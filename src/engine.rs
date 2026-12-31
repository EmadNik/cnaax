use crate::fsutil::Fs;
use crate::model::*;
use crate::run::Runner;
use crate::util::{dir_path, go_quote, join_path, parse_octal_u32_go};
use crate::version;
use chrono::Utc;
use rand::RngCore;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::io::ErrorKind;
use std::sync::Arc;

pub const CHECK_HANDLERS: &[&str] = &[
    "file.permission",
    "sshd.config",
    "sysctl.value",
    "users.uid0",
    "service.active",
    "firewall.backend",
    "systemd.failed",
];

pub const REMEDIATION_HANDLERS: &[&str] = &["file.permission", "sshd.config", "sysctl.value"];

fn known_check(h: &str) -> bool {
    CHECK_HANDLERS.contains(&h)
}
fn known_remediation(h: &str) -> bool {
    REMEDIATION_HANDLERS.contains(&h)
}

pub struct Engine {
    pub fs: Arc<dyn Fs>,
    pub runner: Arc<dyn Runner>,
    pub state_dir: String,
}

#[derive(Debug, Clone, Default)]
pub struct ApplyOptions {
    pub profile: String,
    pub role: String,
    pub system_fingerprint: String,
    pub dry_run: bool,
    pub safe: bool,
    pub assume_yes: bool,
}

impl Engine {
    pub fn new(fs: Arc<dyn Fs>, runner: Arc<dyn Runner>, state_dir: String) -> Self {
        Self {
            fs,
            runner,
            state_dir,
        }
    }

    pub fn known_check_handler(&self, h: &str) -> bool {
        known_check(h)
    }
    pub fn known_remediation_handler(&self, h: &str) -> bool {
        known_remediation(h)
    }

    fn base_check_result(&self, rule: &Rule) -> CheckResult {
        CheckResult {
            rule_id: rule.id.clone(),
            category: rule.category.clone(),
            severity: rule.severity.clone(),
            change_risk: rule.change_risk.clone(),
            lockout_risk: rule.lockout_risk.clone(),
            confirmation_required: rule.requires_confirmation,
            remediation_available: !rule.remediation.handler.trim().is_empty(),
            automatic_remediation: known_remediation(&rule.remediation.handler),
            ..Default::default()
        }
    }

    pub fn evaluate(&self, rule: &Rule, snap: &SystemSnapshot, role: &str) -> CheckResult {
        let mut cr = self.base_check_result(rule);
        if !platform_supported(rule, snap) {
            cr.status = STATUS_UNSUPPORTED.into();
            cr.details = "Rule is not supported on this platform.".into();
            return cr;
        }
        if !role_allowed(rule, role) {
            cr.status = STATUS_NOT_APPLICABLE.into();
            cr.details = "Rule is not applicable to the selected server role.".into();
            return cr;
        }
        if !requirements_met(rule, snap) {
            cr.status = STATUS_NOT_APPLICABLE.into();
            cr.details = "Rule requirements are not present on this system.".into();
            return cr;
        }
        self.check_handler(rule, snap, cr)
    }

    pub fn check_rule(&self, rule: &Rule, snap: &SystemSnapshot) -> CheckResult {
        let cr = self.base_check_result(rule);
        self.check_handler(rule, snap, cr)
    }

    fn check_handler(&self, rule: &Rule, snap: &SystemSnapshot, cr: CheckResult) -> CheckResult {
        match rule.check.handler.as_str() {
            "file.permission" => self.check_file_permission(rule, cr),
            "sshd.config" => self.check_ssh_config(rule, snap, cr),
            "sysctl.value" => self.check_sysctl(rule, cr),
            "users.uid0" => self.check_uid0(cr),
            "service.active" => self.check_service_active(rule, cr),
            "firewall.backend" => self.check_firewall_backend(snap, cr),
            "systemd.failed" => self.check_systemd_failed(cr),
            other => {
                let mut cr = cr;
                cr.status = STATUS_UNSUPPORTED.into();
                cr.error = format!("unknown check handler {}", go_quote(other));
                cr
            }
        }
    }

