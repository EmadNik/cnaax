use crate::engine::{ApplyOptions, Engine};
use crate::fsutil::{self, Fs, OsFs};
use crate::model::*;
use crate::policy;
use crate::rules;
use crate::run::{ExecRunner, Runner};
use crate::sysinfo;
use crate::ui;
use crate::util::join_path;
use crate::version;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct Config {
    pub rules_dir: String,
    pub profiles_dir: String,
    pub profile: String,
    pub role: String,
    pub json: bool,
    pub dry_run: bool,
    pub safe: bool,
    pub yes: bool,
    pub no_color: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            rules_dir: String::new(),
            profiles_dir: String::new(),
            profile: "standard".to_string(),
            role: "generic-server".to_string(),
            json: false,
            dry_run: false,
            safe: false,
            yes: false,
            no_color: false,
        }
    }
}

pub struct App {
    pub cfg: Config,
    pub fs: Arc<dyn Fs>,
    pub runner: Arc<dyn Runner>,
    pub engine: Engine,
}

impl App {
    pub fn new(cfg: Config) -> Result<Self, String> {
        let fs: Arc<dyn Fs> = Arc::new(OsFs);
        let runner: Arc<dyn Runner> = Arc::new(ExecRunner::default());

        if cfg.no_color {
            ui::no_color();
        }
        ui::set_version(version::HUMAN);

        let state_dir = ensure_state_dir()?;
        let engine = Engine::new(fs.clone(), runner.clone(), state_dir);

        Ok(Self {
            cfg,
            fs,
            runner,
            engine,
        })
    }

    pub fn load_rules(&self) -> Result<Vec<Rule>, String> {
        let loaded = rules::load_dir(&self.cfg.rules_dir)?;
        let mut seen: HashSet<String> = HashSet::new();
        let mut out = Vec::new();

        for rule in loaded {
            rule.validate()?;
            if seen.contains(&rule.id) {
                return Err(format!(
                    "duplicate rule ID {}",
                    crate::util::go_quote(&rule.id)
                ));
            }
            seen.insert(rule.id.clone());
            if !self.engine.known_check_handler(&rule.check.handler) {
                return Err(format!(
                    "rule {} uses unknown check handler {}",
                    rule.id,
                    crate::util::go_quote(&rule.check.handler)
                ));
            }
            if !rule.remediation.handler.trim().is_empty()
                && !self
                    .engine
                    .known_remediation_handler(&rule.remediation.handler)
            {
                return Err(format!(
                    "rule {} uses unknown remediation handler {}",
                    rule.id,
                    crate::util::go_quote(&rule.remediation.handler)
                ));
            }
            out.push(rule);
        }
        Ok(out)
    }

    pub fn load_profiles(&self) -> Result<HashMap<String, Profile>, String> {
        policy::load_dir(&self.cfg.profiles_dir)
    }

    fn selected_rule_ids(
        &self,
        profile_name: &str,
        rule_list: &[Rule],
        profiles: &HashMap<String, Profile>,
    ) -> Result<Vec<String>, String> {
        if profile_name.is_empty() || profile_name.to_lowercase() == "all" {
            let mut ids: Vec<String> = rule_list.iter().map(|r| r.id.clone()).collect();
            ids.sort();
            return Ok(ids);
        }
        let profile = profiles
            .get(profile_name)
            .ok_or_else(|| format!("unknown profile {}", crate::util::go_quote(profile_name)))?;
        let rule_ids: HashSet<String> = rule_list.iter().map(|r| r.id.clone()).collect();
        policy::resolve_rules(profile, profiles, &rule_ids)
    }

    fn rule_map(rule_list: &[Rule]) -> HashMap<String, Rule> {
        let mut m = HashMap::new();
        for r in rule_list {
            m.insert(r.id.clone(), r.clone());
        }
        m
    }

    fn system_fingerprint(snap: &SystemSnapshot) -> String {
        [
            snap.os.id.as_str(),
            snap.os.version.as_str(),
            snap.kernel.release.as_str(),
            snap.kernel.hostname.as_str(),
        ]
        .join("/")
    }

