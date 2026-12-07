package tui

import (
	"fmt"
	"strings"

	"github.com/cnaax/cnaax/internal/model"
	"github.com/cnaax/cnaax/internal/ui"
)

// ---------------------------------------------------------------------------
// dashboard
// ---------------------------------------------------------------------------

func (t *tui) dashboardLines() []string {
	iw := t.mainInnerWidth()

	if !t.reportOK {
		return t.errorBlock("audit pipeline failed", t.reportError)
	}

	if iw >= 90 {
		leftW := (iw - 2) * 58 / 100
		rightW := iw - 2 - leftW
		left := t.dashboardLeft(leftW, len(t.report.Categories), false)
		right := t.dashboardRight(rightW)
		height := len(left)
		if len(right) > height {
			height = len(right)
		}
		return ui.TwoColumn(left, right, leftW, 2, height)
	}

	// Single column: reserve room for a compact open-findings digest and
	// cap the category list to whatever fits above it.
	innerH := t.panelInnerHeight()
	findings := t.findings()

	reserve := 0
	if len(findings) > 0 {
		reserve = 2 + min(len(findings), 2) // blank + heading + up to two rows
	}

	maxCats := innerH - 8 - reserve
	if maxCats < 0 {
		maxCats = 0
		reserve = 0
	}

	out := t.dashboardLeft(iw, maxCats, true)
	if reserve > 0 {
		maxRows := innerH - len(out) - 2
		if maxRows > 2 {
			maxRows = 2
		}
		if maxRows >= 1 {
			out = append(out, "")
			out = append(out, t.dashboardFindings(iw, maxRows)...)
		}
	}
	return out
}

// dashboardFindings is a compact open-findings block for single-column
// dashboards. It only renders when vertical space allows it.
func (t *tui) dashboardFindings(width, maxRows int) []string {
	findings := t.findings()
	title := "OPEN FINDINGS"
	if len(findings) > 0 {
		title = fmt.Sprintf("OPEN FINDINGS · %d", len(findings))
	}
	out := []string{ui.RuleLine(title, width)}
	if len(findings) == 0 {
		return append(out, "  "+ui.Success.S("✓ no findings"))
	}

	for i := 0; i < len(findings) && i < maxRows; i++ {
		f := findings[i]
		name := t.ruleName(f.RuleID)
		line := "  " + ui.StatusGlyph(string(f.Status)) + " " +
			ui.SeverityPad(string(f.Severity), 8) +
			ui.Accent.S(ui.TrimTo(f.RuleID, 18)) + "  " +
			ui.Faint.S(ui.Truncate(name, max(width-38, 8)))
		out = append(out, ui.Fit(line, width))
	}
	return out
}

func (t *tui) dashboardLeft(width, maxCategories int, compact bool) []string {
	r := t.report

	out := []string{
		ui.RuleLine("SECURITY POSTURE", width),
		"",
		fmt.Sprintf("  %s %s   %s",
			ui.Title.Sf("%d", r.Score),
			ui.Dim.S("/ 100"),
			ui.ScoreStyle(r.Score).S(ui.ScoreLabel(r.Score)),
		),
		"  " + ui.ScoreBar(r.Score, max(width-4, 6)),
	}
	if compact {
		out = append(out,
			"  "+ui.Faint.S("profile")+" "+ui.White.S(orDash(t.report.Profile))+
				"   "+ui.Faint.S("role")+" "+ui.White.S(orDash(t.report.Role)),
			ui.StatusChips(r.Summary, width < 62),
			"",
			ui.RuleLine("CHECKS BY CATEGORY", width),
		)
	} else {
		out = append(out,
			"",
			"  "+ui.Faint.S("profile")+" "+ui.White.S(orDash(t.report.Profile))+
				"   "+ui.Faint.S("role")+" "+ui.White.S(orDash(t.report.Role)),
			"",
			ui.StatusChips(r.Summary, width < 62),
			"",
			ui.RuleLine("CHECKS BY CATEGORY", width),
		)
	}

	if len(r.Categories) == 0 {
		out = append(out, ui.Faint.S("  no category data"))
		return out
	}

	limit := len(r.Categories)
	if maxCategories < limit {
		limit = maxCategories
	}
	if limit < len(r.Categories) {
		if limit > 0 {
			limit-- // keep one row for the "+N more" hint
		}
		for i := 0; i < limit; i++ {
			out = append(out, t.categoryRow(r.Categories[i], width))
		}
		if limit > 0 {
			out = append(out, "  "+ui.Faint.Sf("+%d more categories", len(r.Categories)-limit))
		}
		return out
	}
	for i := 0; i < limit; i++ {
		out = append(out, t.categoryRow(r.Categories[i], width))
	}

	return out
}