    fn check_file_permission(&self, rule: &Rule, mut cr: CheckResult) -> CheckResult {
        let path = param_string(&rule.check.params, "path", "");
        if path.is_empty() {
            cr.status = STATUS_ERROR.into();
            cr.error = "file.permission check requires path".into();
            return cr;
        }
        let info = match self.fs.stat(&path) {
            Ok(i) => i,
            Err(_) => {
                cr.status = STATUS_FAIL.into();
                cr.current = "missing".into();
                cr.expected = "present".into();
                cr.details = format!("{} does not exist or is inaccessible", path);
                return cr;
            }
        };
        if !self.fs.has_posix_metadata(&path) {
            cr.status = STATUS_UNSUPPORTED.into();
            cr.error = "unable to read POSIX file metadata".into();
            return cr;
        }
        let current_mode = info.mode & 0o777;
        let mut failures: Vec<String> = Vec::new();
        let mut expected_parts: Vec<String> = Vec::new();
        let mut mode_compare = param_string(&rule.check.params, "compare", "equals").to_lowercase();
        if mode_compare != "equals" && mode_compare != "restrictive" {
            cr.status = STATUS_ERROR.into();
            cr.error = format!(
                "invalid compare {}, expected \"equals\" or \"restrictive\"",
                go_quote(&mode_compare)
            );
            return cr;
        }
        if mode_compare.is_empty() {
            mode_compare = "equals".into();
        }
        if let Some(mode_str) = param_string_opt(&rule.check.params, "mode") {
            if !mode_str.is_empty() {
                let parsed = match parse_octal_u32_go(&mode_str) {
                    Ok(v) => v,
                    Err(_) => {
                        cr.status = STATUS_ERROR.into();
                        cr.error = format!("invalid mode {}", go_quote(&mode_str));
                        return cr;
                    }
                };
                if mode_compare == "restrictive" {
                    expected_parts.push(format!("mode<={}", mode_str));
                    if current_mode & !parsed != 0 {
                        failures.push(format!(
                            "mode is {:04o}, expected no more permissive than {}",
                            current_mode, mode_str
                        ));
                    }
                } else {
                    expected_parts.push(format!("mode={}", mode_str));
                    if current_mode != parsed {
                        failures.push(format!(
                            "mode is {:04o}, expected {}",
                            current_mode, mode_str
                        ));
                    }
                }
            }
        }
        cr.current = format!(
            "mode={:04o} uid={} gid={}",
            current_mode, info.uid, info.gid
        );
        if let Some(uid) = param_int(&rule.check.params, "uid") {
            expected_parts.push(format!("uid={}", uid));
            if info.uid as i64 != uid {
                failures.push(format!("uid is {}, expected {}", info.uid, uid));
            }
        }
        if let Some(gid) = param_int(&rule.check.params, "gid") {
            expected_parts.push(format!("gid={}", gid));
            if info.gid as i64 != gid {
                failures.push(format!("gid is {}, expected {}", info.gid, gid));
            }
        }
        cr.expected = expected_parts.join(" ");
        if failures.is_empty() {
            cr.status = STATUS_PASS.into();
        } else {
            cr.status = STATUS_FAIL.into();
            cr.details = failures.join("; ");
        }
        cr
    }

    fn check_ssh_config(
        &self,
        rule: &Rule,
        snap: &SystemSnapshot,
        mut cr: CheckResult,
    ) -> CheckResult {
        let key = param_string(&rule.check.params, "key", "");
        let expected = param_string(&rule.check.params, "expected", "");
        let compare = param_string(&rule.check.params, "compare", "equals");
        if key.is_empty() || expected.is_empty() {
            cr.status = STATUS_ERROR.into();
            cr.error = "sshd.config check requires key and expected".into();
            return cr;
        }
        let values = self.effective_ssh_config(snap);
        let current = values
            .get(&key.to_lowercase())
            .cloned()
            .unwrap_or_else(|| ssh_default(&key).to_string());
        cr.current = format!("{}={}", key, current);
        cr.expected = format!("{}={}", key, expected);
        if compare_value(&compare, &current, &expected) {
            cr.status = STATUS_PASS.into();
        } else {
            cr.status = STATUS_FAIL.into();
        }
        if ssh_change_has_lockout_relevance(&key, &expected) {
            let (risk, reason) = self.assess_lockout(snap);
            if risk != RISK_LOW {
                cr.lockout_risk = risk;
                cr.confirmation_required = true;
                if !cr.details.is_empty() {
                    cr.details.push_str("; ");
                }
                cr.details.push_str(&reason);
            }
        }
        cr
    }

    fn effective_ssh_config(&self, snap: &SystemSnapshot) -> HashMap<String, String> {
        let mut values = HashMap::new();
        let dir = "/etc/ssh/sshd_config.d";
        if let Ok(entries) = self.fs.read_dir(dir) {
            let mut names: Vec<String> = entries
                .into_iter()
                .filter(|e| !e.is_dir && e.name.ends_with(".conf"))
                .map(|e| e.name)
                .collect();
            names.sort();
            for name in names {
                self.parse_ssh_file_into(&join_path(&[dir, &name]), &mut values);
            }
        }
        let main = if snap.ssh.config_path.is_empty() {
            "/etc/ssh/sshd_config"
        } else {
            &snap.ssh.config_path
        };
        self.parse_ssh_file_into(main, &mut values);
        values
    }

