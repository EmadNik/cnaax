use chrono::{DateTime, Datelike, NaiveDate, Timelike, Utc};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;

/// Serializes DateTime<Utc> exactly like Go's time.Time JSON encoding
/// (RFC3339Nano with trailing fractional zeros trimmed and a Z suffix).
mod go_time {
    use super::*;

    pub fn serialize<S: Serializer>(t: &DateTime<Utc>, serializer: S) -> Result<S::Ok, S::Error> {
        let mut out = format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
            t.year(),
            t.month(),
            t.day(),
            t.hour(),
            t.minute(),
            t.second()
        );
        let nanos = t.nanosecond();
        if nanos > 0 {
            let frac = format!("{:09}", nanos);
            let trimmed = frac.trim_end_matches('0');
            out.push('.');
            out.push_str(trimmed);
        }
        out.push('Z');
        serializer.serialize_str(&out)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<DateTime<Utc>, D::Error> {
        let s = String::deserialize(deserializer)?;
        DateTime::parse_from_rfc3339(&s)
            .map(|d| d.with_timezone(&Utc))
            .map_err(serde::de::Error::custom)
    }
}

pub type Status = String;
pub type Severity = String;
pub type Risk = String;

pub const STATUS_PASS: &str = "PASS";
pub const STATUS_FAIL: &str = "FAIL";
pub const STATUS_WARN: &str = "WARN";
pub const STATUS_NOT_APPLICABLE: &str = "NOT_APPLICABLE";
pub const STATUS_UNSUPPORTED: &str = "UNSUPPORTED";
pub const STATUS_ERROR: &str = "ERROR";
pub const STATUS_SKIPPED: &str = "SKIPPED";
pub const STATUS_PENDING: &str = "PENDING";
pub const STATUS_COMPLETED: &str = "COMPLETED";
pub const STATUS_FAILED: &str = "FAILED";
pub const STATUS_ROLLBACK_COMPLETED: &str = "ROLLBACK_COMPLETED";
pub const STATUS_ROLLBACK_FAILED: &str = "ROLLBACK_FAILED";

pub const SEV_INFO: &str = "INFO";
pub const SEV_LOW: &str = "LOW";
pub const SEV_MEDIUM: &str = "MEDIUM";
pub const SEV_HIGH: &str = "HIGH";
pub const SEV_CRITICAL: &str = "CRITICAL";

pub const RISK_LOW: &str = "LOW";
pub const RISK_MEDIUM: &str = "MEDIUM";
pub const RISK_HIGH: &str = "HIGH";
pub const RISK_CRITICAL: &str = "CRITICAL";

pub const KNOWN_ROLES: &[&str] = &[
    "generic-server",
    "web-server",
    "database-server",
    "reverse-proxy",
    "bastion",
    "container-host",
    "vpn-server",
];

