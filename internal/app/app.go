package app

import (
	"context"
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"sort"
	"strings"
	"syscall"

	"github.com/cnaax/cnaax/internal/engine"
	"github.com/cnaax/cnaax/internal/fsutil"
	"github.com/cnaax/cnaax/internal/model"
	"github.com/cnaax/cnaax/internal/policy"
	"github.com/cnaax/cnaax/internal/rules"
	"github.com/cnaax/cnaax/internal/run"
	"github.com/cnaax/cnaax/internal/sysinfo"
	"github.com/cnaax/cnaax/internal/ui"
	"github.com/cnaax/cnaax/internal/version"
)

type Config struct {
	RulesDir    string
	ProfilesDir string
	Profile     string
	Role        string
	JSON        bool
	DryRun      bool
	Safe        bool
	Yes         bool
	NoColor     bool
}

type App struct {
	cfg    Config
	fs     fsutil.FS
	runner run.Runner
	engine *engine.Engine
}

func New(cfg Config) (*App, error) {
	fs := fsutil.OSFS{}
	runner := run.ExecRunner{}

	if cfg.NoColor {
		ui.NoColor()
	}
	ui.SetVersion(version.Human)

	stateDir, err := ensureStateDir()
	if err != nil {
		return nil, err
	}

	eng := engine.New(fs, runner, stateDir)

	return &App{
		cfg:    cfg,
		fs:     fs,
		runner: runner,
		engine: eng,
	}, nil
}

func ensureStateDir() (string, error) {
	var base string

	if os.Geteuid() == 0 {
		base = "/var/lib/cnaax"
	} else {
		home, err := os.UserHomeDir()
		if err != nil {
			base = filepath.Join(os.TempDir(), "cnaax")
		} else {
			base = filepath.Join(home, ".local", "state", "cnaax")
		}
	}

	if err := os.MkdirAll(filepath.Join(base, "transactions"), 0700); err != nil {
		return "", err
	}

	return base, nil
}

func (a *App) LoadRules() ([]model.Rule, error) {
	loaded, err := rules.LoadDir(a.cfg.RulesDir)
	if err != nil {
		return nil, err
	}

	seen := map[string]bool{}
	out := []model.Rule{}

	for _, rule := range loaded {
		if err := rule.Validate(); err != nil {
			return nil, err
		}

		if seen[rule.ID] {
			return nil, fmt.Errorf("duplicate rule ID %q", rule.ID)
		}
		seen[rule.ID] = true

		if !a.engine.KnownCheckHandler(rule.Check.Handler) {
			return nil, fmt.Errorf("rule %s uses unknown check handler %q", rule.ID, rule.Check.Handler)
		}

		if strings.TrimSpace(rule.Remediation.Handler) != "" && !a.engine.KnownRemediationHandler(rule.Remediation.Handler) {
			return nil, fmt.Errorf("rule %s uses unknown remediation handler %q", rule.ID, rule.Remediation.Handler)
		}

		out = append(out, rule)
	}

	return out, nil
}

func (a *App) LoadProfiles() (map[string]model.Profile, error) {
	return policy.LoadDir(a.cfg.ProfilesDir)
}

func (a *App) selectedRuleIDs(profileName string, ruleList []model.Rule, profiles map[string]model.Profile) ([]string, error) {
	ruleIDs := map[string]bool{}
	for _, r := range ruleList {
		ruleIDs[r.ID] = true
	}

	if profileName == "" || strings.ToLower(profileName) == "all" {
		ids := []string{}
		for _, r := range ruleList {
			ids = append(ids, r.ID)
		}
		sort.Strings(ids)
		return ids, nil
	}

	profile, ok := profiles[profileName]
	if !ok {
		return nil, fmt.Errorf("unknown profile %q", profileName)
	}

	return policy.ResolveRules(profile, profiles, ruleIDs)
}

func (a *App) ruleMap(ruleList []model.Rule) map[string]model.Rule {
	m := map[string]model.Rule{}
	for _, r := range ruleList {
		m[r.ID] = r
	}
	return m
}

func (a *App) systemFingerprint(snap model.SystemSnapshot) string {
	parts := []string{
		snap.OS.ID,
		snap.OS.Version,
		snap.Kernel.Release,
		snap.Kernel.Hostname,
	}
	return strings.Join(parts, "/")
}

func (a *App) Detect() error {
	ctx := context.Background()
	snap := sysinfo.Discover(ctx, a.runner)

	if a.cfg.JSON {
		return printJSON(snap)
	}

	ui.Detect(snap, version.Human)
	return nil
}

func (a *App) Audit() error {
	report, err := a.ComputeAudit()
	if err != nil {
		return err
	}

	if a.cfg.JSON {
		return printJSON(report)
	}

	ui.Audit(report, version.Human)
	return nil
}

