package ui

import (
	"fmt"
	"strings"

	"github.com/cnaax/cnaax/internal/model"
)

// ---------------------------------------------------------------------------
// frame drawing
// ---------------------------------------------------------------------------

const (
	boxTL = "╭"
	boxTR = "╮"
	boxBL = "╰"
	boxBR = "╯"
	boxH  = "─"
	boxV  = "│"
)

// FullRow paints content across exactly width cells using a style. Any reset
// sequences inside content are followed by the style again, so a background
// highlight survives nested colors.
func FullRow(content string, width int, style Style) string {
	body := Fit(content, width)
	seq := style.sequence()
	if seq == "" {
		return body
	}
	body = strings.ReplaceAll(body, ansiReset, ansiReset+seq)
	return seq + body + ansiReset
}

// BoxTop draws the top border of a panel with an optional embedded title.
// The returned string is exactly width cells wide.
func BoxTop(title string, width int, focus bool) string {
	if width < 4 {
		return Separator.S(strings.Repeat(boxH, maxInt(width, 0)))
	}

	border := Border
	if focus {
		border = BorderFocus
	}

	if strings.TrimSpace(title) == "" {
		return border.S(boxTL + strings.Repeat(boxH, width-2) + boxTR)
	}

	titleText := " " + title + " "
	if Width(titleText) > width-4 {
		plain := Truncate(PlainText(title), maxInt(width-6, 1))
		titleText = " " + plain + " "
	}
	if !strings.ContainsRune(titleText, '\x1b') || !Enabled() {
		titleText = PanelTitle.S(titleText)
	}

	fill := width - 3 - Width(titleText)
	if fill < 0 {
		fill = 0
	}
	return border.S(boxTL+boxH) + titleText + border.S(strings.Repeat(boxH, fill)+boxTR)
}

// BoxBottom draws the bottom border of a panel.
func BoxBottom(width int, focus bool) string {
	if width < 4 {
		return Separator.S(strings.Repeat(boxH, maxInt(width, 0)))
	}
	border := Border
	if focus {
		border = BorderFocus
	}
	return border.S(boxBL + strings.Repeat(boxH, width-2) + boxBR)
}

// BoxRow draws one content row inside a panel, with one cell of horizontal
// padding on each side. content may contain ANSI styling.
func BoxRow(content string, width int, focus bool) string {
	return boxRow(content, width, boxV, focus)
}

// BoxRowGlyph draws a content row with a custom right border glyph (used for
// scrollbars).
func BoxRowGlyph(content string, width int, right string, focus bool) string {
	return boxRow(content, width, right, focus)
}

func boxRow(content string, width int, right string, focus bool) string {
	if width < 4 {
		return Fit(content, width)
	}
	border := Border
	if focus {
		border = BorderFocus
	}
	inner := width - 4
	if inner < 0 {
		inner = 0
	}
	return border.S(boxV) + " " + Fit(content, inner) + " " + border.S(right)
}

// Box draws a full panel. Every returned line is exactly width cells wide.
func Box(title string, width int, lines []string, focus bool) []string {
	out := []string{BoxTop(title, width, focus)}
	for _, line := range lines {
		out = append(out, BoxRow(line, width, focus))
	}
	out = append(out, BoxBottom(width, focus))
	return out
}

// BoxSized draws a panel of exactly height rows, clipping or padding content.
func BoxSized(title string, width, height int, lines []string, focus bool) []string {
	if height < 2 {
		return Box(title, width, lines, focus)
	}
	inner := height - 2
	if len(lines) > inner {
		lines = lines[:inner]
	}
	out := make([]string, 0, height)
	out = append(out, BoxTop(title, width, focus))
	for _, line := range lines {
		out = append(out, BoxRow(line, width, focus))
	}
	for len(out) < height-1 {
		out = append(out, BoxRow("", width, focus))
	}
	out = append(out, BoxBottom(width, focus))
	return out
}

// RuleLine renders a section rule with an embedded label:
//
//	── Assessment summary ────────────────────────────────
func RuleLine(label string, width int) string {
	label = strings.TrimSpace(label)
	if label == "" {
		return Separator.S(strings.Repeat(boxH, maxInt(width, 0)))
	}
	head := " " + Header.S(label) + " "
	n := width - Width(head) - 2
	if n < 0 {
		n = 0
	}
	return Separator.S(strings.Repeat(boxH, 2)) + head + Separator.S(strings.Repeat(boxH, n))
}

// HRule renders a horizontal rule of exactly width cells.
func HRule(width int) string {
	return Separator.S(strings.Repeat(boxH, maxInt(width, 0)))
}

// SectionTitle renders a CLI section heading with a short accent bar.
func SectionTitle(title string) string {
	return Accent.S("▌") + " " + Header.S(title)
}