func (t *tui) dashboardRight(width int) []string {
	r := t.report

	out := []string{
		ui.RuleLine("SYSTEM", width),
	}

	rows := [][2]string{
		{"OS", orUnknown(r.System.OS.Pretty)},
		{"Kernel", orUnknown(r.System.Kernel.Release)},
		{"Host", orUnknown(r.System.Kernel.Hostname)},
		{"Firewall", firewallLabel(r.System)},
		{"SELinux", orUnknown(r.System.MAC.SELinux)},
	}
	for _, row := range rows {
		out = append(out, "  "+ui.Faint.S(ui.Pad(row[0], 9))+ui.Fit(row[1], width-11))
	}

	out = append(out, "", ui.RuleLine("OPEN FINDINGS", width))

	findings := t.findings()
	if len(findings) == 0 {
		out = append(out,
			"  "+ui.Success.S("✓ no findings"),
			"  "+ui.Faint.S("every evaluated control passed"),
		)
	} else {
		limit := 4
		for i, f := range findings {
			if i >= limit {
				out = append(out, "  "+ui.Faint.Sf("+%d more", len(findings)-limit))
				break
			}
			name := t.ruleName(f.RuleID)
			head := "  " + ui.StatusGlyph(string(f.Status)) + " " + ui.SeverityPad(string(f.Severity), 8) +
				ui.Accent.S(ui.TrimTo(f.RuleID, 18))
			out = append(out, head)
			if name != "" {
				out = append(out, "    "+ui.Faint.S(ui.Truncate(name, width-4)))
			}
		}
	}

	out = append(out, "", ui.Faint.S("press p to inspect the remediation plan"))
	return out
}

func (t *tui) categoryRow(cat model.CategorySummary, width int) string {
	inner := width - 2
	nameW := 13
	if inner < 40 {
		nameW = 10
	}
	countsW := 14
	barW := inner - nameW - countsW - 3
	if barW < 6 {
		barW = 6
	}
	if barW > 26 {
		barW = 26
	}

	s := cat.Summary
	total := s.Pass + s.Fail + s.Warn + s.NotApplicable + s.Unsupported + s.Error + s.Skipped
	if total == 0 {
		total = 1
	}

	counts := ui.Success.Sf("%dP", s.Pass)
	if s.Fail > 0 {
		counts += " " + ui.Failure.Sf("%dF", s.Fail)
	}
	if s.Warn > 0 {
		counts += " " + ui.Warning.Sf("%dW", s.Warn)
	}
	if s.Fail == 0 && s.Warn == 0 {
		counts += " " + ui.Faint.S("ok")
	}

	return "  " + ui.Accent.S(ui.Pad(categoryTitle(cat.Category), nameW)) +
		ui.StackedBar(s, barW) + "  " + counts
}

func firewallLabel(snap model.SystemSnapshot) string {
	if strings.TrimSpace(snap.Firewall.Backend) == "" {
		return "not detected"
	}
	state := snap.Firewall.State
	if state == "" {
		state = "unknown"
	}
	switch state {
	case "active":
		return snap.Firewall.Backend + " · " + ui.Good.S("active")
	case "inactive":
		return snap.Firewall.Backend + " · " + ui.Warning.S("inactive")
	default:
		return snap.Firewall.Backend + " · " + state
	}
}

