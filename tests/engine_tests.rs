mod common;

use cnaax::engine::{ApplyOptions, Engine};
use cnaax::fsutil::{Fs, OsFs};
use cnaax::model::*;
use common::{MemoryFs, ScriptRunner, TempDir};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;

fn params(pairs: &[(&str, serde_json::Value)]) -> Option<BTreeMap<String, serde_json::Value>> {
    let mut m = BTreeMap::new();
    for (k, v) in pairs {
        m.insert((*k).to_string(), v.clone());
    }
    Some(m)
}

fn base_rule(id: &str, handler: &str, ps: Option<BTreeMap<String, serde_json::Value>>) -> Rule {
    Rule {
        id: id.to_string(),
        name: "Test rule".into(),
        description: "test".into(),
        category: "test".into(),
        severity: SEV_MEDIUM.into(),
        change_risk: RISK_LOW.into(),
        check: Step {
            handler: handler.into(),
            params: ps,
        },
        ..Default::default()
    }
}

fn file_rule(id: &str, path: &str, mode: &str, compare: Option<&str>) -> Rule {
    let mut ps = vec![("path", json!(path)), ("mode", json!(mode))];
    if let Some(c) = compare {
        ps.push(("compare", json!(c)));
    }
    let params = params(&ps);
    Rule {
        remediation: Step {
            handler: "file.permission".into(),
            params: params.clone(),
        },
        ..base_rule(id, "file.permission", params)
    }
}

fn engine_mem(fs: &Arc<MemoryFs>, runner: Arc<ScriptRunner>, state: &str) -> Engine {
    Engine::new(fs.clone(), runner, state.to_string())
}

#[test]
fn file_permission_check_and_remediation() {
    let tmp = TempDir::new("fs-perm");
    let target = tmp.join("file.txt");
    std::fs::write(&target, b"test").unwrap();
    std::fs::set_permissions(&target, std::os::unix::fs::PermissionsExt::from_mode(0o644)).unwrap();

    let eng = Engine::new(
        Arc::new(OsFs),
        Arc::new(ScriptRunner::new()),
        tmp.join("state"),
    );

    let rule = Rule {
        id: "CNAAX-TEST-FS-001".into(),
        name: "Test file permission".into(),
        category: "filesystem".into(),
        severity: SEV_MEDIUM.into(),
        change_risk: RISK_LOW.into(),
        check: Step {
            handler: "file.permission".into(),
            params: params(&[("path", json!(target)), ("mode", json!("0600"))]),
        },
        remediation: Step {
            handler: "file.permission".into(),
            params: params(&[("path", json!(target)), ("mode", json!("0600"))]),
        },
        ..Default::default()
    };
    let snap = SystemSnapshot::default();

    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_FAIL);
    let plan = eng.plan_rule(&rule, &snap, &cr);
    assert_eq!(plan.actions.len(), 1);

    let (tx, err) = eng
        .apply_plan(
            &ApplyOptions {
                profile: "test".into(),
                role: "generic-server".into(),
                ..Default::default()
            },
            &snap,
            &[plan],
        )
        .unwrap();
    assert!(err.is_none());
    assert_eq!(tx.status, STATUS_COMPLETED);
    assert_eq!(tx.items.len(), 1);
    assert_eq!(tx.items[0].status, STATUS_PASS, "{}", tx.items[0].error);

    let mode = std::fs::metadata(&target).unwrap().permissions();
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(mode.mode() & 0o777, 0o600);
}

#[test]
fn restrictive_mode_never_widens() {
    let tmp = TempDir::new("fs-restrict");
    let target = tmp.join("shadow-like");
    std::fs::write(&target, b"root:x:0:0:root:/root:/bin/bash").unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o000)).unwrap();

    let eng = Engine::new(
        Arc::new(OsFs),
        Arc::new(ScriptRunner::new()),
        tmp.join("state"),
    );
    let rule = Rule {
        id: "CNAAX-TEST-FS-002".into(),
        name: "Restrict shadow-like file".into(),
        category: "filesystem".into(),
        severity: SEV_HIGH.into(),
        change_risk: RISK_LOW.into(),
        check: Step {
            handler: "file.permission".into(),
            params: params(&[
                ("compare", json!("restrictive")),
                ("path", json!(target)),
                ("mode", json!("0640")),
            ]),
        },
        remediation: Step {
            handler: "file.permission".into(),
            params: params(&[("path", json!(target)), ("mode", json!("0640"))]),
        },
        ..Default::default()
    };
    let snap = SystemSnapshot::default();

    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_PASS, "{}", cr.details);

    std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o666)).unwrap();
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_FAIL);

    let plan = eng.plan_rule(&rule, &snap, &cr);
    assert_eq!(plan.actions.len(), 1);
    assert!(plan.actions[0].restrict);

    let (tx, _) = eng
        .apply_plan(
            &ApplyOptions {
                profile: "test".into(),
                role: "generic-server".into(),
                ..Default::default()
            },
            &snap,
            &[plan],
        )
        .unwrap();
    assert_eq!(tx.status, STATUS_COMPLETED);
    assert_eq!(tx.items[0].status, STATUS_PASS, "{}", tx.items[0].error);
    assert_eq!(
        std::fs::metadata(&target).unwrap().permissions().mode() & 0o777,
        0o640
    );
}

