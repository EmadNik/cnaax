package engine

import (
	"bufio"
	"context"
	"crypto/rand"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"sort"
	"strconv"
	"strings"
	"syscall"
	"time"

	"github.com/cnaax/cnaax/internal/fsutil"
	"github.com/cnaax/cnaax/internal/model"
	"github.com/cnaax/cnaax/internal/run"
	"github.com/cnaax/cnaax/internal/version"
)

var checkHandlers = map[string]bool{
	"file.permission":  true,
	"sshd.config":      true,
	"sysctl.value":     true,
	"users.uid0":       true,
	"service.active":   true,
	"firewall.backend": true,
	"systemd.failed":   true,
}

var remediationHandlers = map[string]bool{
	"file.permission": true,
	"sshd.config":     true,
	"sysctl.value":    true,
}

type Engine struct {
	FS       fsutil.FS
	Runner   run.Runner
	StateDir string
}

func New(fs fsutil.FS, runner run.Runner, stateDir string) *Engine {
	return &Engine{
		FS:       fs,
		Runner:   runner,
		StateDir: stateDir,
	}
}

func (e *Engine) KnownCheckHandler(handler string) bool {
	return checkHandlers[handler]
}

func (e *Engine) KnownRemediationHandler(handler string) bool {
	return remediationHandlers[handler]
}

type ApplyOptions struct {
	Profile           string
	Role              string
	SystemFingerprint string
	DryRun            bool
	Safe              bool
	AssumeYes         bool
}

func baseCheckResult(rule model.Rule) model.CheckResult {
	return model.CheckResult{
		RuleID:               rule.ID,
		Category:             rule.Category,
		Severity:             rule.Severity,
		ChangeRisk:           rule.ChangeRisk,
		LockoutRisk:          rule.LockoutRisk,
		ConfirmationRequired: rule.RequiresConfirmation,
		RemediationAvailable: strings.TrimSpace(rule.Remediation.Handler) != "",
		AutomaticRemediation: remediationHandlers[rule.Remediation.Handler],
	}
}

func (e *Engine) Evaluate(ctx context.Context, rule model.Rule, snap model.SystemSnapshot, role string) model.CheckResult {
	cr := baseCheckResult(rule)

	if !platformSupported(rule, snap) {
		cr.Status = model.StatusUnsupported
		cr.Details = "Rule is not supported on this platform."
		return cr
	}

	if !roleAllowed(rule, role) {
		cr.Status = model.StatusNotApplicable
		cr.Details = "Rule is not applicable to the selected server role."
		return cr
	}

	if !requirementsMet(rule, snap) {
		cr.Status = model.StatusNotApplicable
		cr.Details = "Rule requirements are not present on this system."
		return cr
	}

	return e.checkHandler(ctx, rule, snap, cr)
}

func (e *Engine) CheckRule(ctx context.Context, rule model.Rule, snap model.SystemSnapshot) model.CheckResult {
	cr := baseCheckResult(rule)
	return e.checkHandler(ctx, rule, snap, cr)
}

func platformSupported(rule model.Rule, snap model.SystemSnapshot) bool {
	if len(rule.SupportedPlatforms) == 0 {
		return true
	}

	osID := strings.ToLower(strings.TrimSpace(snap.OS.ID))
	osLike := strings.ToLower(strings.TrimSpace(snap.OS.IDLike))

	for _, p := range rule.SupportedPlatforms {
		p = strings.ToLower(strings.TrimSpace(p))
		if p == osID {
			return true
		}
		if osLike != "" && strings.Contains(osLike, p) {
			return true
		}
	}

	return false
}

func roleAllowed(rule model.Rule, role string) bool {
	role = strings.ToLower(strings.TrimSpace(role))
	if role == "" {
		role = "generic-server"
	}

	if len(rule.RoleConstraints.Allowed) > 0 {
		ok := false
		for _, allowed := range rule.RoleConstraints.Allowed {
			if strings.ToLower(strings.TrimSpace(allowed)) == role {
				ok = true
				break
			}
		}
		if !ok {
			return false
		}
	}

	for _, excluded := range rule.RoleConstraints.Excluded {
		if strings.ToLower(strings.TrimSpace(excluded)) == role {
			return false
		}
	}

	return true
}

func requirementsMet(rule model.Rule, snap model.SystemSnapshot) bool {
	for _, req := range rule.Requires {
		switch strings.ToLower(strings.TrimSpace(req)) {
		case "openssh-server":
			if !snap.SSH.ServerInstalled {
				return false
			}
		case "systemd":
			if !snap.Systemd {
				return false
			}
		}
	}
	return true
}

func (e *Engine) checkHandler(ctx context.Context, rule model.Rule, snap model.SystemSnapshot, cr model.CheckResult) model.CheckResult {
	switch rule.Check.Handler {
	case "file.permission":
		return e.checkFilePermission(rule, cr)
	case "sshd.config":
		return e.checkSSHConfig(rule, snap, cr)
	case "sysctl.value":
		return e.checkSysctl(rule, cr)
	case "users.uid0":
		return e.checkUID0(cr)
	case "service.active":
		return e.checkServiceActive(ctx, rule, cr)
	case "firewall.backend":
		return e.checkFirewallBackend(snap, cr)
	case "systemd.failed":
		return e.checkSystemdFailed(ctx, cr)
	default:
		cr.Status = model.StatusUnsupported
		cr.Error = fmt.Sprintf("unknown check handler %q", rule.Check.Handler)
		return cr
	}
}

