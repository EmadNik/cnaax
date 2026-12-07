package tui

import (
	"fmt"
	"strings"
	"time"

	"github.com/cnaax/cnaax/internal/model"
	"github.com/cnaax/cnaax/internal/ui"
	"github.com/cnaax/cnaax/internal/version"
)

var spinnerFrames = []string{"⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"}

// paint renders the full frame. Every visible row is positioned absolutely
// and cleared, so there is no scrolling and only one buffer write per frame.
func (t *tui) paint() {
	if t.term == nil {
		return
	}

	rows := t.renderFrame()
	var frame strings.Builder
	frame.WriteString("\x1b[?25l\x1b[H")

	for i, row := range rows {
		frame.WriteString("\x1b[2K")
		frame.WriteString(clipRow(row, t.w))
		if i < len(rows)-1 {
			frame.WriteString("\r\n")
		}
	}

	t.term.write(frame.String())
}

// clipRow truncates a (possibly styled) row to the terminal width. Rows are
// normally built to exact width; this is a last-resort guard against wrapping.
func clipRow(row string, width int) string {
	if width <= 0 {
		return ""
	}
	if ui.Width(row) <= width {
		return row
	}
	return ui.Fit(row, width)
}

// ---------------------------------------------------------------------------
// geometry
// ---------------------------------------------------------------------------

func (t *tui) wide() bool {
	return t.w >= wideThreshold && t.h >= tallThreshold
}

func (t *tui) headerHeight() int {
	if t.wide() {
		return 1
	}
	return 2
}

func (t *tui) contentHeight() int {
	n := t.h - t.headerHeight() - 1
	if n < 1 {
		n = 1
	}
	return n
}

func (t *tui) panelInnerHeight() int {
	n := t.contentHeight() - 2
	if n < 1 {
		n = 1
	}
	return n
}

func (t *tui) mainPanelWidth() int {
	if t.wide() {
		return t.w - sidebarWidth - 1
	}
	return t.w
}

func (t *tui) mainInnerWidth() int {
	n := t.mainPanelWidth() - 4
	if n < 1 {
		n = 1
	}
	return n
}

func (t *tui) pageBodyHeight() int {
	return t.contentHeight()
}

// ---------------------------------------------------------------------------
// frame composition
// ---------------------------------------------------------------------------

func (t *tui) renderFrame() []string {
	if t.w < 46 || t.h < 10 {
		return t.tooSmallScreen()
	}
	if !t.ready {
		return t.splashScreen()
	}
	if t.help {
		return t.helpScreen()
	}
	if t.wide() {
		return t.wideScreen()
	}
	return t.narrowScreen()
}

func (t *tui) wideScreen() []string {
	contentH := t.contentHeight()
	side := t.sidebarLines(contentH)
	main := t.mainLines(contentH)

	rows := make([]string, 0, t.h)
	rows = append(rows, t.headerRow())
	for i := 0; i < contentH; i++ {
		rows = append(rows, side[i]+" "+main[i])
	}
	rows = append(rows, t.footerRow())
	return rows
}

func (t *tui) narrowScreen() []string {
	rows := make([]string, 0, t.h)
	rows = append(rows, t.headerRow())
	rows = append(rows, t.tabStrip())
	rows = append(rows, t.mainLines(t.contentHeight())...)
	rows = append(rows, t.footerRow())
	return rows
}

// mainLines builds the framed main panel.
func (t *tui) mainLines(height int) []string {
	width := t.mainPanelWidth()
	innerH := height - 2
	if innerH < 1 {
		innerH = 1
	}

	lines := t.bodyLines(t.current)
	lines = t.clipBody(lines, innerH)

	return ui.BoxSized(t.panelTitle(), width, height, lines, true)
}