// categoryTitle humanizes category slugs while preserving initialisms.
func categoryTitle(s string) string {
	words := strings.FieldsFunc(strings.ToLower(s), func(r rune) bool {
		return r == '-' || r == '_' || r == ' '
	})
	initialisms := map[string]string{
		"ssh": "SSH", "sudo": "Sudo", "pam": "PAM", "tls": "TLS", "acl": "ACL",
		"os": "OS", "dns": "DNS", "tcp": "TCP", "udp": "UDP", "ipv4": "IPv4",
		"ipv6": "IPv6", "mac": "MAC", "fs": "FS",
	}
	for i, w := range words {
		if w == "" {
			continue
		}
		if up, ok := initialisms[w]; ok {
			words[i] = up
			continue
		}
		words[i] = strings.ToUpper(w[:1]) + w[1:]
	}
	return strings.Join(words, " ")
}

// ---------------------------------------------------------------------------
// findings
// ---------------------------------------------------------------------------

func (t *tui) findingsLines() []string {
	iw := t.mainInnerWidth()

	if !t.reportOK {
		return t.errorBlock("audit pipeline failed", t.reportError)
	}

	out := []string{
		t.filterStrip(iw),
		"",
	}

	results := t.findings()
	if len(results) == 0 {
		out = append(out,
			"",
			ui.Success.S("  ✓ No findings match this filter."),
			"",
			ui.Faint.S("  press f to cycle filters: ALL → FAIL → WARN → ERROR → N/A → UNSUPPORTED"),
		)
		return out
	}

	for i := t.top[viewFindings]; i < len(results); i++ {
		r := results[i]
		out = append(out, t.findingEntry(r, i == t.cursor[viewFindings], t.expanded[t.expandKey(viewFindings, r.RuleID)], iw)...)
	}
	return out
}

func (t *tui) filterStrip(width int) string {
	filters := []findingsFilter{
		filterAll, filterFail, filterWarn, filterError, filterNotApplicable, filterUnsupported,
	}

	var parts []string
	for _, f := range filters {
		label := f.String()
		if f == t.filter {
			parts = append(parts, ui.Pill("INFO", label))
		} else {
			parts = append(parts, ui.Faint.S(" "+label+" "))
		}
	}

	line := ui.Faint.S("filter") + "  " + strings.Join(parts, " ")
	return ui.Fit(line, width)
}

func (t *tui) findingEntry(r model.CheckResult, selected, expanded bool, width int) []string {
	name := t.ruleName(r.RuleID)

	marker := "  "
	if selected {
		marker = "▸ "
	}

	head := marker + ui.StatusGlyph(string(r.Status)) + " " +
		ui.StatusPad(string(r.Status), 8) + " " +
		ui.SeverityPad(string(r.Severity), 8) + " " +
		ui.Accent.S(ui.Pad(r.RuleID, 18)) + " "

	avail := width - ui.Width(head) - 1
	if avail < 8 {
		avail = 8
	}
	head += ui.Dim.S(ui.Truncate(name, avail))

	var row string
	if selected {
		row = ui.FullRow(head, width, ui.Selection)
	} else {
		row = ui.Fit(head, width)
	}

	out := []string{row}
	if expanded {
		out = append(out, detailField("current", orNone(r.Current), width)...)
		out = append(out, detailField("expected", orNone(r.Expected), width)...)
		if strings.TrimSpace(r.Details) != "" {
			out = append(out, detailField("details", ui.PlainText(r.Details), width)...)
		}
		meta := ui.Faint.S("change") + " " + ui.Risk(string(r.ChangeRisk)) +
			ui.Faint.S("   lockout") + " " + riskStyled(r.LockoutRisk) +
			ui.Faint.S("   remediation") + " " + availabilityStyled(r.RemediationAvailable)
		out = append(out, "      "+ui.Faint.S(ui.Pad("risk", 11))+meta)
		if strings.TrimSpace(r.Error) != "" {
			out = append(out, detailField("error", ui.PlainText(r.Error), width)...)
		}
	}
	return out
}

// detailField renders a labelled detail row with wrapped plain text.
func detailField(label, value string, width int) []string {
	value = strings.TrimSpace(value)
	indent := "      "
	labelW := 11
	avail := width - ui.Width(indent) - labelW - 1
	if avail < 8 {
		avail = 8
	}

	parts := ui.Wrap(value, avail)
	if len(parts) == 0 {
		parts = []string{""}
	}

	out := []string{
		indent + ui.Faint.S(ui.Pad(label, labelW)) + ui.PlainText(parts[0]),
	}
	for _, cont := range parts[1:] {
		out = append(out, indent+strings.Repeat(" ", labelW)+cont)
	}
	return out
}