#[test]
fn rollback_removes_created_files() {
    let tmp = TempDir::new("tx-rollback");
    let target = tmp.join("99-cnaax-test.conf");
    let eng = Engine::new(
        Arc::new(OsFs),
        Arc::new(ScriptRunner::new()),
        tmp.join("state"),
    );

    let rule = base_rule(
        "CNAAX-TEST-TX-001",
        "file.permission",
        params(&[("path", json!(tmp.join("always-pass.txt")))]),
    );
    std::fs::write(tmp.join("always-pass.txt"), b"x").unwrap();

    let item = PlanItem {
        rule: rule.clone(),
        check: CheckResult {
            rule_id: rule.id.clone(),
            status: STATUS_FAIL.into(),
            ..Default::default()
        },
        actions: vec![PlanAction {
            action_type: "file_write".into(),
            path: target.clone(),
            content: "# Managed by CNAAX\ntest = 1\n".into(),
            mode: "0644".into(),
            uid: -1,
            gid: -1,
            ..Default::default()
        }],
        ..Default::default()
    };
    let snap = SystemSnapshot::default();
    let (tx, err) = eng
        .apply_plan(
            &ApplyOptions {
                profile: "test".into(),
                role: "generic-server".into(),
                ..Default::default()
            },
            &snap,
            &[item],
        )
        .unwrap();
    assert!(err.is_none());
    assert!(std::path::Path::new(&target).exists());

    let (rolled, err) = eng.rollback(&tx.id).unwrap();
    assert!(err.is_none());
    assert_eq!(rolled.status, STATUS_ROLLBACK_COMPLETED);
    assert!(!std::path::Path::new(&target).exists());

    // Transaction JSON is written with two-space indent and no trailing newline.
    let tx_path = tmp.join(&format!("state/transactions/{}.json", tx.id));
    let bytes = std::fs::read(&tx_path).unwrap();
    assert!(!bytes.ends_with(b"\n"));
    let text = String::from_utf8(bytes).unwrap();
    assert!(text.contains("\n  \"id\":"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&tx_path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        let tx_dir = tmp.join(&format!("state/transactions/{}", tx.id));
        assert_eq!(
            std::fs::metadata(&tx_dir).unwrap().permissions().mode() & 0o777,
            0o700
        );
    }
}

#[test]
fn valid_role_table() {
    let cases = [
        ("generic-server", true),
        ("web-server", true),
        ("database-server", true),
        ("reverse-proxy", true),
        ("bastion", true),
        ("container-host", true),
        ("vpn-server", true),
        ("", false),
        ("webserver", false),
        ("prod-bastion", false),
        ("../../etc", false),
    ];
    for (role, want) in cases {
        assert_eq!(valid_role(role), want, "role {:?}", role);
    }
}

#[test]
fn evaluate_gates_order_and_semantics() {
    let fs = Arc::new(MemoryFs::new());
    let runner = Arc::new(ScriptRunner::new());
    let eng = engine_mem(&fs, runner, "/state");
    let snap = SystemSnapshot {
        os: OSInfo {
            id: "ubuntu".into(),
            id_like: "debian".into(),
            ..Default::default()
        },
        systemd: true,
        ssh: SSHInfo {
            server_installed: true,
            ..Default::default()
        },
        ..Default::default()
    };

    let mut rule = base_rule(
        "R",
        "file.permission",
        params(&[("path", json!("/missing"))]),
    );
    assert_eq!(eng.evaluate(&rule, &snap, "").status, STATUS_FAIL);

    rule.supported_platforms = vec!["fedora".into()];
    let cr = eng.evaluate(&rule, &snap, "web-server");
    assert_eq!(cr.status, STATUS_UNSUPPORTED);
    assert_eq!(cr.details, "Rule is not supported on this platform.");

    rule.supported_platforms = vec!["debian".into()];
    rule.role_constraints.allowed = vec!["web-server".into()];
    rule.role_constraints.excluded = vec!["web-server".into()];
    let cr = eng.evaluate(&rule, &snap, "web-server");
    assert_eq!(cr.status, STATUS_NOT_APPLICABLE);
    assert_eq!(
        cr.details,
        "Rule is not applicable to the selected server role."
    );

    rule.role_constraints.excluded = vec![];
    assert_eq!(eng.evaluate(&rule, &snap, "Web-Server").status, STATUS_FAIL);
    rule.role_constraints.allowed = vec![];
    rule.role_constraints.excluded = vec!["web-server".into()];
    assert_eq!(
        eng.evaluate(&rule, &snap, "web-server").status,
        STATUS_NOT_APPLICABLE
    );

    rule.role_constraints = RoleConstraints::default();
    rule.requires = vec!["openssh-server".into(), "systemd".into(), "unknown".into()];
    assert_eq!(
        eng.evaluate(&rule, &snap, "generic-server").status,
        STATUS_FAIL
    );
    let mut snap2 = snap.clone();
    snap2.systemd = false;
    let cr = eng.evaluate(&rule, &snap2, "generic-server");
    assert_eq!(cr.status, STATUS_NOT_APPLICABLE);
    assert_eq!(
        cr.details,
        "Rule requirements are not present on this system."
    );
    snap2.systemd = true;
    snap2.ssh.server_installed = false;
    assert_eq!(
        eng.evaluate(&rule, &snap2, "generic-server").status,
        STATUS_NOT_APPLICABLE
    );
}

#[test]
fn file_permission_branches() {
    let fs = Arc::new(MemoryFs::new());
    fs.add_file("/etc/thing", "x", 0o640);
    let runner = Arc::new(ScriptRunner::new());
    let eng = engine_mem(&fs, runner, "/state");
    let snap = SystemSnapshot::default();

    let rule = base_rule("R", "file.permission", params(&[]));
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_ERROR);
    assert_eq!(cr.error, "file.permission check requires path");

    let rule = base_rule(
        "R",
        "file.permission",
        params(&[("path", json!("/missing")), ("mode", json!("0600"))]),
    );
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_FAIL);
    assert_eq!(cr.current, "missing");
    assert_eq!(cr.expected, "present");
    assert_eq!(cr.details, "/missing does not exist or is inaccessible");

    let rule = base_rule(
        "R",
        "file.permission",
        params(&[
            ("path", json!("/etc/thing")),
            ("mode", json!("0640")),
            ("uid", json!(0)),
            ("gid", json!(0)),
        ]),
    );
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_PASS);
    assert_eq!(cr.current, "mode=0640 uid=0 gid=0");
    assert_eq!(cr.expected, "mode=0640 uid=0 gid=0");

    let rule = base_rule(
        "R",
        "file.permission",
        params(&[
            ("path", json!("/etc/thing")),
            ("mode", json!("0600")),
            ("uid", json!(1)),
            ("gid", json!(2)),
        ]),
    );
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_FAIL);
    assert_eq!(cr.expected, "mode=0600 uid=1 gid=2");
    assert_eq!(
        cr.details,
        "mode is 0640, expected 0600; uid is 0, expected 1; gid is 0, expected 2"
    );

    let rule = base_rule(
        "R",
        "file.permission",
        params(&[
            ("path", json!("/etc/thing")),
            ("mode", json!("0600")),
            ("compare", json!("restrictive")),
        ]),
    );
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_FAIL);
    assert_eq!(cr.expected, "mode<=0600");
    assert_eq!(
        cr.details,
        "mode is 0640, expected no more permissive than 0600"
    );

    let rule = base_rule(
        "R",
        "file.permission",
        params(&[("path", json!("/etc/thing")), ("compare", json!(""))]),
    );
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_ERROR);
    assert_eq!(
        cr.error,
        "invalid compare \"\", expected \"equals\" or \"restrictive\""
    );

    let rule = base_rule(
        "R",
        "file.permission",
        params(&[("path", json!("/etc/thing")), ("mode", json!("09"))]),
    );
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_ERROR);
    assert_eq!(cr.error, "invalid mode \"09\"");

    let rule = base_rule(
        "R",
        "file.permission",
        params(&[("path", json!("/etc/thing")), ("uid", json!(0))]),
    );
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_PASS);
    assert_eq!(cr.current, "mode=0640 uid=0 gid=0");
    assert_eq!(cr.expected, "uid=0");
}