    pub fn detect(&self) -> Result<(), String> {
        let snap = sysinfo::discover(self.runner.as_ref());
        if self.cfg.json {
            return print_json(&snap);
        }
        ui::detect(&snap, version::HUMAN);
        Ok(())
    }

    pub fn audit(&self) -> Result<(), String> {
        let report = self.compute_audit()?;
        self.render_audit(&report)
    }

    /// Render a computed audit report using the configured output mode.
    pub fn render_audit(&self, report: &AuditReport) -> Result<(), String> {
        if self.cfg.json {
            return print_json(report);
        }
        ui::audit(report, version::HUMAN);
        Ok(())
    }

    /// ComputeAudit runs the audit pipeline and returns the report without
    /// rendering it. It is shared by the audit command and the TUI.
    pub fn compute_audit(&self) -> Result<AuditReport, String> {
        self.require_valid_role()?;

        let rule_list = self.load_rules()?;
        let profiles = self.load_profiles()?;
        let selected_ids = self.selected_rule_ids(&self.cfg.profile, &rule_list, &profiles)?;
        let rule_map = Self::rule_map(&rule_list);
        let snap = sysinfo::discover(self.runner.as_ref());

        let mut results = Vec::new();
        for id in &selected_ids {
            let rule = match rule_map.get(id) {
                Some(r) => r,
                None => continue,
            };
            results.push(self.engine.evaluate(rule, &snap, &self.cfg.role));
        }

        Ok(build_audit_report(
            &snap,
            &self.cfg.profile,
            &self.cfg.role,
            &results,
        ))
    }

    /// ComputePlan builds the remediation plan without rendering it.
    pub fn compute_plan(&self) -> Result<Vec<PlanItem>, String> {
        let (items, _) = self.plan_items()?;
        Ok(items)
    }

    /// ComputeHistory returns the recorded transactions.
    pub fn compute_history(&self) -> Result<Vec<Transaction>, String> {
        self.engine.list_transactions()
    }

    fn plan_items(&self) -> Result<(Vec<PlanItem>, SystemSnapshot), String> {
        self.require_valid_role()?;

        let rule_list = self.load_rules()?;
        let profiles = self.load_profiles()?;
        let selected_ids = self.selected_rule_ids(&self.cfg.profile, &rule_list, &profiles)?;
        let rule_map = Self::rule_map(&rule_list);
        let snap = sysinfo::discover(self.runner.as_ref());

        let mut items = Vec::new();
        for id in &selected_ids {
            let rule = match rule_map.get(id) {
                Some(r) => r,
                None => continue,
            };
            let cr = self.engine.evaluate(rule, &snap, &self.cfg.role);
            if cr.status != STATUS_FAIL && cr.status != STATUS_WARN {
                continue;
            }
            let item = self.engine.plan_rule(rule, &snap, &cr);
            items.push(item);
        }
        Ok((items, snap))
    }

    pub fn plan(&self) -> Result<(), String> {
        let (items, _) = self.plan_items()?;
        if self.cfg.json {
            return print_json(&items);
        }
        ui::plan(&items, self.cfg.dry_run);
        Ok(())
    }

    pub fn apply(&self) -> Result<(), String> {
        let lock_path = self.acquire_lock()?;
        let result = self.apply_locked();
        release_lock(&lock_path);
        result
    }