func paramString(params map[string]interface{}, key string, def string) string {
	if params == nil {
		return def
	}
	v, ok := params[key]
	if !ok {
		return def
	}
	s, ok := v.(string)
	if !ok {
		return def
	}
	return s
}

func paramInt(params map[string]interface{}, key string) (int, bool) {
	if params == nil {
		return 0, false
	}
	v, ok := params[key]
	if !ok {
		return 0, false
	}

	switch n := v.(type) {
	case int:
		return n, true
	case int64:
		return int(n), true
	case float64:
		return int(n), true
	default:
		return 0, false
	}
}

func (e *Engine) checkFilePermission(rule model.Rule, cr model.CheckResult) model.CheckResult {
	path := paramString(rule.Check.Params, "path", "")
	if path == "" {
		cr.Status = model.StatusError
		cr.Error = "file.permission check requires path"
		return cr
	}

	info, err := e.FS.Stat(path)
	if err != nil {
		cr.Status = model.StatusFail
		cr.Current = "missing"
		cr.Expected = "present"
		cr.Details = fmt.Sprintf("%s does not exist or is inaccessible", path)
		return cr
	}

	st, ok := info.Sys().(*syscall.Stat_t)
	if !ok {
		cr.Status = model.StatusUnsupported
		cr.Error = "unable to read POSIX file metadata"
		return cr
	}

	currentMode := info.Mode().Perm()

	failures := []string{}
	expectedParts := []string{}
	modeCompare := strings.ToLower(paramString(rule.Check.Params, "compare", "equals"))
	if modeCompare != "equals" && modeCompare != "restrictive" {
		cr.Status = model.StatusError
		cr.Error = fmt.Sprintf("invalid compare %q, expected \"equals\" or \"restrictive\"", modeCompare)
		return cr
	}
	if modeCompare == "" {
		modeCompare = "equals"
	}

	expectedMode := uint32(0)
	if modeStr := paramString(rule.Check.Params, "mode", ""); modeStr != "" {
		parsed, err := strconv.ParseUint(modeStr, 8, 32)
		if err != nil {
			cr.Status = model.StatusError
			cr.Error = fmt.Sprintf("invalid mode %q", modeStr)
			return cr
		}
		expectedMode = uint32(parsed)

		if modeCompare == "restrictive" {
			expectedParts = append(expectedParts, "mode<="+modeStr)
			// Restrictive comparison: the file must not grant any permission
			// beyond the advertised mode. Modes at least as restrictive as
			// the expectation are compliant, so CNAAX never widens access.
			if uint32(currentMode)&^expectedMode != 0 {
				failures = append(failures, fmt.Sprintf("mode is %04o, expected no more permissive than %s", currentMode, modeStr))
			}
		} else {
			expectedParts = append(expectedParts, "mode="+modeStr)
			if uint32(currentMode) != expectedMode {
				failures = append(failures, fmt.Sprintf("mode is %04o, expected %s", currentMode, modeStr))
			}
		}
	}

	current := fmt.Sprintf("mode=%04o uid=%d gid=%d", currentMode, st.Uid, st.Gid)

	if uid, ok := paramInt(rule.Check.Params, "uid"); ok {
		expectedParts = append(expectedParts, fmt.Sprintf("uid=%d", uid))
		if int(st.Uid) != uid {
			failures = append(failures, fmt.Sprintf("uid is %d, expected %d", st.Uid, uid))
		}
	}

	if gid, ok := paramInt(rule.Check.Params, "gid"); ok {
		expectedParts = append(expectedParts, fmt.Sprintf("gid=%d", gid))
		if int(st.Gid) != gid {
			failures = append(failures, fmt.Sprintf("gid is %d, expected %d", st.Gid, gid))
		}
	}

	cr.Current = current
	cr.Expected = strings.Join(expectedParts, " ")

	if len(failures) == 0 {
		cr.Status = model.StatusPass
	} else {
		cr.Status = model.StatusFail
		cr.Details = strings.Join(failures, "; ")
	}

	return cr
}

func (e *Engine) checkSSHConfig(rule model.Rule, snap model.SystemSnapshot, cr model.CheckResult) model.CheckResult {
	key := paramString(rule.Check.Params, "key", "")
	expected := paramString(rule.Check.Params, "expected", "")
	compare := paramString(rule.Check.Params, "compare", "equals")

	if key == "" || expected == "" {
		cr.Status = model.StatusError
		cr.Error = "sshd.config check requires key and expected"
		return cr
	}

	values := e.effectiveSSHConfig(snap)
	current, ok := values[strings.ToLower(key)]
	if !ok {
		current = sshDefault(key)
	}

	cr.Current = fmt.Sprintf("%s=%s", key, current)
	cr.Expected = fmt.Sprintf("%s=%s", key, expected)

	if compareValue(compare, current, expected) {
		cr.Status = model.StatusPass
	} else {
		cr.Status = model.StatusFail
	}

	if sshChangeHasLockoutRelevance(key, expected) {
		lockoutRisk, reason := e.assessLockout(snap)
		if lockoutRisk != model.RiskLow {
			cr.LockoutRisk = lockoutRisk
			cr.ConfirmationRequired = true
			if cr.Details != "" {
				cr.Details += "; "
			}
			cr.Details += reason
		}
	}

	return cr
}