#[test]
fn sshd_config_effective_parse_compare_and_lockout() {
    let fs = Arc::new(MemoryFs::new());
    fs.add_dir("/etc/ssh/sshd_config.d");
    fs.add_file(
        "/etc/ssh/sshd_config.d/10-first.conf",
        "# comment\nPasswordAuthentication   no extra\nOneToken\n",
        0o600,
    );
    fs.add_file(
        "/etc/ssh/sshd_config.d/20-second.conf",
        "passwordauthentication yes\nMaxAuthTries 4\n",
        0o600,
    );
    fs.add_file(
        "/etc/ssh/sshd_config",
        "PermitRootLogin maybe\nMaxAuthTries 9\n",
        0o600,
    );
    let runner = Arc::new(ScriptRunner::new());
    let eng = engine_mem(&fs, runner, "/state");
    let snap = SystemSnapshot {
        ssh: SSHInfo {
            server_installed: true,
            config_path: "/etc/ssh/sshd_config".into(),
            ..Default::default()
        },
        ..Default::default()
    };

    let rule = base_rule("R", "sshd.config", params(&[]));
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_ERROR);
    assert_eq!(cr.error, "sshd.config check requires key and expected");

    // First file wins; keys are case-insensitive; values join remaining fields.
    let rule = base_rule(
        "R",
        "sshd.config",
        params(&[
            ("key", json!("PasswordAuthentication")),
            ("expected", json!("no extra")),
        ]),
    );
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_PASS);
    assert_eq!(cr.current, "PasswordAuthentication=no extra");
    assert_eq!(cr.expected, "PasswordAuthentication=no extra");

    // Main config used only when drop-ins don't define key.
    let rule = base_rule(
        "R",
        "sshd.config",
        params(&[
            ("key", json!("PermitRootLogin")),
            ("expected", json!("maybe")),
        ]),
    );
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_PASS);

    // Defaults table.
    let rule = base_rule(
        "R",
        "sshd.config",
        params(&[("key", json!("X11Forwarding")), ("expected", json!("yes"))]),
    );
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_PASS);
    assert_eq!(cr.current, "X11Forwarding=yes");

    // Numeric comparisons and fallback to equals.
    let rule = base_rule(
        "R",
        "sshd.config",
        params(&[
            ("key", json!("MaxAuthTries")),
            ("expected", json!("4")),
            ("compare", json!("lte")),
        ]),
    );
    assert_eq!(
        eng.evaluate(&rule, &snap, "generic-server").status,
        STATUS_PASS
    );
    let rule = base_rule(
        "R",
        "sshd.config",
        params(&[
            ("key", json!("MaxAuthTries")),
            ("expected", json!("3")),
            ("compare", json!("LTE")),
        ]),
    );
    assert_eq!(
        eng.evaluate(&rule, &snap, "generic-server").status,
        STATUS_FAIL
    );
    let rule = base_rule(
        "R",
        "sshd.config",
        params(&[
            ("key", json!("MaxAuthTries")),
            ("expected", json!("4")),
            ("compare", json!("gte")),
        ]),
    );
    assert_eq!(
        eng.evaluate(&rule, &snap, "generic-server").status,
        STATUS_PASS
    );
    let rule = base_rule(
        "R",
        "sshd.config",
        params(&[
            ("key", json!("PermitRootLogin")),
            ("expected", json!("MAYBE")),
            ("compare", json!("other")),
        ]),
    );
    assert_eq!(
        eng.evaluate(&rule, &snap, "generic-server").status,
        STATUS_PASS
    );

    // Lockout risk: relevant key + non-root user with missing home -> MEDIUM.
    let old_sudo = std::env::var_os("SUDO_USER");
    let old_user = std::env::var_os("USER");
    std::env::set_var("SUDO_USER", "alice");
    std::env::set_var("USER", "alice");
    let mut snap2 = snap.clone();
    snap2.users = vec![];
    let rule = base_rule(
        "R",
        "sshd.config",
        params(&[
            ("key", json!("PasswordAuthentication")),
            ("expected", json!("no")),
        ]),
    );
    let cr = eng.evaluate(&rule, &snap2, "generic-server");
    assert_eq!(cr.status, STATUS_FAIL);
    assert_eq!(cr.lockout_risk, RISK_MEDIUM);
    assert!(cr.confirmation_required);
    assert_eq!(
        cr.details,
        "cannot determine home directory for administrative user alice"
    );

    // Missing authorized_keys -> HIGH.
    snap2.users = vec![UserInfo {
        username: "alice".into(),
        home: "/home/alice".into(),
        ..Default::default()
    }];
    fs.add_dir("/home/alice/.ssh");
    let cr = eng.evaluate(&rule, &snap2, "generic-server");
    assert_eq!(cr.lockout_risk, RISK_HIGH);
    assert!(cr.confirmation_required);
    assert_eq!(
        cr.details,
        "no non-empty authorized_keys file found for administrative user alice"
    );

    // Non-empty authorized_keys -> LOW, no mutation even if check fails.
    fs.add_file(
        "/home/alice/.ssh/authorized_keys",
        "ssh-ed25519 AAAA",
        0o600,
    );
    let cr = eng.evaluate(&rule, &snap2, "generic-server");
    assert_eq!(cr.lockout_risk, "");
    assert!(!cr.confirmation_required);
    assert_eq!(cr.details, "");

    // Empty authorized_keys -> HIGH.
    fs.add_file("/home/alice/.ssh/authorized_keys", "", 0o600);
    let cr = eng.evaluate(&rule, &snap2, "generic-server");
    assert_eq!(cr.lockout_risk, RISK_HIGH);

    // Irrelevant key does not assess lockout.
    let rule = base_rule(
        "R",
        "sshd.config",
        params(&[("key", json!("MaxAuthTries")), ("expected", json!("99"))]),
    );
    let cr = eng.evaluate(&rule, &snap2, "generic-server");
    assert_eq!(cr.lockout_risk, "");
    assert!(!cr.confirmation_required);

    // root user is always LOW.
    std::env::set_var("SUDO_USER", "root");
    let rule = base_rule(
        "R",
        "sshd.config",
        params(&[("key", json!("AllowUsers")), ("expected", json!("bob"))]),
    );
    let cr = eng.evaluate(&rule, &snap2, "generic-server");
    assert_eq!(cr.lockout_risk, "");
    assert!(!cr.confirmation_required);

    match old_sudo {
        Some(v) => std::env::set_var("SUDO_USER", v),
        None => std::env::remove_var("SUDO_USER"),
    }
    match old_user {
        Some(v) => std::env::set_var("USER", v),
        None => std::env::remove_var("USER"),
    }
}