    fn apply_locked(&self) -> Result<(), String> {
        let (mut items, snap) = self.plan_items()?;

        // Safe mode is a filtering policy, not just an execution-time check:
        // previewing a dry run must show exactly the set that apply --safe
        // would consider. Plain plan (and plain apply --dry-run) semantics
        // remain unchanged when --safe is not given.
        if self.cfg.safe {
            items = filter_safe(&items);
        }

        if self.cfg.dry_run {
            ui::plan(&items, true);
            return Ok(());
        }

        if items.is_empty() {
            if self.cfg.json {
                return print_json(&Vec::<PlanItem>::new());
            }
            ui::plan_header(self.cfg.dry_run);
            println!("No changes to apply.");
            return Ok(());
        }

        let mut approved: Vec<PlanItem> = Vec::new();
        for item in &items {
            if item.actions.is_empty() {
                continue;
            }
            if item.confirmation_required && !self.cfg.yes {
                let ok = confirm_item(item)?;
                if !ok {
                    continue;
                }
            }
            approved.push(item.clone());
        }

        let opts = ApplyOptions {
            profile: self.cfg.profile.clone(),
            role: self.cfg.role.clone(),
            system_fingerprint: Self::system_fingerprint(&snap),
            dry_run: false,
            safe: self.cfg.safe,
            assume_yes: self.cfg.yes,
        };

        let (tx, err) = self.engine.apply_plan(&opts, &snap, &approved)?;
        if let Some(e) = err {
            return Err(e);
        }

        ui::transaction(&tx);
        Ok(())
    }

    pub fn verify(&self) -> Result<(), String> {
        self.audit()
    }

    pub fn rollback(&self, transaction_id: &str) -> Result<(), String> {
        if !valid_transaction_id(transaction_id) {
            return Err(format!(
                "invalid transaction ID {}",
                crate::util::go_quote(transaction_id)
            ));
        }

        let lock_path = self.acquire_lock()?;
        let result = (|| -> Result<(), String> {
            let (tx, err) = self.engine.rollback(transaction_id)?;
            if let Some(e) = err {
                return Err(e);
            }
            ui::transaction(&tx);
            Ok(())
        })();
        release_lock(&lock_path);
        result
    }

    pub fn history(&self) -> Result<(), String> {
        let txns = self.engine.list_transactions()?;
        if self.cfg.json {
            return print_json(&txns);
        }
        ui::history_table(&txns);
        Ok(())
    }

    pub fn show(&self, transaction_id: &str) -> Result<(), String> {
        if !valid_transaction_id(transaction_id) {
            return Err(format!(
                "invalid transaction ID {}",
                crate::util::go_quote(transaction_id)
            ));
        }
        let tx = self.engine.load_transaction(transaction_id)?;
        if self.cfg.json {
            return print_json(&tx);
        }
        ui::transaction(&tx);
        Ok(())
    }

    pub fn rules_list(&self) -> Result<(), String> {
        let rule_list = self.load_rules()?;
        if self.cfg.json {
            return print_json(&rule_list);
        }
        ui::rules_table(&rule_list);
        Ok(())
    }

    pub fn rules_validate(&self) -> Result<(), String> {
        let rule_list = self.load_rules()?;
        ui::validation_ok("Validated all rules", rule_list.len());
        Ok(())
    }

    pub fn profile_list(&self) -> Result<(), String> {
        let profiles = self.load_profiles()?;
        if self.cfg.json {
            let sorted: BTreeMap<String, Profile> = profiles.into_iter().collect();
            return print_json(&sorted);
        }
        let sorted: BTreeMap<String, Profile> = profiles.into_iter().collect();
        ui::profiles_table(&sorted);
        Ok(())
    }

    pub fn profile_validate(&self) -> Result<(), String> {
        let rule_list = self.load_rules()?;
        let profiles = self.load_profiles()?;
        let rule_ids: HashSet<String> = rule_list.iter().map(|r| r.id.clone()).collect();

        let mut names: Vec<String> = profiles.keys().cloned().collect();
        names.sort();
        for name in names {
            let profile = &profiles[&name];
            if let Err(e) = policy::resolve_rules(profile, &profiles, &rule_ids) {
                return Err(format!(
                    "profile {} validation failed: {}",
                    crate::util::go_quote(&profile.name),
                    e
                ));
            }
        }

        ui::validation_ok(
            &format!("Validated {} profiles", profiles.len()),
            profiles.len(),
        );
        Ok(())
    }

