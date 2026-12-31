mod common;

use cnaax::app::{compute_score, filter_safe, valid_transaction_id, App, Config};
use cnaax::engine::Engine;
use cnaax::fsutil::OsFs;
use cnaax::model::*;
use cnaax::run::ExecRunner;
use common::TempDir;
use std::sync::Arc;

fn test_app() -> (App, TempDir) {
    let tmp = TempDir::new("app");
    let app = App {
        cfg: Config::default(),
        fs: Arc::new(OsFs),
        runner: Arc::new(ExecRunner::default()),
        engine: Engine::new(Arc::new(OsFs), Arc::new(ExecRunner::default()), tmp.str()),
    };
    (app, tmp)
}

#[test]
fn acquire_lock_audit() {
    let (a, tmp) = test_app();
    let path = a.acquire_lock().expect("acquireLock failed");
    assert!(std::path::Path::new(&path).exists());
    assert!(a.acquire_lock().is_err());
    let _ = std::fs::remove_file(&path);
    drop(tmp);
}

#[test]
fn acquire_lock_stale_recovery() {
    let (a, tmp) = test_app();
    let lock_path = format!("{}/cnaax.lock", a.engine.state_dir);
    std::fs::write(&lock_path, b"999999999\n").unwrap();
    let path = a.acquire_lock().expect("acquireLock should recover stale lock");
    let data = std::fs::read_to_string(&path).unwrap();
    assert!(
        data.contains(&std::process::id().to_string()),
        "expected lock file to contain current PID, got {:?}",
        data
    );
    let _ = std::fs::remove_file(&path);
    drop(tmp);
}

#[test]
fn valid_transaction_id_cases() {
    let cases: &[(&str, bool)] = &[
        ("20261023T120000Z-1234-ab12cd", true),
        ("CNAAX-1", true),
        ("", false),
        ("..", false),
        ("../etc", false),
        ("../../etc/shadow", false),
        ("a/b", false),
        ("a../b", false),
        ("a b", false),
        ("a\nb", false),
        ("a;b", false),
    ];
    for (id, want) in cases {
        assert_eq!(valid_transaction_id(id), *want, "id {:?}", id);
    }
}

#[test]
fn require_valid_role() {
    let (mut a, tmp) = test_app();
    // Invalid role is rejected before any rules directory is touched.
    a.cfg.role = "webserver".into();
    let err = a.compute_audit().unwrap_err();
    assert!(err.contains("webserver"), "err = {}", err);
    assert!(err.contains("unknown server role"), "err = {}", err);

    // Valid roles and the empty default must pass role validation and then
    // fail later on the missing rules directory.
    for role in ["generic-server", "Web-Server", ""] {
        a.cfg.role = role.into();
        let err = a.compute_audit().unwrap_err();
        assert!(
            !err.contains("unknown server role"),
            "role {:?} rejected: {}",
            role,
            err
        );
    }
    drop(tmp);
}

#[test]
fn filter_safe_conditions() {
    let mk = |risk: &str, lockout: &str, has_actions: bool| -> PlanItem {
        let mut item = PlanItem {
            rule: Rule {
                id: "R".into(),
                change_risk: risk.into(),
                ..Default::default()
            },
            check: CheckResult {
                rule_id: "R".into(),
                lockout_risk: lockout.into(),
                ..Default::default()
            },
            rollback_available: has_actions,
            ..Default::default()
        };
        if has_actions {
            item.actions.push(PlanAction {
                action_type: "file_permission".into(),
                ..Default::default()
            });
        }
        item
    };
    let mut items = vec![
        mk("LOW", "LOW", true),
        mk("MEDIUM", "LOW", true),
        mk("LOW", "HIGH", true),
        mk("LOW", "", true),
        mk("LOW", "LOW", false),
    ];
    // confirmation_required is also filtered out.
    let mut confirm = mk("LOW", "LOW", true);
    confirm.confirmation_required = true;
    items.push(confirm);
    let out = filter_safe(&items);
    assert_eq!(out.len(), 2, "only LOW/LOW rollbackable actions are safe");
    assert_eq!(out[0].check.lockout_risk, "LOW");
}

#[test]
fn compute_score_boundaries() {
    let res = |status: &str, severity: &str| CheckResult {
        status: status.into(),
        severity: severity.into(),
        ..Default::default()
    };
    assert_eq!(compute_score(&[]), 100);
    assert_eq!(compute_score(&[res(STATUS_PASS, SEV_CRITICAL)]), 100);
    assert_eq!(compute_score(&[res(STATUS_FAIL, SEV_CRITICAL)]), 75);
    assert_eq!(compute_score(&[res(STATUS_WARN, SEV_MEDIUM)]), 98); // 5/2 = 2
    assert_eq!(compute_score(&[res(STATUS_WARN, SEV_INFO)]), 100);
    assert_eq!(compute_score(&[res(STATUS_FAIL, "UNKNOWN")]), 100);
    let many: Vec<CheckResult> = (0..10).map(|_| res(STATUS_FAIL, SEV_CRITICAL)).collect();
    assert_eq!(compute_score(&many), 0);
}

fn app_with_dirs(rules_dir: &str, profiles_dir: &str, tmp: &TempDir) -> App {
    App {
        cfg: Config {
            rules_dir: rules_dir.to_string(),
            profiles_dir: profiles_dir.to_string(),
            ..Default::default()
        },
        fs: Arc::new(OsFs),
        runner: Arc::new(ExecRunner::default()),
        engine: Engine::new(Arc::new(OsFs), Arc::new(ExecRunner::default()), tmp.join("state")),
    }
}

