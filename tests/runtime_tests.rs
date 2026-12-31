mod common;

use cnaax::fsutil::{Fs, OsFs};
use cnaax::run::{ExecRunner, Runner};
use common::TempDir;
use std::os::unix::fs::PermissionsExt;

fn write_script(dir: &TempDir, name: &str, body: &str) -> String {
    let path = dir.join(name);
    std::fs::write(&path, format!("#!/bin/sh\n{}\n", body)).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

#[test]
fn fsutil_read_errors_and_exists() {
    let tmp = TempDir::new("fs-read");
    let file = tmp.join("file");
    std::fs::write(&file, b"abc").unwrap();
    let fs = OsFs;

    assert_eq!(fs.read_file(&file).unwrap(), b"abc");
    assert!(fs.exists(&file).unwrap());
    let missing = tmp.join("missing");
    assert!(!fs.exists(&missing).unwrap());
    assert_eq!(
        fs.read_file(&missing).unwrap_err().to_string(),
        format!("open {}: no such file or directory", missing)
    );
    assert_eq!(
        fs.read_file(&tmp.str()).unwrap_err().to_string(),
        format!("read {}: is a directory", tmp.str())
    );
    assert_eq!(
        fs.read_dir(&missing).unwrap_err().to_string(),
        format!("open {}: no such file or directory", missing)
    );
    assert_eq!(
        fs.read_dir(&file).unwrap_err().to_string(),
        format!("open {}: not a directory", file)
    );
    assert_eq!(
        fs.stat(&missing).unwrap_err().to_string(),
        format!("stat {}: no such file or directory", missing)
    );
    assert_eq!(
        fs.remove(&missing).unwrap_err().to_string(),
        format!("remove {}: no such file or directory", missing)
    );
}

#[test]
fn fsutil_read_dir_sorted_and_mkdir_all() {
    let tmp = TempDir::new("fs-dir");
    let fs = OsFs;
    std::fs::create_dir(tmp.join("bdir")).unwrap();
    std::fs::write(tmp.join("afile"), b"x").unwrap();
    let entries = fs.read_dir(&tmp.str()).unwrap();
    let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, vec!["afile", "bdir"]);
    assert!(!entries[0].is_dir);
    assert!(entries[1].is_dir);

    let nested = tmp.join("a/b/c");
    fs.mkdir_all(&nested, 0o700).unwrap();
    assert!(std::path::Path::new(&nested).is_dir());

    // MkdirAll over an existing regular file fails with ENOTDIR.
    let err = fs.mkdir_all(&tmp.join("afile"), 0o755).unwrap_err();
    assert!(err.to_string().contains("not a directory"), "err = {}", err);
}

#[test]
fn fsutil_atomic_write_creates_parents_and_sets_mode() {
    let tmp = TempDir::new("fs-atomic");
    let fs = OsFs;
    let target = tmp.join("nested/dir/file.conf");
    let uid = unsafe { libc::getuid() as i64 };
    let gid = unsafe { libc::getgid() as i64 };
    fs.atomic_write(&target, b"payload\x00data", 0o640, uid, gid)
        .unwrap();
    assert_eq!(std::fs::read(&target).unwrap(), b"payload\x00data");
    let meta = std::fs::metadata(&target).unwrap();
    assert_eq!(meta.permissions().mode() & 0o777, 0o640);

    // Overwrite atomically, -1 skips chown.
    fs.atomic_write(&target, b"second", 0o600, -1, -1).unwrap();
    assert_eq!(std::fs::read(&target).unwrap(), b"second");
    assert_eq!(
        std::fs::metadata(&target).unwrap().permissions().mode() & 0o777,
        0o600
    );
    // No temporary files should remain.
    let names: Vec<String> = std::fs::read_dir(tmp.join("nested/dir"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    assert_eq!(names, vec!["file.conf"]);
}

#[test]
fn fsutil_atomic_write_cleans_up_on_rename_failure() {
    let tmp = TempDir::new("fs-atomic-fail");
    let fs = OsFs;
    // Target is a non-empty directory so rename must fail.
    let target = tmp.join("targetdir");
    std::fs::create_dir_all(format!("{}/inside", target)).unwrap();
    let err = fs
        .atomic_write(&target, b"data", 0o600, -1, -1)
        .unwrap_err();
    assert!(err.to_string().starts_with("rename "), "err = {}", err);
    assert!(err.to_string().contains("targetdir"), "err = {}", err);
    // .cnaax-* temp file cleaned up.
    let leftovers: Vec<String> = std::fs::read_dir(tmp.str())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .filter(|n| n.starts_with(".cnaax-"))
        .collect();
    assert!(leftovers.is_empty(), "leftovers: {:?}", leftovers);
}

#[test]
fn fsutil_write_file_and_remove_directory() {
    let tmp = TempDir::new("fs-write");
    let fs = OsFs;
    let path = tmp.join("out.txt");
    fs.write_file(&path, b"hello", 0o644).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"hello");
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o644
    );
    let d = tmp.join("emptydir");
    fs.mkdir_all(&d, 0o755).unwrap();
    fs.remove(&d).unwrap();
    assert!(!std::path::Path::new(&d).exists());
}

#[test]
fn exec_runner_stdout_stderr_exit_and_args() {
    let tmp = TempDir::new("run");
    let script = write_script(
        &tmp,
        "echo.sh",
        "printf 'out:%s:%s' \"$1\" \"$2\"; printf 'err-line\\n' >&2; exit \"$3\"",
    );
    let runner = ExecRunner::default();
    let res = runner.run(&script, &["a", "b", "0"]);
    assert_eq!(res.exit_code, 0);
    assert!(res.err.is_none());
    assert_eq!(res.stdout, "out:a:b");
    assert_eq!(res.stderr, "err-line\n");

    let res = runner.run(&script, &["a", "b", "7"]);
    assert_eq!(res.exit_code, 7);
    assert_eq!(res.err.as_deref(), Some("exit status 7"));
    assert_eq!(res.stdout, "out:a:b");
}

#[test]
fn exec_runner_not_found_and_timeout() {
    let _tmp = TempDir::new("run-errors");
    let runner = ExecRunner::default();
    let res = runner.run("cnaax-no-such-command-xyz", &[]);
    assert_eq!(res.exit_code, 127);
    assert!(
        res.err
            .as_deref()
            .unwrap_or("")
            .contains("executable file not found in $PATH"),
        "err = {:?}",
        res.err
    );

    let timed = ExecRunner::with_timeout(std::time::Duration::from_millis(100));
    let start = std::time::Instant::now();
    let res = timed.run("/bin/sleep", &["5"]);
    assert!(start.elapsed() < std::time::Duration::from_secs(3));
    assert_eq!(res.exit_code, -1);
    assert_eq!(res.err.as_deref(), Some("signal: killed"));
}

#[test]
fn fsutil_write_file_mode_overwrites_existing_file() {
    let tmp = TempDir::new("fs-write-overwrite");
    let fs = OsFs;
    let path = tmp.join("existing.txt");
    std::fs::write(&path, b"old").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();

    fs.write_file(&path, b"new", 0o600).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"new");
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );

    fs.write_file(&path, b"again", 0o644).unwrap();
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o644
    );
}
