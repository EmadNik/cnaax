mod common;

use common::TempDir;
use serde_json::Value;
use std::path::Path;
use std::process::{Command, Output};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_cnaax")
}

fn base_cmd(home: &str) -> Command {
    let mut c = Command::new(bin());
    c.env("HOME", home)
        .env("NO_COLOR", "1")
        .env_remove("CNAAX_COLOR")
        .env_remove("CNAAX_NO_COLOR")
        .env_remove("CNAAX_RULES_DIR")
        .env_remove("CNAAX_PROFILES_DIR")
        .env_remove("XDG_DATA_HOME")
        .env_remove("XDG_STATE_HOME");
    c
}

fn run_in(home: &TempDir, args: &[&str]) -> Output {
    base_cmd(&home.str()).args(args).output().unwrap()
}

fn run_cwd(home: &TempDir, cwd: &str, args: &[&str]) -> Output {
    base_cmd(&home.str())
        .current_dir(cwd)
        .args(args)
        .output()
        .unwrap()
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).to_string()
}

fn make_minimal_rule(dir: &str, target: &str) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(
        format!("{}/rule.yaml", dir),
        format!(
            "id: CNAAX-TEST-CLI-001\nname: Test permission\ncategory: filesystem\nseverity: HIGH\nchange_risk: LOW\ncheck:\n  handler: file.permission\n  params:\n    path: \"{target}\"\n    mode: \"0600\"\nremediation:\n  handler: file.permission\n  params:\n    path: \"{target}\"\n    mode: \"0600\"\n"
        ),
    )
    .unwrap();
}

fn make_minimal_profile(dir: &str, name: &str, rule_id: &str) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(
        format!("{}/profile.yaml", dir),
        format!("name: {name}\nrules:\n - {rule_id}\n"),
    )
    .unwrap();
}

#[test]
fn cli_version_help_and_no_args() {
    let tmp = TempDir::new("cli-basic");

    let o = run_in(&tmp, &[]);
    assert_eq!(o.status.code(), Some(2));
    assert!(stdout(&o).contains("Usage"), "stdout = {}", stdout(&o));
    assert!(stderr(&o).is_empty());

    let o = run_in(&tmp, &["version"]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(stdout(&o), "CNAAX 1.3\n");
    assert!(stderr(&o).is_empty());

    // Version/help ignore positional extras.
    let o = run_in(&tmp, &["version", "extra"]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(stdout(&o), "CNAAX 1.3\n");

    for cmd in ["help", "-h", "--help"] {
        let o = run_in(&tmp, &[cmd, "ignored"]);
        assert_eq!(o.status.code(), Some(0), "cmd {}", cmd);
        assert!(stdout(&o).contains("Usage"), "cmd {}", cmd);
        assert!(stderr(&o).is_empty(), "cmd {}", cmd);
    }

    // --no-color wins over explicit color enabling for help output.
    let o = base_cmd(&tmp.str())
        .env("CNAAX_COLOR", "1")
        .env_remove("NO_COLOR")
        .args(["help", "--no-color"])
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0));
    assert!(!stdout(&o).contains('\x1b'), "unexpected ANSI escapes");
}