    pub fn acquire_lock(&self) -> Result<String, String> {
        let lock_path = join_path(&[&self.engine.state_dir, "cnaax.lock"]);

        for _ in 0..3 {
            match OpenOptions::new()
                .create_new(true)
                .write(true)
                .mode(0o600)
                .open(&lock_path)
            {
                Ok(mut f) => {
                    let _ = writeln!(f, "{}", std::process::id());
                    drop(f);
                    return Ok(lock_path);
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    if stale_lock(&lock_path) {
                        if let Err(re) = std::fs::remove_file(&lock_path) {
                            let pe = crate::fsutil::path_err("remove", &lock_path, re);
                            return Err(format!(
                                "cannot remove stale CNAAX lock {}: {}",
                                lock_path, pe
                            ));
                        }
                        continue;
                    }
                    return Err("CNAAX is already performing a privileged transaction".into());
                }
                Err(e) => return Err(crate::fsutil::path_err("open", &lock_path, e).to_string()),
            }
        }
        Err(format!("cannot acquire CNAAX lock {}", lock_path))
    }

    fn require_valid_role(&self) -> Result<(), String> {
        let role = self.cfg.role.trim().to_lowercase();
        if role.is_empty() {
            return Ok(());
        }
        if !valid_role(&role) {
            return Err(format!(
                "unknown server role {} (valid roles: {})",
                crate::util::go_quote(&self.cfg.role),
                KNOWN_ROLES.join(", ")
            ));
        }
        Ok(())
    }
}

fn ensure_state_dir() -> Result<String, String> {
    let base = if unsafe { libc::geteuid() } == 0 {
        "/var/lib/cnaax".to_string()
    } else {
        match std::env::var("XDG_STATE_HOME") {
            Ok(v) if !v.is_empty() => join_path(&[&v, "cnaax"]),
            _ => match std::env::var("HOME") {
                Ok(home) if !home.is_empty() => join_path(&[&home, ".local", "state", "cnaax"]),
                _ => join_path(&[&std::env::temp_dir().to_string_lossy(), "cnaax"]),
            },
        }
    };

    let tx_dir = join_path(&[&base, "transactions"]);
    fsutil::create_dir_all_mode(&tx_dir, 0o700).map_err(|e| e.to_string())?;
    Ok(base)
}

fn stale_lock(path: &str) -> bool {
    let data = match std::fs::read_to_string(path) {
        Ok(d) => d,
        Err(_) => return false,
    };

    let s = data.trim();
    // Mimic Go's fmt.Sscanf("%d"): parse a leading decimal integer.
    let mut chars = s.chars().peekable();
    let mut sign = 1i64;
    if let Some(&c) = chars.peek() {
        if c == '-' {
            sign = -1;
            chars.next();
        } else if c == '+' {
            chars.next();
        }
    }
    let mut digits = String::new();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() {
            digits.push(c);
            chars.next();
        } else {
            break;
        }
    }
    if digits.is_empty() {
        return false;
    }
    let pid = match digits.parse::<i64>() {
        Ok(v) => sign * v,
        Err(_) => return false,
    };
    if pid <= 0 {
        return false;
    }

    let rc = unsafe { libc::kill(pid as libc::pid_t, 0) };
    if rc == 0 {
        return false;
    }
    let err = std::io::Error::last_os_error();
    if let Some(code) = err.raw_os_error() {
        if code == libc::EPERM {
            return false;
        }
    }
    true
}

fn release_lock(path: &str) {
    if !path.is_empty() {
        let _ = std::fs::remove_file(path);
    }
}

pub fn valid_transaction_id(id: &str) -> bool {
    if id.is_empty() || id.len() > 128 {
        return false;
    }
    if id == "." || id == ".." {
        return false;
    }
    for c in id.chars() {
        let ok = c.is_ascii_digit()
            || c.is_ascii_lowercase()
            || c.is_ascii_uppercase()
            || c == '.'
            || c == '-'
            || c == '_';
        if !ok {
            return false;
        }
    }
    !id.contains("..")
}

