package model

import (
	"fmt"
	"strings"
	"time"
)

type Status string

const (
	StatusPass              Status = "PASS"
	StatusFail              Status = "FAIL"
	StatusWarn              Status = "WARN"
	StatusNotApplicable     Status = "NOT_APPLICABLE"
	StatusUnsupported       Status = "UNSUPPORTED"
	StatusError             Status = "ERROR"
	StatusSkipped           Status = "SKIPPED"
	StatusPending           Status = "PENDING"
	StatusCompleted         Status = "COMPLETED"
	StatusFailed            Status = "FAILED"
	StatusRollbackCompleted Status = "ROLLBACK_COMPLETED"
	StatusRollbackFailed    Status = "ROLLBACK_FAILED"
)

type Severity string

const (
	SeverityInfo     Severity = "INFO"
	SeverityLow      Severity = "LOW"
	SeverityMedium   Severity = "MEDIUM"
	SeverityHigh     Severity = "HIGH"
	SeverityCritical Severity = "CRITICAL"
)

type Risk string

const (
	RiskLow      Risk = "LOW"
	RiskMedium   Risk = "MEDIUM"
	RiskHigh     Risk = "HIGH"
	RiskCritical Risk = "CRITICAL"
)

func ParseSeverity(s string) Severity {
	switch strings.ToLower(strings.TrimSpace(s)) {
	case "info":
		return SeverityInfo
	case "low":
		return SeverityLow
	case "medium":
		return SeverityMedium
	case "high":
		return SeverityHigh
	case "critical":
		return SeverityCritical
	default:
		return Severity(strings.ToUpper(strings.TrimSpace(s)))
	}
}

func ValidSeverity(s Severity) bool {
	switch s {
	case SeverityInfo, SeverityLow, SeverityMedium, SeverityHigh, SeverityCritical:
		return true
	}
	return false
}

func ParseRisk(s string) Risk {
	switch strings.ToLower(strings.TrimSpace(s)) {
	case "low":
		return RiskLow
	case "medium":
		return RiskMedium
	case "high":
		return RiskHigh
	case "critical":
		return RiskCritical
	default:
		return Risk(strings.ToUpper(strings.TrimSpace(s)))
	}
}

func ValidRisk(r Risk) bool {
	switch r {
	case RiskLow, RiskMedium, RiskHigh, RiskCritical:
		return true
	}
	return false
}

// KnownRoles lists the server roles CNAAX recognises. Rules may constrain
// themselves to or exclude any of these roles. Unknown roles are rejected so
// that a typo cannot silently turn rules into NOT_APPLICABLE findings.
var KnownRoles = []string{
	"generic-server",
	"web-server",
	"database-server",
	"reverse-proxy",
	"bastion",
	"container-host",
	"vpn-server",
}

func ValidRole(role string) bool {
	role = strings.ToLower(strings.TrimSpace(role))
	for _, known := range KnownRoles {
		if role == known {
			return true
		}
	}
	return false
}

type RoleConstraints struct {
	Allowed  []string `yaml:"allowed,omitempty" json:"allowed,omitempty"`
	Excluded []string `yaml:"excluded,omitempty" json:"excluded,omitempty"`
}

type Step struct {
	Handler string                 `yaml:"handler" json:"handler"`
	Params  map[string]interface{} `yaml:"params,omitempty" json:"params,omitempty"`
}

type Impact struct {
	Level       string `yaml:"level,omitempty" json:"level,omitempty"`
	Description string `yaml:"description,omitempty" json:"description,omitempty"`
}

type Rule struct {
	ID                   string          `yaml:"id" json:"id"`
	Name                 string          `yaml:"name" json:"name"`
	Description          string          `yaml:"description" json:"description"`
	Category             string          `yaml:"category" json:"category"`
	Severity             Severity        `yaml:"severity" json:"severity"`
	ChangeRisk           Risk            `yaml:"change_risk" json:"change_risk"`
	RiskClass            string          `yaml:"risk_class,omitempty" json:"risk_class,omitempty"`
	SupportedPlatforms   []string        `yaml:"supported_platforms,omitempty" json:"supported_platforms,omitempty"`
	Requires             []string        `yaml:"requires,omitempty" json:"requires,omitempty"`
	Conflicts            []string        `yaml:"conflicts,omitempty" json:"conflicts,omitempty"`
	Tags                 []string        `yaml:"tags,omitempty" json:"tags,omitempty"`
	Profiles             []string        `yaml:"profiles,omitempty" json:"profiles,omitempty"`
	RoleConstraints      RoleConstraints `yaml:"role_constraints,omitempty" json:"role_constraints,omitempty"`
	Check                Step            `yaml:"check" json:"check"`
	Remediation          Step            `yaml:"remediation,omitempty" json:"remediation,omitempty"`
	Verify               Step            `yaml:"verify,omitempty" json:"verify,omitempty"`
	Rollback             Step            `yaml:"rollback,omitempty" json:"rollback,omitempty"`
	Impact               Impact          `yaml:"impact,omitempty" json:"impact,omitempty"`
	LockoutRisk          Risk            `yaml:"lockout_risk,omitempty" json:"lockout_risk,omitempty"`
	RequiresConfirmation bool            `yaml:"requires_confirmation" json:"requires_confirmation"`
}