func (e *Engine) effectiveSSHConfig(snap model.SystemSnapshot) map[string]string {
	values := map[string]string{}

	dir := "/etc/ssh/sshd_config.d"
	if entries, err := e.FS.ReadDir(dir); err == nil {
		names := []string{}
		for _, entry := range entries {
			if entry.IsDir() {
				continue
			}
			name := entry.Name()
			if strings.HasSuffix(name, ".conf") {
				names = append(names, name)
			}
		}
		sort.Strings(names)
		for _, name := range names {
			e.parseSSHFileInto(filepath.Join(dir, name), values)
		}
	}

	main := snap.SSH.ConfigPath
	if main == "" {
		main = "/etc/ssh/sshd_config"
	}
	e.parseSSHFileInto(main, values)

	return values
}

func (e *Engine) parseSSHFileInto(path string, values map[string]string) {
	data, err := e.FS.ReadFile(path)
	if err != nil {
		return
	}

	sc := bufio.NewScanner(strings.NewReader(string(data)))
	for sc.Scan() {
		line := strings.TrimSpace(sc.Text())
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}

		fields := strings.Fields(line)
		if len(fields) < 2 {
			continue
		}

		key := strings.ToLower(fields[0])
		val := strings.Join(fields[1:], " ")

		if _, exists := values[key]; !exists {
			values[key] = val
		}
	}
}

func sshDefault(key string) string {
	switch strings.ToLower(key) {
	case "permitrootlogin":
		return "prohibit-password"
	case "passwordauthentication":
		return "yes"
	case "pubkeyauthentication":
		return "yes"
	case "permitemptypasswords":
		return "no"
	case "maxauthtries":
		return "6"
	case "x11forwarding":
		return "yes"
	case "allowtcpforwarding":
		return "yes"
	case "allowagentforwarding":
		return "yes"
	case "permituserenvironment":
		return "no"
	case "clientaliveinterval":
		return "0"
	case "clientalivecountmax":
		return "3"
	case "logingracetime":
		return "120"
	default:
		return ""
	}
}

func compareValue(compare, current, expected string) bool {
	switch strings.ToLower(compare) {
	case "lte":
		ci, err1 := strconv.Atoi(strings.TrimSpace(current))
		ei, err2 := strconv.Atoi(strings.TrimSpace(expected))
		return err1 == nil && err2 == nil && ci <= ei
	case "gte":
		ci, err1 := strconv.Atoi(strings.TrimSpace(current))
		ei, err2 := strconv.Atoi(strings.TrimSpace(expected))
		return err1 == nil && err2 == nil && ci >= ei
	default:
		return strings.EqualFold(strings.TrimSpace(current), strings.TrimSpace(expected))
	}
}

func sshChangeHasLockoutRelevance(key, expected string) bool {
	key = strings.ToLower(key)
	expected = strings.ToLower(expected)

	if key == "passwordauthentication" && expected == "no" {
		return true
	}
	if key == "permitrootlogin" && expected == "no" {
		return true
	}
	if key == "allowusers" || key == "allowgroups" {
		return true
	}
	return false
}

func (e *Engine) assessLockout(snap model.SystemSnapshot) (model.Risk, string) {
	user := os.Getenv("SUDO_USER")
	if user == "" {
		user = os.Getenv("USER")
	}

	if user == "" || user == "root" {
		return model.RiskLow, ""
	}

	home := ""
	for _, u := range snap.Users {
		if u.Username == user {
			home = u.Home
			break
		}
	}

	if home == "" {
		return model.RiskMedium, fmt.Sprintf("cannot determine home directory for administrative user %s", user)
	}

	keyFile := filepath.Join(home, ".ssh", "authorized_keys")
	info, err := e.FS.Stat(keyFile)
	if err != nil || info.Size() == 0 {
		return model.RiskHigh, fmt.Sprintf("no non-empty authorized_keys file found for administrative user %s", user)
	}

	return model.RiskLow, ""
}

func (e *Engine) checkSysctl(rule model.Rule, cr model.CheckResult) model.CheckResult {
	key := paramString(rule.Check.Params, "key", "")
	expected := paramString(rule.Check.Params, "expected", "")

	if key == "" || expected == "" {
		cr.Status = model.StatusError
		cr.Error = "sysctl.value check requires key and expected"
		return cr
	}

	current, err := e.readSysctl(key)
	if err != nil {
		cr.Status = model.StatusUnsupported
		cr.Error = err.Error()
		return cr
	}

	cr.Current = fmt.Sprintf("%s=%s", key, current)
	cr.Expected = fmt.Sprintf("%s=%s", key, expected)

	if strings.TrimSpace(current) == strings.TrimSpace(expected) {
		cr.Status = model.StatusPass
	} else {
		cr.Status = model.StatusFail
	}

	return cr
}

func (e *Engine) readSysctl(key string) (string, error) {
	path := filepath.Join("/proc/sys", strings.ReplaceAll(key, ".", "/"))
	data, err := e.FS.ReadFile(path)
	if err == nil {
		return strings.TrimSpace(string(data)), nil
	}

	res := e.Runner.Run(context.Background(), "sysctl", "-n", key)
	if res.ExitCode == 0 {
		return strings.TrimSpace(res.Stdout), nil
	}

	return "", fmt.Errorf("sysctl key %s is not available", key)
}

func (e *Engine) checkUID0(cr model.CheckResult) model.CheckResult {
	data, err := e.FS.ReadFile("/etc/passwd")
	if err != nil {
		cr.Status = model.StatusUnsupported
		cr.Error = "cannot read /etc/passwd"
		return cr
	}

	uid0 := []string{}
	sc := bufio.NewScanner(strings.NewReader(string(data)))
	for sc.Scan() {
		line := strings.TrimSpace(sc.Text())
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, ":")
		if len(fields) < 3 {
			continue
		}
		uid, err := strconv.Atoi(fields[2])
		if err != nil {
			continue
		}
		if uid == 0 {
			uid0 = append(uid0, fields[0])
		}
	}

	cr.Current = fmt.Sprintf("uid0_accounts=%d (%s)", len(uid0), strings.Join(uid0, ","))
	cr.Expected = "uid0_accounts=1 (root)"

	if len(uid0) == 1 && uid0[0] == "root" {
		cr.Status = model.StatusPass
	} else {
		cr.Status = model.StatusFail
	}

	return cr
}