// clipBody limits body rows and appends a "more" hint when content is cut.
func (t *tui) clipBody(lines []string, height int) []string {
	if len(lines) <= height {
		return lines
	}
	if height <= 1 {
		return lines[:height]
	}
	more := len(lines) - height + 1
	out := make([]string, 0, height)
	out = append(out, lines[:height-1]...)
	out = append(out, ui.Faint.Sf("… %d more  ↓", more))
	return out
}

// panelTitle composes the focused panel's title with position context.
func (t *tui) panelTitle() string {
	title := viewTitles[t.current]
	switch t.current {
	case viewFindings:
		title += " · " + t.filter.String()
	case viewPlan:
		if t.planOK {
			title += fmt.Sprintf(" · %d items", len(t.plan))
		}
	case viewRules:
		if t.rulesOK {
			title += fmt.Sprintf(" · %d rules", len(t.rules))
		}
	case viewHistory:
		if t.txnsOK {
			title += fmt.Sprintf(" · %d", len(t.txns))
		}
	}

	count := t.entryCount(t.current)
	visible := t.visibleEntries(t.current)
	if count > visible && t.current != viewDashboard {
		cur := t.cursor[t.current] + 1
		title += fmt.Sprintf(" · %d/%d", cur, count)
	}
	return title
}

// ---------------------------------------------------------------------------
// header, tabs, footer
// ---------------------------------------------------------------------------

func (t *tui) headerRow() string {
	clock := time.Now().Format("15:04")
	t.lastClock = clock

	left := "  " + ui.GradientBrand("◆ CNAAX") + " " + ui.Dim.S(version.Short) +
		"   " + ui.Separator.S("│") + "   " + ui.PanelTitle.S(viewTitles[t.current])

	right := ui.Dim.S(clock)
	if t.reportOK && t.w >= 96 {
		profile := orDash(t.report.Profile)
		role := orDash(t.report.Role)
		right = ui.Dim.S(profile) + ui.Separator.S(" · ") + ui.Dim.S(role) +
			ui.Separator.S("   │   ") + ui.Dim.S(clock)
	}
	if t.w < 72 {
		right = ui.Dim.S(clock)
	}

	content := left
	if ui.Width(left)+ui.Width(right)+2 <= t.w {
		gap := t.w - ui.Width(left) - ui.Width(right) - 2
		content = left + strings.Repeat(" ", gap) + right + "  "
	}
	return ui.FullRow(content, t.w, ui.Bar)
}

// tabStrip renders the narrow layout's view tabs.
func (t *tui) tabStrip() string {
	type tab struct {
		key   string
		label string
		short string
		view  viewId
	}
	tabs := []tab{
		{"a", "Dashboard", "Dash", viewDashboard},
		{"d", "Findings", "Find", viewFindings},
		{"p", "Plan", "Plan", viewPlan},
		{"b", "Rules", "Rules", viewRules},
		{"t", "History", "Hist", viewHistory},
	}

	build := func(withLabels bool) string {
		var parts []string
		for _, tb := range tabs {
			label := tb.short
			if withLabels {
				label = tb.label
			}
			text := " " + tb.key + " " + label + " "
			if tb.view == t.current {
				parts = append(parts, ui.Selection.S(text))
			} else {
				parts = append(parts, ui.Separator.S(text))
			}
		}
		return " " + strings.Join(parts, ui.Faint.S("·"))
	}

	line := build(true)
	if ui.Width(line) > t.w {
		line = build(false)
	}
	if ui.Width(line) > t.w {
		line = " " + ui.Selection.S(" "+viewTitles[t.current]+" ") + ui.Dim.S("   Tab next  ·  ? help")
	}
	return ui.Fit(line, t.w)
}

