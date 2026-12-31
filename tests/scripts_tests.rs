mod common;

use common::TempDir;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

fn copy_tree(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for entry in std::fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&from, &to);
        } else {
            std::fs::copy(&from, &to).unwrap();
        }
    }
}

fn make_repo(tmp: &TempDir, with_binary: bool) -> String {
    let repo = tmp.join("repo");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::create_dir_all(format!("{}/src", repo)).unwrap();
    std::fs::write(format!("{}/Cargo.toml", repo), "[package]\nname = \"cnaax\"\n").unwrap();
    copy_tree(&root.join("rules"), &Path::new(&repo).join("rules"));
    copy_tree(&root.join("profiles"), &Path::new(&repo).join("profiles"));
    copy_tree(&root.join("scripts"), &Path::new(&repo).join("scripts"));
    std::fs::copy(root.join("VERSION"), format!("{}/VERSION", repo)).unwrap();
    if with_binary {
        std::fs::create_dir_all(format!("{}/bin", repo)).unwrap();
        std::fs::copy(env!("CARGO_BIN_EXE_cnaax"), format!("{}/bin/cnaax", repo)).unwrap();
        std::fs::set_permissions(
            format!("{}/bin/cnaax", repo),
            std::fs::Permissions::from_mode(0o755),
        )
        .unwrap();
    }
    repo
}

fn run(script: &str, repo: &str, home: &str, args: &[&str]) -> Output {
    Command::new(script)
        .current_dir(repo)
        .env("HOME", home)
        .env("NO_COLOR", "1")
        .env_remove("XDG_DATA_HOME")
        .env_remove("XDG_STATE_HOME")
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn install_and_uninstall_lifecycle_and_safety() {
    let tmp = TempDir::new("scripts-lifecycle");
    let repo = make_repo(&tmp, false);
    let home = tmp.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let install = format!("{}/scripts/install.sh", repo);
    let uninstall = format!("{}/scripts/uninstall.sh", repo);

    let o = run(&install, &repo, &home, &["--help"]);
    assert_eq!(o.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&o.stdout).contains("Usage: install.sh"));

    let o = run(&install, &repo, &home, &["--bogus"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("unknown option --bogus"));

    let o = run(&install, &repo, &home, &["--prefix"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("--prefix requires an argument"));

    // --no-build without bin/cnaax fails before mutating destinations.
    let o = run(&install, &repo, &home, &["--no-build"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("--no-build requires ./bin/cnaax"));

    // Stage a prebuilt binary (as `make build` would) and run a full install.
    std::fs::create_dir_all(format!("{}/bin", repo)).unwrap();
    std::fs::copy(env!("CARGO_BIN_EXE_cnaax"), format!("{}/bin/cnaax", repo)).unwrap();
    std::fs::set_permissions(
        format!("{}/bin/cnaax", repo),
        std::fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    let prefix = tmp.join("prefix");
    let state = tmp.join("state");
    let o = run(
        &install,
        &repo,
        &home,
        &["--no-build", "--prefix", &prefix, "--state-dir", &state],
    );
    assert_eq!(
        o.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("CNAAX 1.3 installed at:"), "{}", out);
    assert!(out.contains("rules validate"), "{}", out);
    assert!(out.contains("profiles validate"), "{}", out);

    let bin = format!("{}/bin/cnaax", prefix);
    let data = format!("{}/share/cnaax", prefix);
    assert_eq!(std::fs::metadata(&bin).unwrap().permissions().mode() & 0o777, 0o755);
    let manifest = std::fs::read_to_string(format!("{}/.manifest", data)).unwrap();
    let mut lines: Vec<&str> = manifest.lines().collect();
    lines.sort();
    assert_eq!(lines.len(), 21);
    assert!(lines.starts_with(&["profiles/basic.yaml", "profiles/high-security.yaml"]));
    assert!(lines.contains(&"rules/filesystem/CNAAX-FS-001.yaml"));
    assert!(lines.contains(&"profiles/server/container-host.yaml"));
    let state_manifest = std::fs::read_to_string(format!("{}/install-manifest", state)).unwrap();
    assert!(state_manifest.contains(&format!("bin={}", bin)));
    assert!(state_manifest.contains(&format!("data={}", data)));
    assert!(state_manifest.contains(&format!("state={}", state)));

    // Uninstall honors --state-dir, removes binary/data, preserves state.
    let o = run(&uninstall, &repo, &home, &["--state-dir", &state, "--yes"]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("removed 21 data file(s)"), "{}", out);
    assert!(!Path::new(&bin).exists());
    assert!(!Path::new(&format!("{}/rules", data)).exists());
    assert!(Path::new(&format!("{}/install-manifest", state)).exists());
    assert!(Path::new(&format!("{}/transactions", state)).exists());

    // Purge removes state.
    let o = run(
        &uninstall,
        &repo,
        &home,
        &["--state-dir", &state, "--purge", "--yes"],
    );
    assert_eq!(o.status.code(), Some(0));
    assert!(!Path::new(&state).exists());
}

#[test]
fn install_refuses_foreign_data_directory() {
    let tmp = TempDir::new("scripts-foreign");
    let repo = make_repo(&tmp, true);
    let home = tmp.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let data = tmp.join("data");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(format!("{}/README.txt", data), "not cnaax").unwrap();
    let o = run(
        &format!("{}/scripts/install.sh", repo),
        &repo,
        &home,
        &["--no-build", "--data-dir", &data, "--state-dir", &tmp.join("state")],
    );
    assert_eq!(o.status.code(), Some(1));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("refusing to merge"), "{}", err);
    assert!(!Path::new(&tmp.join("state")).exists());
}
