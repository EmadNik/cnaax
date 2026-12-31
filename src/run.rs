use crate::fsutil::go_err_text;
use crate::util::go_quote;
use std::ffi::OsStr;
use std::io::Read;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Default)]
pub struct RunResult {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    pub duration: Duration,
    pub err: Option<String>,
}

pub trait Runner: Send + Sync {
    fn run(&self, name: &str, args: &[&str]) -> RunResult;
}

#[derive(Debug, Clone)]
pub struct ExecRunner {
    pub timeout: Duration,
}

impl Default for ExecRunner {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(30),
        }
    }
}

impl ExecRunner {
    pub fn with_timeout(timeout: Duration) -> Self {
        Self { timeout }
    }
}

fn is_executable_file(path: &Path) -> bool {
    match std::fs::metadata(path) {
        Ok(m) => m.is_file() && (m.permissions().mode() & 0o111) != 0,
        Err(_) => false,
    }
}

fn execerrdot_disabled() -> bool {
    match std::env::var("GODEBUG") {
        Ok(v) => v.split(',').any(|part| part == "execerrdot=0"),
        Err(_) => false,
    }
}

enum LookResult {
    Found(PathBuf),
    NotFound,
    Dot,
}

/// Mirrors exec.LookPath on Unix.
fn go_look_path(name: &str) -> LookResult {
    if name.contains('/') {
        let p = PathBuf::from(name);
        return if is_executable_file(&p) {
            LookResult::Found(p)
        } else {
            LookResult::NotFound
        };
    }
    let path = match std::env::var_os("PATH") {
        Some(p) => p,
        None => return LookResult::NotFound,
    };
    let bytes = path.as_bytes();
    if bytes.is_empty() {
        return LookResult::NotFound;
    }
    for part in bytes.split(|&b| b == b':') {
        let dir: &[u8] = if part.is_empty() { b"." } else { part };
        let mut candidate = Vec::with_capacity(dir.len() + 1 + name.len());
        candidate.extend_from_slice(dir);
        if !candidate.ends_with(b"/") {
            candidate.push(b'/');
        }
        candidate.extend_from_slice(name.as_bytes());
        let p = PathBuf::from(OsStr::from_bytes(&candidate));
        if !is_executable_file(&p) {
            continue;
        }
        if !dir.starts_with(b"/") && !execerrdot_disabled() {
            return LookResult::Dot;
        }
        return LookResult::Found(p);
    }
    LookResult::NotFound
}

fn signal_error_name(sig: i32) -> String {
    match sig {
        1 => "hangup".into(),
        2 => "interrupt".into(),
        3 => "quit".into(),
        6 => "aborted".into(),
        9 => "killed".into(),
        11 => "segmentation fault".into(),
        13 => "broken pipe".into(),
        14 => "alarm clock".into(),
        15 => "terminated".into(),
        s => format!("signal {}", s),
    }
}

impl Runner for ExecRunner {
    fn run(&self, name: &str, args: &[&str]) -> RunResult {
        let started = Instant::now();
        let timeout = if self.timeout.is_zero() {
            Duration::from_secs(30)
        } else {
            self.timeout
        };

        let program: PathBuf;
        let mut display_name = name.to_string();
        if name.contains('/') {
            program = PathBuf::from(name);
        } else {
            match go_look_path(name) {
                LookResult::Found(p) => {
                    display_name = p.to_string_lossy().to_string();
                    program = p;
                }
                LookResult::Dot => {
                    return RunResult {
                        exit_code: 127,
                        stdout: String::new(),
                        stderr: String::new(),
                        duration: started.elapsed(),
                        err: Some(format!(
                            "exec: {}: cannot run executable found relative to current directory",
                            go_quote(name)
                        )),
                    };
                }
                LookResult::NotFound => {
                    return RunResult {
                        exit_code: 127,
                        stdout: String::new(),
                        stderr: String::new(),
                        duration: started.elapsed(),
                        err: Some(format!(
                            "exec: {}: executable file not found in $PATH",
                            go_quote(name)
                        )),
                    };
                }
            }
        }

        let mut cmd = Command::new(&program);
        cmd.args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                return RunResult {
                    exit_code: 127,
                    stdout: String::new(),
                    stderr: String::new(),
                    duration: started.elapsed(),
                    err: Some(format!("fork/exec {}: {}", display_name, go_err_text(&e))),
                };
            }
        };
        let stdout_handle = child.stdout.take().map(|mut s| {
            std::thread::spawn(move || {
                let mut buf = Vec::new();
                let _ = s.read_to_end(&mut buf);
                buf
            })
        });
        let stderr_handle = child.stderr.take().map(|mut s| {
            std::thread::spawn(move || {
                let mut buf = Vec::new();
                let _ = s.read_to_end(&mut buf);
                buf
            })
        });

        let mut status = None;
        let mut timed_out = false;
        loop {
            match child.try_wait() {
                Ok(Some(s)) => {
                    status = Some(s);
                    break;
                }
                Ok(None) => {
                    if started.elapsed() >= timeout {
                        let _ = child.kill();
                        timed_out = true;
                        status = child.wait().ok();
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
        let stdout = stdout_handle
            .and_then(|h| h.join().ok())
            .map(|b| String::from_utf8_lossy(&b).to_string())
            .unwrap_or_default();
        let stderr = stderr_handle
            .and_then(|h| h.join().ok())
            .map(|b| String::from_utf8_lossy(&b).to_string())
            .unwrap_or_default();
        let (exit_code, err) = if timed_out {
            (-1, Some("signal: killed".to_string()))
        } else {
            match status {
                Some(s) => {
                    if let Some(code) = s.code() {
                        if code == 0 {
                            (0, None)
                        } else {
                            (code, Some(format!("exit status {}", code)))
                        }
                    } else {
                        let sig = s.signal().unwrap_or(0);
                        (-1, Some(format!("signal: {}", signal_error_name(sig))))
                    }
                }
                None => (-1, Some("wait: no child processes".to_string())),
            }
        };
        RunResult {
            exit_code,
            stdout,
            stderr,
            duration: started.elapsed(),
            err,
        }
    }
}

pub fn arc_exec() -> Arc<dyn Runner> {
    Arc::new(ExecRunner::default())
}

#[cfg(test)]
pub struct FakeRunner {
    pub responses: std::collections::HashMap<String, RunResult>,
    pub calls: std::sync::Mutex<Vec<String>>,
}

#[cfg(test)]
impl Default for FakeRunner {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
impl FakeRunner {
    pub fn new() -> Self {
        Self {
            responses: Default::default(),
            calls: Default::default(),
        }
    }
    pub fn add(&mut self, key: &str, res: RunResult) {
        self.responses.insert(key.to_string(), res);
    }
}

#[cfg(test)]
impl Runner for FakeRunner {
    fn run(&self, name: &str, args: &[&str]) -> RunResult {
        let key = if args.is_empty() {
            name.to_string()
        } else {
            format!("{} {}", name, args.join(" "))
        };
        self.calls.lock().unwrap().push(key.clone());
        if let Some(r) = self.responses.get(&key) {
            return r.clone();
        }
        if let Some(r) = self.responses.get(name) {
            return r.clone();
        }
        RunResult {
            exit_code: 127,
            stdout: String::new(),
            stderr: String::new(),
            duration: Duration::ZERO,
            err: Some(format!("command not found: {}", name)),
        }
    }
}