func (r Rule) HasTag(tag string) bool {
	tag = strings.ToLower(strings.TrimSpace(tag))
	for _, t := range r.Tags {
		if strings.ToLower(strings.TrimSpace(t)) == tag {
			return true
		}
	}
	return false
}

func (r Rule) Validate() error {
	if strings.TrimSpace(r.ID) == "" {
		return fmt.Errorf("rule id is missing")
	}
	if strings.TrimSpace(r.Name) == "" {
		return fmt.Errorf("rule %s: name is missing", r.ID)
	}
	if strings.TrimSpace(r.Category) == "" {
		return fmt.Errorf("rule %s: category is missing", r.ID)
	}
	if !ValidSeverity(r.Severity) {
		return fmt.Errorf("rule %s: invalid severity %q", r.ID, r.Severity)
	}
	if !ValidRisk(r.ChangeRisk) {
		return fmt.Errorf("rule %s: invalid change_risk %q", r.ID, r.ChangeRisk)
	}
	if strings.TrimSpace(r.Check.Handler) == "" {
		return fmt.Errorf("rule %s: check handler is missing", r.ID)
	}
	return nil
}

type Profile struct {
	Name        string   `yaml:"name" json:"name"`
	Description string   `yaml:"description,omitempty" json:"description,omitempty"`
	Inherits    []string `yaml:"inherits,omitempty" json:"inherits,omitempty"`
	Rules       []string `yaml:"rules" json:"rules"`
}

func (p Profile) Validate() error {
	if strings.TrimSpace(p.Name) == "" {
		return fmt.Errorf("profile name is missing")
	}
	return nil
}

type OSInfo struct {
	ID       string `json:"id,omitempty"`
	IDLike   string `json:"id_like,omitempty"`
	Name     string `json:"name,omitempty"`
	Version  string `json:"version,omitempty"`
	Pretty   string `json:"pretty,omitempty"`
	Hostname string `json:"hostname,omitempty"`
}

type KernelInfo struct {
	Release      string `json:"release,omitempty"`
	Architecture string `json:"architecture,omitempty"`
	Hostname     string `json:"hostname,omitempty"`
}

type ServiceInfo struct {
	Name    string `json:"name,omitempty"`
	Active  string `json:"active,omitempty"`
	Enabled string `json:"enabled,omitempty"`
	State   string `json:"state,omitempty"`
}

type UserInfo struct {
	Username string `json:"username,omitempty"`
	UID      int    `json:"uid"`
	GID      int    `json:"gid"`
	Home     string `json:"home,omitempty"`
	Shell    string `json:"shell,omitempty"`
}

type PortInfo struct {
	LocalAddr string `json:"local_addr,omitempty"`
	Protocol  string `json:"protocol,omitempty"`
	Process   string `json:"process,omitempty"`
}

type FirewallInfo struct {
	Backend string `json:"backend,omitempty"`
	State   string `json:"state,omitempty"`
	Notes   string `json:"notes,omitempty"`
}

type SSHInfo struct {
	ServerInstalled bool              `json:"server_installed"`
	ConfigPath      string            `json:"config_path,omitempty"`
	Effective       map[string]string `json:"effective,omitempty"`
}

type MACInfo struct {
	SELinux  string `json:"selinux,omitempty"`
	AppArmor string `json:"apparmor,omitempty"`
}

type FilesystemInfo struct {
	Mountpoint string `json:"mountpoint,omitempty"`
	Type       string `json:"type,omitempty"`
}

type SystemSnapshot struct {
	OS             OSInfo           `json:"os"`
	Kernel         KernelInfo       `json:"kernel"`
	Virtualization string           `json:"virtualization,omitempty"`
	Systemd        bool             `json:"systemd"`
	PackageManager string           `json:"package_manager,omitempty"`
	Services       []ServiceInfo    `json:"services,omitempty"`
	Users          []UserInfo       `json:"users,omitempty"`
	ListeningPorts []PortInfo       `json:"listening_ports,omitempty"`
	Firewall       FirewallInfo     `json:"firewall,omitempty"`
	SSH            SSHInfo          `json:"ssh,omitempty"`
	MAC            MACInfo          `json:"mac,omitempty"`
	Filesystems    []FilesystemInfo `json:"filesystems,omitempty"`
	CollectedAt    time.Time        `json:"collected_at"`
}

