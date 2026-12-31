use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::os::unix::io::AsRawFd;

#[derive(Debug, Clone)]
pub struct FileStat {
    pub mode: u32,
    pub uid: u32,
    pub gid: u32,
    pub size: u64,
    pub is_dir: bool,
    pub is_file: bool,
}

#[derive(Debug, Clone)]
pub struct DirEntryInfo {
    pub name: String,
    pub is_dir: bool,
}

pub trait Fs: Send + Sync {
    fn read_file(&self, path: &str) -> io::Result<Vec<u8>>;
    fn write_file(&self, path: &str, data: &[u8], mode: u32) -> io::Result<()>;
    fn atomic_write(
        &self,
        path: &str,
        data: &[u8],
        mode: u32,
        uid: i64,
        gid: i64,
    ) -> io::Result<()>;
    fn stat(&self, path: &str) -> io::Result<FileStat>;
    fn exists(&self, path: &str) -> io::Result<bool>;
    fn mkdir_all(&self, path: &str, mode: u32) -> io::Result<()>;
    fn rename(&self, old: &str, new: &str) -> io::Result<()>;
    fn remove(&self, path: &str) -> io::Result<()>;
    fn chmod(&self, path: &str, mode: u32) -> io::Result<()>;
    fn chown(&self, path: &str, uid: i64, gid: i64) -> io::Result<()>;
    fn read_dir(&self, path: &str) -> io::Result<Vec<DirEntryInfo>>;
    /// Reports whether Stat returned full POSIX metadata (Go's
    /// info.Sys().(*syscall.Stat_t) assertion). Fakes may override.
    fn has_posix_metadata(&self, _path: &str) -> bool {
        true
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct OsFs;

fn map_meta(m: &fs::Metadata) -> FileStat {
    FileStat {
        mode: m.mode() & 0o777,
        uid: m.uid(),
        gid: m.gid(),
        size: m.size(),
        is_dir: m.is_dir(),
        is_file: m.is_file(),
    }
}

/// Format an OS error the way Go's syscall.Errno.Error does (lowercase
/// message without Rust's "(os error N)" suffix).
pub(crate) fn go_err_text(e: &io::Error) -> String {
    if let Some(code) = e.raw_os_error() {
        let s = io::Error::from_raw_os_error(code).to_string();
        let base = s.split(" (os error").next().unwrap_or(&s);
        let mut chars = base.chars();
        return match chars.next() {
            Some(c) => c.to_lowercase().collect::<String>() + chars.as_str(),
            None => base.to_string(),
        };
    }
    e.to_string()
}

pub(crate) fn path_err(op: &str, path: &str, e: io::Error) -> io::Error {
    io::Error::new(e.kind(), format!("{} {}: {}", op, path, go_err_text(&e)))
}

pub(crate) fn path_err2(op: &str, old: &str, new: &str, e: io::Error) -> io::Error {
    io::Error::new(
        e.kind(),
        format!("{} {} {}: {}", op, old, new, go_err_text(&e)),
    )
}

impl Fs for OsFs {
    fn read_file(&self, path: &str) -> io::Result<Vec<u8>> {
        let mut f = File::open(path).map_err(|e| path_err("open", path, e))?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf)
            .map_err(|e| path_err("read", path, e))?;
        Ok(buf)
    }

    fn write_file(&self, path: &str, data: &[u8], mode: u32) -> io::Result<()> {
        let mut opts = OpenOptions::new();
        opts.create(true).write(true).truncate(true).mode(mode);
        let mut f = opts.open(path).map_err(|e| path_err("open", path, e))?;
        // OpenOptions::mode is only a creation hint and is masked by the
        // process umask. Apply the requested mode explicitly so restrictive
        // and permissive umasks, as well as overwrites of existing files,
        // converge on the same authoritative permissions. For backups this
        // keeps the stored copy at 0600 even if the source was broader.
        let rc = unsafe { libc::fchmod(f.as_raw_fd(), mode as libc::mode_t) };
        if rc != 0 {
            return Err(path_err("chmod", path, io::Error::last_os_error()));
        }
        f.write_all(data).map_err(|e| path_err("write", path, e))
    }

    fn atomic_write(
        &self,
        path: &str,
        data: &[u8],
        mode: u32,
        uid: i64,
        gid: i64,
    ) -> io::Result<()> {
        let dir_str = crate::util::dir_path(path);
        create_dir_all_mode(&dir_str, 0o755)?;

        // Mirror os.CreateTemp(dir, ".cnaax-*"): 0600, random decimal suffix,
        // retrying on collision.
        let mut last_err: Option<io::Error> = None;
        let mut opened: Option<(std::path::PathBuf, String, File)> = None;
        for _ in 0..10000 {
            let n: u32 = rand::random();
            let tmp_name = format!(".cnaax-{}", n);
            let tmp_path = crate::util::join_path(&[&dir_str, &tmp_name]);
            match OpenOptions::new()
                .read(true)
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&tmp_path)
            {
                Ok(f) => {
                    opened = Some((std::path::PathBuf::from(&tmp_path), tmp_path, f));
                    break;
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                    last_err = Some(e);
                    continue;
                }
                Err(e) => {
                    return Err(path_err("open", &tmp_path, e));
                }
            }
        }
        let (tmp_path, tmp_display, mut f) = match opened {
            Some(v) => v,
            None => {
                let e = last_err.unwrap_or_else(|| io::Error::from_raw_os_error(libc::EEXIST));
                let probe = crate::util::join_path(&[&dir_str, ".cnaax-*"]);
                return Err(path_err("open", &probe, e));
            }
        };

        let mut result: io::Result<()> = Ok(());
        if let Err(e) = f.write_all(data) {
            result = Err(path_err("write", &tmp_display, e));
        }
        if result.is_ok() {
            let rc = unsafe { libc::fchmod(f.as_raw_fd(), mode as libc::mode_t) };
            if rc != 0 {
                result = Err(path_err("chmod", &tmp_display, io::Error::last_os_error()));
            }
        }
        if result.is_ok() && uid >= 0 && gid >= 0 {
            let rc = unsafe { libc::fchown(f.as_raw_fd(), uid as libc::uid_t, gid as libc::gid_t) };
            if rc != 0 {
                result = Err(path_err("chown", &tmp_display, io::Error::last_os_error()));
            }
        }
        // Take ownership of the raw descriptor so close errors are observable
        // (Go's tmp.Close() returns a PathError on close failure).
        use std::os::unix::io::IntoRawFd;
        let raw = f.into_raw_fd();
        let rc = unsafe { libc::close(raw) };
        if result.is_ok() && rc != 0 {
            result = Err(path_err("close", &tmp_display, io::Error::last_os_error()));
        }
        if result.is_ok() {
            if let Err(e) = fs::rename(&tmp_path, path) {
                result = Err(path_err2("rename", &tmp_display, path, e));
            }
        }
        if result.is_err() {
            let _ = fs::remove_file(&tmp_path);
        }
        result
    }