pub fn filter_safe(items: &[PlanItem]) -> Vec<PlanItem> {
    let mut out = Vec::new();
    for item in items {
        if item.actions.is_empty() {
            continue;
        }
        if item.rule.change_risk != RISK_LOW {
            continue;
        }
        if item.check.lockout_risk != RISK_LOW && !item.check.lockout_risk.is_empty() {
            continue;
        }
        if item.confirmation_required {
            continue;
        }
        if !item.rollback_available {
            continue;
        }
        out.push(item.clone());
    }
    out
}

fn confirm_item(item: &PlanItem) -> Result<bool, String> {
    ui::confirm_divider();
    ui::confirm_header(&item.rule.id);
    ui::kv("Name", &item.rule.name);
    ui::kv("Security severity", &ui::severity(&item.rule.severity));
    ui::kv("Change risk", &ui::risk(&item.rule.change_risk));
    ui::kv("Lockout risk", &ui::risk(&item.check.lockout_risk));
    ui::kv(
        "Rollback available",
        if item.rollback_available {
            "true"
        } else {
            "false"
        },
    );
    ui::warnings("Warnings:", &item.warnings);
    ui::confirm_prompt()
}

pub fn build_audit_report(
    snap: &SystemSnapshot,
    profile: &str,
    role: &str,
    results: &[CheckResult],
) -> AuditReport {
    let summary = build_summary(results);
    let coverage = build_coverage(results);
    let score = compute_score(results);
    let grade = score_rating(score, &coverage).to_string();
    AuditReport {
        generated_at: snap.collected_at,
        system: snap.clone(),
        profile: profile.to_string(),
        role: role.to_string(),
        results: Some(results.to_vec()),
        summary,
        coverage,
        categories: build_category_summaries(results),
        score,
        grade,
    }
}

pub fn build_coverage(results: &[CheckResult]) -> EvaluationCoverage {
    let mut c = EvaluationCoverage {
        total: results.len() as i64,
        ..Default::default()
    };
    for r in results {
        match r.status.as_str() {
            STATUS_PASS => {
                c.pass += 1;
                c.evaluated += 1;
            }
            STATUS_FAIL => {
                c.fail += 1;
                c.evaluated += 1;
            }
            STATUS_WARN => {
                c.warn += 1;
                c.evaluated += 1;
            }
            STATUS_NOT_APPLICABLE => c.not_applicable += 1,
            STATUS_UNSUPPORTED => c.unsupported += 1,
            STATUS_ERROR => c.error += 1,
            STATUS_SKIPPED => c.skipped += 1,
            _ => {}
        }
    }
    if c.total > 0 {
        c.percent = c.evaluated * 100 / c.total;
    }
    c
}

pub fn build_summary(results: &[CheckResult]) -> Summary {
    let mut s = Summary::default();
    for r in results {
        match r.status.as_str() {
            STATUS_PASS => s.pass += 1,
            STATUS_FAIL => s.fail += 1,
            STATUS_WARN => s.warn += 1,
            STATUS_NOT_APPLICABLE => s.not_applicable += 1,
            STATUS_UNSUPPORTED => s.unsupported += 1,
            STATUS_ERROR => s.error += 1,
            STATUS_SKIPPED => s.skipped += 1,
            _ => {}
        }
        if r.status == STATUS_FAIL || r.status == STATUS_WARN {
            match r.severity.as_str() {
                SEV_CRITICAL => s.critical += 1,
                SEV_HIGH => s.high += 1,
                SEV_MEDIUM => s.medium += 1,
                SEV_LOW => s.low += 1,
                SEV_INFO => s.info += 1,
                _ => {}
            }
        }
    }
    s
}

pub fn build_category_summaries(results: &[CheckResult]) -> Vec<CategorySummary> {
    let mut categories: BTreeMap<String, Vec<CheckResult>> = BTreeMap::new();
    for r in results {
        let cat = if r.category.is_empty() {
            "uncategorized".to_string()
        } else {
            r.category.clone()
        };
        categories.entry(cat).or_default().push(r.clone());
    }
    let mut out = Vec::new();
    for (name, group) in categories {
        out.push(CategorySummary {
            category: name,
            summary: build_summary(&group),
        });
    }
    out
}