// ComputeAudit runs the audit pipeline and returns the report without
// rendering it. It is shared by the audit command and the TUI.
func (a *App) ComputeAudit() (model.AuditReport, error) {
	if err := a.requireValidRole(); err != nil {
		return model.AuditReport{}, err
	}

	ctx := context.Background()

	ruleList, err := a.LoadRules()
	if err != nil {
		return model.AuditReport{}, err
	}

	profiles, err := a.LoadProfiles()
	if err != nil {
		return model.AuditReport{}, err
	}

	selectedIDs, err := a.selectedRuleIDs(a.cfg.Profile, ruleList, profiles)
	if err != nil {
		return model.AuditReport{}, err
	}

	ruleMap := a.ruleMap(ruleList)
	snap := sysinfo.Discover(ctx, a.runner)

	results := []model.CheckResult{}

	for _, id := range selectedIDs {
		rule, ok := ruleMap[id]
		if !ok {
			continue
		}
		res := a.engine.Evaluate(ctx, rule, snap, a.cfg.Role)
		results = append(results, res)
	}

	return buildAuditReport(snap, a.cfg.Profile, a.cfg.Role, results), nil
}

// OrUnknown proxies the ui helper for callers that still need it.
func valueOrUnknown(s string) string {
	return ui.OrUnknown(s)
}

// ComputePlan builds the remediation plan without rendering it. It is shared
// by the plan command, apply, and the TUI.
func (a *App) ComputePlan() ([]model.PlanItem, model.SystemSnapshot, error) {
	return a.planItems()
}

// ComputeHistory returns the recorded transactions. It is shared by the
// history command and the TUI.
func (a *App) ComputeHistory() ([]model.Transaction, error) {
	return a.engine.ListTransactions()
}

func (a *App) planItems() ([]model.PlanItem, model.SystemSnapshot, error) {
	if err := a.requireValidRole(); err != nil {
		return nil, model.SystemSnapshot{}, err
	}

	ctx := context.Background()

	ruleList, err := a.LoadRules()
	if err != nil {
		return nil, model.SystemSnapshot{}, err
	}

	profiles, err := a.LoadProfiles()
	if err != nil {
		return nil, model.SystemSnapshot{}, err
	}

	selectedIDs, err := a.selectedRuleIDs(a.cfg.Profile, ruleList, profiles)
	if err != nil {
		return nil, model.SystemSnapshot{}, err
	}

	ruleMap := a.ruleMap(ruleList)
	snap := sysinfo.Discover(ctx, a.runner)

	items := []model.PlanItem{}

	for _, id := range selectedIDs {
		rule, ok := ruleMap[id]
		if !ok {
			continue
		}

		cr := a.engine.Evaluate(ctx, rule, snap, a.cfg.Role)
		if cr.Status != model.StatusFail && cr.Status != model.StatusWarn {
			continue
		}

		item := a.engine.PlanRule(ctx, rule, snap, cr)
		items = append(items, item)
	}

	return items, snap, nil
}

func (a *App) Plan() error {
	items, _, err := a.planItems()
	if err != nil {
		return err
	}

	if a.cfg.JSON {
		return printJSON(items)
	}

	ui.Plan(items, a.cfg.DryRun)
	return nil
}

func (a *App) Apply() error {
	lockPath, err := a.acquireLock()
	if err != nil {
		return err
	}
	defer releaseLock(lockPath)

	items, snap, err := a.planItems()
	if err != nil {
		return err
	}

	if a.cfg.DryRun {
		ui.Plan(items, true)
		return nil
	}

	if a.cfg.Safe {
		items = filterSafe(items)
	}

	if len(items) == 0 {
		if a.cfg.JSON {
			return printJSON([]model.PlanItem{})
		}
		ui.PlanHeader(a.cfg.DryRun)
		fmt.Println("No changes to apply.")
		return nil
	}

	approved := []model.PlanItem{}

	for _, item := range items {
		if len(item.Actions) == 0 {
			continue
		}

		if item.ConfirmationRequired && !a.cfg.Yes {
			ok, err := confirmItem(item)
			if err != nil {
				return err
			}
			if !ok {
				continue
			}
		}

		approved = append(approved, item)
	}

	opts := engine.ApplyOptions{
		Profile:           a.cfg.Profile,
		Role:              a.cfg.Role,
		SystemFingerprint: a.systemFingerprint(snap),
		DryRun:            false,
		Safe:              a.cfg.Safe,
		AssumeYes:         a.cfg.Yes,
	}

	tx, err := a.engine.ApplyPlan(context.Background(), opts, snap, approved)
	if err != nil {
		return err
	}

	ui.Transaction(tx)
	return nil
}

func (a *App) Verify() error {
	return a.Audit()
}