#[test]
fn sysctl_value_branches() {
    let fs = Arc::new(MemoryFs::new());
    fs.add_file("/proc/sys/net/ipv4/ip_forward", "1\n", 0o644);
    let runner = Arc::new(
        ScriptRunner::new()
            .ok("sysctl -n net.core.somaxconn", "4096\n")
            .ok("sysctl -n kernel.unknown", "7"),
    );
    let eng = engine_mem(&fs, runner.clone(), "/state");
    let snap = SystemSnapshot::default();

    let rule = base_rule("R", "sysctl.value", params(&[]));
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_ERROR);
    assert_eq!(cr.error, "sysctl.value check requires key and expected");

    let rule = base_rule(
        "R",
        "sysctl.value",
        params(&[
            ("key", json!("net.ipv4.ip_forward")),
            ("expected", json!("1")),
        ]),
    );
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_PASS);
    assert_eq!(cr.current, "net.ipv4.ip_forward=1");
    assert_eq!(cr.expected, "net.ipv4.ip_forward=1");

    let rule = base_rule(
        "R",
        "sysctl.value",
        params(&[
            ("key", json!("net.ipv4.ip_forward")),
            ("expected", json!("0")),
        ]),
    );
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_FAIL);

    let rule = base_rule(
        "R",
        "sysctl.value",
        params(&[
            ("key", json!("net.core.somaxconn")),
            ("expected", json!("4096")),
        ]),
    );
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_PASS);
    assert!(runner
        .calls()
        .iter()
        .any(|c| c == "sysctl -n net.core.somaxconn"));

    let existing = runner.clone();
    let missing_runner = Arc::new(ScriptRunner::new());
    let eng2 = engine_mem(&fs, missing_runner, "/state");
    let rule = base_rule(
        "R",
        "sysctl.value",
        params(&[("key", json!("vm.swappiness")), ("expected", json!("1"))]),
    );
    let cr = eng2.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_UNSUPPORTED);
    assert_eq!(cr.error, "sysctl key vm.swappiness is not available");
    let _ = existing;
}

#[test]
fn uid0_service_firewall_and_systemd_checks() {
    let fs = Arc::new(MemoryFs::new());
    let runner = Arc::new(
        ScriptRunner::new()
            .code("systemctl is-active sshd", 0)
            .code("systemctl is-active nope", 3)
            .code("systemctl is-active weird", 1)
            .code(
                "systemctl list-units --state=failed --no-legend --no-pager",
                0,
            ),
    );
    let eng = engine_mem(&fs, runner, "/state");
    let snap = SystemSnapshot::default();

    let rule = base_rule("R", "users.uid0", params(&[]));
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_UNSUPPORTED);
    assert_eq!(cr.error, "cannot read /etc/passwd");

    fs.add_file(
        "/etc/passwd",
        "# comment\nroot:x:0:0:root:/root:/bin/bash\nbad\nalice:x:0:0:a:/home/a:/bin/sh\nguest:x:abc:0:g:/h:/s\ninvalid\n",
        0o644,
    );
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_FAIL);
    assert_eq!(cr.current, "uid0_accounts=2 (root,alice)");
    assert_eq!(cr.expected, "uid0_accounts=1 (root)");

    fs.add_file("/etc/passwd", "root:x:0:0:root:/root:/bin/bash\n", 0o644);
    assert_eq!(
        eng.evaluate(&rule, &snap, "generic-server").status,
        STATUS_PASS
    );
    fs.add_file("/etc/passwd", "admin:x:0:0:admin:/root:/bin/bash\n", 0o644);
    assert_eq!(
        eng.evaluate(&rule, &snap, "generic-server").status,
        STATUS_FAIL
    );

    let rule = base_rule("R", "service.active", params(&[]));
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_ERROR);
    assert_eq!(cr.error, "service.active check requires name");

    for (name, status, current, err) in [
        ("sshd", STATUS_PASS, "sshd is active", ""),
        ("nope", STATUS_FAIL, "nope is not active", ""),
        (
            "weird",
            STATUS_UNSUPPORTED,
            "",
            "cannot determine service state for weird",
        ),
    ] {
        let rule = base_rule("R", "service.active", params(&[("name", json!(name))]));
        let cr = eng.evaluate(&rule, &snap, "generic-server");
        assert_eq!(cr.status, status);
        assert_eq!(cr.current, current);
        assert_eq!(cr.error, err);
    }

    let rule = base_rule("R", "firewall.backend", params(&[]));
    let mut fw_snap = snap.clone();
    fw_snap.firewall = FirewallInfo {
        backend: "nftables".into(),
        state: "active".into(),
        ..Default::default()
    };
    let cr = eng.evaluate(&rule, &fw_snap, "generic-server");
    assert_eq!(cr.status, STATUS_PASS);
    assert_eq!(cr.current, "backend=nftables state=active");
    assert_eq!(cr.expected, "an active firewall backend");
    fw_snap.firewall.state = "available".into();
    assert_eq!(
        eng.evaluate(&rule, &fw_snap, "generic-server").status,
        STATUS_FAIL
    );

    let rule = base_rule("R", "systemd.failed", params(&[]));
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_PASS);
    assert_eq!(cr.current, "no failed systemd units");

    let runner2 = Arc::new(ScriptRunner::new().ok(
        "systemctl list-units --state=failed --no-legend --no-pager",
        "  unit failed\n\n",
    ));
    let eng2 = engine_mem(&fs, runner2, "/state");
    let cr = eng2.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_FAIL);
    assert_eq!(cr.current, "failed units present");
    assert_eq!(cr.details, "unit failed");

    let runner3 = Arc::new(ScriptRunner::new().code(
        "systemctl list-units --state=failed --no-legend --no-pager",
        1,
    ));
    let eng3 = engine_mem(&fs, runner3, "/state");
    let cr = eng3.evaluate(&rule, &snap, "generic-server");
    assert_eq!(cr.status, STATUS_UNSUPPORTED);
    assert_eq!(cr.error, "systemd failed-unit query unavailable");
}