func (t *tui) footerRow() string {
	left := t.footerHints()
	right := ""

	now := time.Now()
	if t.msg != "" && !t.toastExpired(now) {
		style := ui.Info
		switch {
		case strings.HasPrefix(t.msg, "✓"):
			style = ui.Success
		case strings.HasPrefix(t.msg, "press q"):
			style = ui.Warning
		}
		right = style.S(t.msg)
	} else if !t.quitArmedUntil.IsZero() && now.Before(t.quitArmedUntil) {
		right = ui.Warning.S("q again to quit")
	} else if t.current != viewDashboard {
		count := t.entryCount(t.current)
		if count > 0 {
			right = ui.Faint.Sf("%d/%d", t.cursor[t.current]+1, count)
		}
	}

	if right == "" {
		return ui.Fit(" "+left, t.w)
	}
	gap := t.w - ui.Width(left) - ui.Width(right) - 2
	if gap < 1 {
		return ui.Fit(" "+left, t.w)
	}
	return ui.Fit(" "+left+strings.Repeat(" ", gap)+right+" ", t.w)
}

func (t *tui) footerHints() string {
	type hint struct{ key, desc string }

	hints := []hint{
		{"↑↓", "move"},
		{"⏎", "details"},
		{"r", "refresh"},
		{"?", "help"},
		{"q", "quit"},
	}
	if t.current == viewDashboard || (t.countAtCursor() == 0 && t.current != viewFindings) {
		hints = []hint{
			{"?", "help"},
			{"r", "refresh"},
			{"q", "quit"},
		}
	} else if t.current == viewFindings {
		hints = append(hints[:2], append([]hint{{"f", "filter"}}, hints[2:]...)...)
	}

	var parts []string
	for _, h := range hints {
		parts = append(parts, ui.Keycap.S(" "+h.key+" ")+" "+ui.Dim.S(h.desc))
	}

	if t.w < 64 {
		// Drop descriptions on very narrow terminals, keeping the keycaps legible.
		parts = parts[:0]
		for _, h := range hints {
			parts = append(parts, ui.Keycap.S(" "+h.key+" "))
		}
	}
	return strings.Join(parts, "  ")
}

func (t *tui) countAtCursor() int {
	switch t.current {
	case viewFindings:
		return len(t.findings())
	case viewPlan:
		return len(t.plan)
	case viewRules:
		return len(t.rules)
	case viewHistory:
		return len(t.txns)
	}
	return 0
}

// ---------------------------------------------------------------------------
// sidebar
// ---------------------------------------------------------------------------

func (t *tui) sidebarLines(height int) []string {
	navH := 10
	if height < 24 {
		navH = 8
	}
	maxNav := height - 5
	if navH > maxNav {
		navH = maxNav
	}
	if navH < 5 {
		navH = 5
	}

	nav := ui.BoxSized("Navigation", sidebarWidth, navH, t.navLines(navH-2), false)
	postureH := height - navH - 1
	if postureH < 3 {
		postureH = 3
	}

	posture := ui.BoxSized("Security posture", sidebarWidth, postureH, t.postureLines(postureH-2), false)

	out := make([]string, 0, height)
	out = append(out, nav...)
	out = append(out, strings.Repeat(" ", sidebarWidth))
	out = append(out, posture...)
	for len(out) < height {
		out = append(out, strings.Repeat(" ", sidebarWidth))
	}
	return out[:height]
}

func (t *tui) navLines(innerH int) []string {
	inner := sidebarWidth - 4
	views := []viewId{viewDashboard, viewFindings, viewPlan, viewRules, viewHistory}
	keys := []string{"a", "d", "p", "b", "t"}

	lines := []string{}
	for i, v := range views {
		active := v == t.current
		marker := " "
		if active {
			marker = "▸"
		}
		line := marker + " " + viewIcons[v] + "  " + keys[i] + "  " + viewTitles[v]

		badge := t.viewBadge(v)
		if badge != "" {
			avail := inner - ui.Width(badge) - 1
			if avail < 1 {
				avail = 1
			}
			line = ui.Fit(line, avail) + " " + badge
		}

		if active {
			lines = append(lines, ui.FullRow(line, inner, ui.Selection))
		} else {
			lines = append(lines, FitPlain(line, inner))
		}
	}

	if len(lines) < innerH {
		lines = append(lines, "")
	}
	if len(lines) < innerH {
		lines = append(lines, ui.Faint.S("? help")+ui.Faint.S("   q quit"))
	}

	if len(lines) > innerH {
		lines = lines[:innerH]
	}
	return lines
}