pub fn zero_time() -> DateTime<Utc> {
    NaiveDate::from_ymd_opt(1, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc()
}

fn is_zero_time(t: &DateTime<Utc>) -> bool {
    *t == zero_time()
}

pub fn parse_severity(s: &str) -> Severity {
    match s.trim().to_lowercase().as_str() {
        "info" => SEV_INFO.into(),
        "low" => SEV_LOW.into(),
        "medium" => SEV_MEDIUM.into(),
        "high" => SEV_HIGH.into(),
        "critical" => SEV_CRITICAL.into(),
        _ => s.trim().to_uppercase(),
    }
}

pub fn valid_severity(s: &str) -> bool {
    matches!(s, SEV_INFO | SEV_LOW | SEV_MEDIUM | SEV_HIGH | SEV_CRITICAL)
}

pub fn parse_risk(s: &str) -> Risk {
    match s.trim().to_lowercase().as_str() {
        "low" => RISK_LOW.into(),
        "medium" => RISK_MEDIUM.into(),
        "high" => RISK_HIGH.into(),
        "critical" => RISK_CRITICAL.into(),
        _ => s.trim().to_uppercase(),
    }
}

pub fn valid_risk(r: &str) -> bool {
    matches!(r, RISK_LOW | RISK_MEDIUM | RISK_HIGH | RISK_CRITICAL)
}

pub fn valid_role(role: &str) -> bool {
    let r = role.trim().to_lowercase();
    KNOWN_ROLES.contains(&r.as_str())
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RoleConstraints {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub excluded: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Step {
    #[serde(default)]
    pub handler: String,
    #[serde(default, skip_serializing_if = "is_none_or_empty_map")]
    pub params: Option<BTreeMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Impact {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub level: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Rule {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub severity: Severity,
    #[serde(default)]
    pub change_risk: Risk,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub risk_class: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supported_platforms: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conflicts: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub profiles: Vec<String>,
    #[serde(default)]
    pub role_constraints: RoleConstraints,
    #[serde(default)]
    pub check: Step,
    #[serde(default)]
    pub remediation: Step,
    #[serde(default)]
    pub verify: Step,
    #[serde(default)]
    pub rollback: Step,
    #[serde(default)]
    pub impact: Impact,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub lockout_risk: Risk,
    #[serde(default)]
    pub requires_confirmation: bool,
}

fn is_none_or_empty_map<T>(v: &Option<BTreeMap<String, T>>) -> bool {
    match v {
        None => true,
        Some(m) => m.is_empty(),
    }
}

/// escape_json_html mirrors Go encoding/json's default HTML escaping.
pub fn escape_json_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c => out.push(c),
        }
    }
    out
}

/// marshal_pretty_json produces Go `json.MarshalIndent(v, "", "  ")` bytes.
pub fn marshal_pretty_json<T: Serialize>(v: &T) -> Result<String, serde_json::Error> {
    let data = serde_json::to_string_pretty(v)?;
    Ok(escape_json_html(&data))
}

impl Rule {
    pub fn has_tag(&self, tag: &str) -> bool {
        let tag = tag.trim().to_lowercase();
        self.tags.iter().any(|t| t.trim().to_lowercase() == tag)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.id.trim().is_empty() {
            return Err("rule id is missing".into());
        }
        if self.name.trim().is_empty() {
            return Err(format!("rule {}: name is missing", self.id));
        }
        if self.category.trim().is_empty() {
            return Err(format!("rule {}: category is missing", self.id));
        }
        if !valid_severity(&self.severity) {
            return Err(format!(
                "rule {}: invalid severity {}",
                self.id,
                crate::util::go_quote(&self.severity)
            ));
        }
        if !valid_risk(&self.change_risk) {
            return Err(format!(
                "rule {}: invalid change_risk {}",
                self.id,
                crate::util::go_quote(&self.change_risk)
            ));
        }
        if self.check.handler.trim().is_empty() {
            return Err(format!("rule {}: check handler is missing", self.id));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Profile {
    #[serde(default)]
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inherits: Vec<String>,
    #[serde(default)]
    pub rules: Option<Vec<String>>,
}

impl Profile {
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("profile name is missing".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OSInfo {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id_like: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub version: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub pretty: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub hostname: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KernelInfo {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub release: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub architecture: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub hostname: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServiceInfo {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub active: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub enabled: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub state: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserInfo {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub username: String,
    #[serde(default)]
    pub uid: i64,
    #[serde(default)]
    pub gid: i64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub home: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub shell: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PortInfo {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub local_addr: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub protocol: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub process: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FirewallInfo {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub backend: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub state: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SSHInfo {
    #[serde(default)]
    pub server_installed: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub config_path: String,
    #[serde(default, skip_serializing_if = "is_none_or_empty_map")]
    pub effective: Option<BTreeMap<String, String>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MACInfo {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub selinux: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub apparmor: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FilesystemInfo {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub mountpoint: String,
    #[serde(rename = "type", default, skip_serializing_if = "String::is_empty")]
    pub fs_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemSnapshot {
    #[serde(default)]
    pub os: OSInfo,
    #[serde(default)]
    pub kernel: KernelInfo,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub virtualization: String,
    #[serde(default)]
    pub systemd: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub package_manager: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub services: Vec<ServiceInfo>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub users: Vec<UserInfo>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub listening_ports: Vec<PortInfo>,
    #[serde(default)]
    pub firewall: FirewallInfo,
    #[serde(default)]
    pub ssh: SSHInfo,
    #[serde(default)]
    pub mac: MACInfo,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filesystems: Vec<FilesystemInfo>,
    #[serde(default = "zero_time", with = "go_time")]
    pub collected_at: DateTime<Utc>,
}

impl Default for SystemSnapshot {
    fn default() -> Self {
        Self {
            os: Default::default(),
            kernel: Default::default(),
            virtualization: String::new(),
            systemd: false,
            package_manager: String::new(),
            services: Vec::new(),
            users: Vec::new(),
            listening_ports: Vec::new(),
            firewall: Default::default(),
            ssh: Default::default(),
            mac: Default::default(),
            filesystems: Vec::new(),
            collected_at: zero_time(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CheckResult {
    #[serde(default)]
    pub rule_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub category: String,
    #[serde(default)]
    pub status: Status,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub severity: Severity,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub change_risk: Risk,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub lockout_risk: Risk,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub current: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub expected: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub details: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub error: String,
    #[serde(default)]
    pub remediation_available: bool,
    #[serde(default)]
    pub automatic_remediation: bool,
    #[serde(default)]
    pub confirmation_required: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlanAction {
    #[serde(rename = "type", default, skip_serializing_if = "String::is_empty")]
    pub action_type: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub path: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub content: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub mode: String,
    #[serde(default)]
    pub uid: i64,
    #[serde(default)]
    pub gid: i64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub service: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub key: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub value: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub restrict: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlanItem {
    #[serde(default)]
    pub rule: Rule,
    #[serde(default)]
    pub check: CheckResult,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<PlanAction>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub affected_files: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub affected_services: Vec<String>,
    #[serde(default)]
    pub backup_required: bool,
    #[serde(default)]
    pub rollback_available: bool,
    #[serde(default)]
    pub confirmation_required: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Backup {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub original_path: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub backup_path: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub mode: String,
    #[serde(default)]
    pub uid: i64,
    #[serde(default)]
    pub gid: i64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sha256: String,
    #[serde(default = "zero_time", with = "go_time")]
    pub created_at: DateTime<Utc>,
}

impl Default for Backup {
    fn default() -> Self {
        Self {
            id: String::new(),
            original_path: String::new(),
            backup_path: String::new(),
            mode: String::new(),
            uid: 0,
            gid: 0,
            sha256: String::new(),
            created_at: zero_time(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TxItem {
    #[serde(default)]
    pub rule_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default)]
    pub status: Status,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<PlanAction>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub backups: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub created_files: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub verify_status: Status,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    #[serde(default)]
    pub id: String,
    #[serde(default = "zero_time", with = "go_time")]
    pub started_at: DateTime<Utc>,
    #[serde(default = "zero_time", with = "go_time")]
    pub completed_at: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub profile: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub role: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub system_fingerprint: String,
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default)]
    pub safe: bool,
    #[serde(default)]
    pub status: Status,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<TxItem>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub backups: Vec<Backup>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub created_files: Vec<String>,
}

impl Default for Transaction {
    fn default() -> Self {
        Self {
            id: String::new(),
            started_at: zero_time(),
            completed_at: zero_time(),
            profile: String::new(),
            role: String::new(),
            system_fingerprint: String::new(),
            dry_run: false,
            safe: false,
            status: String::new(),
            items: Vec::new(),
            backups: Vec::new(),
            created_files: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Summary {
    #[serde(default)]
    pub critical: i64,
    #[serde(default)]
    pub high: i64,
    #[serde(default)]
    pub medium: i64,
    #[serde(default)]
    pub low: i64,
    #[serde(default)]
    pub info: i64,
    #[serde(default)]
    pub pass: i64,
    #[serde(default)]
    pub fail: i64,
    #[serde(default)]
    pub warn: i64,
    #[serde(default)]
    pub not_applicable: i64,
    #[serde(default)]
    pub unsupported: i64,
    #[serde(default)]
    pub error: i64,
    #[serde(default)]
    pub skipped: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CategorySummary {
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub summary: Summary,
}

/// EvaluationCoverage describes how many selected controls produced an
/// evaluated result (PASS, FAIL, or WARN) versus how many were skipped by
/// applicability/platform gates or failed to evaluate.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvaluationCoverage {
    #[serde(default)]
    pub total: i64,
    #[serde(default)]
    pub evaluated: i64,
    #[serde(default)]
    pub percent: i64,
    #[serde(default)]
    pub pass: i64,
    #[serde(default)]
    pub fail: i64,
    #[serde(default)]
    pub warn: i64,
    #[serde(default)]
    pub not_applicable: i64,
    #[serde(default)]
    pub unsupported: i64,
    #[serde(default)]
    pub error: i64,
    #[serde(default)]
    pub skipped: i64,
}

impl EvaluationCoverage {
    pub fn is_complete(&self) -> bool {
        self.total == 0 || self.evaluated == self.total
    }
}

/// score_rating maps a numeric score and evaluation coverage to a shared
/// rating label. Partial coverage can never claim EXCELLENT, and a report
/// with no evaluated controls is explicitly labelled rather than treated as
/// a perfect score.
pub fn score_rating(score: i64, coverage: &EvaluationCoverage) -> &'static str {
    if coverage.total == 0 {
        return "NOT EVALUATED";
    }
    if coverage.evaluated == 0 {
        return "NO EVALUATED CONTROLS";
    }
    let partial = !coverage.is_complete();
    match score {
        90.. => {
            if partial {
                "GOOD (PARTIAL)"
            } else {
                "EXCELLENT"
            }
        }
        80..=89 => {
            if partial {
                "GOOD (PARTIAL)"
            } else {
                "GOOD"
            }
        }
        60..=79 => {
            if partial {
                "FAIR (PARTIAL)"
            } else {
                "FAIR"
            }
        }
        40..=59 => {
            if partial {
                "AT RISK (PARTIAL)"
            } else {
                "AT RISK"
            }
        }
        _ => {
            if partial {
                "CRITICAL (PARTIAL)"
            } else {
                "CRITICAL"
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditReport {
    #[serde(default = "zero_time", with = "go_time")]
    pub generated_at: DateTime<Utc>,
    #[serde(default)]
    pub system: SystemSnapshot,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub profile: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub role: String,
    #[serde(default)]
    pub results: Option<Vec<CheckResult>>,
    #[serde(default)]
    pub summary: Summary,
    #[serde(default)]
    pub coverage: EvaluationCoverage,
    #[serde(default)]
    pub categories: Vec<CategorySummary>,
    #[serde(default)]
    pub score: i64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub grade: String,
}

impl Default for AuditReport {
    fn default() -> Self {
        Self {
            generated_at: zero_time(),
            system: Default::default(),
            profile: String::new(),
            role: String::new(),
            results: None,
            summary: Default::default(),
            coverage: Default::default(),
            categories: Vec::new(),
            score: 0,
            grade: String::new(),
        }
    }
}

pub fn is_time_zero(t: &DateTime<Utc>) -> bool {
    is_zero_time(t)
}