#[test]
fn planning_branches_and_confirmation() {
    let fs = Arc::new(MemoryFs::new());
    fs.add_file("/etc/file", "x", 0o644);
    fs.add_dir("/etc/ssh/sshd_config.d");
    fs.add_file(
        "/etc/ssh/sshd_config",
        "#Include /etc/ssh/sshd_config.d\nInclude /etc/ssh/sshd_config.d/*.conf\n",
        0o600,
    );
    let runner = Arc::new(ScriptRunner::new());
    let eng = engine_mem(&fs, runner, "/state");
    let snap = SystemSnapshot::default();

    // Non-FAIL status: no actions, backup required, rollback unavailable.
    let rule = file_rule("R", "/etc/file", "0600", None);
    let cr = CheckResult {
        rule_id: "R".into(),
        status: STATUS_PASS.into(),
        confirmation_required: false,
        ..Default::default()
    };
    let item = eng.plan_rule(&rule, &snap, &cr);
    assert!(item.actions.is_empty());
    assert!(item.backup_required);
    assert!(!item.rollback_available);
    assert!(!item.confirmation_required);

    // file.permission action defaults and restrict.
    let rule = Rule {
        check: Step {
            handler: "file.permission".into(),
            params: params(&[
                ("path", json!("/etc/file")),
                ("mode", json!("0640")),
                ("compare", json!("restrictive")),
            ]),
        },
        remediation: Step {
            handler: "file.permission".into(),
            params: params(&[("path", json!("/etc/file"))]),
        },
        ..base_rule("R", "file.permission", None)
    };
    let cr = CheckResult {
        status: STATUS_FAIL.into(),
        ..Default::default()
    };
    let item = eng.plan_rule(&rule, &snap, &cr);
    assert_eq!(item.actions.len(), 1);
    assert_eq!(item.actions[0].action_type, "file_permission");
    assert_eq!(item.actions[0].path, "/etc/file");
    assert_eq!(item.actions[0].mode, "0640");
    assert_eq!(item.actions[0].uid, -1);
    assert_eq!(item.actions[0].gid, -1);
    assert!(item.actions[0].restrict);
    assert_eq!(item.affected_files, vec!["/etc/file"]);
    assert!(item.rollback_available);

    // Missing path and nonexistent path warnings.
    let rule = base_rule(
        "R",
        "file.permission",
        params(&[("path", json!("/etc/missing"))]),
    );
    let rule = Rule {
        remediation: Step {
            handler: "file.permission".into(),
            params: None,
        },
        ..rule
    };
    let item = eng.plan_rule(&rule, &snap, &cr);
    assert_eq!(
        item.warnings,
        vec!["/etc/missing does not exist; permission remediation skipped"]
    );

    let rule = Rule {
        check: Step {
            handler: "file.permission".into(),
            params: Some(BTreeMap::new()),
        },
        remediation: Step {
            handler: "file.permission".into(),
            params: Some(BTreeMap::new()),
        },
        ..base_rule("R", "file.permission", None)
    };
    let item = eng.plan_rule(&rule, &snap, &cr);
    assert_eq!(
        item.warnings,
        vec!["file.permission remediation requires path"]
    );

    // sshd.config plan: include support, confirmation always, lockout warning.
    let rule = base_rule(
        "R",
        "sshd.config",
        params(&[
            ("key", json!("PasswordAuthentication")),
            ("expected", json!("no")),
        ]),
    );
    let rule = Rule {
        remediation: Step {
            handler: "sshd.config".into(),
            params: None,
        },
        ..rule
    };
    let cr = CheckResult {
        status: STATUS_FAIL.into(),
        lockout_risk: RISK_HIGH.into(),
        ..Default::default()
    };
    let item = eng.plan_rule(&rule, &snap, &cr);
    assert_eq!(item.actions.len(), 1);
    assert_eq!(item.actions[0].action_type, "sshd_config");
    assert_eq!(item.actions[0].path, "/etc/ssh/sshd_config.d/00-cnaax.conf");
    assert_eq!(item.actions[0].key, "PasswordAuthentication");
    assert_eq!(item.actions[0].value, "no");
    assert_eq!(item.actions[0].uid, 0);
    assert_eq!(item.actions[0].gid, 0);
    assert_eq!(
        item.affected_files,
        vec!["/etc/ssh/sshd_config.d/00-cnaax.conf"]
    );
    assert_eq!(item.affected_services, vec!["sshd"]);
    assert!(item.rollback_available);
    assert!(item.confirmation_required);
    assert_eq!(
        item.warnings,
        vec!["This SSH change may cause administrative lockout."]
    );

    // Lockout LOW -> no warning but confirmation still required.
    let cr_low = CheckResult {
        status: STATUS_FAIL.into(),
        lockout_risk: RISK_LOW.into(),
        ..Default::default()
    };
    let item = eng.plan_rule(&rule, &snap, &cr_low);
    assert!(item.warnings.is_empty());
    assert!(item.confirmation_required);

    // Missing sshd key/value warning.
    let rule_bad = base_rule("R", "sshd.config", params(&[]));
    let rule_bad = Rule {
        remediation: Step {
            handler: "sshd.config".into(),
            params: None,
        },
        ..rule_bad
    };
    let item = eng.plan_rule(&rule_bad, &snap, &cr);
    assert_eq!(
        item.warnings,
        vec!["sshd.config remediation requires key and value"]
    );
    assert!(item.actions.is_empty());

    // Drop-in unsupported when main config does not include directory.
    fs.add_file(
        "/etc/ssh/sshd_config",
        "# Include /etc/ssh/sshd_config.d\n",
        0o600,
    );
    let item = eng.plan_rule(&rule, &snap, &cr_low);
    assert_eq!(
        item.warnings,
        vec!["SSH main configuration does not include /etc/ssh/sshd_config.d"]
    );
    fs.remove_node_for_test("/etc/ssh/sshd_config");
    let item = eng.plan_rule(&rule, &snap, &cr_low);
    assert_eq!(
        item.warnings,
        vec!["cannot read /etc/ssh/sshd_config to verify SSH drop-in support (run as root)"]
    );

    // sysctl plan and sanitized path.
    let rule = base_rule(
        "R",
        "sysctl.value",
        params(&[
            ("key", json!("net.ipv4.ip_forward")),
            ("expected", json!("0")),
        ]),
    );
    let rule = Rule {
        remediation: Step {
            handler: "sysctl.value".into(),
            params: None,
        },
        ..rule
    };
    let item = eng.plan_rule(&rule, &snap, &cr_low);
    assert_eq!(item.actions.len(), 1);
    assert_eq!(item.actions[0].action_type, "sysctl");
    assert_eq!(
        item.actions[0].path,
        "/etc/sysctl.d/99-cnaax-net-ipv4-ip_forward.conf"
    );
    assert_eq!(item.actions[0].key, "net.ipv4.ip_forward");
    assert_eq!(item.actions[0].value, "0");
    assert_eq!(
        item.affected_files,
        vec!["/etc/sysctl.d/99-cnaax-net-ipv4-ip_forward.conf"]
    );
    assert!(item.rollback_available);
    // change_risk LOW, lockout LOW -> confirmation remains false.
    assert!(!item.confirmation_required);

    let rule_bad = base_rule("R", "sysctl.value", params(&[]));
    let rule_bad = Rule {
        remediation: Step {
            handler: "sysctl.value".into(),
            params: None,
        },
        ..rule_bad
    };
    let item = eng.plan_rule(&rule_bad, &snap, &cr_low);
    assert_eq!(
        item.warnings,
        vec!["sysctl.value remediation requires key and value"]
    );

    // Empty handler / unknown handler warnings.
    let rule = base_rule("R", "file.permission", params(&[]));
    let item = eng.plan_rule(&rule, &snap, &cr_low);
    assert_eq!(
        item.warnings,
        vec!["No remediation is defined for this rule."]
    );

    let rule = Rule {
        remediation: Step {
            handler: "bogus.handler".into(),
            params: None,
        },
        ..base_rule("R", "file.permission", params(&[]))
    };
    let item = eng.plan_rule(&rule, &snap, &cr_low);
    assert_eq!(
        item.warnings,
        vec!["Remediation handler \"bogus.handler\" is not implemented in CNAAX 1.3.5."]
    );

    // Post-switch confirmation: lockout or change risk forces true.
    let rule = Rule {
        change_risk: RISK_MEDIUM.into(),
        remediation: Step {
            handler: "sysctl.value".into(),
            params: params(&[("key", json!("a.b")), ("value", json!("1"))]),
        },
        ..base_rule("R", "sysctl.value", params(&[]))
    };
    let item = eng.plan_rule(&rule, &snap, &cr_low);
    assert!(item.confirmation_required);

    let cr_med = CheckResult {
        status: STATUS_FAIL.into(),
        lockout_risk: RISK_MEDIUM.into(),
        ..Default::default()
    };
    let rule = Rule {
        remediation: Step {
            handler: "sysctl.value".into(),
            params: params(&[("key", json!("a.b")), ("value", json!("1"))]),
        },
        ..base_rule("R", "sysctl.value", params(&[]))
    };
    assert!(eng.plan_rule(&rule, &snap, &cr_med).confirmation_required);

    // Rule requires_confirmation propagates even for passing checks.
    let rule = Rule {
        requires_confirmation: true,
        ..base_rule("R", "file.permission", params(&[]))
    };
    let item = eng.plan_rule(
        &rule,
        &snap,
        &CheckResult {
            status: STATUS_PASS.into(),
            ..Default::default()
        },
    );
    assert!(item.confirmation_required);
}