func (e *Engine) checkServiceActive(ctx context.Context, rule model.Rule, cr model.CheckResult) model.CheckResult {
	name := paramString(rule.Check.Params, "name", "")
	if name == "" {
		cr.Status = model.StatusError
		cr.Error = "service.active check requires name"
		return cr
	}

	res := e.Runner.Run(ctx, "systemctl", "is-active", name)
	switch res.ExitCode {
	case 0:
		cr.Status = model.StatusPass
		cr.Current = fmt.Sprintf("%s is active", name)
		cr.Expected = fmt.Sprintf("%s is active", name)
	case 3:
		cr.Status = model.StatusFail
		cr.Current = fmt.Sprintf("%s is not active", name)
		cr.Expected = fmt.Sprintf("%s is active", name)
	default:
		cr.Status = model.StatusUnsupported
		cr.Error = fmt.Sprintf("cannot determine service state for %s", name)
	}

	return cr
}

func (e *Engine) checkFirewallBackend(snap model.SystemSnapshot, cr model.CheckResult) model.CheckResult {
	cr.Current = fmt.Sprintf("backend=%s state=%s", snap.Firewall.Backend, snap.Firewall.State)
	cr.Expected = "an active firewall backend"

	if snap.Firewall.State == "active" {
		cr.Status = model.StatusPass
	} else {
		cr.Status = model.StatusFail
	}

	return cr
}

func (e *Engine) checkSystemdFailed(ctx context.Context, cr model.CheckResult) model.CheckResult {
	res := e.Runner.Run(ctx, "systemctl", "list-units", "--state=failed", "--no-legend", "--no-pager")
	if res.ExitCode != 0 {
		cr.Status = model.StatusUnsupported
		cr.Error = "systemd failed-unit query unavailable"
		return cr
	}

	out := strings.TrimSpace(res.Stdout)
	cr.Current = "no failed systemd units"
	cr.Expected = "no failed systemd units"

	if out == "" {
		cr.Status = model.StatusPass
	} else {
		cr.Status = model.StatusFail
		cr.Current = "failed units present"
		cr.Details = out
	}

	return cr
}

func (e *Engine) PlanRule(ctx context.Context, rule model.Rule, snap model.SystemSnapshot, cr model.CheckResult) model.PlanItem {
	item := model.PlanItem{
		Rule:                 rule,
		Check:                cr,
		BackupRequired:       true,
		RollbackAvailable:    false,
		ConfirmationRequired: cr.ConfirmationRequired || rule.RequiresConfirmation,
	}

	if cr.Status != model.StatusFail && cr.Status != model.StatusWarn {
		return item
	}

	switch rule.Remediation.Handler {
	case "file.permission":
		path := e.filePermissionPath(rule)
		if path == "" {
			item.Warnings = append(item.Warnings, "file.permission remediation requires path")
			return item
		}

		exists, err := e.FS.Exists(path)
		if err != nil {
			item.Warnings = append(item.Warnings, fmt.Sprintf("cannot inspect %s: %v", path, err))
			return item
		}
		if !exists {
			// A missing path cannot be chmod'ed. Plan a warning instead of
			// failing the whole transaction midway during apply.
			item.Warnings = append(item.Warnings, fmt.Sprintf("%s does not exist; permission remediation skipped", path))
			return item
		}

		action := e.filePermissionAction(rule, path)
		item.Actions = append(item.Actions, action)
		item.AffectedFiles = append(item.AffectedFiles, action.Path)
		item.RollbackAvailable = true

	case "sshd.config":
		key := paramString(rule.Remediation.Params, "key", paramString(rule.Check.Params, "key", ""))
		value := paramString(rule.Remediation.Params, "value", paramString(rule.Check.Params, "expected", ""))

		if key == "" || value == "" {
			item.Warnings = append(item.Warnings, "sshd.config remediation requires key and value")
			return item
		}

		supported, dropinReason := e.sshDropinStatus()
		if !supported {
			item.Warnings = append(item.Warnings, dropinReason)
			return item
		}

		action := model.PlanAction{
			Type:        "sshd_config",
			Description: fmt.Sprintf("Set SSH directive %s to %s", key, value),
			Path:        "/etc/ssh/sshd_config.d/00-cnaax.conf",
			Key:         key,
			Value:       value,
		}

		item.Actions = append(item.Actions, action)
		item.AffectedFiles = append(item.AffectedFiles, action.Path)
		item.AffectedServices = append(item.AffectedServices, "sshd")
		item.RollbackAvailable = true
		item.ConfirmationRequired = true

		if cr.LockoutRisk != model.RiskLow {
			item.Warnings = append(item.Warnings, "This SSH change may cause administrative lockout.")
		}

	case "sysctl.value":
		key := paramString(rule.Remediation.Params, "key", paramString(rule.Check.Params, "key", ""))
		value := paramString(rule.Remediation.Params, "value", paramString(rule.Check.Params, "expected", ""))

		if key == "" || value == "" {
			item.Warnings = append(item.Warnings, "sysctl.value remediation requires key and value")
			return item
		}

		path := filepath.Join("/etc/sysctl.d", "99-cnaax-"+sanitizeKey(key)+".conf")
		action := model.PlanAction{
			Type:        "sysctl",
			Description: fmt.Sprintf("Set sysctl %s to %s", key, value),
			Path:        path,
			Key:         key,
			Value:       value,
		}

		item.Actions = append(item.Actions, action)
		item.AffectedFiles = append(item.AffectedFiles, path)
		item.RollbackAvailable = true

	default:
		if strings.TrimSpace(rule.Remediation.Handler) != "" {
			item.Warnings = append(item.Warnings, fmt.Sprintf("Remediation handler %q is not implemented in CNAAX %s.", rule.Remediation.Handler, version.Short))
		} else {
			item.Warnings = append(item.Warnings, "No remediation is defined for this rule.")
		}
	}

	if item.Check.LockoutRisk != model.RiskLow || rule.ChangeRisk != model.RiskLow {
		item.ConfirmationRequired = true
	}

	return item
}