func (a *App) Rollback(transactionID string) error {
	if !validTransactionID(transactionID) {
		return fmt.Errorf("invalid transaction ID %q", transactionID)
	}

	lockPath, err := a.acquireLock()
	if err != nil {
		return err
	}
	defer releaseLock(lockPath)

	tx, err := a.engine.Rollback(context.Background(), transactionID)
	if err != nil {
		return err
	}

	ui.Transaction(tx)
	return nil
}

func (a *App) History() error {
	txns, err := a.engine.ListTransactions()
	if err != nil {
		return err
	}

	if a.cfg.JSON {
		return printJSON(txns)
	}

	ui.HistoryTable(txns)
	return nil
}

func (a *App) Show(transactionID string) error {
	if !validTransactionID(transactionID) {
		return fmt.Errorf("invalid transaction ID %q", transactionID)
	}

	tx, err := a.engine.LoadTransaction(transactionID)
	if err != nil {
		return err
	}

	if a.cfg.JSON {
		return printJSON(tx)
	}

	ui.Transaction(tx)
	return nil
}

func (a *App) RulesList() error {
	ruleList, err := a.LoadRules()
	if err != nil {
		return err
	}

	if a.cfg.JSON {
		return printJSON(ruleList)
	}

	ui.RulesTable(ruleList)
	return nil
}

func (a *App) RulesValidate() error {
	ruleList, err := a.LoadRules()
	if err != nil {
		return err
	}

	ui.ValidationOK("Validated all rules", len(ruleList))
	return nil
}

func (a *App) ProfileList() error {
	profiles, err := a.LoadProfiles()
	if err != nil {
		return err
	}

	if a.cfg.JSON {
		return printJSON(profiles)
	}

	ui.ProfilesTable(profiles)
	return nil
}

func (a *App) ProfileValidate() error {
	ruleList, err := a.LoadRules()
	if err != nil {
		return err
	}

	profiles, err := a.LoadProfiles()
	if err != nil {
		return err
	}

	ruleIDs := map[string]bool{}
	for _, rule := range ruleList {
		ruleIDs[rule.ID] = true
	}

	for _, profile := range profiles {
		if _, err := policy.ResolveRules(profile, profiles, ruleIDs); err != nil {
			return fmt.Errorf("profile %q validation failed: %w", profile.Name, err)
		}
	}

	ui.ValidationOK(fmt.Sprintf("Validated %d profiles", len(profiles)), len(profiles))
	return nil
}

func (a *App) acquireLock() (string, error) {
	lockPath := filepath.Join(a.engine.StateDir, "cnaax.lock")

	for attempt := 0; attempt < 3; attempt++ {
		f, err := os.OpenFile(lockPath, os.O_CREATE|os.O_EXCL|os.O_WRONLY, 0600)
		if err == nil {
			fmt.Fprintf(f, "%d\n", os.Getpid())
			f.Close()
			return lockPath, nil
		}

		if os.IsExist(err) && staleLock(lockPath) {
			// A crashed CNAAX process left a lock behind. Recover and retry.
			if err := os.Remove(lockPath); err != nil {
				return "", fmt.Errorf("cannot remove stale CNAAX lock %s: %w", lockPath, err)
			}
			continue
		}

		if os.IsExist(err) {
			return "", fmt.Errorf("CNAAX is already performing a privileged transaction")
		}

		return "", err
	}

	return "", fmt.Errorf("cannot acquire CNAAX lock %s", lockPath)
}

// staleLock reports whether an existing lock file belongs to a process that
// is no longer running.
func staleLock(path string) bool {
	data, err := os.ReadFile(path)
	if err != nil {
		return false
	}

	pid := 0
	if _, err := fmt.Sscanf(strings.TrimSpace(string(data)), "%d", &pid); err != nil {
		return false
	}

	if pid <= 0 {
		return false
	}

	// Signal 0 probes for the existence of the process without affecting it.
	// If the file cannot be interpreted, the lock is treated as live to avoid
	// removing a lock owned by another process.
	if err := syscall.Kill(pid, syscall.Signal(0)); err == nil {
		return false
	} else if err == syscall.EPERM {
		// The process exists but belongs to another user, or the signal is
		// denied: treat it as live.
		return false
	}

	return true
}

func releaseLock(path string) {
	if path != "" {
		_ = os.Remove(path)
	}
}

// requireValidRole rejects unknown server roles before any evaluation. A
// misspelled role must not silently turn role-constrained rules into
// NOT_APPLICABLE findings and weaken the audit.
func (a *App) requireValidRole() error {
	role := strings.ToLower(strings.TrimSpace(a.cfg.Role))
	if role == "" {
		// Empty roles fall back to the documented default.
		return nil
	}
	if !model.ValidRole(role) {
		return fmt.Errorf("unknown server role %q (valid roles: %s)", a.cfg.Role, strings.Join(model.KnownRoles, ", "))
	}
	return nil
}