#[test]
fn apply_plan_dry_run_no_state_and_actionless_items() {
    let fs = Arc::new(MemoryFs::new());
    let runner = Arc::new(ScriptRunner::new());
    let eng = engine_mem(&fs, runner, "/state");
    let snap = SystemSnapshot::default();

    let item = PlanItem {
        rule: base_rule("R", "file.permission", params(&[])),
        check: CheckResult {
            status: STATUS_FAIL.into(),
            ..Default::default()
        },
        actions: vec![PlanAction {
            action_type: "file_write".into(),
            path: "/new".into(),
            content: "x".into(),
            mode: "0644".into(),
            uid: -1,
            gid: -1,
            ..Default::default()
        }],
        ..Default::default()
    };
    let (tx, err) = eng
        .apply_plan(
            &ApplyOptions {
                profile: "p".into(),
                role: "r".into(),
                dry_run: true,
                ..Default::default()
            },
            &snap,
            std::slice::from_ref(&item),
        )
        .unwrap();
    assert!(err.is_none());
    assert_eq!(tx.status, STATUS_COMPLETED);
    assert_eq!(tx.items.len(), 1);
    assert_eq!(tx.items[0].status, STATUS_SKIPPED);
    assert_eq!(tx.items[0].error, "dry-run only; no changes made");
    assert!(!fs.exists("/new").unwrap());
    assert!(!fs.exists("/state").unwrap());

    let no_actions = PlanItem {
        rule: base_rule("R2", "file.permission", params(&[])),
        check: CheckResult {
            status: STATUS_FAIL.into(),
            ..Default::default()
        },
        actions: vec![],
        ..Default::default()
    };
    let (tx, _) = eng
        .apply_plan(
            &ApplyOptions {
                profile: "p".into(),
                role: "r".into(),
                ..Default::default()
            },
            &snap,
            &[no_actions],
        )
        .unwrap();
    assert_eq!(tx.status, STATUS_COMPLETED);
    assert_eq!(tx.items[0].status, STATUS_UNSUPPORTED);
    assert_eq!(tx.items[0].error, "no remediation actions available");
}