func (e *Engine) filePermissionPath(rule model.Rule) string {
	params := rule.Remediation.Params
	if len(params) == 0 {
		params = rule.Check.Params
	}
	return paramString(params, "path", paramString(rule.Check.Params, "path", ""))
}

func (e *Engine) filePermissionAction(rule model.Rule, path string) model.PlanAction {
	params := rule.Remediation.Params
	if len(params) == 0 {
		params = rule.Check.Params
	}

	// The check drives enforcement semantics: a restrictive comparison means
	// mode changes may only remove permissions, never add them.
	restrict := strings.ToLower(strings.TrimSpace(paramString(rule.Check.Params, "compare", "equals"))) == "restrictive"

	action := model.PlanAction{
		Type:        "file_permission",
		Description: fmt.Sprintf("Correct permissions on %s", path),
		Path:        path,
		Mode:        paramString(params, "mode", paramString(rule.Check.Params, "mode", "")),
		UID:         -1,
		GID:         -1,
		Restrict:    restrict,
	}

	if uid, ok := paramInt(params, "uid"); ok {
		action.UID = uid
	} else if uid, ok := paramInt(rule.Check.Params, "uid"); ok {
		action.UID = uid
	}

	if gid, ok := paramInt(params, "gid"); ok {
		action.GID = gid
	} else if gid, ok := paramInt(rule.Check.Params, "gid"); ok {
		action.GID = gid
	}

	return action
}

func sanitizeKey(key string) string {
	key = strings.ReplaceAll(key, ".", "-")
	key = strings.ReplaceAll(key, "/", "-")
	return key
}

// sshDropinStatus reports whether the running sshd configuration includes the
// drop-in directory, plus a human-readable reason when it cannot be used.
func (e *Engine) sshDropinStatus() (bool, string) {
	path := "/etc/ssh/sshd_config"
	data, err := e.FS.ReadFile(path)
	if err != nil {
		return false, fmt.Sprintf("cannot read %s to verify SSH drop-in support (run as root)", path)
	}

	sc := bufio.NewScanner(strings.NewReader(string(data)))
	for sc.Scan() {
		line := strings.TrimSpace(sc.Text())
		if strings.HasPrefix(line, "#") {
			continue
		}
		if strings.HasPrefix(line, "Include") && strings.Contains(line, "/etc/ssh/sshd_config.d") {
			return true, ""
		}
	}

	return false, "SSH main configuration does not include /etc/ssh/sshd_config.d"
}

func (e *Engine) ApplyPlan(ctx context.Context, opts ApplyOptions, snap model.SystemSnapshot, items []model.PlanItem) (*model.Transaction, error) {
	tx := &model.Transaction{
		ID:                newID(),
		StartedAt:         time.Now().UTC(),
		Profile:           opts.Profile,
		Role:              opts.Role,
		SystemFingerprint: opts.SystemFingerprint,
		DryRun:            opts.DryRun,
		Safe:              opts.Safe,
		Status:            model.StatusPending,
	}

	if opts.DryRun {
		for _, item := range items {
			tx.Items = append(tx.Items, model.TxItem{
				RuleID:      item.Rule.ID,
				Description: item.Rule.Name,
				Status:      model.StatusSkipped,
				Actions:     item.Actions,
				Error:       "dry-run only; no changes made",
			})
		}
		tx.Status = model.StatusCompleted
		tx.CompletedAt = time.Now().UTC()
		return tx, nil
	}

	txDir := filepath.Join(e.StateDir, "transactions", tx.ID)
	if err := e.FS.MkdirAll(txDir, 0700); err != nil {
		return nil, fmt.Errorf("cannot create transaction directory: %w", err)
	}

	for _, item := range items {
		txItem := e.applyItem(ctx, tx, txDir, snap, item)
		tx.Items = append(tx.Items, txItem)
		_ = e.saveTransaction(tx)

		switch txItem.Status {
		case model.StatusError, model.StatusFailed, model.StatusRollbackFailed:
			tx.Status = model.StatusFailed
			tx.CompletedAt = time.Now().UTC()
			_ = e.saveTransaction(tx)
			return tx, nil
		}
	}

	tx.Status = model.StatusCompleted
	tx.CompletedAt = time.Now().UTC()
	if err := e.saveTransaction(tx); err != nil {
		return tx, err
	}

	return tx, nil
}