    fn parse_ssh_file_into(&self, path: &str, values: &mut HashMap<String, String>) {
        let data = match self.fs.read_file(path) {
            Ok(d) => d,
            Err(_) => return,
        };
        let text = String::from_utf8_lossy(&data);
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 2 {
                continue;
            }
            let key = fields[0].to_lowercase();
            let val = fields[1..].join(" ");
            values.entry(key).or_insert(val);
        }
    }

    fn assess_lockout(&self, snap: &SystemSnapshot) -> (Risk, String) {
        let user = std::env::var("SUDO_USER")
            .ok()
            .filter(|s| !s.is_empty())
            .or_else(|| std::env::var("USER").ok().filter(|s| !s.is_empty()))
            .unwrap_or_default();
        if user.is_empty() || user == "root" {
            return (RISK_LOW.into(), String::new());
        }
        let mut home = String::new();
        for u in &snap.users {
            if u.username == user {
                home = u.home.clone();
                break;
            }
        }
        if home.is_empty() {
            return (
                RISK_MEDIUM.into(),
                format!(
                    "cannot determine home directory for administrative user {}",
                    user
                ),
            );
        }
        let key_file = join_path(&[&home, ".ssh", "authorized_keys"]);
        match self.fs.stat(&key_file) {
            Ok(info) if info.size > 0 => (RISK_LOW.into(), String::new()),
            _ => (
                RISK_HIGH.into(),
                format!(
                    "no non-empty authorized_keys file found for administrative user {}",
                    user
                ),
            ),
        }
    }

    fn check_sysctl(&self, rule: &Rule, mut cr: CheckResult) -> CheckResult {
        let key = param_string(&rule.check.params, "key", "");
        let expected = param_string(&rule.check.params, "expected", "");
        if key.is_empty() || expected.is_empty() {
            cr.status = STATUS_ERROR.into();
            cr.error = "sysctl.value check requires key and expected".into();
            return cr;
        }
        match self.read_sysctl(&key) {
            Ok(current) => {
                cr.current = format!("{}={}", key, current);
                cr.expected = format!("{}={}", key, expected);
                if current.trim() == expected.trim() {
                    cr.status = STATUS_PASS.into();
                } else {
                    cr.status = STATUS_FAIL.into();
                }
            }
            Err(e) => {
                cr.status = STATUS_UNSUPPORTED.into();
                cr.error = e;
            }
        }
        cr
    }

    fn read_sysctl(&self, key: &str) -> Result<String, String> {
        let path = join_path(&["/proc/sys", &key.replace('.', "/")]);
        if let Ok(data) = self.fs.read_file(&path) {
            return Ok(String::from_utf8_lossy(&data).trim().to_string());
        }
        let res = self.runner.run("sysctl", &["-n", key]);
        if res.exit_code == 0 {
            return Ok(res.stdout.trim().to_string());
        }
        Err(format!("sysctl key {} is not available", key))
    }

    fn check_uid0(&self, mut cr: CheckResult) -> CheckResult {
        let data = match self.fs.read_file("/etc/passwd") {
            Ok(d) => d,
            Err(_) => {
                cr.status = STATUS_UNSUPPORTED.into();
                cr.error = "cannot read /etc/passwd".into();
                return cr;
            }
        };
        let text = String::from_utf8_lossy(&data);
        let mut uid0: Vec<String> = Vec::new();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let fields: Vec<&str> = line.split(':').collect();
            if fields.len() < 3 {
                continue;
            }
            if let Ok(uid) = fields[2].parse::<i64>() {
                if uid == 0 {
                    uid0.push(fields[0].to_string());
                }
            }
        }
        cr.current = format!("uid0_accounts={} ({})", uid0.len(), uid0.join(","));
        cr.expected = "uid0_accounts=1 (root)".into();
        if uid0.len() == 1 && uid0[0] == "root" {
            cr.status = STATUS_PASS.into();
        } else {
            cr.status = STATUS_FAIL.into();
        }
        cr
    }

    fn check_service_active(&self, rule: &Rule, mut cr: CheckResult) -> CheckResult {
        let name = param_string(&rule.check.params, "name", "");
        if name.is_empty() {
            cr.status = STATUS_ERROR.into();
            cr.error = "service.active check requires name".into();
            return cr;
        }
        let res = self.runner.run("systemctl", &["is-active", &name]);
        match res.exit_code {
            0 => {
                cr.status = STATUS_PASS.into();
                cr.current = format!("{} is active", name);
                cr.expected = format!("{} is active", name);
            }
            3 => {
                cr.status = STATUS_FAIL.into();
                cr.current = format!("{} is not active", name);
                cr.expected = format!("{} is active", name);
            }
            _ => {
                cr.status = STATUS_UNSUPPORTED.into();
                cr.error = format!("cannot determine service state for {}", name);
            }
        }
        cr
    }

    fn check_firewall_backend(&self, snap: &SystemSnapshot, mut cr: CheckResult) -> CheckResult {
        cr.current = format!(
            "backend={} state={}",
            snap.firewall.backend, snap.firewall.state
        );
        cr.expected = "an active firewall backend".into();
        if snap.firewall.state == "active" {
            cr.status = STATUS_PASS.into();
        } else {
            cr.status = STATUS_FAIL.into();
        }
        cr
    }

    fn check_systemd_failed(&self, mut cr: CheckResult) -> CheckResult {
        let res = self.runner.run(
            "systemctl",
            &["list-units", "--state=failed", "--no-legend", "--no-pager"],
        );
        if res.exit_code != 0 {
            cr.status = STATUS_UNSUPPORTED.into();
            cr.error = "systemd failed-unit query unavailable".into();
            return cr;
        }
        let out = res.stdout.trim().to_string();
        cr.current = "no failed systemd units".into();
        cr.expected = "no failed systemd units".into();
        if out.is_empty() {
            cr.status = STATUS_PASS.into();
        } else {
            cr.status = STATUS_FAIL.into();
            cr.current = "failed units present".into();
            cr.details = out;
        }
        cr
    }

    pub fn plan_rule(&self, rule: &Rule, _snap: &SystemSnapshot, cr: &CheckResult) -> PlanItem {
        let mut item = PlanItem {
            rule: rule.clone(),
            check: cr.clone(),
            backup_required: true,
            rollback_available: false,
            confirmation_required: cr.confirmation_required || rule.requires_confirmation,
            ..Default::default()
        };
        if cr.status != STATUS_FAIL && cr.status != STATUS_WARN {
            return item;
        }
        match rule.remediation.handler.as_str() {
            "file.permission" => {
                let path = self.file_permission_path(rule);
                if path.is_empty() {
                    item.warnings
                        .push("file.permission remediation requires path".into());
                    return item;
                }
                let exists = match self.fs.exists(&path) {
                    Ok(b) => b,
                    Err(e) => {
                        item.warnings
                            .push(format!("cannot inspect {}: {}", path, e));
                        return item;
                    }
                };
                if !exists {
                    item.warnings.push(format!(
                        "{} does not exist; permission remediation skipped",
                        path
                    ));
                    return item;
                }
                let action = self.file_permission_action(rule, &path);
                item.actions.push(action.clone());
                item.affected_files.push(action.path.clone());
                item.rollback_available = true;
            }
            "sshd.config" => {
                let key = param_string(
                    &rule.remediation.params,
                    "key",
                    &param_string(&rule.check.params, "key", ""),
                );
                let value = param_string(
                    &rule.remediation.params,
                    "value",
                    &param_string(&rule.check.params, "expected", ""),
                );
                if key.is_empty() || value.is_empty() {
                    item.warnings
                        .push("sshd.config remediation requires key and value".into());
                    return item;
                }
                let (supported, reason) = self.ssh_dropin_status();
                if !supported {
                    item.warnings.push(reason);
                    return item;
                }
                let action = PlanAction {
                    action_type: "sshd_config".into(),
                    description: format!("Set SSH directive {} to {}", key, value),
                    path: "/etc/ssh/sshd_config.d/00-cnaax.conf".into(),
                    key,
                    value,
                    ..Default::default()
                };
                item.actions.push(action.clone());
                item.affected_files.push(action.path.clone());
                item.affected_services.push("sshd".into());
                item.rollback_available = true;
                item.confirmation_required = true;
                if cr.lockout_risk != RISK_LOW {
                    item.warnings
                        .push("This SSH change may cause administrative lockout.".into());
                }
            }
            "sysctl.value" => {
                let key = param_string(
                    &rule.remediation.params,
                    "key",
                    &param_string(&rule.check.params, "key", ""),
                );
                let value = param_string(
                    &rule.remediation.params,
                    "value",
                    &param_string(&rule.check.params, "expected", ""),
                );
                if key.is_empty() || value.is_empty() {
                    item.warnings
                        .push("sysctl.value remediation requires key and value".into());
                    return item;
                }
                let path = join_path(&[
                    "/etc/sysctl.d",
                    &format!("99-cnaax-{}.conf", sanitize_key(&key)),
                ]);
                let action = PlanAction {
                    action_type: "sysctl".into(),
                    description: format!("Set sysctl {} to {}", key, value),
                    path: path.clone(),
                    key,
                    value,
                    ..Default::default()
                };
                item.actions.push(action);
                item.affected_files.push(path);
                item.rollback_available = true;
            }
            _ => {
                if !rule.remediation.handler.trim().is_empty() {
                    item.warnings.push(format!(
                        "Remediation handler {} is not implemented in CNAAX {}.",
                        go_quote(&rule.remediation.handler),
                        version::SHORT
                    ));
                } else {
                    item.warnings
                        .push("No remediation is defined for this rule.".into());
                }
            }
        }
        if item.check.lockout_risk != RISK_LOW || rule.change_risk != RISK_LOW {
            item.confirmation_required = true;
        }
        item
    }

    fn file_permission_path(&self, rule: &Rule) -> String {
        let check = &rule.check.params;
        let params = if params_len(&rule.remediation.params) == 0 {
            check
        } else {
            &rule.remediation.params
        };
        param_string(params, "path", &param_string(check, "path", ""))
    }

    fn file_permission_action(&self, rule: &Rule, path: &str) -> PlanAction {
        let check = &rule.check.params;
        let params = if params_len(&rule.remediation.params) == 0 {
            check
        } else {
            &rule.remediation.params
        };
        let restrict = param_string(check, "compare", "equals")
            .trim()
            .to_lowercase()
            == "restrictive";
        let mut action = PlanAction {
            action_type: "file_permission".into(),
            description: format!("Correct permissions on {}", path),
            path: path.to_string(),
            mode: param_string(params, "mode", &param_string(check, "mode", "")),
            uid: -1,
            gid: -1,
            restrict,
            ..Default::default()
        };
        if let Some(uid) = param_int(params, "uid").or_else(|| param_int(check, "uid")) {
            action.uid = uid;
        }
        if let Some(gid) = param_int(params, "gid").or_else(|| param_int(check, "gid")) {
            action.gid = gid;
        }
        action
    }

    fn ssh_dropin_status(&self) -> (bool, String) {
        let path = "/etc/ssh/sshd_config";
        let data = match self.fs.read_file(path) {
            Ok(d) => d,
            Err(_) => {
                return (
                    false,
                    format!(
                        "cannot read {} to verify SSH drop-in support (run as root)",
                        path
                    ),
                );
            }
        };
        let text = String::from_utf8_lossy(&data);
        for raw in text.lines() {
            let line = raw.trim();
            if line.starts_with('#') {
                continue;
            }
            if line.starts_with("Include") && line.contains("/etc/ssh/sshd_config.d") {
                return (true, String::new());
            }
        }
        (
            false,
            "SSH main configuration does not include /etc/ssh/sshd_config.d".into(),
        )
    }

    pub fn apply_plan(
        &self,
        opts: &ApplyOptions,
        snap: &SystemSnapshot,
        items: &[PlanItem],
    ) -> Result<(Transaction, Option<String>), String> {
        let mut tx = Transaction {
            id: new_id(),
            started_at: Utc::now(),
            profile: opts.profile.clone(),
            role: opts.role.clone(),
            system_fingerprint: opts.system_fingerprint.clone(),
            dry_run: opts.dry_run,
            safe: opts.safe,
            status: STATUS_PENDING.into(),
            ..Default::default()
        };
        if opts.dry_run {
            for item in items {
                tx.items.push(TxItem {
                    rule_id: item.rule.id.clone(),
                    description: item.rule.name.clone(),
                    status: STATUS_SKIPPED.into(),
                    actions: item.actions.clone(),
                    error: "dry-run only; no changes made".into(),
                    ..Default::default()
                });
            }
            tx.status = STATUS_COMPLETED.into();
            tx.completed_at = Utc::now();
            return Ok((tx, None));
        }
        let tx_dir = join_path(&[&self.state_dir, "transactions", &tx.id]);
        if let Err(e) = self.fs.mkdir_all(&tx_dir, 0o700) {
            return Err(format!("cannot create transaction directory: {}", e));
        }
        for item in items {
            let tx_item = self.apply_item(&mut tx, &tx_dir, snap, item);
            tx.items.push(tx_item.clone());
            let _ = self.save_transaction(&tx);
            if matches!(
                tx_item.status.as_str(),
                STATUS_ERROR | STATUS_FAILED | STATUS_ROLLBACK_FAILED
            ) {
                tx.status = STATUS_FAILED.into();
                tx.completed_at = Utc::now();
                let _ = self.save_transaction(&tx);
                return Ok((tx, None));
            }
        }
        tx.status = STATUS_COMPLETED.into();
        tx.completed_at = Utc::now();
        let err = self.save_transaction(&tx).err();
        Ok((tx, err))
    }

    fn apply_item(
        &self,
        tx: &mut Transaction,
        tx_dir: &str,
        snap: &SystemSnapshot,
        item: &PlanItem,
    ) -> TxItem {
        let mut tx_item = TxItem {
            rule_id: item.rule.id.clone(),
            description: item.rule.name.clone(),
            status: STATUS_PENDING.into(),
            actions: item.actions.clone(),
            ..Default::default()
        };
        if item.actions.is_empty() {
            tx_item.status = STATUS_UNSUPPORTED.into();
            tx_item.error = "no remediation actions available".into();
            return tx_item;
        }
        let paths = affected_paths(&item.actions);
        let mut created: Vec<String> = Vec::new();
        for path in &paths {
            let exists = match self.fs.exists(path) {
                Ok(b) => b,
                Err(e) => {
                    tx_item.status = STATUS_ERROR.into();
                    tx_item.error = format!("cannot inspect {}: {}", path, e);
                    return tx_item;
                }
            };
            if exists {
                match self.backup_file(tx_dir, path) {
                    Ok(backup) => {
                        tx.backups.push(backup.clone());
                        tx_item.backups.push(backup.id);
                    }
                    Err(e) => {
                        tx_item.status = STATUS_ERROR.into();
                        tx_item.error = format!("backup failed for {}: {}", path, e);
                        return tx_item;
                    }
                }
            } else {
                created.push(path.clone());
            }
        }
        tx.created_files.extend(created.iter().cloned());
        tx_item.created_files = created;

        for action in &item.actions {
            if let Err(e) = self.apply_action(action) {
                tx_item.error = e.to_string();
                match self.rollback_item(tx, &tx_item.backups, &tx_item.created_files) {
                    Err(rb) => {
                        tx_item.status = STATUS_ROLLBACK_FAILED.into();
                        tx_item.error = format!("apply failed: {}; rollback failed: {}", e, rb);
                    }
                    Ok(()) => {
                        tx_item.status = STATUS_ROLLBACK_COMPLETED.into();
                        tx_item.error = format!("apply failed: {}; rollback completed", e);
                        if has_ssh_action(&item.actions) {
                            let _ = self.validate_ssh_config();
                            let _ = self.reload_ssh();
                        }
                    }
                }
                return tx_item;
            }
        }
        let verify = self.check_rule(&item.rule, snap);
        tx_item.verify_status = verify.status.clone();
        if verify.status == STATUS_PASS {
            tx_item.status = STATUS_PASS.into();
            return tx_item;
        }
        match self.rollback_item(tx, &tx_item.backups, &tx_item.created_files) {
            Err(rb) => {
                tx_item.status = STATUS_ROLLBACK_FAILED.into();
                tx_item.error = format!("verification failed and rollback failed: {}", rb);
            }
            Ok(()) => {
                tx_item.status = STATUS_ROLLBACK_COMPLETED.into();
                tx_item.error = "verification failed; rollback completed".into();
                if has_ssh_action(&item.actions) {
                    let _ = self.validate_ssh_config();
                    let _ = self.reload_ssh();
                }
            }
        }
        tx_item
    }

    fn backup_file(&self, tx_dir: &str, path: &str) -> Result<Backup, String> {
        let info = self.fs.stat(path).map_err(|e| e.to_string())?;
        let data = self.fs.read_file(path).map_err(|e| e.to_string())?;
        if !self.fs.has_posix_metadata(path) {
            return Err(format!("cannot read POSIX metadata for {}", path));
        }
        let mut hasher = Sha256::new();
        hasher.update(&data);
        let sum = hex::encode(hasher.finalize());
        let escaped = path.strip_prefix('/').unwrap_or(path).replace('/', "_");
        let backup_path = join_path(&[tx_dir, "backups", &escaped]);
        let parent = dir_path(&backup_path);
        self.fs
            .mkdir_all(&parent, 0o700)
            .map_err(|e| e.to_string())?;
        self.fs
            .write_file(&backup_path, &data, 0o600)
            .map_err(|e| e.to_string())?;
        Ok(Backup {
            id: new_id(),
            original_path: path.to_string(),
            backup_path,
            mode: format!("{:04o}", info.mode & 0o777),
            uid: info.uid as i64,
            gid: info.gid as i64,
            sha256: sum,
            created_at: Utc::now(),
        })
    }

    fn apply_action(&self, action: &PlanAction) -> Result<(), String> {
        match action.action_type.as_str() {
            "file_permission" => {
                if action.path.is_empty() {
                    return Err("file_permission action requires path".into());
                }
                let exists = self
                    .fs
                    .exists(&action.path)
                    .map_err(|e| format!("cannot inspect {}: {}", action.path, e))?;
                if !exists {
                    return Err(format!(
                        "{} does not exist; cannot fix permissions",
                        action.path
                    ));
                }
                if !action.mode.is_empty() {
                    let expected = parse_octal_u32_go(&action.mode)
                        .map_err(|e| format!("invalid mode {}: {}", go_quote(&action.mode), e))?;
                    let mut target = expected;
                    if action.restrict {
                        let info = self.fs.stat(&action.path).map_err(|e| {
                            format!("cannot stat {} before chmod: {}", action.path, e)
                        })?;
                        target = (info.mode & 0o777) & expected;
                    }
                    let info = self
                        .fs
                        .stat(&action.path)
                        .map_err(|e| format!("cannot stat {} before chmod: {}", action.path, e))?;
                    if info.mode & 0o777 != target {
                        self.fs
                            .chmod(&action.path, target)
                            .map_err(|e| format!("chmod failed for {}: {}", action.path, e))?;
                    }
                }
                if action.uid >= 0 || action.gid >= 0 {
                    self.fs
                        .chown(&action.path, action.uid, action.gid)
                        .map_err(|e| format!("chown failed for {}: {}", action.path, e))?;
                }
                Ok(())
            }
            "file_write" => {
                let mode = if action.mode.is_empty() {
                    0o644
                } else {
                    parse_octal_u32_go(&action.mode)
                        .map_err(|e| format!("invalid mode {}: {}", go_quote(&action.mode), e))?
                };
                self.fs
                    .atomic_write(
                        &action.path,
                        action.content.as_bytes(),
                        mode,
                        action.uid,
                        action.gid,
                    )
                    .map_err(|e| format!("atomic write failed for {}: {}", action.path, e))
            }
            "sshd_config" => self.apply_ssh_setting(&action.key, &action.value),
            "sysctl" => self.apply_sysctl(&action.key, &action.value, &action.path),
            other => Err(format!("unsupported action type {}", go_quote(other))),
        }
    }

    fn apply_ssh_setting(&self, key: &str, value: &str) -> Result<(), String> {
        let (supported, reason) = self.ssh_dropin_status();
        if !supported {
            return Err(format!("SSH drop-in configuration unavailable: {}", reason));
        }
        let path = "/etc/ssh/sshd_config.d/00-cnaax.conf";
        let mut lines: Vec<String>;
        match self.fs.read_file(path) {
            Ok(data) => {
                lines = Vec::new();
                let text = String::from_utf8_lossy(&data);
                let mut found = false;
                for raw in text.lines() {
                    let line = raw.strip_suffix('\r').unwrap_or(raw).to_string();
                    let trimmed = line.trim();
                    if !trimmed.is_empty() && !trimmed.starts_with('#') {
                        let fields: Vec<&str> = trimmed.split_whitespace().collect();
                        if fields.len() >= 2 && fields[0].eq_ignore_ascii_case(key) {
                            lines.push(format!("{} {}", key, value));
                            found = true;
                            continue;
                        }
                    }
                    lines.push(line);
                }
                if !found {
                    lines.push(format!("{} {}", key, value));
                }
            }
            Err(_) => {
                lines = vec!["# Managed by CNAAX".into(), format!("{} {}", key, value)];
            }
        }
        let content = format!("{}\n", lines.join("\n"));
        self.fs
            .atomic_write(path, content.as_bytes(), 0o600, 0, 0)
            .map_err(|e| format!("failed to write SSH drop-in configuration: {}", e))?;
        self.validate_ssh_config()?;
        self.reload_ssh()
    }

    fn validate_ssh_config(&self) -> Result<(), String> {
        let mut sshd = "";
        for c in ["/usr/sbin/sshd", "/usr/bin/sshd"] {
            if self.fs.stat(c).is_ok() {
                sshd = c;
                break;
            }
        }
        if sshd.is_empty() {
            return Err("sshd binary not found; cannot validate SSH configuration".into());
        }
        let res = self.runner.run(sshd, &["-t"]);
        if res.exit_code != 0 {
            return Err(format!(
                "sshd configuration validation failed: {}",
                res.stderr.trim()
            ));
        }
        Ok(())
    }

    fn reload_ssh(&self) -> Result<(), String> {
        for name in ["ssh", "sshd"] {
            let res = self.runner.run("systemctl", &["reload", name]);
            if res.exit_code == 0 {
                return Ok(());
            }
        }
        Err("unable to reload SSH service".into())
    }

    fn apply_sysctl(&self, key: &str, value: &str, path: &str) -> Result<(), String> {
        let path = if path.is_empty() {
            join_path(&[
                "/etc/sysctl.d",
                &format!("99-cnaax-{}.conf", sanitize_key(key)),
            ])
        } else {
            path.to_string()
        };
        let content = format!("# Managed by CNAAX\n{} = {}\n", key, value);
        self.fs
            .atomic_write(&path, content.as_bytes(), 0o644, 0, 0)
            .map_err(|e| format!("failed to write sysctl configuration: {}", e))?;
        let res = self.runner.run("sysctl", &["-p", &path]);
        if res.exit_code == 0 {
            return Ok(());
        }
        let res = self
            .runner
            .run("sysctl", &["-w", &format!("{}={}", key, value)]);
        if res.exit_code != 0 {
            return Err(format!(
                "failed to apply sysctl value: {}",
                res.stderr.trim()
            ));
        }
        Ok(())
    }

    fn rollback_item(
        &self,
        tx: &Transaction,
        backup_ids: &[String],
        created_files: &[String],
    ) -> Result<(), String> {
        let id_set: HashSet<&str> = backup_ids.iter().map(|s| s.as_str()).collect();
        for backup in tx.backups.iter().rev() {
            if !id_set.contains(backup.id.as_str()) {
                continue;
            }
            self.restore_backup(backup).map_err(|e| e.to_string())?;
        }
        self.remove_created_files(created_files)
    }

    fn remove_created_files(&self, created_files: &[String]) -> Result<(), String> {
        for path in created_files.iter().rev() {
            match self.fs.stat(path) {
                Err(e) if e.kind() == ErrorKind::NotFound => continue,
                Err(e) => return Err(format!("cannot inspect {}: {}", path, e)),
                Ok(info) => {
                    if !info.is_file {
                        return Err(format!("refusing to remove non-regular file {}", path));
                    }
                }
            }
            self.fs
                .remove(path)
                .map_err(|e| format!("cannot remove created file {}: {}", path, e))?;
        }
        Ok(())
    }

    fn restore_backup(&self, backup: &Backup) -> Result<(), String> {
        let data = self
            .fs
            .read_file(&backup.backup_path)
            .map_err(|e| e.to_string())?;
        let mut mode = 0o644u32;
        if !backup.mode.is_empty() {
            if let Ok(parsed) = parse_octal_u32_go(&backup.mode) {
                mode = parsed;
            }
        }
        self.fs
            .atomic_write(&backup.original_path, &data, mode, backup.uid, backup.gid)
            .map_err(|e| e.to_string())
    }

    pub fn rollback(&self, transaction_id: &str) -> Result<(Transaction, Option<String>), String> {
        let mut tx = self.load_transaction(transaction_id)?;
        for backup in tx.backups.clone().iter().rev() {
            if let Err(e) = self.restore_backup(backup) {
                tx.status = STATUS_ROLLBACK_FAILED.into();
                tx.completed_at = Utc::now();
                let _ = self.save_transaction(&tx);
                return Ok((
                    tx,
                    Some(format!(
                        "rollback failed while restoring {}: {}",
                        backup.original_path, e
                    )),
                ));
            }
        }
        if let Err(e) = self.remove_created_files(&tx.created_files) {
            tx.status = STATUS_ROLLBACK_FAILED.into();
            tx.completed_at = Utc::now();
            let _ = self.save_transaction(&tx);
            return Ok((
                tx,
                Some(format!(
                    "rollback failed while removing created files: {}",
                    e
                )),
            ));
        }
        let has_ssh = tx
            .backups
            .iter()
            .any(|b| b.original_path.starts_with("/etc/ssh/"))
            || tx.created_files.iter().any(|p| p.starts_with("/etc/ssh/"));
        if has_ssh {
            let _ = self.validate_ssh_config();
            let _ = self.reload_ssh();
        }
        tx.status = STATUS_ROLLBACK_COMPLETED.into();
        tx.completed_at = Utc::now();
        if let Err(e) = self.save_transaction(&tx) {
            return Ok((tx, Some(e)));
        }
        Ok((tx, None))
    }

    fn save_transaction(&self, tx: &Transaction) -> Result<(), String> {
        let dir = join_path(&[&self.state_dir, "transactions"]);
        self.fs.mkdir_all(&dir, 0o700).map_err(|e| e.to_string())?;
        let data = marshal_pretty_json(tx).map_err(|e| e.to_string())?;
        let path = join_path(&[&dir, &format!("{}.json", tx.id)]);
        self.fs
            .atomic_write(&path, data.as_bytes(), 0o600, -1, -1)
            .map_err(|e| e.to_string())
    }

    pub fn load_transaction(&self, id: &str) -> Result<Transaction, String> {
        let path = join_path(&[&self.state_dir, "transactions", &format!("{}.json", id)]);
        let data = self.fs.read_file(&path).map_err(|e| e.to_string())?;
        serde_json::from_slice(&data).map_err(|e| e.to_string())
    }

    pub fn list_transactions(&self) -> Result<Vec<Transaction>, String> {
        let dir = join_path(&[&self.state_dir, "transactions"]);
        let entries = self.fs.read_dir(&dir).map_err(|e| e.to_string())?;
        let mut names: Vec<String> = entries
            .into_iter()
            .filter(|e| !e.is_dir && e.name.ends_with(".json"))
            .map(|e| e.name)
            .collect();
        names.sort();
        let mut out = Vec::new();
        for name in names {
            let id = name.strip_suffix(".json").unwrap_or(&name);
            if let Ok(tx) = self.load_transaction(id) {
                out.push(tx);
            }
        }
        Ok(out)
    }
}