#[test]
fn apply_failure_and_verification_failure_rollback_semantics() {
    let fs = Arc::new(MemoryFs::new());
    let runner = Arc::new(ScriptRunner::new());
    let eng = engine_mem(&fs, runner, "/state");
    let snap = SystemSnapshot::default();

    // Apply failure on a missing path (tracked as created) rolls back cleanly.
    let item = PlanItem {
        rule: base_rule("R", "file.permission", params(&[])),
        check: CheckResult {
            status: STATUS_FAIL.into(),
            ..Default::default()
        },
        actions: vec![PlanAction {
            action_type: "file_permission".into(),
            path: "/missing".into(),
            mode: "0600".into(),
            uid: -1,
            gid: -1,
            ..Default::default()
        }],
        ..Default::default()
    };
    let (tx, _) = eng
        .apply_plan(
            &ApplyOptions {
                profile: "p".into(),
                role: "r".into(),
                ..Default::default()
            },
            &snap,
            &[item],
        )
        .unwrap();
    assert_eq!(
        tx.status, STATUS_COMPLETED,
        "ROLLBACK_COMPLETED does not stop ApplyPlan"
    );
    assert_eq!(tx.items[0].status, STATUS_ROLLBACK_COMPLETED);
    assert_eq!(
        tx.items[0].error,
        "apply failed: /missing does not exist; cannot fix permissions; rollback completed"
    );

    // Verification failure rolls back created file and leaves tx COMPLETED.
    let check = file_rule("VERIFY-RULE", "/verify-target", "0600", None);
    let item = PlanItem {
        rule: check,
        check: CheckResult {
            status: STATUS_FAIL.into(),
            ..Default::default()
        },
        actions: vec![PlanAction {
            action_type: "file_write".into(),
            path: "/verify-target".into(),
            content: "hello".into(),
            mode: "0644".into(),
            uid: -1,
            gid: -1,
            ..Default::default()
        }],
        ..Default::default()
    };
    let (tx, _) = eng
        .apply_plan(
            &ApplyOptions {
                profile: "p".into(),
                role: "r".into(),
                ..Default::default()
            },
            &snap,
            &[item],
        )
        .unwrap();
    assert_eq!(tx.status, STATUS_COMPLETED);
    assert_eq!(tx.items[0].status, STATUS_ROLLBACK_COMPLETED);
    assert_eq!(tx.items[0].verify_status, STATUS_FAIL);
    assert_eq!(tx.items[0].error, "verification failed; rollback completed");
    assert!(!fs.exists("/verify-target").unwrap());

    // Backup failure -> ERROR item, FAILED tx, no actions performed.
    fs.add_dir("/dirpath");
    let item = PlanItem {
        rule: base_rule("BACKUP-FAIL", "file.permission", params(&[])),
        check: CheckResult {
            status: STATUS_FAIL.into(),
            ..Default::default()
        },
        actions: vec![PlanAction {
            action_type: "file_write".into(),
            path: "/dirpath".into(),
            content: "x".into(),
            mode: "0644".into(),
            uid: -1,
            gid: -1,
            ..Default::default()
        }],
        ..Default::default()
    };
    let (tx, _) = eng
        .apply_plan(
            &ApplyOptions {
                profile: "p".into(),
                role: "r".into(),
                ..Default::default()
            },
            &snap,
            &[item],
        )
        .unwrap();
    assert_eq!(tx.status, STATUS_FAILED);
    assert_eq!(tx.items[0].status, STATUS_ERROR);
    assert!(
        tx.items[0].error.starts_with("backup failed for /dirpath:"),
        "{}",
        tx.items[0].error
    );
    assert!(fs.exists("/dirpath").unwrap());
}

