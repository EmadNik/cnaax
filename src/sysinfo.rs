use crate::model::*;
use crate::run::Runner;
use chrono::Utc;
use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

fn exists(path: &str) -> bool {
    Path::new(path).exists()
}

fn dir_exists(path: &str) -> bool {
    Path::new(path).is_dir()
}

pub fn discover(runner: &dyn Runner) -> SystemSnapshot {
    let mut snap = SystemSnapshot {
        collected_at: Utc::now(),
        ..Default::default()
    };
    snap.os = read_os_release();
    snap.kernel = read_kernel(runner);
    snap.systemd = dir_exists("/run/systemd/system");
    snap.package_manager = detect_package_manager(&snap.os.id, &snap.os.id_like, &exists);
    snap.users = parse_passwd();
    snap.services = list_services(runner);
    snap.firewall = detect_firewall(runner);
    snap.ssh = detect_ssh();
    snap.mac = detect_mac();
    snap.filesystems = parse_mounts();
    if let Some(host) = go_hostname() {
        snap.kernel.hostname = host.clone();
        snap.os.hostname = host;
    }
    snap
}

/// Mirrors os.Hostname on Linux: prefer uname(2) nodename unless it looks
/// truncated, then fall back to /proc/sys/kernel/hostname.
fn go_hostname() -> Option<String> {
    let mut uts: libc::utsname = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::uname(&mut uts) };
    let nodename = unsafe {
        let ptr = uts.nodename.as_ptr() as *const u8;
        let mut len = 0usize;
        while len < uts.nodename.len() && *ptr.add(len) != 0 {
            len += 1;
        }
        std::slice::from_raw_parts(ptr, len)
    };
    let name = String::from_utf8_lossy(nodename).to_string();
    if rc == 0 && !name.is_empty() && name.len() < 64 {
        return Some(name);
    }
    let mut data = fs::read("/proc/sys/kernel/hostname").ok()?;
    if data.last() == Some(&b'\n') {
        data.pop();
    }
    Some(String::from_utf8_lossy(&data).to_string())
}

fn read_os_release() -> OSInfo {
    let bytes = match fs::read("/etc/os-release") {
        Ok(d) => d,
        Err(_) => return OSInfo::default(),
    };
    parse_os_release_data(&String::from_utf8_lossy(&bytes))
}

fn parse_os_release_data(data: &str) -> OSInfo {
    let mut info = OSInfo::default();
    for raw in data.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.splitn(2, '=');
        let key = match parts.next() {
            Some(k) => k.trim(),
            None => continue,
        };
        let val = match parts.next() {
            Some(v) => v
                .trim()
                .trim_matches(|c| c == '\'' || c == '"')
                .to_string(),
            None => continue,
        };
        match key {
            "ID" => info.id = val.to_lowercase(),
            "ID_LIKE" => info.id_like = val.to_lowercase(),
            "NAME" => info.name = val,
            "VERSION_ID" => info.version = val,
            "PRETTY_NAME" => info.pretty = val,
            _ => {}
        }
    }
    info
}

fn read_kernel(runner: &dyn Runner) -> KernelInfo {
    let mut k = KernelInfo::default();
    let res = runner.run("uname", &["-r"]);
    if res.exit_code == 0 {
        k.release = res.stdout.trim().to_string();
    }
    let res = runner.run("uname", &["-m"]);
    if res.exit_code == 0 {
        k.architecture = res.stdout.trim().to_string();
    }
    k
}

pub fn detect_package_manager(id: &str, id_like: &str, exists: &dyn Fn(&str) -> bool) -> String {
    let id = id.trim().to_lowercase();
    let id_like = id_like.trim().to_lowercase();
    let one_of = |keys: &[&str]| -> bool {
        for k in keys {
            if id == *k {
                return true;
            }
            if !id_like.is_empty() {
                for part in id_like.split_whitespace() {
                    if part == *k {
                        return true;
                    }
                }
            }
        }
        false
    };
    if one_of(&["fedora", "rhel", "rocky", "almalinux", "centos", "ol", "amzn"]) {
        if exists("/usr/bin/dnf") { return "dnf".into(); }
        if exists("/usr/bin/yum") { return "yum".into(); }
        if exists("/usr/bin/rpm") { return "rpm".into(); }
    } else if one_of(&["debian", "ubuntu", "linuxmint", "kali", "pop", "elementary"]) {
        if exists("/usr/bin/apt") || exists("/usr/bin/apt-get") || exists("/usr/bin/dpkg") {
            return "dpkg/apt".into();
        }
    } else if one_of(&["alpine"]) {
        if exists("/sbin/apk") || exists("/usr/sbin/apk") {
            return "apk".into();
        }
    } else if one_of(&["opensuse", "suse", "sled", "sles"]) {
        if exists("/usr/bin/zypper") { return "zypper".into(); }
    } else if one_of(&["arch", "manjaro"]) {
        if exists("/usr/bin/pacman") { return "pacman".into(); }
    }
    if exists("/usr/bin/dnf") { return "dnf".into(); }
    if exists("/usr/bin/apt") || exists("/usr/bin/apt-get") || exists("/usr/bin/dpkg") { return "dpkg/apt".into(); }
    if exists("/usr/bin/yum") { return "yum".into(); }
    if exists("/sbin/apk") || exists("/usr/sbin/apk") { return "apk".into(); }
    if exists("/usr/bin/zypper") { return "zypper".into(); }
    if exists("/usr/bin/pacman") { return "pacman".into(); }
    if exists("/usr/bin/rpm") { return "rpm".into(); }
    "unknown".into()
}