// KVLine renders an aligned "label value" line used in panels.
func KVLine(label, value string, labelWidth, width int) string {
	label = strings.TrimSpace(label)
	plain := Label.S(padRight(label, labelWidth))

	avail := width - labelWidth - 1
	if avail < 1 {
		return TrimTo(plain+" "+value, width)
	}
	return plain + " " + Fit(value, avail)
}

// TwoColumn joins two column blocks into lines of a shared height.
func TwoColumn(left, right []string, leftWidth, gap, height int) []string {
	if height < 0 {
		height = 0
	}
	out := make([]string, 0, height)
	for i := 0; i < height; i++ {
		l, r := "", ""
		if i < len(left) {
			l = left[i]
		}
		if i < len(right) {
			r = right[i]
		}
		out = append(out, Fit(l, leftWidth)+strings.Repeat(" ", gap)+r)
	}
	return out
}

// ---------------------------------------------------------------------------
// summary rendering
// ---------------------------------------------------------------------------

// StackedBar renders the full status mix of a summary as a single bar of
// exactly width cells. Colors separate the segments; without color the bar
// degrades to a pass ratio.
func StackedBar(s model.Summary, width int) string {
	if width < 1 {
		return ""
	}

	type segment struct {
		count int
		style Style
		label string
	}

	segs := []segment{
		{s.Pass, Success, "pass"},
		{s.Fail, Failure, "fail"},
		{s.Warn, Warning, "warn"},
		{s.Error, Critical, "error"},
		{s.Unsupported, Info, "unsupported"},
		{s.NotApplicable + s.Skipped, Neutral, "other"},
	}

	total := 0
	for _, seg := range segs {
		total += seg.count
	}

	if total == 0 {
		return Separator.S(strings.Repeat("░", width))
	}

	if !Enabled() {
		filled := width * s.Pass / total
		return strings.Repeat("█", filled) + Separator.S(strings.Repeat("░", width-filled))
	}

	// Largest-remainder allocation keeps the bar exactly width cells.
	parts := make([]int, len(segs))
	rem := make([]int, len(segs))
	used := 0
	for i, seg := range segs {
		parts[i] = width * seg.count / total
		rem[i] = width * seg.count % total
		used += parts[i]
	}
	for used < width {
		best := -1
		for i := range segs {
			if segs[i].count == 0 || parts[i] >= segs[i].count {
				continue
			}
			if best == -1 || rem[i] > rem[best] {
				best = i
			}
		}
		if best == -1 {
			break
		}
		parts[best]++
		rem[best] = -1
		used++
	}

	var b strings.Builder
	for i, seg := range segs {
		if parts[i] == 0 {
			continue
		}
		glyph := "█"
		if seg.count == 0 {
			glyph = "░"
		}
		b.WriteString(seg.style.S(strings.Repeat(glyph, parts[i])))
	}
	if pad := width - used; pad > 0 {
		b.WriteString(Separator.S(strings.Repeat("░", pad)))
	}
	return b.String()
}

// StatusChips renders a row of status pills. Zero counts are omitted except
// for PASS/FAIL, which anchor the summary. compat keeps the line narrow.
func StatusChips(s model.Summary, compact bool) string {
	type chip struct {
		kind  string
		label string
		count int
		keep  bool
	}

	chips := []chip{
		{"PASS", "PASS", s.Pass, true},
		{"FAIL", "FAIL", s.Fail, true},
		{"WARN", "WARN", s.Warn, false},
		{"ERROR", "ERROR", s.Error, false},
		{"NOT_APPLICABLE", "N/A", s.NotApplicable, false},
		{"UNSUPPORTED", "UNS", s.Unsupported, false},
		{"SKIPPED", "SKIP", s.Skipped, false},
	}

	var out []string
	for _, c := range chips {
		if c.count == 0 && !c.keep {
			continue
		}
		label := fmt.Sprintf("%s %d", c.label, c.count)
		out = append(out, Pill(c.kind, label))
	}
	return strings.Join(out, " ")
}

// CountsRow renders the status counters as one themed line.
func CountsRow(s model.Summary) string {
	return StatusChips(s, false)
}

// SeverityRow renders the severity counters as one themed line.
func SeverityRow(s model.Summary) string {
	cells := []string{
		Pill("CRITICAL", fmt.Sprintf("CRIT %d", s.Critical)),
		Pill("HIGH", fmt.Sprintf("HIGH %d", s.High)),
		Pill("MEDIUM", fmt.Sprintf("MED %d", s.Medium)),
		Pill("LOW", fmt.Sprintf("LOW %d", s.Low)),
	}
	return strings.Join(cells, " ")
}

// CountsRowCompact renders narrowed status counters for narrow terminals.
func CountsRowCompact(s model.Summary) string {
	return StatusChips(s, true)
}

// MiniBar renders the category pass share bar.
func MiniBar(pass, total, width int) string {
	return miniBar(pass, total, width)
}

func maxInt(a, b int) int {
	if a > b {
		return a
	}
	return b
}
