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
    std::fs::write(
        format!("{}/Cargo.toml", repo),
        "[package]\nname = \"cnaax\"\n",
    )
    .unwrap();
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
    assert!(out.contains("CNAAX 1.3.5 installed at:"), "{}", out);
    assert!(out.contains("rules validate"), "{}", out);
    assert!(out.contains("profiles validate"), "{}", out);

    let bin = format!("{}/bin/cnaax", prefix);
    let data = format!("{}/share/cnaax", prefix);
    assert_eq!(
        std::fs::metadata(&bin).unwrap().permissions().mode() & 0o777,
        0o755
    );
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
        &[
            "--no-build",
            "--data-dir",
            &data,
            "--state-dir",
            &tmp.join("state"),
        ],
    );
    assert_eq!(o.status.code(), Some(1));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("refusing to merge"), "{}", err);
    assert!(!Path::new(&tmp.join("state")).exists());
}

fn tool_available(tool: &str, probe: &str) -> bool {
    Command::new(tool)
        .arg(probe)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[test]
fn release_artifact_install_and_uninstall_lifecycle() {
    let tmp = TempDir::new("scripts-release");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = tmp.join("dist");
    let script = root.join("scripts/package-release.sh");

    let mut formats = vec!["tar"];
    let has_deb = tool_available("dpkg-deb", "--version");
    if has_deb {
        formats.push("deb");
    }
    let has_rpm = tool_available("rpmbuild", "--version") && tool_available("rpm", "--version");
    if has_rpm {
        formats.push("rpm");
    }
    let formats = formats.join(",");

    let build = |dir: &str| {
        Command::new("sh")
            .arg(&script)
            .arg("--output")
            .arg(dir)
            .arg("--skip-build")
            .arg("--binary")
            .arg(env!("CARGO_BIN_EXE_cnaax"))
            .arg("--formats")
            .arg(&formats)
            .env("SOURCE_DATE_EPOCH", "1700000000")
            .output()
            .unwrap()
    };
    let o = build(&out);
    assert_eq!(
        o.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );

    let tarball = std::fs::read_dir(&out)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy().ends_with(".tar.gz"))
                .unwrap_or(false)
        })
        .expect("release tarball");
    let sums = std::fs::read_to_string(format!("{}/SHA256SUMS", out)).unwrap();
    assert!(sums.contains(".tar.gz"), "{}", sums);
    assert!(summary_contains(&out, "PROVENANCE"), "{}", sums);

    if has_deb {
        assert!(sums.contains("_amd64.deb"), "{}", sums);
        let deb = std::fs::read_dir(&out)
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| {
                p.file_name()
                    .map(|n| n.to_string_lossy().ends_with(".deb"))
                    .unwrap_or(false)
            })
            .expect("deb package");
        let info = Command::new("dpkg-deb")
            .arg("--info")
            .arg(&deb)
            .output()
            .unwrap();
        assert!(info.status.success());
        let info = String::from_utf8_lossy(&info.stdout);
        assert!(info.contains("Package: cnaax"), "{}", info);
        assert!(info.contains("Version: 1.3.5-1"), "{}", info);
        assert!(info.contains("Architecture: amd64"), "{}", info);
        let installed_size = info
            .lines()
            .find_map(|line| line.strip_prefix(" Installed-Size: "))
            .expect("Installed-Size field")
            .trim()
            .parse::<u64>()
            .expect("numeric Installed-Size");
        assert!(installed_size > 0, "{}", info);
        let contents = Command::new("dpkg-deb")
            .arg("--contents")
            .arg(&deb)
            .output()
            .unwrap();
        assert!(contents.status.success());
        let contents = String::from_utf8_lossy(&contents.stdout);
        for required in [
            "usr/bin/cnaax",
            "usr/share/cnaax/rules/ssh/CNAAX-SSH-001.yaml",
            "usr/share/cnaax/profiles/standard.yaml",
            "usr/share/doc/cnaax/copyright",
            "usr/share/doc/cnaax/LICENSE",
            "usr/share/doc/cnaax/README.md",
            "usr/share/doc/cnaax/INSTALL.md",
            "usr/share/doc/cnaax/PROVENANCE",
        ] {
            assert!(
                contents.contains(required),
                "deb missing {}: {}",
                required,
                contents
            );
        }
        let deb_extract = tmp.join("deb-extract");
        std::fs::create_dir_all(&deb_extract).unwrap();
        let o = Command::new("dpkg-deb")
            .arg("-x")
            .arg(&deb)
            .arg(&deb_extract)
            .output()
            .unwrap();
        assert!(
            o.status.success(),
            "dpkg-deb -x failed: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        let packaged_license =
            std::fs::read_to_string(format!("{}/usr/share/doc/cnaax/LICENSE", deb_extract))
                .unwrap();
        let repo_license = std::fs::read_to_string(root.join("LICENSE")).unwrap();
        assert_eq!(packaged_license, repo_license);
        let packaged_provenance =
            std::fs::read_to_string(format!("{}/usr/share/doc/cnaax/PROVENANCE", deb_extract))
                .unwrap();
        assert!(
            packaged_provenance.contains("version=1.3.5"),
            "{}",
            packaged_provenance
        );
        assert!(
            packaged_provenance.contains("license=LicenseRef-CSL-1.0-Draft"),
            "{}",
            packaged_provenance
        );
        let copyright =
            std::fs::read_to_string(format!("{}/usr/share/doc/cnaax/copyright", deb_extract))
                .unwrap();
        assert!(
            copyright.contains("LicenseRef-CSL-1.0-Draft"),
            "{}",
            copyright
        );
    }

    if has_rpm {
        assert!(sums.contains(".x86_64.rpm"), "{}", sums);
        let rpm = std::fs::read_dir(&out)
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| {
                p.file_name()
                    .map(|n| n.to_string_lossy().ends_with(".rpm"))
                    .unwrap_or(false)
            })
            .expect("rpm package");
        let info = Command::new("rpm")
            .args([
                "-qp",
                "--qf",
                "%{NAME} %{VERSION} %{RELEASE} %{ARCH} %{LICENSE}\\n",
            ])
            .arg(&rpm)
            .output()
            .unwrap();
        assert!(info.status.success());
        assert_eq!(
            String::from_utf8_lossy(&info.stdout).trim(),
            "cnaax 1.3.5 1 x86_64 LicenseRef-CSL-1.0-Draft"
        );
        let contents = Command::new("rpm").arg("-qpl").arg(&rpm).output().unwrap();
        assert!(contents.status.success());
        let contents = String::from_utf8_lossy(&contents.stdout);
        for required in [
            "/usr/bin/cnaax",
            "/usr/share/cnaax/rules/ssh/CNAAX-SSH-001.yaml",
            "/usr/share/cnaax/profiles/standard.yaml",
            "/usr/share/licenses/cnaax/LICENSE",
            "/usr/share/doc/cnaax/README.md",
            "/usr/share/doc/cnaax/INSTALL.md",
            "/usr/share/doc/cnaax/PROVENANCE",
        ] {
            assert!(
                contents.contains(required),
                "rpm missing {}: {}",
                required,
                contents
            );
        }
    }

    let verify = Command::new("sha256sum")
        .args(["-c", "SHA256SUMS"])
        .current_dir(&out)
        .output()
        .unwrap();
    assert!(
        verify.status.success(),
        "sha256sum -c failed: {}",
        String::from_utf8_lossy(&verify.stderr)
    );

    let out2 = tmp.join("dist2");
    let o = build(&out2);
    assert_eq!(
        o.status.code(),
        Some(0),
        "second package build failed: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    for entry in std::fs::read_dir(&out).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy();
        if name == "SHA256SUMS" || name.ends_with(".sha256") {
            continue;
        }
        let other = Path::new(&out2).join(name.as_ref());
        assert_eq!(
            std::fs::read(&path).unwrap(),
            std::fs::read(&other).unwrap(),
            "artifact is not reproducible: {}",
            name
        );
    }

    let extract = tmp.join("extract");
    std::fs::create_dir_all(&extract).unwrap();
    let o = Command::new("tar")
        .args(["-xzf", &tarball.to_string_lossy()])
        .arg("-C")
        .arg(&extract)
        .output()
        .unwrap();
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let bundle = std::fs::read_dir(&extract)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.is_dir())
        .expect("extracted bundle directory");
    let bundle_str = bundle.to_string_lossy().to_string();

    for required in [
        "bin/cnaax",
        "rules",
        "profiles",
        "LICENSE",
        "README.md",
        "INSTALL.md",
        "VERSION",
        "PROVENANCE",
        "scripts/install.sh",
        "scripts/uninstall.sh",
    ] {
        assert!(
            bundle.join(required).exists(),
            "release artifact missing {}",
            required
        );
    }

    let home = tmp.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let prefix = tmp.join("prefix");
    let state = tmp.join("state");
    let install = format!("{}/scripts/install.sh", bundle_str);
    let uninstall = format!("{}/scripts/uninstall.sh", bundle_str);
    let o = run(
        &install,
        &bundle_str,
        &home,
        &["--prefix", &prefix, "--state-dir", &state],
    );
    assert_eq!(
        o.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    let installed_bin = format!("{}/bin/cnaax", prefix);
    assert!(Path::new(&installed_bin).is_file());
    let o = Command::new(&installed_bin)
        .arg("version")
        .env("HOME", &home)
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&o.stdout).contains("CNAAX 1.3.5"));

    let o = run(
        &uninstall,
        &bundle_str,
        &home,
        &["--state-dir", &state, "--purge", "--yes"],
    );
    assert_eq!(
        o.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(!Path::new(&installed_bin).exists());
    assert!(!Path::new(&state).exists());
}

fn summary_contains(dir: &str, needle: &str) -> bool {
    std::fs::read_to_string(format!("{}/SHA256SUMS", dir))
        .map(|s| s.contains(needle))
        .unwrap_or(false)
}