func (e *Engine) applyItem(ctx context.Context, tx *model.Transaction, txDir string, snap model.SystemSnapshot, item model.PlanItem) model.TxItem {
	txItem := model.TxItem{
		RuleID:      item.Rule.ID,
		Description: item.Rule.Name,
		Status:      model.StatusPending,
		Actions:     item.Actions,
	}

	if len(item.Actions) == 0 {
		txItem.Status = model.StatusUnsupported
		txItem.Error = "no remediation actions available"
		return txItem
	}

	paths := affectedPaths(item.Actions)

	created := []string{}

	for _, path := range paths {
		exists, err := e.FS.Exists(path)
		if err != nil {
			txItem.Status = model.StatusError
			txItem.Error = fmt.Sprintf("cannot inspect %s: %v", path, err)
			return txItem
		}

		if exists {
			backup, err := e.backupFile(txDir, path)
			if err != nil {
				txItem.Status = model.StatusError
				txItem.Error = fmt.Sprintf("backup failed for %s: %v", path, err)
				return txItem
			}
			tx.Backups = append(tx.Backups, backup)
			txItem.Backups = append(txItem.Backups, backup.ID)
		} else {
			// The path does not exist yet and will be created by the action.
			// Record it so rollback can remove it again.
			created = append(created, path)
		}
	}
	tx.CreatedFiles = append(tx.CreatedFiles, created...)
	txItem.CreatedFiles = created

	for _, action := range item.Actions {
		if err := e.applyAction(ctx, action); err != nil {
			txItem.Error = err.Error()

			if rbErr := e.rollBackItem(tx, txItem.Backups, txItem.CreatedFiles); rbErr != nil {
				txItem.Status = model.StatusRollbackFailed
				txItem.Error = fmt.Sprintf("apply failed: %v; rollback failed: %v", err, rbErr)
			} else {
				txItem.Status = model.StatusRollbackCompleted
				txItem.Error = fmt.Sprintf("apply failed: %v; rollback completed", err)
				if hasSSHAction(item.Actions) {
					_ = e.validateSSHConfig(ctx)
					_ = e.reloadSSH(ctx)
				}
			}

			return txItem
		}
	}

	verify := e.CheckRule(ctx, item.Rule, snap)
	txItem.VerifyStatus = verify.Status

	if verify.Status == model.StatusPass {
		txItem.Status = model.StatusPass
		return txItem
	}

	if rbErr := e.rollBackItem(tx, txItem.Backups, txItem.CreatedFiles); rbErr != nil {
		txItem.Status = model.StatusRollbackFailed
		txItem.Error = fmt.Sprintf("verification failed and rollback failed: %v", rbErr)
	} else {
		txItem.Status = model.StatusRollbackCompleted
		txItem.Error = "verification failed; rollback completed"
		if hasSSHAction(item.Actions) {
			_ = e.validateSSHConfig(ctx)
			_ = e.reloadSSH(ctx)
		}
	}

	return txItem
}

func affectedPaths(actions []model.PlanAction) []string {
	seen := map[string]bool{}
	out := []string{}

	for _, action := range actions {
		if action.Path == "" {
			continue
		}
		if seen[action.Path] {
			continue
		}
		seen[action.Path] = true
		out = append(out, action.Path)
	}

	return out
}

func hasSSHAction(actions []model.PlanAction) bool {
	for _, action := range actions {
		if action.Type == "sshd_config" {
			return true
		}
	}
	return false
}

func (e *Engine) backupFile(txDir, path string) (model.Backup, error) {
	info, err := e.FS.Stat(path)
	if err != nil {
		return model.Backup{}, err
	}

	data, err := e.FS.ReadFile(path)
	if err != nil {
		return model.Backup{}, err
	}

	st, ok := info.Sys().(*syscall.Stat_t)
	if !ok {
		return model.Backup{}, fmt.Errorf("cannot read POSIX metadata for %s", path)
	}

	sum := sha256.Sum256(data)

	escaped := strings.ReplaceAll(strings.TrimPrefix(path, "/"), "/", "_")
	backupPath := filepath.Join(txDir, "backups", escaped)

	if err := e.FS.MkdirAll(filepath.Dir(backupPath), 0700); err != nil {
		return model.Backup{}, err
	}

	if err := e.FS.WriteFile(backupPath, data, 0600); err != nil {
		return model.Backup{}, err
	}

	return model.Backup{
		ID:           newID(),
		OriginalPath: path,
		BackupPath:   backupPath,
		Mode:         fmt.Sprintf("%04o", info.Mode().Perm()),
		UID:          int(st.Uid),
		GID:          int(st.Gid),
		SHA256:       hex.EncodeToString(sum[:]),
		CreatedAt:    time.Now().UTC(),
	}, nil
}

