package ui

import (
	"fmt"
	"sort"
	"strings"

	"github.com/cnaax/cnaax/internal/model"
)

// contentWidth is the standard CLI card width. With the two-space gutter it
// fits an 80-column terminal.
const contentWidth = 76

// Section prints a bold section heading.
func Section(title string) {
	fmt.Println()
	fmt.Println("  " + SectionTitle(title))
}

// Divider prints a rule line.
func Divider() {
	fmt.Println("  " + HRule(78))
}

// KV prints an aligned "Label: value" line.
func KV(label, value string) {
	fmt.Printf("  %s %s\n", Label.Sf("%-18s", label+":"), value)
}

// Warnings prints an indented warning list.
func Warnings(prefix string, warnings []string) {
	if len(warnings) == 0 {
		return
	}
	fmt.Println("  " + Warning.S("! "+strings.TrimSuffix(prefix, ":")))
	for _, w := range warnings {
		fmt.Printf("    %s %s\n", Warning.S("!"), w)
	}
}

// ---------------------------------------------------------------------------
// detect
// ---------------------------------------------------------------------------

// Detect renders the system snapshot report.
func Detect(snap model.SystemSnapshot, version string) {
	Hero(version)
	fmt.Println()

	fmt.Println("  " + SectionTitle("System"))
	host := []string{}
	host = append(host, cardField("OS", orUnknown(snap.OS.Pretty), 16, contentWidth-4)...)
	host = append(host, cardField("Distribution ID", orUnknown(snap.OS.ID), 16, contentWidth-4)...)
	host = append(host, cardField("Kernel", orUnknown(snap.Kernel.Release), 16, contentWidth-4)...)
	host = append(host, cardField("Architecture", orUnknown(snap.Kernel.Architecture), 16, contentWidth-4)...)
	host = append(host, cardField("Hostname", orUnknown(snap.Kernel.Hostname), 16, contentWidth-4)...)
	printCard("Host", contentWidth, host)

	fmt.Println()
	platform := []string{}
	platform = append(platform, cardField("Systemd", boolValue(snap.Systemd), 16, contentWidth-4)...)
	platform = append(platform, cardField("Package manager", orUnknown(snap.PackageManager), 16, contentWidth-4)...)
	platform = append(platform, cardField("SSH server", yesNoState(snap.SSH.ServerInstalled), 16, contentWidth-4)...)
	printCard("Platform", contentWidth, platform)

	fmt.Println()
	controls := []string{}
	controls = append(controls, cardField("Firewall", firewallDisplay(snap.Firewall), 16, contentWidth-4)...)
	controls = append(controls, cardField("SELinux", macDisplay(snap.MAC.SELinux), 16, contentWidth-4)...)
	controls = append(controls, cardField("AppArmor", macDisplay(snap.MAC.AppArmor), 16, contentWidth-4)...)
	printCard("Security controls", contentWidth, controls)
}

func firewallDisplay(f model.FirewallInfo) string {
	switch f.State {
	case "active":
		return f.Backend + " " + Separator.S("·") + " " + Success.S("active")
	case "inactive":
		return f.Backend + " " + Separator.S("·") + " " + Warning.S("inactive")
	default:
		return orUnknown(f.Backend + " " + f.State)
	}
}

func macDisplay(state string) string {
	switch strings.ToLower(strings.TrimSpace(state)) {
	case "enforcing":
		return Success.S("enforcing")
	case "permissive":
		return Warning.S("permissive")
	case "disabled":
		return Failure.S("disabled")
	default:
		return orUnknown(state)
	}
}

func yesNoState(v bool) string {
	if v {
		return Success.S("installed")
	}
	return Dim.S("not installed")
}

func boolValue(v bool) string {
	if v {
		return Success.S("enabled")
	}
	return Dim.S("disabled")
}

func firewallState(state string) string {
	switch state {
	case "active":
		return Success.S("active")
	case "inactive":
		return Warning.S("inactive")
	default:
		return orUnknown(state)
	}
}

func orUnknown(s string) string {
	if strings.TrimSpace(s) == "" {
		return Dim.S("not available")
	}
	return s
}

// ---------------------------------------------------------------------------
// audit
// ---------------------------------------------------------------------------