func riskStyled(r model.Risk) string {
	if strings.TrimSpace(string(r)) == "" {
		return ui.Faint.S("none")
	}
	return ui.Risk(string(r))
}

func availabilityStyled(v bool) string {
	if v {
		return ui.Good.S("available")
	}
	return ui.Faint.S("audit only")
}

// ---------------------------------------------------------------------------
// plan
// ---------------------------------------------------------------------------

func (t *tui) planLines() []string {
	iw := t.mainInnerWidth()

	if t.planErr != nil {
		return t.errorBlock("plan pipeline failed", t.planErr)
	}

	if len(t.plan) == 0 {
		return []string{
			"",
			ui.Success.S("  ✓ Nothing to apply. The system matches the selected profile."),
			"",
			ui.Faint.S("  the remediation plan is computed from failed and warning checks"),
		}
	}

	actions, warnings := 0, 0
	risk := map[model.Risk]int{}
	for _, item := range t.plan {
		actions += len(item.Actions)
		warnings += len(item.Warnings)
		risk[item.Rule.ChangeRisk]++
	}

	summary := fmt.Sprintf("  %s %s   %s %s   %s %s",
		ui.Accent.Sf("%d", len(t.plan)), ui.Faint.S("items"),
		ui.Info.Sf("%d", actions), ui.Faint.S("actions"),
		ui.Warning.Sf("%d", warnings), ui.Faint.S("warnings"),
	)

	out := []string{summary, ""}
	if risk[model.RiskHigh] > 0 || risk[model.RiskCritical] > 0 {
		out = append(out,
			"  "+ui.Warning.Sf("%d high/critical change-risk item(s)", risk[model.RiskHigh]+risk[model.RiskCritical]),
			"",
		)
	}

	for i := t.top[viewPlan]; i < len(t.plan); i++ {
		item := t.plan[i]
		out = append(out, t.planEntry(item, i == t.cursor[viewPlan], t.expanded[t.expandKey(viewPlan, item.Rule.ID)], iw)...)
	}
	return out
}

func (t *tui) planEntry(item model.PlanItem, selected, expanded bool, width int) []string {
	marker := "  "
	if selected {
		marker = "▸ "
	}

	actionText := ui.Failure.S("no actions")
	switch n := len(item.Actions); {
	case n == 1:
		actionText = ui.Info.S("1 action")
	case n > 1:
		actionText = ui.Info.Sf("%d actions", n)
	}

	badge := ""
	if len(item.Warnings) > 0 {
		badge = " " + ui.Warning.Sf("!%d", len(item.Warnings))
	}

	head := marker + ui.SeverityPad(string(item.Rule.Severity), 8) + " " +
		ui.RiskPad(string(item.Rule.ChangeRisk), 7) + " " +
		ui.Accent.S(ui.Pad(item.Rule.ID, 18)) + " " +
		ui.Pad(actionText, 11) + badge + " "

	avail := width - ui.Width(head) - 1
	if avail < 8 {
		avail = 8
	}
	name := item.Rule.Name
	if name == "" {
		name = item.Rule.ID
	}
	head += ui.Dim.S(ui.Truncate(name, avail))

	var row string
	if selected {
		row = ui.FullRow(head, width, ui.Selection)
	} else {
		row = ui.Fit(head, width)
	}
	out := []string{row}

	if expanded {
		if strings.TrimSpace(item.Rule.Description) != "" {
			out = append(out, detailField("about", strings.Join(ui.Wrap(item.Rule.Description, width-20), " "), width)...)
		}
		if len(item.Actions) == 0 {
			out = append(out, detailField("actions", "no remediation actions available", width)...)
		}
		for _, act := range item.Actions {
			out = append(out, actionLines(act.Description, width)...)
		}
		for _, f := range item.AffectedFiles {
			out = append(out, detailField("file", f, width)...)
		}
		for _, svc := range item.AffectedServices {
			out = append(out, detailField("service", svc, width)...)
		}
		for _, w := range item.Warnings {
			out = append(out, detailField("warning", w, width)...)
		}
	}
	return out
}