pub fn compute_score(results: &[CheckResult]) -> i64 {
    let mut penalty = 0i64;
    for r in results {
        if r.status != STATUS_FAIL && r.status != STATUS_WARN {
            continue;
        }
        let mut base = match r.severity.as_str() {
            SEV_CRITICAL => 25,
            SEV_HIGH => 10,
            SEV_MEDIUM => 5,
            SEV_LOW => 2,
            SEV_INFO => 0,
            _ => 0,
        };
        if r.status == STATUS_WARN {
            base /= 2;
        }
        penalty += base;
    }
    let score = 100 - penalty;
    if score < 0 {
        0
    } else {
        score
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailOn {
    Fail,
    Warn,
    Error,
    Unsupported,
    Skipped,
    NotApplicable,
    Any,
    Severity(i64),
}

fn severity_rank(sev: &str) -> Option<i64> {
    match sev.trim().to_uppercase().as_str() {
        "INFO" => Some(0),
        "LOW" => Some(1),
        "MEDIUM" => Some(2),
        "HIGH" => Some(3),
        "CRITICAL" => Some(4),
        _ => None,
    }
}

pub fn parse_fail_on(value: &str) -> Result<FailOn, String> {
    let v = value.trim().to_lowercase();
    let parsed = match v.as_str() {
        "fail" | "failure" => FailOn::Fail,
        "warn" | "warning" => FailOn::Warn,
        "error" => FailOn::Error,
        "unsupported" => FailOn::Unsupported,
        "skipped" | "skip" => FailOn::Skipped,
        "not-applicable" | "not_applicable" | "na" => FailOn::NotApplicable,
        "any" => FailOn::Any,
        "info" => FailOn::Severity(0),
        "low" => FailOn::Severity(1),
        "medium" => FailOn::Severity(2),
        "high" => FailOn::Severity(3),
        "critical" => FailOn::Severity(4),
        _ => {
            return Err(format!(
                "invalid value {} for -fail-on: expected fail, warn, error, unsupported, skipped, not-applicable, any, or a severity (info, low, medium, high, critical)",
                crate::util::go_quote(value)
            ))
        }
    };
    Ok(parsed)
}

pub fn audit_fails(report: &AuditReport, rule: FailOn) -> bool {
    let results = report.results.as_deref().unwrap_or(&[]);
    match rule {
        FailOn::Severity(min_rank) => results.iter().any(|r| {
            if r.status != STATUS_FAIL && r.status != STATUS_WARN {
                return false;
            }
            severity_rank(&r.severity).is_some_and(|rank| rank >= min_rank)
        }),
        FailOn::Any => results.iter().any(|r| r.status != STATUS_PASS),
        threshold => results.iter().any(|r| match threshold {
            FailOn::Fail => r.status == STATUS_FAIL,
            FailOn::Warn => r.status == STATUS_FAIL || r.status == STATUS_WARN,
            FailOn::Error => {
                r.status == STATUS_FAIL || r.status == STATUS_WARN || r.status == STATUS_ERROR
            }
            FailOn::Unsupported => {
                matches!(
                    r.status.as_str(),
                    STATUS_FAIL | STATUS_WARN | STATUS_ERROR | STATUS_UNSUPPORTED
                )
            }
            FailOn::Skipped => {
                matches!(
                    r.status.as_str(),
                    STATUS_FAIL | STATUS_WARN | STATUS_ERROR | STATUS_UNSUPPORTED | STATUS_SKIPPED
                )
            }
            FailOn::NotApplicable => r.status != STATUS_PASS,
            FailOn::Any | FailOn::Severity(_) => false,
        }),
    }
}

pub fn print_json<T: serde::Serialize>(v: &T) -> Result<(), String> {
    let data = marshal_pretty_json(v).map_err(|e| e.to_string())?;
    println!("{}", data);
    Ok(())
}