// viewBadge returns the compact counter shown next to a view.
func (t *tui) viewBadge(v viewId) string {
	switch v {
	case viewFindings:
		if t.reportOK {
			n := 0
			for _, r := range t.report.Results {
				if r.Status != model.StatusPass {
					n++
				}
			}
			if n == 0 {
				return ui.Good.S("✓")
			}
			return ui.Failure.Sf("%d", n)
		}
	case viewPlan:
		if t.planOK {
			if len(t.plan) == 0 {
				return ui.Good.S("✓")
			}
			return ui.Accent.Sf("%d", len(t.plan))
		}
		if t.reportOK {
			n := t.report.Summary.Fail + t.report.Summary.Warn
			if n == 0 {
				return ui.Good.S("✓")
			}
			return ui.Accent.Sf("%d", n)
		}
	case viewRules:
		if t.rulesOK {
			return ui.Faint.Sf("%d", len(t.rules))
		}
	case viewHistory:
		if t.txnsOK {
			return ui.Faint.Sf("%d", len(t.txns))
		}
	}
	return ""
}

func (t *tui) postureLines(innerH int) []string {
	inner := sidebarWidth - 4
	if !t.reportOK {
		msg := "audit unavailable"
		if t.reportError != nil {
			msg = t.reportError.Error()
		}
		return []string{
			ui.Failure.S("audit error"),
			"",
			ui.Faint.S(ui.Truncate(msg, inner)),
		}
	}

	r := t.report
	lines := []string{
		ui.White.Sf("%d", r.Score) + ui.Dim.S(" / 100   ") + ui.ScoreStyle(r.Score).S(ui.ScoreLabel(r.Score)),
		ui.ScoreBar(r.Score, inner),
		"",
	}

	lines = append(lines, fitPair("profile", orDash(r.Profile), inner))
	lines = append(lines, fitPair("role", orDash(r.Role), inner))
	lines = append(lines, "")

	s := r.Summary
	lines = append(lines, ui.Success.Sf("PASS %-3d", s.Pass)+" "+ui.Failure.Sf("FAIL %-3d", s.Fail))
	lines = append(lines, ui.Warning.Sf("WARN %-3d", s.Warn)+" "+ui.Neutral.Sf("N/A  %-3d", s.NotApplicable))
	if s.Error > 0 || s.Unsupported > 0 || s.Skipped > 0 {
		lines = append(lines, ui.Failure.Sf("ERR %-2d", s.Error)+" "+
			ui.Info.Sf("UNS %-2d", s.Unsupported)+" "+ui.Neutral.Sf("SKIP %d", s.Skipped))
	}

	lines = append(lines, "")
	lines = append(lines, ui.Faint.S("SYSTEM"))
	lines = append(lines, ui.Faint.S("OS")+"     "+ui.Fit(orUnknown(r.System.OS.Pretty), inner-7))
	lines = append(lines, ui.Faint.S("Kernel")+" "+ui.Fit(orUnknown(r.System.Kernel.Release), inner-7))

	lines = append(lines, "", ui.Faint.S("PLATFORM"))
	lines = append(lines, ui.Faint.S("Package")+" "+ui.Fit(orUnknown(r.System.PackageManager), inner-8))
	lines = append(lines, ui.Faint.S("Systemd")+" "+boolSidebar(r.System.Systemd))
	lines = append(lines, ui.Faint.S("SSH")+"     "+boolSidebar(r.System.SSH.ServerInstalled))

	if len(lines) > innerH {
		lines = lines[:innerH]
	}
	return lines
}

// boolSidebar renders a compact enabled/installed marker for the sidebar.
func boolSidebar(v bool) string {
	if v {
		return ui.Good.S("enabled")
	}
	return ui.Faint.S("disabled")
}