// Audit renders the audit report.
func Audit(report model.AuditReport, version string) {
	Hero(version)
	fmt.Println()

	posture := []string{
		"",
		fmt.Sprintf("   %s %s   %s",
			Title.Sf("%3d", report.Score),
			Dim.S("/ 100"),
			ScoreStyle(report.Score).S(ScoreLabel(report.Score)),
		),
		"   " + ScoreBar(report.Score, 58),
		"",
		fmt.Sprintf("   %s %s   %s %s",
			Dim.S("profile"), White.S(orDash(report.Profile)),
			Dim.S("role"), White.S(orDash(report.Role)),
		),
	}
	printCard("Security posture", contentWidth, posture)

	fmt.Println()
	fmt.Println("  " + StatusChips(report.Summary, false))

	if len(report.Categories) > 0 {
		Section("Categories")
		for _, cat := range report.Categories {
			fmt.Println("  " + categoryBar(cat, 26, contentWidth))
		}
	}

	findings := nonPassing(report.Results)
	Section(fmt.Sprintf("Findings  %s", Dim.Sf("(%d)", len(findings))))

	if len(findings) == 0 {
		printCard("", contentWidth, []string{
			Success.S("✔  No findings. Every evaluated control passed."),
		})
	} else {
		for _, r := range findings {
			fmt.Println()
			printFinding(r)
		}
	}

	fmt.Println()
	fmt.Println("  " + Dim.S("This score is an indicator of evaluated controls only."))
	fmt.Println("  " + Dim.S("It is not proof that the system is secure."))
}

func categoryBar(cat model.CategorySummary, barWidth, width int) string {
	name := titleize(cat.Category)
	s := cat.Summary
	total := s.Pass + s.Fail + s.Warn + s.NotApplicable + s.Unsupported + s.Error + s.Skipped
	if total == 0 {
		total = 1
	}

	var stat string
	switch {
	case s.Fail > 0:
		stat = Failure.Sf("%d fail", s.Fail)
	case s.Warn > 0:
		stat = Warning.Sf("%d warn", s.Warn)
	default:
		stat = Success.Sf("%d pass", s.Pass)
	}

	line := Accent.PadTo(TrimTo(name, 16), 17) + " " +
		StackedBar(s, barWidth) + "  " + stat

	if s.Pass > 0 && (s.Fail > 0 || s.Warn > 0) {
		line += Dim.Sf("  · %d pass", s.Pass)
	}
	return TrimTo(line, width)
}

func printFinding(r model.CheckResult) {
	title := StatusPill(string(r.Status)) + " " + SeverityPill(string(r.Severity)) + " " + Accent.S(r.RuleID)
	lines := []string{}

	if strings.TrimSpace(r.Details) != "" {
		lines = append(lines, Bold.S(TrimTo(r.Details, contentWidth-4)))
	}
	lines = append(lines, cardField("Current", orUnknown(r.Current), 10, contentWidth-4)...)
	lines = append(lines, cardField("Expected", orUnknown(r.Expected), 10, contentWidth-4)...)
	lines = append(lines, "")
	lines = append(lines, fmt.Sprintf("%s %s   %s %s   %s %s",
		Dim.S("change"), rk(string(r.ChangeRisk)),
		Dim.S("lockout"), riskDisplay(r.LockoutRisk),
		Dim.S("remediation"), remediationDisplay(r.RemediationAvailable),
	))
	if strings.TrimSpace(r.Error) != "" {
		lines = append(lines, "")
		lines = append(lines, cardField("Error", Failure.S(PlainText(r.Error)), 10, contentWidth-4)...)
	}

	printCard(title, contentWidth, lines)
}

func riskDisplay(risk model.Risk) string {
	if strings.TrimSpace(string(risk)) == "" {
		return Dim.S("none")
	}
	return rk(string(risk))
}

func remediationDisplay(available bool) string {
	if available {
		return Good.S("available")
	}
	return Dim.S("audit only")
}

func nonPassing(results []model.CheckResult) []model.CheckResult {
	out := []model.CheckResult{}
	for _, r := range results {
		if r.Status != model.StatusPass {
			out = append(out, r)
		}
	}
	return out
}