func (e *Engine) applyAction(ctx context.Context, action model.PlanAction) error {
	switch action.Type {
	case "file_permission":
		if action.Path == "" {
			return fmt.Errorf("file_permission action requires path")
		}

		exists, err := e.FS.Exists(action.Path)
		if err != nil {
			return fmt.Errorf("cannot inspect %s: %w", action.Path, err)
		}
		if !exists {
			return fmt.Errorf("%s does not exist; cannot fix permissions", action.Path)
		}

		if action.Mode != "" {
			expected, err := strconv.ParseUint(action.Mode, 8, 32)
			if err != nil {
				return fmt.Errorf("invalid mode %q: %w", action.Mode, err)
			}

			target := os.FileMode(expected)

			if action.Restrict {
				// Restrictive rules only remove permissions. The applied mode
				// is the intersection of the current and advertised mode, so
				// CNAAX never widens access (for example turning a 0000
				// /etc/shadow into group-readable 0640).
				info, statErr := e.FS.Stat(action.Path)
				if statErr != nil {
					return fmt.Errorf("cannot stat %s before chmod: %w", action.Path, statErr)
				}
				target = info.Mode().Perm() & os.FileMode(expected)
			}

			info, statErr := e.FS.Stat(action.Path)
			if statErr != nil {
				return fmt.Errorf("cannot stat %s before chmod: %w", action.Path, statErr)
			}
			if info.Mode().Perm() != target {
				if err := e.FS.Chmod(action.Path, target); err != nil {
					return fmt.Errorf("chmod failed for %s: %w", action.Path, err)
				}
			}
		}

		if action.UID >= 0 || action.GID >= 0 {
			uid := action.UID
			gid := action.GID
			if err := e.FS.Chown(action.Path, uid, gid); err != nil {
				return fmt.Errorf("chown failed for %s: %w", action.Path, err)
			}
		}

		return nil

	case "file_write":
		mode := os.FileMode(0644)
		if action.Mode != "" {
			parsed, err := strconv.ParseUint(action.Mode, 8, 32)
			if err != nil {
				return fmt.Errorf("invalid mode %q: %w", action.Mode, err)
			}
			mode = os.FileMode(parsed)
		}

		if err := e.FS.AtomicWrite(action.Path, []byte(action.Content), mode, action.UID, action.GID); err != nil {
			return fmt.Errorf("atomic write failed for %s: %w", action.Path, err)
		}

		return nil

	case "sshd_config":
		if err := e.applySSHSetting(ctx, action.Key, action.Value); err != nil {
			return err
		}
		return nil

	case "sysctl":
		if err := e.applySysctl(ctx, action.Key, action.Value, action.Path); err != nil {
			return err
		}
		return nil

	default:
		return fmt.Errorf("unsupported action type %q", action.Type)
	}
}

func (e *Engine) applySSHSetting(ctx context.Context, key, value string) error {
	if supported, reason := e.sshDropinStatus(); !supported {
		return fmt.Errorf("SSH drop-in configuration unavailable: %s", reason)
	}

	path := "/etc/ssh/sshd_config.d/00-cnaax.conf"
	lines := []string{"# Managed by CNAAX"}

	data, err := e.FS.ReadFile(path)
	if err == nil {
		lines = []string{}
		sc := bufio.NewScanner(strings.NewReader(string(data)))
		found := false

		for sc.Scan() {
			line := sc.Text()
			trimmed := strings.TrimSpace(line)

			if trimmed != "" && !strings.HasPrefix(trimmed, "#") {
				fields := strings.Fields(trimmed)
				if len(fields) >= 2 && strings.EqualFold(fields[0], key) {
					line = fmt.Sprintf("%s %s", key, value)
					found = true
				}
			}

			lines = append(lines, line)
		}

		if !found {
			lines = append(lines, fmt.Sprintf("%s %s", key, value))
		}
	} else {
		lines = append(lines, fmt.Sprintf("%s %s", key, value))
	}

	content := strings.Join(lines, "\n") + "\n"

	if err := e.FS.AtomicWrite(path, []byte(content), 0600, 0, 0); err != nil {
		return fmt.Errorf("failed to write SSH drop-in configuration: %w", err)
	}

	if err := e.validateSSHConfig(ctx); err != nil {
		return err
	}

	return e.reloadSSH(ctx)
}

func (e *Engine) validateSSHConfig(ctx context.Context) error {
	sshd := ""
	candidates := []string{"/usr/sbin/sshd", "/usr/bin/sshd"}

	for _, c := range candidates {
		if _, err := e.FS.Stat(c); err == nil {
			sshd = c
			break
		}
	}

	if sshd == "" {
		return fmt.Errorf("sshd binary not found; cannot validate SSH configuration")
	}

	res := e.Runner.Run(ctx, sshd, "-t")
	if res.ExitCode != 0 {
		return fmt.Errorf("sshd configuration validation failed: %s", strings.TrimSpace(res.Stderr))
	}

	return nil
}

func (e *Engine) reloadSSH(ctx context.Context) error {
	names := []string{"ssh", "sshd"}

	for _, name := range names {
		res := e.Runner.Run(ctx, "systemctl", "reload", name)
		if res.ExitCode == 0 {
			return nil
		}
	}

	return fmt.Errorf("unable to reload SSH service")
}

func (e *Engine) applySysctl(ctx context.Context, key, value, path string) error {
	if path == "" {
		path = filepath.Join("/etc/sysctl.d", "99-cnaax-"+sanitizeKey(key)+".conf")
	}

	content := fmt.Sprintf("# Managed by CNAAX\n%s = %s\n", key, value)

	if err := e.FS.AtomicWrite(path, []byte(content), 0644, 0, 0); err != nil {
		return fmt.Errorf("failed to write sysctl configuration: %w", err)
	}

	res := e.Runner.Run(ctx, "sysctl", "-p", path)
	if res.ExitCode == 0 {
		return nil
	}

	res = e.Runner.Run(ctx, "sysctl", "-w", key+"="+value)
	if res.ExitCode != 0 {
		return fmt.Errorf("failed to apply sysctl value: %s", strings.TrimSpace(res.Stderr))
	}

	return nil
}

// rollBackItem restores the item's backups and removes files the item
// created during this transaction.
func (e *Engine) rollBackItem(tx *model.Transaction, backupIDs []string, createdFiles []string) error {
	idSet := map[string]bool{}
	for _, id := range backupIDs {
		idSet[id] = true
	}

	for i := len(tx.Backups) - 1; i >= 0; i-- {
		backup := tx.Backups[i]
		if !idSet[backup.ID] {
			continue
		}

		if err := e.restoreBackup(backup); err != nil {
			return err
		}
	}

	return removeCreatedFiles(e.FS, createdFiles)
}