// validTransactionID guards against path traversal through transaction IDs.
// Transaction IDs are generated by CNAAX and contain only the characters
// accepted here.
func validTransactionID(id string) bool {
	if id == "" || len(id) > 128 {
		return false
	}
	if id == "." || id == ".." {
		return false
	}
	for _, c := range id {
		switch {
		case c >= '0' && c <= '9':
		case c >= 'a' && c <= 'z':
		case c >= 'A' && c <= 'Z':
		case c == '.' || c == '-' || c == '_':
		default:
			return false
		}
	}
	return !strings.Contains(id, "..")
}

func filterSafe(items []model.PlanItem) []model.PlanItem {
	out := []model.PlanItem{}

	for _, item := range items {
		if len(item.Actions) == 0 {
			continue
		}
		if item.Rule.ChangeRisk != model.RiskLow {
			continue
		}
		if item.Check.LockoutRisk != model.RiskLow && item.Check.LockoutRisk != "" {
			continue
		}
		if item.ConfirmationRequired {
			continue
		}
		if !item.RollbackAvailable {
			continue
		}
		out = append(out, item)
	}

	return out
}

func confirmItem(item model.PlanItem) (bool, error) {
	ui.ConfirmDivider()
	ui.ConfirmHeader(item.Rule.ID)
	ui.KV("Name", item.Rule.Name)
	ui.KV("Security severity", ui.Severity(string(item.Rule.Severity)))
	ui.KV("Change risk", ui.Risk(string(item.Rule.ChangeRisk)))
	ui.KV("Lockout risk", ui.Risk(string(item.Check.LockoutRisk)))
	ui.KV("Rollback available", fmt.Sprintf("%t", item.RollbackAvailable))

	ui.Warnings("Warnings:", item.Warnings)

	return ui.ConfirmPrompt()
}

func buildAuditReport(snap model.SystemSnapshot, profile, role string, results []model.CheckResult) model.AuditReport {
	report := model.AuditReport{
		GeneratedAt: snap.CollectedAt,
		System:      snap,
		Profile:     profile,
		Role:        role,
		Results:     results,
		Summary:     buildSummary(results),
		Categories:  buildCategorySummaries(results),
		Score:       computeScore(results),
	}

	return report
}

func buildSummary(results []model.CheckResult) model.Summary {
	s := model.Summary{}

	for _, r := range results {
		switch r.Status {
		case model.StatusPass:
			s.Pass++
		case model.StatusFail:
			s.Fail++
		case model.StatusWarn:
			s.Warn++
		case model.StatusNotApplicable:
			s.NotApplicable++
		case model.StatusUnsupported:
			s.Unsupported++
		case model.StatusError:
			s.Error++
		case model.StatusSkipped:
			s.Skipped++
		}

		if r.Status == model.StatusFail || r.Status == model.StatusWarn {
			switch r.Severity {
			case model.SeverityCritical:
				s.Critical++
			case model.SeverityHigh:
				s.High++
			case model.SeverityMedium:
				s.Medium++
			case model.SeverityLow:
				s.Low++
			case model.SeverityInfo:
				s.Info++
			}
		}
	}

	return s
}

func buildCategorySummaries(results []model.CheckResult) []model.CategorySummary {
	categories := map[string][]model.CheckResult{}

	for _, r := range results {
		cat := r.Category
		if cat == "" {
			cat = "uncategorized"
		}
		categories[cat] = append(categories[cat], r)
	}

	out := []model.CategorySummary{}

	names := []string{}
	for name := range categories {
		names = append(names, name)
	}
	sort.Strings(names)

	for _, name := range names {
		out = append(out, model.CategorySummary{
			Category: name,
			Summary:  buildSummary(categories[name]),
		})
	}

	return out
}

func computeScore(results []model.CheckResult) int {
	penalty := 0

	for _, r := range results {
		if r.Status != model.StatusFail && r.Status != model.StatusWarn {
			continue
		}

		base := 0
		switch r.Severity {
		case model.SeverityCritical:
			base = 25
		case model.SeverityHigh:
			base = 10
		case model.SeverityMedium:
			base = 5
		case model.SeverityLow:
			base = 2
		case model.SeverityInfo:
			base = 0
		}

		if r.Status == model.StatusWarn {
			base = base / 2
		}

		penalty += base
	}

	score := 100 - penalty
	if score < 0 {
		score = 0
	}

	return score
}

func printJSON(v interface{}) error {
	data, err := json.MarshalIndent(v, "", "  ")
	if err != nil {
		return err
	}
	fmt.Println(string(data))
	return nil
}