fn platform_supported(rule: &Rule, snap: &SystemSnapshot) -> bool {
    if rule.supported_platforms.is_empty() {
        return true;
    }
    let os_id = snap.os.id.trim().to_lowercase();
    let os_like = snap.os.id_like.trim().to_lowercase();
    for p in &rule.supported_platforms {
        let p = p.trim().to_lowercase();
        if p == os_id {
            return true;
        }
        if !os_like.is_empty() && os_like.contains(&p) {
            return true;
        }
    }
    false
}

fn role_allowed(rule: &Rule, role: &str) -> bool {
    let mut role = role.trim().to_lowercase();
    if role.is_empty() {
        role = "generic-server".into();
    }
    if !rule.role_constraints.allowed.is_empty() {
        let ok = rule
            .role_constraints
            .allowed
            .iter()
            .any(|a| a.trim().to_lowercase() == role);
        if !ok {
            return false;
        }
    }
    for ex in &rule.role_constraints.excluded {
        if ex.trim().to_lowercase() == role {
            return false;
        }
    }
    true
}

fn requirements_met(rule: &Rule, snap: &SystemSnapshot) -> bool {
    for req in &rule.requires {
        match req.trim().to_lowercase().as_str() {
            "openssh-server" => {
                if !snap.ssh.server_installed {
                    return false;
                }
            }
            "systemd" if !snap.systemd => {
                return false;
            }
            "systemd" => {}
            _ => {}
        }
    }
    true
}