// fitPair renders a small two-column label/value line in the sidebar.
func fitPair(label, value string, width int) string {
	lw := 8
	if width < 16 {
		return ui.Faint.S(ui.Truncate(value, width))
	}
	return ui.Faint.S(ui.Pad(label, lw)) + ui.Fit(value, width-lw)
}

// ---------------------------------------------------------------------------
// splash and degraded screens
// ---------------------------------------------------------------------------

func (t *tui) splashScreen() []string {
	rows := make([]string, t.h)

	var block []string
	if t.w >= 56 {
		for _, line := range ui.WordmarkStyled() {
			block = append(block, line)
		}
	} else {
		block = append(block, ui.GradientBrand("CNAAX"))
	}

	block = append(block, "")
	block = append(block, ui.Dim.S("Linux security audit & hardening"))
	block = append(block, ui.Brand.S(version.Short))
	block = append(block, "")

	frame := spinnerFrames[t.spinner%len(spinnerFrames)]
	block = append(block, ui.Accent.S(frame)+" "+ui.White.S("Running system audit…"))
	block = append(block, ui.Faint.S("loading rules, profiles and controls"))

	start := (t.h - len(block)) / 2
	if start < 0 {
		start = 0
	}
	for i, line := range block {
		row := start + i
		if row >= 0 && row < len(rows) {
			rows[row] = ui.Center(line, t.w)
		}
	}

	if t.h >= 8 {
		rows[t.h-2] = ui.Center(ui.Faint.S("CNAAX does not claim that a system is secure."), t.w)
		rows[t.h-1] = ""
	}
	return rows
}

func (t *tui) tooSmallScreen() []string {
	rows := make([]string, t.h)
	msg := []string{
		ui.GradientBrand("CNAAX"),
		"",
		ui.Warning.S("Terminal too small"),
		ui.Faint.Sf("resize to at least 46 × 10 (now %d × %d)", t.w, t.h),
	}
	start := (t.h - len(msg)) / 2
	if start < 0 {
		start = 0
	}
	for i, line := range msg {
		if start+i < len(rows) {
			rows[start+i] = ui.Center(line, t.w)
		}
	}
	return rows
}

// ---------------------------------------------------------------------------
// help overlay
// ---------------------------------------------------------------------------

func (t *tui) helpScreen() []string {
	bodyH := t.contentHeight()
	if !t.wide() {
		bodyH = t.h - 2
	}

	rows := make([]string, 0, t.h)
	rows = append(rows, t.headerRow())

	content := t.helpLines()
	modalW := 92
	if t.w-4 < modalW {
		modalW = t.w - 4
	}
	if modalW < 30 {
		modalW = t.w
	}

	// Reserve two rows for the frame so the bottom border always fits.
	maxContent := bodyH - 2
	if maxContent < 1 {
		maxContent = 1
	}
	if len(content) > maxContent {
		content = content[:maxContent]
	}

	modalH := len(content) + 2

	box := ui.BoxSized("Keyboard shortcuts", modalW, modalH, content, true)

	leftPad := (t.w - modalW) / 2
	if leftPad < 0 {
		leftPad = 0
	}
	topPad := (bodyH - len(box)) / 2
	if topPad < 0 {
		topPad = 0
	}

	for i := 0; i < bodyH; i++ {
		rows = append(rows, "")
	}
	for i, line := range box {
		idx := 1 + topPad + i
		if idx >= 1 && idx < 1+bodyH && idx < len(rows) {
			rows[idx] = strings.Repeat(" ", leftPad) + line
		}
	}

	rows = append(rows, ui.Fit(" "+ui.Keycap.S(" Esc ")+" "+ui.Dim.S("close help"), t.w))
	return rows
}

// FitPlain pads a styled line to width, used by sidebar navigation rows.
func FitPlain(s string, width int) string {
	return ui.Fit(s, width)
}