#[test]
fn apply_ssh_and_sysctl_actions_with_runners() {
    let fs = Arc::new(MemoryFs::new());
    fs.add_dir("/etc/ssh/sshd_config.d");
    fs.add_file(
        "/etc/ssh/sshd_config",
        "Include /etc/ssh/sshd_config.d/*.conf\n",
        0o600,
    );
    fs.add_file("/usr/sbin/sshd", "", 0o755);
    let rule = base_rule(
        "SSH-RULE",
        "sshd.config",
        params(&[
            ("key", json!("PasswordAuthentication")),
            ("expected", json!("no")),
            ("compare", json!("equals")),
        ]),
    );
    let rule = Rule {
        remediation: Step {
            handler: "sshd.config".into(),
            params: params(&[
                ("key", json!("PasswordAuthentication")),
                ("value", json!("no")),
            ]),
        },
        ..rule
    };
    let item = PlanItem {
        rule: rule.clone(),
        check: CheckResult {
            status: STATUS_FAIL.into(),
            ..Default::default()
        },
        actions: vec![PlanAction {
            action_type: "sshd_config".into(),
            path: "/etc/ssh/sshd_config.d/00-cnaax.conf".into(),
            key: "PasswordAuthentication".into(),
            value: "no".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let runner = Arc::new(
        ScriptRunner::new()
            .code("/usr/sbin/sshd -t", 0)
            .code("systemctl reload ssh", 0),
    );
    let eng = engine_mem(&fs, runner.clone(), "/state");
    let (tx, err) = eng
        .apply_plan(
            &ApplyOptions {
                profile: "p".into(),
                role: "r".into(),
                ..Default::default()
            },
            &SystemSnapshot::default(),
            std::slice::from_ref(&item),
        )
        .unwrap();
    assert!(err.is_none());
    assert_eq!(tx.items[0].status, STATUS_PASS, "{}", tx.items[0].error);
    let content = String::from_utf8(
        fs.file_data("/etc/ssh/sshd_config.d/00-cnaax.conf")
            .unwrap(),
    )
    .unwrap();
    assert_eq!(content, "# Managed by CNAAX\nPasswordAuthentication no\n");
    assert_eq!(
        fs.file_mode("/etc/ssh/sshd_config.d/00-cnaax.conf"),
        Some(0o600)
    );
    let calls = runner.calls();
    assert!(calls.contains(&"/usr/sbin/sshd -t".to_string()));
    assert!(calls.contains(&"systemctl reload ssh".to_string()));
    // Rollback removes created ssh drop-in and reloads ssh service again.
    let (rolled, err) = eng.rollback(&tx.id).unwrap();
    assert!(err.is_none());
    assert_eq!(rolled.status, STATUS_ROLLBACK_COMPLETED);
    assert!(!fs.exists("/etc/ssh/sshd_config.d/00-cnaax.conf").unwrap());

    // Existing ssh drop-in is updated preserving lines and replacing key line.
    fs.add_file(
        "/etc/ssh/sshd_config.d/00-cnaax.conf",
        "# keep\npasswordauthentication yes extra\nOther value\n",
        0o600,
    );
    let item2 = PlanItem {
        rule: rule.clone(),
        check: CheckResult {
            status: STATUS_FAIL.into(),
            ..Default::default()
        },
        actions: vec![PlanAction {
            action_type: "sshd_config".into(),
            path: "/etc/ssh/sshd_config.d/00-cnaax.conf".into(),
            key: "PasswordAuthentication".into(),
            value: "no".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let runner2 = Arc::new(
        ScriptRunner::new()
            .code("/usr/sbin/sshd -t", 1)
            .code("systemctl reload sshd", 0)
            .code("systemctl reload ssh", 1),
    );
    let eng2 = engine_mem(&fs, runner2.clone(), "/state");
    let (tx2, _) = eng2
        .apply_plan(
            &ApplyOptions {
                profile: "p".into(),
                role: "r".into(),
                ..Default::default()
            },
            &SystemSnapshot::default(),
            &[item2],
        )
        .unwrap();
    // Validation fails -> action error -> item rollback restores original file.
    assert_eq!(tx2.items[0].status, STATUS_ROLLBACK_COMPLETED);
    assert_eq!(
        String::from_utf8(
            fs.file_data("/etc/ssh/sshd_config.d/00-cnaax.conf")
                .unwrap()
        )
        .unwrap(),
        "# keep\npasswordauthentication yes extra\nOther value\n"
    );

    // Sysctl apply success and fallback to -w.
    let rule_sys = base_rule(
        "SYS-RULE",
        "sysctl.value",
        params(&[
            ("key", json!("net.ipv4.ip_forward")),
            ("expected", json!("0")),
        ]),
    );
    let item_sys = PlanItem {
        rule: rule_sys,
        check: CheckResult {
            status: STATUS_FAIL.into(),
            ..Default::default()
        },
        actions: vec![PlanAction {
            action_type: "sysctl".into(),
            path: "/etc/sysctl.d/99-cnaax-net-ipv4-ip_forward.conf".into(),
            key: "net.ipv4.ip_forward".into(),
            value: "0".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let runner3 = Arc::new(
        ScriptRunner::new()
            .code(
                "sysctl -p /etc/sysctl.d/99-cnaax-net-ipv4-ip_forward.conf",
                1,
            )
            .code("sysctl -w net.ipv4.ip_forward=0", 0),
    );
    let fs3 = Arc::new(MemoryFs::new());
    fs3.add_file("/proc/sys/net/ipv4/ip_forward", "0\n", 0o644);
    let eng3 = engine_mem(&fs3, runner3.clone(), "/state");
    let (tx3, _) = eng3
        .apply_plan(
            &ApplyOptions {
                profile: "p".into(),
                role: "r".into(),
                ..Default::default()
            },
            &SystemSnapshot::default(),
            &[item_sys],
        )
        .unwrap();
    assert_eq!(tx3.items[0].status, STATUS_PASS, "{}", tx3.items[0].error);
    assert_eq!(
        String::from_utf8(
            fs3.file_data("/etc/sysctl.d/99-cnaax-net-ipv4-ip_forward.conf")
                .unwrap()
        )
        .unwrap(),
        "# Managed by CNAAX\nnet.ipv4.ip_forward = 0\n"
    );
    assert_eq!(
        fs3.file_mode("/etc/sysctl.d/99-cnaax-net-ipv4-ip_forward.conf"),
        Some(0o644)
    );
    assert!(runner3
        .calls()
        .iter()
        .any(|c| c == "sysctl -w net.ipv4.ip_forward=0"));
}

#[test]
fn backups_listing_and_restore() {
    let tmp = TempDir::new("backups");
    let target = tmp.join("data.txt");
    std::fs::write(&target, b"hello").unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o644)).unwrap();
    }
    let state = tmp.join("state");
    let eng = Engine::new(Arc::new(OsFs), Arc::new(ScriptRunner::new()), state.clone());
    let rule = file_rule("R", &target, "0600", None);
    let snap = SystemSnapshot::default();
    let cr = eng.evaluate(&rule, &snap, "generic-server");
    let plan = eng.plan_rule(&rule, &snap, &cr);
    let (tx, _) = eng
        .apply_plan(
            &ApplyOptions {
                profile: "p".into(),
                role: "r".into(),
                ..Default::default()
            },
            &snap,
            &[plan],
        )
        .unwrap();
    assert_eq!(tx.status, STATUS_COMPLETED);
    assert_eq!(tx.backups.len(), 1);
    let b = &tx.backups[0];
    assert_eq!(b.original_path, target);
    assert_eq!(b.mode, "0644");
    assert_eq!(
        b.backup_path,
        format!(
            "{}/transactions/{}/backups/{}",
            state,
            tx.id,
            b.original_path.trim_start_matches('/').replace('/', "_")
        )
    );
    use sha2::Digest;
    let mut h = sha2::Sha256::new();
    h.update(b"hello");
    let sum = h
        .finalize()
        .iter()
        .map(|x| format!("{:02x}", x))
        .collect::<String>();
    assert_eq!(b.sha256, sum);
    assert_eq!(std::fs::read(&b.backup_path).unwrap(), b"hello");

    let (rolled, err) = eng.rollback(&tx.id).unwrap();
    assert!(err.is_none());
    assert_eq!(rolled.status, STATUS_ROLLBACK_COMPLETED);
    assert_eq!(std::fs::read(&target).unwrap(), b"hello");
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&target).unwrap().permissions().mode() & 0o777,
            0o644
        );
    }

    // List transactions skips corrupt/non-json/directories and sorts lexicographically.
    let tx_dir = std::path::Path::new(&state).join("transactions");
    std::fs::create_dir_all(tx_dir.join("dir.json")).unwrap();
    std::fs::write(tx_dir.join("corrupt.json"), b"{bad").unwrap();
    std::fs::write(tx_dir.join("ignored.txt"), b"{}").unwrap();
    let mut earlier = Transaction {
        id: "aaa-first".into(),
        status: STATUS_COMPLETED.into(),
        ..Default::default()
    };
    earlier.completed_at = earlier.started_at;
    std::fs::write(
        tx_dir.join("aaa-first.json"),
        cnaax::model::marshal_pretty_json(&earlier).unwrap(),
    )
    .unwrap();
    let list = eng.list_transactions().unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].id, tx.id);
    assert_eq!(list[1].id, "aaa-first");

    // Load missing and corrupt errors.
    assert!(eng.load_transaction("missing").is_err());

    // Missing transactions directory is an error.
    let tmp2 = TempDir::new("no-txdir");
    let eng2 = Engine::new(Arc::new(OsFs), Arc::new(ScriptRunner::new()), tmp2.str());
    assert!(eng2.list_transactions().is_err());
}

#[test]
fn save_transaction_escapes_html_and_handles_zero_time() {
    let tmp = TempDir::new("json-tx");
    let eng = Engine::new(Arc::new(OsFs), Arc::new(ScriptRunner::new()), tmp.str());
    let mut tx = Transaction {
        id: "tx-1".into(),
        profile: "<p>&".into(),
        status: STATUS_COMPLETED.into(),
        ..Default::default()
    };
    tx.started_at = zero_time();
    tx.completed_at = zero_time();
    let _ = &tx;
    let fs = cnaax::fsutil::OsFs;
    let dir = tmp.join("transactions");
    fs.mkdir_all(&dir, 0o700).unwrap();
    let data = marshal_pretty_json(&tx).unwrap();
    assert!(data.contains("\\u003cp\\u003e\\u0026"));
    assert!(data.contains("\"started_at\": \"0001-01-01T00:00:00Z\""));
    assert!(data.contains("\"completed_at\": \"0001-01-01T00:00:00Z\""));
    fs.atomic_write(
        &format!("{}/tx-1.json", dir),
        data.as_bytes(),
        0o600,
        -1,
        -1,
    )
    .unwrap();
    let loaded = eng.load_transaction("tx-1").unwrap();
    assert_eq!(loaded.profile, "<p>&");
    assert_eq!(loaded.started_at, zero_time());
}