// removeCreatedFiles deletes regular files that were newly created by a
// transaction, in reverse order of creation.
func removeCreatedFiles(fsys fsutil.FS, createdFiles []string) error {
	for i := len(createdFiles) - 1; i >= 0; i-- {
		info, err := fsys.Stat(createdFiles[i])
		if err != nil {
			if os.IsNotExist(err) {
				continue
			}
			return fmt.Errorf("cannot inspect %s: %w", createdFiles[i], err)
		}
		if !info.Mode().IsRegular() {
			return fmt.Errorf("refusing to remove non-regular file %s", createdFiles[i])
		}
		if err := fsys.Remove(createdFiles[i]); err != nil {
			return fmt.Errorf("cannot remove created file %s: %w", createdFiles[i], err)
		}
	}
	return nil
}

func (e *Engine) restoreBackup(backup model.Backup) error {
	data, err := e.FS.ReadFile(backup.BackupPath)
	if err != nil {
		return err
	}

	mode := os.FileMode(0644)
	if backup.Mode != "" {
		parsed, err := strconv.ParseUint(backup.Mode, 8, 32)
		if err == nil {
			mode = os.FileMode(parsed)
		}
	}

	return e.FS.AtomicWrite(backup.OriginalPath, data, mode, backup.UID, backup.GID)
}

func (e *Engine) Rollback(ctx context.Context, transactionID string) (*model.Transaction, error) {
	tx, err := e.LoadTransaction(transactionID)
	if err != nil {
		return nil, err
	}

	for i := len(tx.Backups) - 1; i >= 0; i-- {
		backup := tx.Backups[i]
		if err := e.restoreBackup(backup); err != nil {
			tx.Status = model.StatusRollbackFailed
			tx.CompletedAt = time.Now().UTC()
			_ = e.saveTransaction(tx)
			return tx, fmt.Errorf("rollback failed while restoring %s: %w", backup.OriginalPath, err)
		}
	}

	if err := e.removeCreatedFiles(tx.CreatedFiles); err != nil {
		tx.Status = model.StatusRollbackFailed
		tx.CompletedAt = time.Now().UTC()
		_ = e.saveTransaction(tx)
		return tx, fmt.Errorf("rollback failed while removing created files: %w", err)
	}

	if hasSSHBackup(tx.Backups) || hasSSHPath(tx.CreatedFiles) {
		_ = e.validateSSHConfig(ctx)
		_ = e.reloadSSH(ctx)
	}

	tx.Status = model.StatusRollbackCompleted
	tx.CompletedAt = time.Now().UTC()

	if err := e.saveTransaction(tx); err != nil {
		return tx, err
	}

	return tx, nil
}

// removeCreatedFiles removes files created by a transaction.
func (e *Engine) removeCreatedFiles(createdFiles []string) error {
	return removeCreatedFiles(e.FS, createdFiles)
}

func hasSSHPath(paths []string) bool {
	for _, p := range paths {
		if strings.HasPrefix(p, "/etc/ssh/") {
			return true
		}
	}
	return false
}

func hasSSHBackup(backups []model.Backup) bool {
	for _, b := range backups {
		if strings.HasPrefix(b.OriginalPath, "/etc/ssh/") {
			return true
		}
	}
	return false
}

func (e *Engine) saveTransaction(tx *model.Transaction) error {
	dir := filepath.Join(e.StateDir, "transactions")
	if err := e.FS.MkdirAll(dir, 0700); err != nil {
		return err
	}

	data, err := json.MarshalIndent(tx, "", "  ")
	if err != nil {
		return err
	}

	path := filepath.Join(dir, tx.ID+".json")
	return e.FS.AtomicWrite(path, data, 0600, -1, -1)
}

func (e *Engine) LoadTransaction(id string) (*model.Transaction, error) {
	path := filepath.Join(e.StateDir, "transactions", id+".json")
	data, err := e.FS.ReadFile(path)
	if err != nil {
		return nil, err
	}

	var tx model.Transaction
	if err := json.Unmarshal(data, &tx); err != nil {
		return nil, err
	}

	return &tx, nil
}

func (e *Engine) ListTransactions() ([]model.Transaction, error) {
	dir := filepath.Join(e.StateDir, "transactions")
	entries, err := e.FS.ReadDir(dir)
	if err != nil {
		return nil, err
	}

	names := []string{}
	for _, entry := range entries {
		if entry.IsDir() {
			continue
		}
		if strings.HasSuffix(entry.Name(), ".json") {
			names = append(names, entry.Name())
		}
	}
	sort.Strings(names)

	out := []model.Transaction{}
	for _, name := range names {
		id := strings.TrimSuffix(name, ".json")
		tx, err := e.LoadTransaction(id)
		if err != nil {
			continue
		}
		out = append(out, *tx)
	}

	return out, nil
}

// newID generates a transaction identifier. The random component prevents
// collisions for identifiers generated within the same microsecond by the
// same process.
func newID() string {
	now := time.Now().UTC()

	var randBytes [3]byte
	if _, err := rand.Read(randBytes[:]); err != nil {
		// rand must work on Linux; fall back to the nanosecond remainder.
		return fmt.Sprintf("%s-%d-%06d", now.Format("20060102T150405Z"), os.Getpid(), now.UnixNano()%1000000)
	}

	return fmt.Sprintf("%s-%d-%s",
		now.Format("20060102T150405Z"),
		os.Getpid(),
		hex.EncodeToString(randBytes[:]),
	)
}