func actionLines(desc string, width int) []string {
	desc = strings.TrimSpace(desc)
	indent := "      "
	avail := width - ui.Width(indent) - 2
	if avail < 8 {
		avail = 8
	}
	parts := ui.Wrap(desc, avail)
	if len(parts) == 0 {
		return nil
	}
	out := []string{indent + ui.Info.S("→") + " " + parts[0]}
	for _, cont := range parts[1:] {
		out = append(out, indent+"  "+cont)
	}
	return out
}

// ---------------------------------------------------------------------------
// rules
// ---------------------------------------------------------------------------

func (t *tui) rulesLines() []string {
	iw := t.mainInnerWidth()

	if t.rulesErr != nil {
		return t.errorBlock("rules failed to load", t.rulesErr)
	}
	if len(t.rules) == 0 {
		return []string{ui.Faint.S("  No rules loaded.")}
	}

	out := []string{
		"  " + ui.Faint.Sf("%d rules · %d categories · select Enter for details",
			len(t.rules), t.ruleCategoryCount()),
		"",
	}

	for i := t.top[viewRules]; i < len(t.rules); i++ {
		rule := t.rules[i]
		out = append(out, t.rulesRow(rule, i == t.cursor[viewRules], t.expanded[t.expandKey(viewRules, rule.ID)], iw)...)
	}
	return out
}

func (t *tui) ruleCategoryCount() int {
	seen := map[string]bool{}
	for _, r := range t.rules {
		seen[r.Category] = true
	}
	return len(seen)
}

func (t *tui) rulesRow(rule model.Rule, selected, expanded bool, width int) []string {
	marker := "  "
	if selected {
		marker = "▸ "
	}

	status := "·"
	if st, ok := t.statusByRule[rule.ID]; ok {
		status = ui.StatusGlyph(string(st))
	}

	head := marker + status + " " +
		ui.SeverityPad(string(rule.Severity), 8) + " " +
		ui.Faint.S(ui.Pad(ui.Truncate(categoryTitle(rule.Category), 11), 11)) + " " +
		ui.Accent.S(ui.Pad(rule.ID, 18)) + " "

	avail := width - ui.Width(head) - 1
	if avail < 8 {
		avail = 8
	}
	head += ui.Truncate(rule.Name, avail)

	var row string
	if selected {
		row = ui.FullRow(head, width, ui.Selection)
	} else {
		row = ui.Fit(head, width)
	}
	out := []string{row}

	if expanded {
		if strings.TrimSpace(rule.Description) != "" {
			out = append(out, detailField("about", rule.Description, width)...)
		}
		out = append(out, detailField("check", rule.Check.Handler, width)...)
		if rule.Remediation.Handler != "" {
			out = append(out, detailField("remediate", rule.Remediation.Handler, width)...)
		} else {
			out = append(out, detailField("remediate", "audit only", width)...)
		}
		out = append(out, detailField("profiles", orDash(strings.Join(rule.Profiles, ", ")), width)...)
		if len(rule.Tags) > 0 {
			out = append(out, detailField("tags", strings.Join(rule.Tags, ", "), width)...)
		}
		roles := "all roles"
		if len(rule.RoleConstraints.Allowed) > 0 {
			roles = "allowed: " + strings.Join(rule.RoleConstraints.Allowed, ", ")
		} else if len(rule.RoleConstraints.Excluded) > 0 {
			roles = "excluded: " + strings.Join(rule.RoleConstraints.Excluded, ", ")
		}
		out = append(out, detailField("roles", roles, width)...)
	}
	return out
}

// ---------------------------------------------------------------------------
// history
// ---------------------------------------------------------------------------

func (t *tui) historyLines() []string {
	iw := t.mainInnerWidth()

	if t.txnsErr != nil {
		return t.errorBlock("history failed to load", t.txnsErr)
	}
	if len(t.txns) == 0 {
		return []string{
			"",
			ui.Faint.S("  No CNAAX transactions recorded yet."),
			"",
			ui.Faint.S("  apply a plan to create the first transaction"),
		}
	}

	out := []string{
		"  " + ui.Faint.Sf("%d transaction(s) · newest first", len(t.txns)),
		"",
	}

	for i := t.top[viewHistory]; i < len(t.txns); i++ {
		tx := t.txns[i]
		out = append(out, t.historyEntry(tx, i == t.cursor[viewHistory], t.expanded[t.expandKey(viewHistory, tx.ID)], iw)...)
	}
	return out
}