fn ssh_default(key: &str) -> &'static str {
    match key.to_lowercase().as_str() {
        "permitrootlogin" => "prohibit-password",
        "passwordauthentication" => "yes",
        "pubkeyauthentication" => "yes",
        "permitemptypasswords" => "no",
        "maxauthtries" => "6",
        "x11forwarding" => "yes",
        "allowtcpforwarding" => "yes",
        "allowagentforwarding" => "yes",
        "permituserenvironment" => "no",
        "clientaliveinterval" => "0",
        "clientalivecountmax" => "3",
        "logingracetime" => "120",
        _ => "",
    }
}

fn compare_value(compare: &str, current: &str, expected: &str) -> bool {
    match compare.to_lowercase().as_str() {
        "lte" => match (
            current.trim().parse::<i64>(),
            expected.trim().parse::<i64>(),
        ) {
            (Ok(ci), Ok(ei)) => ci <= ei,
            _ => false,
        },
        "gte" => match (
            current.trim().parse::<i64>(),
            expected.trim().parse::<i64>(),
        ) {
            (Ok(ci), Ok(ei)) => ci >= ei,
            _ => false,
        },
        _ => current.trim().to_lowercase() == expected.trim().to_lowercase(),
    }
}

fn ssh_change_has_lockout_relevance(key: &str, expected: &str) -> bool {
    let key = key.to_lowercase();
    let expected = expected.to_lowercase();
    (key == "passwordauthentication" && expected == "no")
        || (key == "permitrootlogin" && expected == "no")
        || key == "allowusers"
        || key == "allowgroups"
}