#[test]
fn load_rules_validation_and_duplicate_checks() {
    let tmp = TempDir::new("app-rules");
    let rules = tmp.join("rules");
    let profiles = tmp.join("profiles");
    std::fs::create_dir_all(&rules).unwrap();
    std::fs::create_dir_all(&profiles).unwrap();
    let app = app_with_dirs(&rules, &profiles, &tmp);

    // Lowercase severity/risk are normalized by the loader before Validate.
    std::fs::write(
        rules.clone() + "/a.yaml",
        "id: R1\nname: n\ncategory: c\nseverity: low\nchange_risk: low\ncheck:\n  handler: users.uid0\nremediation:\n  handler: '   '\n",
    )
    .unwrap();
    let loaded = app.load_rules().unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].severity, "LOW");

    // Duplicate IDs are rejected after validation.
    std::fs::write(
        rules.clone() + "/b.yaml",
        "id: R1\nname: n\ncategory: c\nseverity: LOW\nchange_risk: LOW\ncheck:\n  handler: users.uid0\n",
    )
    .unwrap();
    let err = app.load_rules().unwrap_err();
    assert_eq!(err, "duplicate rule ID \"R1\"");

    // Unknown check handler.
    std::fs::remove_file(rules.clone() + "/b.yaml").unwrap();
    std::fs::write(
        rules.clone() + "/b.yaml",
        "id: R2\nname: n\ncategory: c\nseverity: LOW\nchange_risk: LOW\ncheck:\n  handler: nope.handler\n",
    )
    .unwrap();
    let err = app.load_rules().unwrap_err();
    assert!(err.contains("uses unknown check handler \"nope.handler\""), "err = {}", err);

    // Unknown non-empty remediation handler; whitespace is ignored.
    std::fs::write(
        rules.clone() + "/b.yaml",
        "id: R2\nname: n\ncategory: c\nseverity: LOW\nchange_risk: LOW\ncheck:\n  handler: users.uid0\nremediation:\n  handler: nope.remed\n",
    )
    .unwrap();
    let err = app.load_rules().unwrap_err();
    assert!(err.contains("uses unknown remediation handler \"nope.remed\""), "err = {}", err);

    // Rule validation runs before duplicate/handler checks.
    std::fs::write(
        rules.clone() + "/b.yaml",
        "id: R2\nname: n\ncategory: ''\nseverity: LOW\nchange_risk: LOW\ncheck:\n  handler: nope.handler\n",
    )
    .unwrap();
    let err = app.load_rules().unwrap_err();
    assert_eq!(err, "rule R2: category is missing");
}

#[test]
fn profile_validate_wraps_resolution_errors() {
    let tmp = TempDir::new("app-profiles");
    let rules = tmp.join("rules");
    let profiles = tmp.join("profiles");
    std::fs::create_dir_all(&rules).unwrap();
    std::fs::create_dir_all(&profiles).unwrap();
    std::fs::write(
        rules.clone() + "/r.yaml",
        "id: R1\nname: n\ncategory: c\nseverity: LOW\nchange_risk: LOW\ncheck:\n  handler: users.uid0\n",
    )
    .unwrap();
    std::fs::write(profiles.clone() + "/p.yaml", "name: p\nrules:\n - R1\n").unwrap();
    let app = app_with_dirs(&rules, &profiles, &tmp);
    app.profile_validate().unwrap();

    std::fs::write(profiles.clone() + "/q.yaml", "name: q\nrules:\n - MISSING\n").unwrap();
    let err = app.profile_validate().unwrap_err();
    assert_eq!(
        err,
        "profile \"q\" validation failed: profile \"q\" references unknown rule \"MISSING\""
    );
}

#[test]
fn selected_rule_ids_all_and_profile_lookup() {
    let tmp = TempDir::new("app-select");
    let rules = tmp.join("rules");
    let profiles = tmp.join("profiles");
    std::fs::create_dir_all(&rules).unwrap();
    std::fs::create_dir_all(&profiles).unwrap();
    let write_rule = |file: &str, id: &str| {
        std::fs::write(
            format!("{}/{}", rules, file),
            format!(
                "id: {id}\nname: {id}\ncategory: c\nseverity: LOW\nchange_risk: LOW\ncheck:\n  handler: users.uid0\n"
            ),
        )
        .unwrap();
    };
    write_rule("b.yaml", "B");
    write_rule("a.yaml", "A");
    std::fs::write(profiles.clone() + "/only-a.yaml", "name: only-a\nrules:\n - A\n").unwrap();

    let mut app = app_with_dirs(&rules, &profiles, &tmp);
    let ids = |report: &AuditReport| -> Vec<String> {
        report
            .results
            .as_ref()
            .unwrap()
            .iter()
            .map(|r| r.rule_id.clone())
            .collect()
    };

    app.cfg.profile = "all".into();
    let report = app.compute_audit().unwrap();
    assert_eq!(ids(&report), vec!["A", "B"]);

    app.cfg.profile = "ALL".into();
    let report = app.compute_audit().unwrap();
    assert_eq!(ids(&report), vec!["A", "B"]);

    app.cfg.profile = "".into();
    let report = app.compute_audit().unwrap();
    assert_eq!(ids(&report), vec!["A", "B"]);

    app.cfg.profile = "only-a".into();
    let report = app.compute_audit().unwrap();
    assert_eq!(ids(&report), vec!["A"]);

    app.cfg.profile = "Only-A".into();
    let err = app.compute_audit().unwrap_err();
    assert_eq!(err, "unknown profile \"Only-A\"");
}