func (t *tui) historyEntry(tx model.Transaction, selected, expanded bool, width int) []string {
	marker := "  "
	if selected {
		marker = "▸ "
	}

	statusText := ui.TrimTo(string(tx.Status), 12)
	profile := orDash(tx.Profile)

	head := marker + ui.StatusGlyph(string(tx.Status)) + " " +
		ui.StatusPad(statusText, 13) + " " +
		ui.Faint.S(tx.StartedAt.Format("2006-01-02 15:04")) + "  " +
		ui.Faint.S(ui.Pad(profile, 10))

	avail := width - ui.Width(head) - 2
	if avail < 8 {
		avail = 8
	}
	head += " " + ui.Accent.S(ui.Truncate(tx.ID, avail))

	var row string
	if selected {
		row = ui.FullRow(head, width, ui.Selection)
	} else {
		row = ui.Fit(head, width)
	}
	out := []string{row}

	if expanded {
		out = append(out, detailField("started", tx.StartedAt.Format("2006-01-02 15:04:05 MST"), width)...)
		if !tx.CompletedAt.IsZero() {
			out = append(out, detailField("completed", tx.CompletedAt.Format("2006-01-02 15:04:05 MST"), width)...)
		}
		out = append(out, detailField("mode", fmt.Sprintf("safe %t · dry-run %t · items %d · backups %d",
			tx.Safe, tx.DryRun, len(tx.Items), len(tx.Backups)), width)...)
		for _, item := range tx.Items {
			line := ui.TrimTo(item.RuleID, 18) + "  " + string(item.Status)
			out = append(out, detailField("item", line, width)...)
		}
	}
	return out
}

// ---------------------------------------------------------------------------
// shared helpers
// ---------------------------------------------------------------------------

func (t *tui) errorBlock(title string, err error) []string {
	msg := "unknown error"
	if err != nil {
		msg = err.Error()
	}
	lines := []string{
		"",
		"  " + ui.Failure.S("✖ "+title),
		"",
	}
	for _, part := range ui.Wrap(msg, t.mainInnerWidth()-6) {
		lines = append(lines, "  "+ui.Faint.S(part))
	}
	lines = append(lines, "", "  "+ui.Faint.S("press r to retry"))
	return lines
}

func orNone(s string) string {
	if strings.TrimSpace(s) == "" {
		return "not available"
	}
	return ui.PlainText(s)
}

func orUnknown(s string) string {
	if strings.TrimSpace(s) == "" {
		return "not available"
	}
	return s
}

func orDash(s string) string {
	if strings.TrimSpace(s) == "" {
		return "—"
	}
	return s
}

// ---------------------------------------------------------------------------
// help
// ---------------------------------------------------------------------------

func (t *tui) helpLines() []string {
	type entry struct{ key, desc string }
	groups := []struct {
		title   string
		entries []entry
	}{
		{"NAVIGATION", []entry{
			{"a d p b t", "dashboard / findings / plan / rules / history"},
			{"Tab  ← →", "next / previous view"},
		}},
		{"LISTS", []entry{
			{"↑ ↓ / k j", "move selection"},
			{"PgUp PgDn", "page up / page down"},
			{"Home End", "first / last entry (also g / G)"},
			{"Enter Space", "expand or collapse details"},
			{"f", "cycle the findings filter"},
		}},
		{"GENERAL", []entry{
			{"r", "re-run the audit pipeline"},
			{"?", "toggle this help"},
			{"q / Esc", "quit (press twice to confirm)"},
		}},
	}

	out := []string{}
	for gi, g := range groups {
		if gi > 0 {
			out = append(out, "")
		}
		out = append(out, ui.SectionTitle(g.title))
		for _, e := range g.entries {
			key := ui.Keycap.S(" " + e.key + " ")
			out = append(out, "  "+ui.Pad(key, 16)+" "+e.desc)
		}
	}

	out = append(out,
		"",
		ui.Faint.S("CNAAX does not claim that a system is secure."),
		ui.Faint.S("Reports whether selected controls passed, failed, or were N/A."),
	)
	return out
}