type CheckResult struct {
	RuleID               string   `json:"rule_id"`
	Category             string   `json:"category,omitempty"`
	Status               Status   `json:"status"`
	Severity             Severity `json:"severity,omitempty"`
	ChangeRisk           Risk     `json:"change_risk,omitempty"`
	LockoutRisk          Risk     `json:"lockout_risk,omitempty"`
	Current              string   `json:"current,omitempty"`
	Expected             string   `json:"expected,omitempty"`
	Details              string   `json:"details,omitempty"`
	Error                string   `json:"error,omitempty"`
	RemediationAvailable bool     `json:"remediation_available"`
	AutomaticRemediation bool     `json:"automatic_remediation"`
	ConfirmationRequired bool     `json:"confirmation_required"`
}

type PlanAction struct {
	Type        string `json:"type,omitempty"`
	Description string `json:"description,omitempty"`
	Path        string `json:"path,omitempty"`
	Content     string `json:"content,omitempty"`
	Mode        string `json:"mode,omitempty"`
	UID         int    `json:"uid"`
	GID         int    `json:"gid"`
	Service     string `json:"service,omitempty"`
	Key         string `json:"key,omitempty"`
	Value       string `json:"value,omitempty"`
	// Restrict marks mode changes as permission restrictions only: the
	// applied mode is the intersection of the current and advertised mode,
	// so CNAAX never widens existing permissions.
	Restrict bool `json:"restrict,omitempty"`
}

type PlanItem struct {
	Rule                 Rule         `json:"rule"`
	Check                CheckResult  `json:"check"`
	Actions              []PlanAction `json:"actions,omitempty"`
	AffectedFiles        []string     `json:"affected_files,omitempty"`
	AffectedServices     []string     `json:"affected_services,omitempty"`
	BackupRequired       bool         `json:"backup_required"`
	RollbackAvailable    bool         `json:"rollback_available"`
	ConfirmationRequired bool         `json:"confirmation_required"`
	Warnings             []string     `json:"warnings,omitempty"`
}

type Backup struct {
	ID           string    `json:"id"`
	OriginalPath string    `json:"original_path"`
	BackupPath   string    `json:"backup_path,omitempty"`
	Mode         string    `json:"mode,omitempty"`
	UID          int       `json:"uid"`
	GID          int       `json:"gid"`
	SHA256       string    `json:"sha256,omitempty"`
	CreatedAt    time.Time `json:"created_at"`
}

type TxItem struct {
	RuleID       string       `json:"rule_id"`
	Description  string       `json:"description,omitempty"`
	Status       Status       `json:"status"`
	Actions      []PlanAction `json:"actions,omitempty"`
	Backups      []string     `json:"backups,omitempty"`
	CreatedFiles []string     `json:"created_files,omitempty"`
	VerifyStatus Status       `json:"verify_status,omitempty"`
	Error        string       `json:"error,omitempty"`
}

type Transaction struct {
	ID                string    `json:"id"`
	StartedAt         time.Time `json:"started_at"`
	CompletedAt       time.Time `json:"completed_at,omitempty"`
	Profile           string    `json:"profile,omitempty"`
	Role              string    `json:"role,omitempty"`
	SystemFingerprint string    `json:"system_fingerprint,omitempty"`
	DryRun            bool      `json:"dry_run"`
	Safe              bool      `json:"safe"`
	Status            Status    `json:"status"`
	Items             []TxItem  `json:"items,omitempty"`
	Backups           []Backup  `json:"backups,omitempty"`
	// CreatedFiles lists regular files that did not exist before the
	// transaction and were created by it. Rollback removes them.
	CreatedFiles []string `json:"created_files,omitempty"`
}

type Summary struct {
	Critical      int `json:"critical"`
	High          int `json:"high"`
	Medium        int `json:"medium"`
	Low           int `json:"low"`
	Info          int `json:"info"`
	Pass          int `json:"pass"`
	Fail          int `json:"fail"`
	Warn          int `json:"warn"`
	NotApplicable int `json:"not_applicable"`
	Unsupported   int `json:"unsupported"`
	Error         int `json:"error"`
	Skipped       int `json:"skipped"`
}

type CategorySummary struct {
	Category string  `json:"category"`
	Summary  Summary `json:"summary"`
}

type AuditReport struct {
	GeneratedAt time.Time         `json:"generated_at"`
	System      SystemSnapshot    `json:"system"`
	Profile     string            `json:"profile,omitempty"`
	Role        string            `json:"role,omitempty"`
	Results     []CheckResult     `json:"results"`
	Summary     Summary           `json:"summary"`
	Categories  []CategorySummary `json:"categories,omitempty"`
	Score       int               `json:"score"`
}
