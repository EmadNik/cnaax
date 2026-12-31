#![allow(dead_code)]

use cnaax::fsutil::{DirEntryInfo, FileStat, Fs};
use cnaax::run::{RunResult, Runner};
use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Create a unique temporary directory without external crates.
pub fn temp_dir(prefix: &str) -> PathBuf {
    let n = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "cnaax-test-{}-{}-{}-{}",
        prefix,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos(),
        n
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

pub struct TempDir {
    pub path: PathBuf,
}

impl TempDir {
    pub fn new(prefix: &str) -> Self {
        Self {
            path: temp_dir(prefix),
        }
    }

    pub fn str(&self) -> String {
        self.path.to_string_lossy().to_string()
    }

    pub fn join(&self, rel: &str) -> String {
        self.path.join(rel).to_string_lossy().to_string()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[derive(Clone)]
pub struct ScriptRunner {
    pub responses: BTreeMap<String, RunResult>,
    pub calls: std::sync::Arc<Mutex<Vec<String>>>,
}

impl ScriptRunner {
    pub fn new() -> Self {
        Self {
            responses: BTreeMap::new(),
            calls: std::sync::Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn with(mut self, key: &str, res: RunResult) -> Self {
        self.responses.insert(key.to_string(), res);
        self
    }

    pub fn ok(mut self, key: &str, stdout: &str) -> Self {
        self.responses.insert(
            key.to_string(),
            RunResult {
                exit_code: 0,
                stdout: stdout.to_string(),
                stderr: String::new(),
                duration: std::time::Duration::ZERO,
                err: None,
            },
        );
        self
    }

    pub fn code(mut self, key: &str, code: i32) -> Self {
        self.responses.insert(
            key.to_string(),
            RunResult {
                exit_code: code,
                stdout: String::new(),
                stderr: String::new(),
                duration: std::time::Duration::ZERO,
                err: if code == 0 {
                    None
                } else {
                    Some(format!("exit status {}", code))
                },
            },
        );
        self
    }

    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }
}

impl Runner for ScriptRunner {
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
            duration: std::time::Duration::ZERO,
            err: Some(format!("command not found: {}", name)),
        }
    }
}

#[derive(Debug, Clone)]
enum Node {
    File {
        data: Vec<u8>,
        mode: u32,
        uid: i64,
        gid: i64,
    },
    Dir,
}

fn nf() -> io::Error {
    io::Error::new(io::ErrorKind::NotFound, "no such file or directory")
}

fn parent_exists(tree: &BTreeMap<String, Node>, path: &str) -> bool {
    let parent = cnaax::util::dir_path(path);
    parent == "." || parent == "/" || matches!(tree.get(&parent), Some(Node::Dir))
}

/// In-memory filesystem used by engine and loader tests.
#[derive(Default)]
pub struct MemoryFs {
    nodes: Mutex<BTreeMap<String, Node>>,
}

impl MemoryFs {
    pub fn new() -> Self {
        let mut m = BTreeMap::new();
        m.insert("/".to_string(), Node::Dir);
        Self {
            nodes: Mutex::new(m),
        }
    }

    pub fn add_file(&self, path: &str, data: &str, mode: u32) {
        self.add_file_uid_gid(path, data.as_bytes(), mode, 0, 0);
    }

    pub fn add_file_uid_gid(&self, path: &str, data: &[u8], mode: u32, uid: i64, gid: i64) {
        let mut tree = self.nodes.lock().unwrap();
        let mut cur = String::new();
        if path.starts_with('/') {
            cur.push('/');
        }
        let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
        for (i, part) in parts.iter().enumerate() {
            if !cur.is_empty() && !cur.ends_with('/') {
                cur.push('/');
            }
            cur.push_str(part);
            if i + 1 == parts.len() {
                tree.insert(
                    cur.clone(),
                    Node::File {
                        data: data.to_vec(),
                        mode,
                        uid,
                        gid,
                    },
                );
            } else if !tree.contains_key(&cur) {
                tree.insert(cur.clone(), Node::Dir);
            }
        }
    }

    pub fn add_dir(&self, path: &str) {
        let mut tree = self.nodes.lock().unwrap();
        let mut cur = String::new();
        if path.starts_with('/') {
            cur.push('/');
        }
        for part in path.split('/').filter(|p| !p.is_empty()) {
            if !cur.is_empty() && !cur.ends_with('/') {
                cur.push('/');
            }
            cur.push_str(part);
            tree.entry(cur.clone()).or_insert(Node::Dir);
        }
    }

    pub fn file_data(&self, path: &str) -> Option<Vec<u8>> {
        match self.nodes.lock().unwrap().get(path) {
            Some(Node::File { data, .. }) => Some(data.clone()),
            _ => None,
        }
    }

    pub fn file_mode(&self, path: &str) -> Option<u32> {
        match self.nodes.lock().unwrap().get(path) {
            Some(Node::File { mode, .. }) => Some(*mode),
            _ => None,
        }
    }

    pub fn entries(&self) -> Vec<String> {
        self.nodes.lock().unwrap().keys().cloned().collect()
    }

    pub fn remove_node_for_test(&self, path: &str) {
        self.nodes.lock().unwrap().remove(path);
    }
}

impl Fs for MemoryFs {
    fn read_file(&self, path: &str) -> io::Result<Vec<u8>> {
        match self.nodes.lock().unwrap().get(path) {
            Some(Node::File { data, .. }) => Ok(data.clone()),
            _ => Err(nf()),
        }
    }

    fn write_file(&self, path: &str, data: &[u8], mode: u32) -> io::Result<()> {
        let mut tree = self.nodes.lock().unwrap();
        if !parent_exists(&tree, path) {
            return Err(nf());
        }
        match tree.get_mut(path) {
            Some(Node::File { data: d, .. }) => {
                *d = data.to_vec();
            }
            _ => {
                tree.insert(
                    path.to_string(),
                    Node::File {
                        data: data.to_vec(),
                        mode,
                        uid: 0,
                        gid: 0,
                    },
                );
            }
        }
        Ok(())
    }

    fn atomic_write(
        &self,
        path: &str,
        data: &[u8],
        mode: u32,
        uid: i64,
        gid: i64,
    ) -> io::Result<()> {
        let dir = cnaax::util::dir_path(path);
        self.mkdir_all(&dir, 0o755)?;
        let mut tree = self.nodes.lock().unwrap();
        let (u, g) = if uid >= 0 && gid >= 0 {
            (uid, gid)
        } else {
            match tree.get(path) {
                Some(Node::File { uid, gid, .. }) => (*uid, *gid),
                _ => (uid, gid),
            }
        };
        tree.insert(
            path.to_string(),
            Node::File {
                data: data.to_vec(),
                mode,
                uid: u,
                gid: g,
            },
        );
        Ok(())
    }

    fn stat(&self, path: &str) -> io::Result<FileStat> {
        match self.nodes.lock().unwrap().get(path) {
            Some(Node::File {
                data,
                mode,
                uid,
                gid,
            }) => Ok(FileStat {
                mode: *mode & 0o777,
                uid: *uid as u32,
                gid: *gid as u32,
                size: data.len() as u64,
                is_dir: false,
                is_file: true,
            }),
            Some(Node::Dir) => Ok(FileStat {
                mode: 0o755,
                uid: 0,
                gid: 0,
                size: 0,
                is_dir: true,
                is_file: false,
            }),
            None => Err(nf()),
        }
    }

    fn exists(&self, path: &str) -> io::Result<bool> {
        Ok(self.nodes.lock().unwrap().contains_key(path))
    }

    fn mkdir_all(&self, path: &str, mode: u32) -> io::Result<()> {
        if path.is_empty() {
            return Err(nf());
        }
        let mut tree = self.nodes.lock().unwrap();
        let mut cur = String::new();
        if path.starts_with('/') {
            cur.push('/');
        }
        for part in path.split('/').filter(|p| !p.is_empty()) {
            if !cur.is_empty() && !cur.ends_with('/') {
                cur.push('/');
            }
            cur.push_str(part);
            match tree.get(&cur) {
                Some(Node::File { .. }) => {
                    return Err(io::Error::new(
                        io::ErrorKind::NotADirectory,
                        "not a directory",
                    ));
                }
                _ => {
                    tree.entry(cur.clone()).or_insert(Node::Dir);
                }
            }
        }
        let _ = mode;
        Ok(())
    }

    fn rename(&self, old: &str, new: &str) -> io::Result<()> {
        let mut tree = self.nodes.lock().unwrap();
        let node = tree.remove(old).ok_or_else(nf)?;
        tree.insert(new.to_string(), node);
        Ok(())
    }

    fn remove(&self, path: &str) -> io::Result<()> {
        let mut tree = self.nodes.lock().unwrap();
        match tree.get(path) {
            Some(Node::File { .. }) => {
                tree.remove(path);
                Ok(())
            }
            Some(Node::Dir) => {
                let prefix = format!("{}/", path.trim_end_matches('/'));
                if tree.keys().any(|k| k != path && k.starts_with(&prefix)) {
                    return Err(io::Error::other("directory not empty"));
                }
                tree.remove(path);
                Ok(())
            }
            None => Err(nf()),
        }
    }

    fn chmod(&self, path: &str, mode: u32) -> io::Result<()> {
        let mut tree = self.nodes.lock().unwrap();
        match tree.get_mut(path) {
            Some(Node::File { mode: m, .. }) => {
                *m = mode & 0o777;
                Ok(())
            }
            _ => Err(nf()),
        }
    }

    fn chown(&self, path: &str, uid: i64, gid: i64) -> io::Result<()> {
        let mut tree = self.nodes.lock().unwrap();
        match tree.get_mut(path) {
            Some(Node::File { uid: u, gid: g, .. }) => {
                if uid >= 0 {
                    *u = uid;
                }
                if gid >= 0 {
                    *g = gid;
                }
                Ok(())
            }
            _ => Err(nf()),
        }
    }

    fn read_dir(&self, path: &str) -> io::Result<Vec<DirEntryInfo>> {
        let tree = self.nodes.lock().unwrap();
        match tree.get(path) {
            Some(Node::Dir) => {}
            _ => return Err(nf()),
        }
        let base = path.trim_end_matches('/');
        let mut out = Vec::new();
        for (k, v) in tree.iter() {
            if k == path || k == "/" {
                continue;
            }
            let rest = if base.is_empty() {
                k.trim_start_matches('/')
            } else if let Some(r) = k.strip_prefix(base) {
                r.trim_start_matches('/')
            } else {
                continue;
            };
            if rest.is_empty() || rest.contains('/') {
                continue;
            }
            out.push(DirEntryInfo {
                name: rest.to_string(),
                is_dir: matches!(v, Node::Dir),
            });
        }
        out.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(out)
    }
}