// titleize converts "web-server" style category names to "Web server",
// preserving common security initialisms.
func titleize(s string) string {
	words := strings.FieldsFunc(strings.ToLower(s), func(r rune) bool {
		return r == '-' || r == '_' || r == ' '
	})
	initialisms := map[string]string{
		"ssh": "SSH", "sudo": "Sudo", "pam": "PAM", "tls": "TLS", "acl": "ACL",
		"os": "OS", "dns": "DNS", "tcp": "TCP", "udp": "UDP", "ipv4": "IPv4",
		"ipv6": "IPv6", "mac": "MAC", "fs": "FS", "usb": "USB",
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
// plan
// ---------------------------------------------------------------------------

// Plan renders the hardening plan.
func Plan(items []model.PlanItem, dryRun bool) {
	Banner(versionConst)
	fmt.Println()
	planModeLine(dryRun)

	if len(items) == 0 {
		fmt.Println()
		printCard("", contentWidth, []string{
			Success.S("✔  Nothing to apply. The system matches the selected profile."),
		})
		return
	}

	for i, item := range items {
		fmt.Println()
		printPlanItem(i+1, item)
	}

	fmt.Println()
	fmt.Println("  " + Dim.Sf("%d planned item(s). Apply runs inside a transaction with backups and verification.", len(items)))
}

func printPlanItem(n int, item model.PlanItem) {
	title := fmt.Sprintf("%s %s %s",
		Dim.Sf("%d", n),
		Accent.S(item.Rule.ID),
		SeverityPill(string(item.Rule.Severity)),
	)

	lines := []string{}
	if strings.TrimSpace(item.Rule.Name) != "" {
		lines = append(lines, Bold.S(TrimTo(item.Rule.Name, contentWidth-4)))
	}
	lines = append(lines, fmt.Sprintf("%s %s   %s %s   %s %s",
		Dim.S("risk"), rk(string(item.Rule.ChangeRisk)),
		Dim.S("lockout"), riskDisplay(item.Check.LockoutRisk),
		Dim.S("confirmation"), boolLabel(item.ConfirmationRequired, "required", "not required"),
	))
	lines = append(lines, "")
	lines = append(lines, cardField("Current", orUnknown(item.Check.Current), 12, contentWidth-4)...)
	lines = append(lines, cardField("Desired", orUnknown(item.Check.Expected), 12, contentWidth-4)...)
	lines = append(lines, cardField("Backup", yesNo(item.BackupRequired), 12, contentWidth-4)...)
	lines = append(lines, cardField("Rollback", yesNoLabel(item.RollbackAvailable), 12, contentWidth-4)...)

	if len(item.AffectedFiles) > 0 {
		lines = append(lines, "", Label.S("Affected files"))
		for _, f := range item.AffectedFiles {
			lines = append(lines, "  "+Dim.S("•")+" "+PlainText(f))
		}
	}
	if len(item.AffectedServices) > 0 {
		lines = append(lines, "", Label.S("Affected services"))
		for _, s := range item.AffectedServices {
			lines = append(lines, "  "+Dim.S("•")+" "+s)
		}
	}

	lines = append(lines, "", Label.S("Planned actions"))
	if len(item.Actions) == 0 {
		lines = append(lines, "  "+Failure.S("no remediation actions available"))
	}
	for _, action := range item.Actions {
		for i, part := range Wrap(action.Description, contentWidth-10) {
			if i == 0 {
				lines = append(lines, "  "+Info.S("→")+" "+part)
			} else {
				lines = append(lines, "    "+part)
			}
		}
	}

	for _, w := range item.Warnings {
		lines = append(lines, "")
		for i, part := range Wrap(w, contentWidth-10) {
			if i == 0 {
				lines = append(lines, "  "+Warning.S("!")+" "+part)
			} else {
				lines = append(lines, "    "+part)
			}
		}
	}

	printCard(title, contentWidth, lines)
}

func listBlock(label string, items []string) {
	fmt.Printf("  %s\n", Label.S(label+":"))
	for _, item := range items {
		fmt.Printf("    %s %s\n", Dim.S("•"), item)
	}
}

func yesNo(v bool) string {
	return boolLabel(v, "yes", "no")
}

func yesNoLabel(v bool) string {
	return boolLabel(v, "available", "not available")
}

func boolLabel(v bool, yes, no string) string {
	if v {
		return Good.S(yes)
	}
	return Dim.S(no)
}

// ---------------------------------------------------------------------------
// transactions
// ---------------------------------------------------------------------------

// Transaction renders a transaction record.
func Transaction(tx *model.Transaction) {
	Banner(versionConst)
	fmt.Println()

	head := []string{}
	head = append(head, cardField("ID", Accent.S(tx.ID), 12, contentWidth-4)...)
	head = append(head, cardField("Status", StatusPill(string(tx.Status)), 12, contentWidth-4)...)
	head = append(head, cardField("Profile", orUnknown(tx.Profile), 12, contentWidth-4)...)
	head = append(head, cardField("Role", orUnknown(tx.Role), 12, contentWidth-4)...)
	head = append(head, cardField("Started", tx.StartedAt.Format("2006-01-02 15:04:05 MST"), 12, contentWidth-4)...)
	if !tx.CompletedAt.IsZero() {
		head = append(head, cardField("Completed", tx.CompletedAt.Format("2006-01-02 15:04:05 MST"), 12, contentWidth-4)...)
	}
	head = append(head, cardField("Mode", fmt.Sprintf("safe %s   dry-run %s   items %d",
		yesNo(tx.Safe), yesNo(tx.DryRun), len(tx.Items)), 12, contentWidth-4)...)
	head = append(head, cardField("Backups", fmt.Sprintf("%d", len(tx.Backups)), 12, contentWidth-4)...)
	printCard("Transaction", contentWidth, head)

	if len(tx.Items) > 0 {
		Section("Items")
		for _, item := range tx.Items {
			lines := []string{
				fmt.Sprintf("%s %s", StatusPill(string(item.Status)), Accent.S(item.RuleID)),
			}
			if item.Description != "" {
				lines = append(lines, Dim.S(item.Description))
			}
			lines = append(lines, fmt.Sprintf("%s %s   %s %s",
				Dim.S("verify"), st(string(item.VerifyStatus)),
				Dim.S("backups"), Dim.Sf("%d", len(item.Backups)),
			))
			if item.Error != "" {
				lines = append(lines, Failure.Sf("error  %s", item.Error))
			}
			fmt.Println()
			printCard("", contentWidth, lines)
		}
	}
}

// ---------------------------------------------------------------------------
// catalogs
// ---------------------------------------------------------------------------

// RulesTable renders the rule catalog.
func RulesTable(rules []model.Rule) {
	Banner(versionConst)
	fmt.Println()
	fmt.Println("  " + SectionTitle("Rule catalog") + "  " + Dim.Sf("%d rules", len(rules)))

	const cols = 18 + 1 + 12 + 1 + 10 + 1 + 9 + 1

	width := Width("NAME")
	for _, rule := range rules {
		if w := Width(rule.Name); w > width {
			width = w
		}
	}
	ruleWidth := cols + width
	if ruleWidth < contentWidth {
		ruleWidth = contentWidth
	}

	header := "  " + Header.S(
		Pad("ID", 18)+" "+Pad("CATEGORY", 12)+" "+Pad("SEVERITY", 10)+" "+Pad("RISK", 9)+" NAME",
	)
	fmt.Println()
	fmt.Println(header)
	fmt.Println("  " + HRule(ruleWidth))

	for _, rule := range rules {
		fmt.Printf("  %s %s %s %s %s\n",
			Accent.S(Pad(rule.ID, 18)),
			Pad(PlainText(rule.Category), 12),
			Pad(severityStyle(string(rule.Severity)).S(string(rule.Severity)), 10),
			Pad(riskStyle(string(rule.ChangeRisk)).S(string(rule.ChangeRisk)), 9),
			rule.Name,
		)
	}
}

// ProfilesTable renders the profile catalog.
func ProfilesTable(profiles map[string]model.Profile) {
	Banner(versionConst)
	fmt.Println()
	fmt.Println("  " + SectionTitle("Profiles") + "  " + Dim.Sf("%d profiles", len(profiles)))

	names := sortedKeys(profiles)
	for _, name := range names {
		p := profiles[name]
		lines := []string{}
		if strings.TrimSpace(p.Description) != "" {
			for _, line := range Wrap(p.Description, contentWidth-4) {
				lines = append(lines, line)
			}
		}
		meta := fmt.Sprintf("%s %s   %s %s",
			Dim.S("rules"), White.Sf("%d", len(p.Rules)),
			Dim.S("inherits"), Dim.S(orDash(strings.Join(p.Inherits, ", "))),
		)
		lines = append(lines, "", meta)
		fmt.Println()
		printCard(Accent.S(name), contentWidth, lines)
	}
}

// sortedKeys returns map keys in ascending order.
func sortedKeys(m map[string]model.Profile) []string {
	keys := make([]string, 0, len(m))
	for k := range m {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	return keys
}

// HistoryTable renders the transaction history.
func HistoryTable(txns []model.Transaction) {
	if len(txns) == 0 {
		Banner(versionConst)
		fmt.Println()
		printCard("", contentWidth, []string{
			Dim.S("No CNAAX transactions recorded yet."),
			Dim.S("Apply a plan to create the first transaction."),
		})
		return
	}

	Banner(versionConst)
	fmt.Println()
	fmt.Println("  " + SectionTitle("Transaction history") + "  " + Dim.Sf("%d", len(txns)))
	fmt.Println()
	fmt.Printf("  %s %s %s %s\n",
		Header.S(Pad("TRANSACTION", 34)),
		Header.S(Pad("STATUS", 24)),
		Header.S(Pad("PROFILE", 12)),
		Header.S("ROLE"),
	)
	fmt.Println("  " + HRule(88))

	for i, tx := range txns {
		profile := orDash(tx.Profile)
		role := orDash(tx.Role)
		fmt.Printf("  %s %s %s %s\n",
			Pad(White.S(TrimTo(tx.ID, 34)), 34),
			Pad(StatusPill(string(tx.Status)), 24),
			Pad(Dim.S(TrimTo(profile, 12)), 12),
			Dim.S(role),
		)
		if i < len(txns)-1 {
			fmt.Println("  " + Faint.S(strings.Repeat("─", 84)))
		}
	}
}

// LDim dims the given text (kept small to avoid name clashes).
func LDim(s string) string {
	return Dim.S(s)
}

// ValidationOK renders a positive validation summary card.
func ValidationOK(message string, n int) {
	Banner(versionConst)
	fmt.Println()
	printCard("Validation", contentWidth, []string{
		Success.S("✔  " + message),
		"",
		Dim.Sf("%d entries checked  ·  no invalid entries detected", n),
	})
}

// ---------------------------------------------------------------------------
// cards, fields, helpers
// ---------------------------------------------------------------------------

// printCard renders a bordered card at the standard content width.
func printCard(title string, width int, lines []string) {
	for _, line := range Box(title, width, lines, false) {
		fmt.Println("  " + line)
	}
}

// cardField renders an aligned label plus a wrapped value as panel rows.
// Styled single-line values keep their colors; longer values are wrapped as
// plain text so alignment and width stay exact.
func cardField(label, value string, labelWidth, width int) []string {
	avail := width - labelWidth - 1
	if avail < 4 {
		avail = 4
	}

	plain := PlainText(value)
	styledOK := strings.ContainsRune(value, '\x1b') && Width(value) <= avail

	parts := Wrap(plain, avail)
	if len(parts) == 0 {
		parts = []string{""}
	}

	first := parts[0]
	if styledOK {
		first = value
	}

	rows := []string{
		Label.S(Pad(label, labelWidth)) + " " + first,
	}
	for _, cont := range parts[1:] {
		rows = append(rows, strings.Repeat(" ", labelWidth+1)+cont)
	}
	return rows
}

// versionConst is filled by the version package setter to avoid an import
// cycle; cmd wiring sets it at startup.
var versionConst = "CNAAX"

// SetVersion records the product version string used in renderers.
func SetVersion(v string) {
	versionConst = v
}

func yesNoColored(label string, v bool) string {
	if v {
		return Good.S(label)
	}
	return Dim.S(label)
}

func orDash(s string) string {
	if strings.TrimSpace(s) == "" {
		return "—"
	}
	return s
}
