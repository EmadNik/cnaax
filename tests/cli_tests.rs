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
    assert_eq!(stdout(&o), "CNAAX 1.3.5\n");
    assert!(stderr(&o).is_empty());

    // Version/help ignore positional extras.
    let o = run_in(&tmp, &["version", "extra"]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(stdout(&o), "CNAAX 1.3.5\n");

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
    assert!(
        stderr(&o).contains("flag provided but not defined: -bogus"),
        "{}",
        stderr(&o)
    );
    assert!(stderr(&o).contains("Usage of audit:"), "{}", stderr(&o));
    assert!(stdout(&o).is_empty());

    let o = run_in(&tmp, &["audit", "-json=maybe"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(
        stderr(&o).contains("invalid boolean value \"maybe\" for -json"),
        "{}",
        stderr(&o)
    );

    let o = run_in(&tmp, &["audit", "-profile"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(
        stderr(&o).contains("flag needs an argument: -profile"),
        "{}",
        stderr(&o)
    );

    let o = run_in(&tmp, &["audit", "-h"]);
    assert_eq!(o.status.code(), Some(0));
    assert!(stderr(&o).contains("Usage of audit:"), "{}", stderr(&o));
    assert!(stdout(&o).is_empty());

    let o = run_in(&tmp, &["nonesuch"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).contains("Usage"), "stdout = {}", stdout(&o));
    assert!(
        stderr(&o).contains("Error: unknown command \"nonesuch\""),
        "{}",
        stderr(&o)
    );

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
    assert!(
        stderr(&o).contains("unexpected argument(s) for \"show\": [extra]"),
        "{}",
        stderr(&o)
    );

    let o = run_in(&tmp, &["rules", "list", "extra"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        stderr(&o).contains("unexpected argument(s) for \"rules\": [extra]"),
        "{}",
        stderr(&o)
    );

    let o = run_in(&tmp, &["rollback", "../etc"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        stderr(&o).contains("invalid transaction ID \"../etc\""),
        "{}",
        stderr(&o)
    );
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
        &[
            "rules",
            "-rules",
            &rules_dir,
            "-profiles",
            &profiles_dir,
            "-json",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    let rules: Value = serde_json::from_str(&stdout(&o)).unwrap();
    assert_eq!(rules.as_array().unwrap().len(), 12);

    let o = run_in(
        &home,
        &[
            "profile",
            "-rules",
            &rules_dir,
            "-profiles",
            &profiles_dir,
            "-json",
        ],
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

    let o = run_in(&home, &["rules", "-rules", &rules_dir, "validate"]);
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    assert!(
        stdout(&o).contains("Validated all rules"),
        "stdout={}",
        stdout(&o)
    );
    assert!(
        stdout(&o).contains("12 entries checked"),
        "stdout={}",
        stdout(&o)
    );

    let o = run_in(
        &home,
        &[
            "profile",
            "-rules",
            &rules_dir,
            "-profiles",
            &profiles_dir,
            "validate",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    assert!(
        stdout(&o).contains("Validated 9 profiles"),
        "stdout={}",
        stdout(&o)
    );
    assert!(
        stdout(&o).contains("9 entries checked"),
        "stdout={}",
        stdout(&o)
    );

    let o = run_in(&home, &["rules", "-rules", &rules_dir, "bogus"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        stderr(&o).contains("unknown rules subcommand \"bogus\""),
        "{}",
        stderr(&o)
    );

    let o = run_in(&home, &["profile", "-profiles", &profiles_dir, "bogus"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        stderr(&o).contains("unknown profile subcommand \"bogus\""),
        "{}",
        stderr(&o)
    );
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
    let args_common = [
        "-rules",
        rules.as_str(),
        "-profiles",
        profiles.as_str(),
        "-profile",
        "local",
    ];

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
    assert!(
        stderr(&o).contains("unknown server role \"webserver\""),
        "{}",
        stderr(&o)
    );
}

#[test]
fn cli_honors_xdg_state_home_for_non_root_state() {
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let home = TempDir::new("cli-xdg-state-home");
    let xdg_state = home.join("xdg-state");
    let o = base_cmd(&home.str())
        .env("XDG_STATE_HOME", &xdg_state)
        .args(["history", "--json"])
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    assert!(Path::new(&format!("{}/cnaax/transactions", xdg_state)).is_dir());
    assert!(!Path::new(&format!("{}/.local/state/cnaax", home.str())).exists());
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
    let common = [
        "-rules",
        rules.as_str(),
        "-profiles",
        profiles.as_str(),
        "-profile",
        "local",
    ];

    // Dry-run ignores --json, prints the human plan, and mutates nothing.
    let mut args = vec!["apply", "--dry-run", "--json"];
    args.extend(common);
    let o = run_in(&home, &args);
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    assert!(
        !stdout(&o).trim_start().starts_with('['),
        "dry-run JSON was used"
    );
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

fn write_yaml(path: &str, text: &str) {
    if let Some(parent) = Path::new(path).parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, text).unwrap();
}

fn set_mode(path: &str, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

fn mode_of(path: &str) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).unwrap().permissions().mode() & 0o777
}

fn run_with_umask(home: &TempDir, mask: &str, args: &[&str]) -> Output {
    let script = format!("umask {}; exec \"$0\" \"$@\"", mask);
    let mut c = Command::new("sh");
    c.arg("-c")
        .arg(script)
        .arg(bin())
        .args(args)
        .env("HOME", home.str())
        .env("NO_COLOR", "1")
        .env_remove("CNAAX_COLOR")
        .env_remove("CNAAX_NO_COLOR")
        .env_remove("CNAAX_RULES_DIR")
        .env_remove("CNAAX_PROFILES_DIR")
        .env_remove("XDG_DATA_HOME")
        .env_remove("XDG_STATE_HOME");
    c.output().unwrap()
}

fn file_rule_yaml(
    id: &str,
    target: &str,
    mode: &str,
    severity: &str,
    change_risk: &str,
    extra: &str,
) -> String {
    format!(
        "id: {id}\nname: {id} test rule\ncategory: filesystem\nseverity: {severity}\nchange_risk: {change_risk}\nlockout_risk: LOW\nrequires_confirmation: false\n{extra}check:\n  handler: file.permission\n  params:\n    path: \"{target}\"\n    mode: \"{mode}\"\nremediation:\n  handler: file.permission\n  params:\n    path: \"{target}\"\n    mode: \"{mode}\"\n"
    )
}

#[test]
fn cli_apply_safe_dry_run_matches_safe_apply() {
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let home = TempDir::new("cli-safe-home");
    let work = TempDir::new("cli-safe-work");
    let safe_target = work.join("safe.txt");
    let unsafe_target = work.join("unsafe.txt");
    std::fs::write(&safe_target, b"safe").unwrap();
    std::fs::write(&unsafe_target, b"unsafe").unwrap();
    set_mode(&safe_target, 0o644);
    set_mode(&unsafe_target, 0o644);
    write_yaml(
        &format!("{}/rules/safe.yaml", work.str()),
        &file_rule_yaml(
            "CNAAX-TEST-CLI-001",
            &safe_target,
            "0600",
            "HIGH",
            "LOW",
            "",
        ),
    );
    write_yaml(
        &format!("{}/rules/unsafe.yaml", work.str()),
        &file_rule_yaml(
            "CNAAX-TEST-UNSAFE-001",
            &unsafe_target,
            "0600",
            "HIGH",
            "HIGH",
            "",
        ),
    );
    make_minimal_profile(&work.join("profiles"), "local", "CNAAX-TEST-CLI-001");
    // Extend the profile to include the unsafe rule too.
    std::fs::write(
        work.join("profiles/profile.yaml"),
        "name: local\nrules:\n - CNAAX-TEST-CLI-001\n - CNAAX-TEST-UNSAFE-001\n",
    )
    .unwrap();

    let rules = work.join("rules");
    let profiles = work.join("profiles");
    let common = [
        "-rules",
        rules.as_str(),
        "-profiles",
        profiles.as_str(),
        "-profile",
        "local",
    ];

    let mut args = vec!["apply", "--safe", "--dry-run"];
    args.extend(common);
    let o = run_in(&home, &args);
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    let out = stdout(&o);
    assert!(out.contains("CNAAX-TEST-CLI-001"), "{}", out);
    assert!(
        !out.contains("CNAAX-TEST-UNSAFE-001"),
        "unsafe rule leaked into safe preview: {}",
        out
    );
    assert_eq!(mode_of(&safe_target), 0o644);
    assert_eq!(mode_of(&unsafe_target), 0o644);
    assert!(!Path::new(&home.join(".local/state/cnaax/cnaax.lock")).exists());

    // Plain plan keeps the full set, including the unsafe item.
    let mut args = vec!["plan", "--dry-run"];
    args.extend(common);
    let o = run_in(&home, &args);
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    let out = stdout(&o);
    assert!(out.contains("CNAAX-TEST-CLI-001"), "{}", out);
    assert!(out.contains("CNAAX-TEST-UNSAFE-001"), "{}", out);

    let mut args = vec!["plan", "--json"];
    args.extend(common);
    let o = run_in(&home, &args);
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    let plan: Value = serde_json::from_str(&stdout(&o)).unwrap();
    assert_eq!(plan.as_array().unwrap().len(), 2);

    // Real apply --safe applies the same subset the preview showed.
    let mut args = vec!["apply", "--safe", "--yes"];
    args.extend(common);
    let o = run_in(&home, &args);
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    assert_eq!(mode_of(&safe_target), 0o600);
    assert_eq!(mode_of(&unsafe_target), 0o644);
    let o = run_in(&home, &["history", "--json"]);
    let txns: Value = serde_json::from_str(&stdout(&o)).unwrap();
    let items = txns[0]["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["rule_id"], "CNAAX-TEST-CLI-001");
}

#[test]
fn cli_exit_code_and_fail_on_matrix() {
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let home = TempDir::new("cli-exit-home");
    let work = TempDir::new("cli-exit-work");
    let pass_target = work.join("pass.txt");
    let fail_target = work.join("fail.txt");
    std::fs::write(&pass_target, b"p").unwrap();
    std::fs::write(&fail_target, b"f").unwrap();
    set_mode(&pass_target, 0o600);
    set_mode(&fail_target, 0o644);
    let rules = work.join("rules");
    let profiles = work.join("profiles");
    write_yaml(
        &format!("{}/rules/pass.yaml", work.str()),
        &file_rule_yaml(
            "CNAAX-TEST-PASS-001",
            &pass_target,
            "0600",
            "HIGH",
            "LOW",
            "",
        ),
    );
    write_yaml(
        &format!("{}/rules/fail.yaml", work.str()),
        &file_rule_yaml(
            "CNAAX-TEST-FAIL-001",
            &fail_target,
            "0600",
            "LOW",
            "LOW",
            "",
        ),
    );
    write_yaml(
        &format!("{}/rules/unsupported.yaml", work.str()),
        &file_rule_yaml(
            "CNAAX-TEST-UNSUP-001",
            &pass_target,
            "0600",
            "HIGH",
            "LOW",
            "supported_platforms:\n  - definitely-not-this-os\n",
        ),
    );
    write_yaml(
        &format!("{}/rules/na.yaml", work.str()),
        &file_rule_yaml(
            "CNAAX-TEST-NA-001",
            &pass_target,
            "0600",
            "HIGH",
            "LOW",
            "role_constraints:\n  allowed:\n    - web-server\n",
        ),
    );
    write_yaml(
        &format!("{}/profiles/pass.yaml", profiles),
        "name: pass\nrules:\n - CNAAX-TEST-PASS-001\n",
    );
    write_yaml(
        &format!("{}/profiles/unsupported.yaml", profiles),
        "name: unsupported\nrules:\n - CNAAX-TEST-UNSUP-001\n",
    );
    write_yaml(
        &format!("{}/profiles/mixed.yaml", profiles),
        "name: mixed\nrules:\n - CNAAX-TEST-PASS-001\n - CNAAX-TEST-FAIL-001\n - CNAAX-TEST-UNSUP-001\n - CNAAX-TEST-NA-001\n",
    );
    let base = |profile: &str, extra: &[&str]| -> Vec<String> {
        let mut args = vec![
            "audit".to_string(),
            "-rules".to_string(),
            rules.clone(),
            "-profiles".to_string(),
            profiles.clone(),
            "-profile".to_string(),
            profile.to_string(),
        ];
        args.extend(extra.iter().map(|s| s.to_string()));
        args
    };
    let run = |args: &[String]| -> Output {
        let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        run_in(&home, &refs)
    };

    // Default behavior: findings do not fail the process.
    let o = run(&base("mixed", &[]));
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    let human = stdout(&o);
    assert!(human.contains("coverage"), "{}", human);
    assert!(human.contains("NOT_APPLICABLE"), "{}", human);
    assert!(human.contains("UNSUPPORTED"), "{}", human);
    assert!(!human.contains("EXCELLENT"), "{}", human);

    let o = run(&base("mixed", &["--json"]));
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    let report: Value = serde_json::from_str(&stdout(&o)).unwrap();
    assert_eq!(report["coverage"]["total"], 4);
    assert_eq!(report["coverage"]["evaluated"], 2);
    assert_eq!(report["coverage"]["unsupported"], 1);
    assert_eq!(report["coverage"]["not_applicable"], 1);
    assert!(!report["grade"].as_str().unwrap().contains("EXCELLENT"));

    // Success cases stay 0 under opt-in automation flags.
    for extra in [
        vec!["--exit-code"],
        vec!["--fail-on", "fail"],
        vec!["--fail-on", "warning"],
        vec!["--fail-on", "any"],
    ] {
        let o = run(&base("pass", &extra));
        assert_eq!(
            o.status.code(),
            Some(0),
            "args {:?} stderr={}",
            extra,
            stderr(&o)
        );
    }

    // Failure cases return 1, including via verify.
    for extra in [
        vec!["--exit-code"],
        vec!["--fail-on", "fail"],
        vec!["--fail-on", "warning"],
        vec!["--fail-on", "warn"],
        vec!["--fail-on", "unsupported"],
    ] {
        let o = run(&base("mixed", &extra));
        assert_eq!(
            o.status.code(),
            Some(1),
            "args {:?} stdout={} stderr={}",
            extra,
            stdout(&o),
            stderr(&o)
        );
    }
    let mut verify_args = base("mixed", &["--exit-code"]);
    verify_args[0] = "verify".to_string();
    let o = run(&verify_args);
    assert_eq!(o.status.code(), Some(1), "stderr={}", stderr(&o));

    let o = run(&base("unsupported", &["--fail-on", "unsupported"]));
    assert_eq!(o.status.code(), Some(1), "stderr={}", stderr(&o));
    let o = run(&base("unsupported", &["--fail-on", "fail"]));
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));

    // --fail-on overrides --exit-code when both are supplied.
    let o = run(&base("mixed", &["--exit-code", "--fail-on", "high"]));
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    let o = run(&base("mixed", &["--fail-on", "low", "--exit-code"]));
    assert_eq!(o.status.code(), Some(1), "stderr={}", stderr(&o));

    // Invalid options and missing values are usage errors (2).
    let o = run(&base("mixed", &["--fail-on", "bogus"]));
    assert_eq!(o.status.code(), Some(2));
    assert!(
        stderr(&o).contains("invalid value \"bogus\" for -fail-on"),
        "{}",
        stderr(&o)
    );
    let o = run(&base("mixed", &["--fail-on"]));
    assert_eq!(o.status.code(), Some(2));
    assert!(
        stderr(&o).contains("flag needs an argument: -fail-on"),
        "{}",
        stderr(&o)
    );
}

#[test]
fn cli_backup_mode_is_authoritative_under_umask_variants() {
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    for (mask, initial_mode) in [("077", 0o644u32), ("000", 0o666u32)] {
        let home = TempDir::new("cli-umask-home");
        let work = TempDir::new("cli-umask-work");
        let target = work.join("target.txt");
        std::fs::write(&target, b"original-content").unwrap();
        set_mode(&target, initial_mode);
        let rules = work.join("rules");
        let profiles = work.join("profiles");
        write_yaml(
            &format!("{}/rules/rule.yaml", work.str()),
            &file_rule_yaml("CNAAX-TEST-CLI-001", &target, "0600", "HIGH", "LOW", ""),
        );
        write_yaml(
            &format!("{}/profiles/profile.yaml", work.str()),
            "name: local\nrules:\n - CNAAX-TEST-CLI-001\n",
        );
        let args = [
            "apply",
            "--yes",
            "-rules",
            rules.as_str(),
            "-profiles",
            profiles.as_str(),
            "-profile",
            "local",
        ];
        let o = run_with_umask(&home, mask, &args);
        assert_eq!(
            o.status.code(),
            Some(0),
            "mask {} stderr={}",
            mask,
            stderr(&o)
        );
        assert_eq!(mode_of(&target), 0o600, "mask {}", mask);

        let tx_dir = home.join(".local/state/cnaax/transactions");
        let tx_file = std::fs::read_dir(&tx_dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| p.extension().map(|e| e == "json").unwrap_or(false))
            .expect("transaction json");
        let tx: Value = serde_json::from_str(&std::fs::read_to_string(&tx_file).unwrap()).unwrap();
        let backup_path = tx["backups"][0]["backup_path"].as_str().unwrap();
        assert_eq!(mode_of(backup_path), 0o600, "mask {}", mask);
        assert_eq!(std::fs::read(backup_path).unwrap(), b"original-content");
        assert_eq!(
            mode_of(&tx_file.to_string_lossy()),
            0o600,
            "transaction file mode mask {}",
            mask
        );
    }
}