    fn stat(&self, path: &str) -> io::Result<FileStat> {
        let m = fs::metadata(path).map_err(|e| path_err("stat", path, e))?;
        Ok(map_meta(&m))
    }

    fn exists(&self, path: &str) -> io::Result<bool> {
        match fs::metadata(path) {
            Ok(_) => Ok(true),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(path_err("stat", path, e)),
        }
    }

    fn mkdir_all(&self, path: &str, mode: u32) -> io::Result<()> {
        create_dir_all_mode(path, mode)
    }

    fn rename(&self, old: &str, new: &str) -> io::Result<()> {
        fs::rename(old, new).map_err(|e| path_err2("rename", old, new, e))
    }

    fn remove(&self, path: &str) -> io::Result<()> {
        match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(e) if e.raw_os_error() == Some(libc::EISDIR) => {
                fs::remove_dir(path).map_err(|e| path_err("remove", path, e))
            }
            Err(e) => Err(path_err("remove", path, e)),
        }
    }

    fn chmod(&self, path: &str, mode: u32) -> io::Result<()> {
        fs::set_permissions(path, fs::Permissions::from_mode(mode))
            .map_err(|e| path_err("chmod", path, e))
    }

    fn chown(&self, path: &str, uid: i64, gid: i64) -> io::Result<()> {
        let cpath = std::ffi::CString::new(path)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "invalid path"))?;
        let rc = unsafe { libc::chown(cpath.as_ptr(), uid as libc::uid_t, gid as libc::gid_t) };
        if rc != 0 {
            return Err(path_err("chown", path, io::Error::last_os_error()));
        }
        Ok(())
    }

    fn read_dir(&self, path: &str) -> io::Result<Vec<DirEntryInfo>> {
        let mut out = Vec::new();
        // Go 1.26 os.ReadDir on a non-directory reports
        // "open <path>: not a directory".
        let rd = fs::read_dir(path).map_err(|e| path_err("open", path, e))?;
        for entry in rd {
            let entry = entry.map_err(|e| path_err("readdirent", path, e))?;
            let name = entry.file_name().to_string_lossy().to_string();
            let is_dir = entry
                .file_type()
                .map_err(|e| path_err("stat", path, e))?
                .is_dir();
            out.push(DirEntryInfo { name, is_dir });
        }
        out.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(out)
    }
}

pub fn create_dir_all_mode(path: &str, mode: u32) -> io::Result<()> {
    // Mirrors Go's os.MkdirAll algorithm, including its error paths.
    if let Ok(meta) = fs::metadata(path) {
        if meta.is_dir() {
            return Ok(());
        }
        return Err(path_err(
            "mkdir",
            path,
            io::Error::from_raw_os_error(libc::ENOTDIR),
        ));
    }

    let bytes = path.as_bytes();
    let mut i: isize = bytes.len() as isize - 1;
    while i >= 0 && bytes[i as usize] == b'/' {
        i -= 1;
    }
    while i >= 0 && bytes[i as usize] != b'/' {
        i -= 1;
    }
    if i < 0 {
        i = 0;
    }
    let parent = &path[..i as usize];
    if !parent.is_empty() {
        create_dir_all_mode(parent, mode)?;
    }

    match fs::DirBuilder::new().mode(mode).create(path) {
        Ok(()) => Ok(()),
        Err(err) => {
            // Handle arguments like "foo/." by double-checking that the
            // directory does not exist (Go uses Lstat here).
            if let Ok(meta) = fs::symlink_metadata(path) {
                if meta.is_dir() {
                    return Ok(());
                }
            }
            Err(path_err("mkdir", path, err))
        }
    }
}

#[allow(dead_code)]
pub fn open_read(path: &str) -> io::Result<File> {
    File::open(path)
}