fn parse_passwd() -> Vec<UserInfo> {
    let bytes = match fs::read("/etc/passwd") {
        Ok(d) => d,
        Err(_) => return Vec::new(),
    };
    parse_passwd_data(&String::from_utf8_lossy(&bytes))
}

fn parse_passwd_data(data: &str) -> Vec<UserInfo> {
    let mut users = Vec::new();
    for raw in data.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split(':').collect();
        if fields.len() < 7 {
            continue;
        }
        let uid = match fields[2].parse::<i64>() { Ok(v) => v, Err(_) => continue };
        let gid = match fields[3].parse::<i64>() { Ok(v) => v, Err(_) => continue };
        users.push(UserInfo {
            username: fields[0].to_string(),
            uid,
            gid,
            home: fields[5].to_string(),
            shell: fields[6].to_string(),
        });
    }
    users
}

fn is_executable_file(path: &Path) -> bool {
    match fs::metadata(path) {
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

/// Mirrors exec.LookPath on Unix for the cases sysinfo cares about.
fn look_path(name: &str) -> bool {
    if name.contains('/') {
        return is_executable_file(Path::new(name));
    }
    let path = match std::env::var_os("PATH") {
        Some(p) => p,
        None => return false,
    };
    let bytes = path.as_bytes();
    if bytes.is_empty() {
        return false;
    }
    for part in bytes.split(|&b| b == b':') {
        let dir: &[u8] = if part.is_empty() { b"." } else { part };
        let mut candidate = Vec::with_capacity(dir.len() + 1 + name.len());
        candidate.extend_from_slice(dir);
        if !candidate.ends_with(b"/") {
            candidate.push(b'/');
        }
        candidate.extend_from_slice(name.as_bytes());
        let candidate_path = PathBuf::from(OsStr::from_bytes(&candidate));
        if !is_executable_file(&candidate_path) {
            continue;
        }
        if !dir.starts_with(b"/") && !execerrdot_disabled() {
            // Go's exec.LookPath returns ErrDot for a match found relative
            // to the current directory; callers test err == nil.
            return false;
        }
        return true;
    }
    false
}

fn list_services(runner: &dyn Runner) -> Vec<ServiceInfo> {
    if !look_path("systemctl") {
        return Vec::new();
    }
    let res = runner.run("systemctl", &["list-units", "--type=service", "--all", "--no-legend", "--no-pager"]);
    if res.exit_code != 0 {
        return Vec::new();
    }
    parse_services_output(&res.stdout)
}

fn parse_services_output(stdout: &str) -> Vec<ServiceInfo> {
    let mut services = Vec::new();
    for raw in stdout.lines() {
        let line = raw.trim();
        if line.is_empty() { continue; }
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 4 { continue; }
        let name = fields[0].strip_suffix(".service").unwrap_or(fields[0]).to_string();
        services.push(ServiceInfo {
            name,
            active: fields[2].to_string(),
            state: fields[3].to_string(),
            enabled: String::new(),
        });
    }
    services
}

fn service_active(runner: &dyn Runner, name: &str) -> bool {
    runner.run("systemctl", &["is-active", name]).exit_code == 0
}

fn detect_firewall(runner: &dyn Runner) -> FirewallInfo {
    let mut fw = FirewallInfo { backend: "none".into(), state: "unknown".into(), notes: String::new() };
    if look_path("firewalld") || service_active(runner, "firewalld") {
        fw.backend = "firewalld".into();
        if service_active(runner, "firewalld") {
            fw.state = "active".into();
        } else {
            fw.state = "inactive".into();
        }
        return fw;
    }
    if look_path("nft") {
        fw.backend = "nftables".into();
        if service_active(runner, "nftables") {
            fw.state = "active".into();
            return fw;
        }
        let res = runner.run("nft", &["list", "ruleset"]);
        if res.exit_code == 0 {
            fw.state = "available".into();
        } else {
            fw.state = "unknown".into();
        }
        return fw;
    }
    if look_path("iptables") {
        fw.backend = "iptables".into();
        fw.state = "unknown".into();
        return fw;
    }
    fw
}

fn detect_ssh() -> SSHInfo {
    let mut info = SSHInfo {
        server_installed: false,
        config_path: "/etc/ssh/sshd_config".into(),
        effective: None,
    };
    for c in ["/usr/sbin/sshd", "/usr/bin/sshd"] {
        if exists(c) {
            info.server_installed = true;
            break;
        }
    }
    if !exists(&info.config_path) {
        info.config_path.clear();
    }
    info
}

fn detect_mac() -> MACInfo {
    let mut mac = MACInfo { selinux: "not available".into(), apparmor: "not available".into() };
    if dir_exists("/sys/fs/selinux") {
        mac.selinux = "available".into();
        let enforce = read_first_line("/sys/fs/selinux/enforce");
        if enforce == "1" {
            mac.selinux = "enforcing".into();
        } else if enforce == "0" {
            mac.selinux = "permissive".into();
        }
    }
    if exists("/sys/module/apparmor/parameters/enabled") {
        let enabled = read_first_line("/sys/module/apparmor/parameters/enabled");
        if enabled == "Y" {
            mac.apparmor = "enabled".into();
        } else {
            mac.apparmor = "disabled".into();
        }
    }
    mac
}

fn read_first_line(path: &str) -> String {
    match fs::read(path) {
        Ok(d) => String::from_utf8_lossy(&d)
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .to_string(),
        Err(_) => String::new(),
    }
}

fn parse_mounts() -> Vec<FilesystemInfo> {
    let bytes = match fs::read("/proc/mounts") {
        Ok(d) => d,
        Err(_) => return Vec::new(),
    };
    parse_mounts_data(&String::from_utf8_lossy(&bytes))
}

fn parse_mounts_data(data: &str) -> Vec<FilesystemInfo> {
    let mut mounts = Vec::new();
    for raw in data.lines() {
        let fields: Vec<&str> = raw.split_whitespace().collect();
        if fields.len() < 3 { continue; }
        mounts.push(FilesystemInfo {
            mountpoint: fields[1].to_string(),
            fs_type: fields[2].to_string(),
        });
    }
    mounts
}


#[cfg(test)]
mod parser_tests {
    use super::*;

    #[test]
    fn os_release_parsing() {
        let info = parse_os_release_data(
            "# comment\n \nID=\"Ubuntu\"\nID_LIKE='debian ubuntu'\nNAME=\"My Distro\"\nVERSION_ID=\"24.04\"\nPRETTY_NAME=Pretty\nUNKNOWN=1\nBADLINE\n",
        );
        assert_eq!(info.id, "ubuntu");
        assert_eq!(info.id_like, "debian ubuntu");
        assert_eq!(info.name, "My Distro");
        assert_eq!(info.version, "24.04");
        assert_eq!(info.pretty, "Pretty");
    }

    #[test]
    fn passwd_parsing() {
        let data = "root:x:0:0:root:/root:/bin/bash\n# c\nbad:x:1:1:home:shell\nno:x:abc:0:h:/bin/sh\nuser:x:1000:1000:User:/home/user:/bin/zsh\n";
        let users = parse_passwd_data(data);
        assert_eq!(users.len(), 2);
        assert_eq!(users[0].username, "root");
        assert_eq!(users[0].uid, 0);
        assert_eq!(users[0].gid, 0);
        assert_eq!(users[0].home, "/root");
        assert_eq!(users[0].shell, "/bin/bash");
        assert_eq!(users[1].username, "user");
        assert_eq!(users[1].uid, 1000);
        assert_eq!(users[1].gid, 1000);
        assert_eq!(users[1].home, "/home/user");
        assert_eq!(users[1].shell, "/bin/zsh");
    }

    #[test]
    fn mounts_parsing() {
        let data = "proc /proc proc rw 0 0\nsysfs /sys sysfs rw 0 0\nshort line\n tmpfs /run tmpfs rw 0 0\n";
        let mounts = parse_mounts_data(data);
        assert_eq!(mounts.len(), 3);
        assert_eq!(mounts[0].mountpoint, "/proc");
        assert_eq!(mounts[0].fs_type, "proc");
        assert_eq!(mounts[1].mountpoint, "/sys");
        assert_eq!(mounts[2].mountpoint, "/run");
        assert_eq!(mounts[2].fs_type, "tmpfs");
    }

    #[test]
    fn services_output_parsing() {
        let data = "ssh.service loaded active running OpenBSD SSH\n\nshort line here\nfoo.timer loaded inactive dead Timer\n";
        let services = parse_services_output(data);
        assert_eq!(services.len(), 2);
        assert_eq!(services[0].name, "ssh");
        assert_eq!(services[0].active, "active");
        assert_eq!(services[0].state, "running");
        assert_eq!(services[0].enabled, "");
        assert_eq!(services[1].name, "foo.timer");
        assert_eq!(services[1].active, "inactive");
        assert_eq!(services[1].state, "dead");
    }
}