#[test]
fn cli_flag_errors_and_unknown_command() {
    let tmp = TempDir::new("cli-flags");

    let o = run_in(&tmp, &["audit", "--bogus"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(stderr(&o).contains("flag provided but not defined: -bogus"), "{}", stderr(&o));
    assert!(stderr(&o).contains("Usage of audit:"), "{}", stderr(&o));
    assert!(stdout(&o).is_empty());

    let o = run_in(&tmp, &["audit", "-json=maybe"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(stderr(&o).contains("invalid boolean value \"maybe\" for -json"), "{}", stderr(&o));

    let o = run_in(&tmp, &["audit", "-profile"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(stderr(&o).contains("flag needs an argument: -profile"), "{}", stderr(&o));

    let o = run_in(&tmp, &["audit", "-h"]);
    assert_eq!(o.status.code(), Some(0));
    assert!(stderr(&o).contains("Usage of audit:"), "{}", stderr(&o));
    assert!(stdout(&o).is_empty());

    let o = run_in(&tmp, &["nonesuch"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).contains("Usage"), "stdout = {}", stdout(&o));
    assert!(stderr(&o).contains("Error: unknown command \"nonesuch\""), "{}", stderr(&o));

    let o = run_in(&tmp, &["rollback"]);
    assert_eq!(o.status.code(), Some(2));
    assert_eq!(stderr(&o), "Usage: cnaax rollback <transaction-id>\n");

    let o = run_in(&tmp, &["show"]);
    assert_eq!(o.status.code(), Some(2));
    assert_eq!(stderr(&o), "Usage: cnaax show <transaction-id>\n");
}

#[test]
fn cli_positional_and_flag_ordering_errors() {
    let tmp = TempDir::new("cli-pos");
    // Flags after positional arguments are treated as positional arguments.
    let o = run_in(&tmp, &["rollback", "CNAAX-1", "--json"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        stderr(&o).contains("unexpected argument(s) for \"rollback\": [--json]"),
        "{}",
        stderr(&o)
    );

    let o = run_in(&tmp, &["show", "CNAAX-1", "extra"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("unexpected argument(s) for \"show\": [extra]"), "{}", stderr(&o));

    let o = run_in(&tmp, &["rules", "list", "extra"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("unexpected argument(s) for \"rules\": [extra]"), "{}", stderr(&o));

    let o = run_in(&tmp, &["rollback", "../etc"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("invalid transaction ID \"../etc\""), "{}", stderr(&o));
}

#[test]
fn cli_rules_and_profiles_subcommands() {
    let home = TempDir::new("cli-cat-home");
    let root = env!("CARGO_MANIFEST_DIR");
    let rules_dir = format!("{}/rules", root);
    let profiles_dir = format!("{}/profiles", root);

    // Subcommand defaults to list.
    let o = run_in(
        &home,
        &["rules", "-rules", &rules_dir, "-profiles", &profiles_dir, "-json"],
    );
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    let rules: Value = serde_json::from_str(&stdout(&o)).unwrap();
    assert_eq!(rules.as_array().unwrap().len(), 12);

    let o = run_in(
        &home,
        &["profile", "-rules", &rules_dir, "-profiles", &profiles_dir, "-json"],
    );
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    let profiles: Value = serde_json::from_str(&stdout(&o)).unwrap();
    let obj = profiles.as_object().unwrap();
    assert_eq!(obj.len(), 9);
    assert!(obj.contains_key("standard"));
    // Map keys are sorted in JSON output.
    let keys: Vec<&String> = obj.keys().collect();
    let mut sorted = keys.clone();
    sorted.sort();
    assert_eq!(keys, sorted);

    let o = run_in(
        &home,
        &["rules", "-rules", &rules_dir, "validate"],
    );
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    assert!(stdout(&o).contains("Validated all rules"), "stdout={}", stdout(&o));
    assert!(stdout(&o).contains("12 entries checked"), "stdout={}", stdout(&o));

    let o = run_in(
        &home,
        &["profile", "-rules", &rules_dir, "-profiles", &profiles_dir, "validate"],
    );
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    assert!(stdout(&o).contains("Validated 9 profiles"), "stdout={}", stdout(&o));
    assert!(stdout(&o).contains("9 entries checked"), "stdout={}", stdout(&o));

    let o = run_in(&home, &["rules", "-rules", &rules_dir, "bogus"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("unknown rules subcommand \"bogus\""), "{}", stderr(&o));

    let o = run_in(&home, &["profile", "-profiles", &profiles_dir, "bogus"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("unknown profile subcommand \"bogus\""), "{}", stderr(&o));
}

#[test]
fn cli_default_dirs_env_and_cwd() {
    let home = TempDir::new("cli-dirs-home");
    let work = TempDir::new("cli-dirs-work");
    let target = work.join("f.txt");
    std::fs::write(&target, b"x").unwrap();
    make_minimal_rule(&work.join("rules"), &target);
    make_minimal_profile(&work.join("profiles"), "local", "CNAAX-TEST-CLI-001");

    // CWD rules/profiles directories are discovered.
    let o = run_cwd(&home, &work.str(), &["rules", "-json", "list"]);
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    let rules: Value = serde_json::from_str(&stdout(&o)).unwrap();
    assert_eq!(rules.as_array().unwrap().len(), 1);
    assert_eq!(rules[0]["id"], "CNAAX-TEST-CLI-001");

    // Environment override takes precedence over CWD.
    let other = TempDir::new("cli-dirs-other");
    make_minimal_rule(&other.join("rules"), &target);
    let o = base_cmd(&home.str())
        .current_dir(work.str())
        .env("CNAAX_RULES_DIR", other.join("rules"))
        .args(["rules", "-json", "list"])
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    let rules: Value = serde_json::from_str(&stdout(&o)).unwrap();
    assert_eq!(rules.as_array().unwrap().len(), 1);
}

#[test]
fn cli_detect_audit_and_plan_json_shapes() {
    let home = TempDir::new("cli-json-home");
    let work = TempDir::new("cli-json-work");
    let target = work.join("target.txt");
    std::fs::write(&target, b"x").unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o644)).unwrap();
    }
    make_minimal_rule(&work.join("rules"), &target);
    make_minimal_profile(&work.join("profiles"), "local", "CNAAX-TEST-CLI-001");
    let rules = work.join("rules");
    let profiles = work.join("profiles");
    let args_common = ["-rules", rules.as_str(), "-profiles", profiles.as_str(), "-profile", "local"];

    let o = run_in(&home, &["detect", "-json"]);
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    let detect: Value = serde_json::from_str(&stdout(&o)).unwrap();
    assert!(detect.get("os").is_some());
    assert!(detect.get("kernel").is_some());
    assert!(detect.get("collected_at").is_some());
    assert!(stdout(&o).ends_with('\n'));

    let mut args = vec!["audit", "-json"];
    args.extend(args_common);
    let o = run_in(&home, &args);
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    let report: Value = serde_json::from_str(&stdout(&o)).unwrap();
    assert_eq!(report["profile"], "local");
    assert_eq!(report["role"], "generic-server");
    assert_eq!(report["results"][0]["rule_id"], "CNAAX-TEST-CLI-001");
    assert_eq!(report["results"][0]["status"], "FAIL");
    assert_eq!(report["summary"]["fail"], 1);
    assert_eq!(report["score"], 90);

    let mut args = vec!["plan", "-json"];
    args.extend(args_common);
    let o = run_in(&home, &args);
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    let plan: Value = serde_json::from_str(&stdout(&o)).unwrap();
    assert_eq!(plan.as_array().unwrap().len(), 1);
    assert_eq!(plan[0]["rule"]["id"], "CNAAX-TEST-CLI-001");
    assert_eq!(plan[0]["actions"][0]["type"], "file_permission");
    assert_eq!(plan[0]["actions"][0]["path"], target);

    // Invalid role is rejected.
    let mut args = vec!["audit", "-json", "-role", "webserver"];
    args.extend(args_common);
    let o = run_in(&home, &args);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("unknown server role \"webserver\""), "{}", stderr(&o));
}

#[test]
fn cli_apply_dry_run_apply_show_rollback_history() {
    use std::os::unix::fs::PermissionsExt;
    if unsafe { libc::geteuid() } == 0 {
        // State dir is /var/lib/cnaax for root; avoid modifying host state.
        return;
    }
    let home = TempDir::new("cli-e2e-home");
    let work = TempDir::new("cli-e2e-work");
    let target = work.join("target.txt");
    std::fs::write(&target, b"original").unwrap();
    std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o644)).unwrap();
    make_minimal_rule(&work.join("rules"), &target);
    make_minimal_profile(&work.join("profiles"), "local", "CNAAX-TEST-CLI-001");
    let rules = work.join("rules");
    let profiles = work.join("profiles");
    let common = ["-rules", rules.as_str(), "-profiles", profiles.as_str(), "-profile", "local"];

    // Dry-run ignores --json, prints the human plan, and mutates nothing.
    let mut args = vec!["apply", "--dry-run", "--json"];
    args.extend(common);
    let o = run_in(&home, &args);
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    assert!(!stdout(&o).trim_start().starts_with('['), "dry-run JSON was used");
    assert!(stdout(&o).contains("CNAAX-TEST-CLI-001"), "{}", stdout(&o));
    assert_eq!(
        std::fs::metadata(&target).unwrap().permissions().mode() & 0o777,
        0o644
    );
    let lock = home.join(".local/state/cnaax/cnaax.lock");
    assert!(!Path::new(&lock).exists());

    // Apply without --yes would prompt; --yes applies and records a transaction.
    let mut args = vec!["apply", "--yes"];
    args.extend(common);
    let o = run_in(&home, &args);
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    assert_eq!(
        std::fs::metadata(&target).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert!(stdout(&o).contains("COMPLETED"), "stdout={}", stdout(&o));

    // History JSON lists the transaction.
    let o = run_in(&home, &["history", "--json"]);
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    let txns: Value = serde_json::from_str(&stdout(&o)).unwrap();
    let arr = txns.as_array().unwrap();
    assert_eq!(arr.len(), 1);
    let id = arr[0]["id"].as_str().unwrap().to_string();
    assert_eq!(arr[0]["status"], "COMPLETED");
    assert_eq!(arr[0]["profile"], "local");
    assert_eq!(arr[0]["items"][0]["status"], "PASS");
    // Transaction file should have mode 0600.
    let tx_path = format!("{}/.local/state/cnaax/transactions/{}.json", home.str(), id);
    assert_eq!(
        std::fs::metadata(&tx_path).unwrap().permissions().mode() & 0o777,
        0o600
    );

    // Show JSON returns the same transaction.
    let o = run_in(&home, &["show", "--json", &id]);
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    let shown: Value = serde_json::from_str(&stdout(&o)).unwrap();
    assert_eq!(shown["id"], id);

    // Rollback restores the original mode and marks ROLLBACK_COMPLETED.
    let o = run_in(&home, &["rollback", "--json", &id]);
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    assert!(stdout(&o).contains("ROLLBACK_COMPLETED"));
    assert_eq!(
        std::fs::metadata(&target).unwrap().permissions().mode() & 0o777,
        0o644
    );
    let o = run_in(&home, &["show", "--json", &id]);
    let shown: Value = serde_json::from_str(&stdout(&o)).unwrap();
    assert_eq!(shown["status"], "ROLLBACK_COMPLETED");

    // Missing transaction show fails cleanly.
    let o = run_in(&home, &["show", "--json", "does-not-exist"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("Error:"), "{}", stderr(&o));
}