fn sanitize_key(key: &str) -> String {
    key.replace(['.', '/'], "-")
}

fn affected_paths(actions: &[PlanAction]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for a in actions {
        if a.path.is_empty() {
            continue;
        }
        if seen.insert(a.path.clone()) {
            out.push(a.path.clone());
        }
    }
    out
}

fn has_ssh_action(actions: &[PlanAction]) -> bool {
    actions.iter().any(|a| a.action_type == "sshd_config")
}

pub fn new_id() -> String {
    let now = Utc::now();
    let pid = std::process::id();
    let mut rand_bytes = [0u8; 3];
    if rand::thread_rng().try_fill_bytes(&mut rand_bytes).is_ok() {
        format!(
            "{}-{}-{}",
            now.format("%Y%m%dT%H%M%SZ"),
            pid,
            hex::encode(rand_bytes)
        )
    } else {
        let n = now.timestamp_nanos_opt().unwrap_or(0).rem_euclid(1_000_000);
        format!("{}-{}-{:06}", now.format("%Y%m%dT%H%M%SZ"), pid, n)
    }
}

// Minimal hex helper to avoid an extra crate.
mod hex {
    pub fn encode(bytes: impl AsRef<[u8]>) -> String {
        let mut s = String::new();
        for b in bytes.as_ref() {
            s.push_str(&format!("{:02x}", b));
        }
        s
    }
}

pub fn param_string(
    params: &Option<std::collections::BTreeMap<String, Value>>,
    key: &str,
    def: &str,
) -> String {
    match params {
        Some(map) => match map.get(key) {
            Some(Value::String(s)) => s.clone(),
            _ => def.to_string(),
        },
        None => def.to_string(),
    }
}

fn param_string_opt(
    params: &Option<std::collections::BTreeMap<String, Value>>,
    key: &str,
) -> Option<String> {
    match params {
        Some(map) => match map.get(key) {
            Some(Value::String(s)) => Some(s.clone()),
            _ => None,
        },
        None => None,
    }
}

fn param_int(params: &Option<std::collections::BTreeMap<String, Value>>, key: &str) -> Option<i64> {
    let map = params.as_ref()?;
    let v = map.get(key)?;
    match v {
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Some(i)
            } else if let Some(u) = n.as_u64() {
                Some(u as i64)
            } else {
                n.as_f64().map(|f| f as i64)
            }
        }
        _ => None,
    }
}

fn params_len(params: &Option<std::collections::BTreeMap<String, Value>>) -> usize {
    params.as_ref().map(|m| m.len()).unwrap_or(0)
}
