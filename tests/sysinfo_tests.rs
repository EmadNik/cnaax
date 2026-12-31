mod common;

use cnaax::sysinfo::{
    classify_apparmor, classify_selinux, detect_firewall_with, detect_package_manager,
    detect_ssh_with,
};
use common::ScriptRunner;
use std::collections::HashSet;

fn exists(paths: &[&str]) -> impl Fn(&str) -> bool {
    let set: HashSet<String> = paths.iter().map(|s| s.to_string()).collect();
    move |p: &str| set.contains(p)
}

#[test]
fn detect_package_manager_table() {
    let cases: Vec<(&str, &str, &str, Vec<&str>, &str)> = vec![
        (
            "fedora with foreign dpkg installed prefers dnf",
            "fedora",
            "",
            vec!["/usr/bin/dnf", "/usr/bin/dpkg"],
            "dnf",
        ),
        (
            "rhel-like falls back yum",
            "rocky",
            "rhel centos fedora",
            vec!["/usr/bin/yum"],
            "yum",
        ),
        (
            "debian uses apt",
            "debian",
            "",
            vec!["/usr/bin/apt", "/usr/bin/dpkg"],
            "dpkg/apt",
        ),
        (
            "ubuntu uses id_like match",
            "some-derivative",
            "debian ubuntu",
            vec!["/usr/bin/dpkg"],
            "dpkg/apt",
        ),
        ("alpine uses apk", "alpine", "", vec!["/sbin/apk"], "apk"),
        (
            "arch uses pacman",
            "arch",
            "",
            vec!["/usr/bin/pacman"],
            "pacman",
        ),
        (
            "suse uses zypper",
            "opensuse-tumbleweed",
            "suse opensuse",
            vec!["/usr/bin/zypper"],
            "zypper",
        ),
        (
            "unknown dist probes apt first",
            "",
            "",
            vec!["/usr/bin/dpkg", "/usr/bin/dnf"],
            "dnf",
        ),
        (
            "unknown dist without dnf probes dpkg",
            "",
            "",
            vec!["/usr/bin/dpkg"],
            "dpkg/apt",
        ),
        (
            "unknown dist with nothing returns unknown",
            "",
            "",
            vec![],
            "unknown",
        ),
    ];
    for (name, id, id_like, paths, want) in cases {
        let f = exists(&paths);
        let got = detect_package_manager(id, id_like, &f);
        assert_eq!(got, want, "{}", name);
    }
}

fn has(paths: &[&str]) -> impl Fn(&str) -> bool {
    let set: HashSet<String> = paths.iter().map(|s| s.to_string()).collect();
    move |p: &str| set.contains(p)
}

#[test]
fn firewall_backend_fixture_matrix() {
    let active_firewalld = ScriptRunner::new().code("systemctl is-active firewalld", 0);
    let fw = detect_firewall_with(&active_firewalld, &has(&["firewalld"]));
    assert_eq!(fw.backend, "firewalld");
    assert_eq!(fw.state, "active");

    // firewalld installed but inactive even when nft exists.
    let inactive_firewalld = ScriptRunner::new().code("systemctl is-active firewalld", 3);
    let fw = detect_firewall_with(&inactive_firewalld, &has(&["firewalld", "nft"]));
    assert_eq!(fw.backend, "firewalld");
    assert_eq!(fw.state, "inactive");

    // Active service is enough to select firewalld when the lookup misses.
    let fw = detect_firewall_with(&active_firewalld, &has(&[]));
    assert_eq!(fw.backend, "firewalld");
    assert_eq!(fw.state, "active");

    let active_nft = ScriptRunner::new()
        .code("systemctl is-active firewalld", 3)
        .code("systemctl is-active nftables", 0);
    let fw = detect_firewall_with(&active_nft, &has(&["nft"]));
    assert_eq!(fw.backend, "nftables");
    assert_eq!(fw.state, "active");

    let available_nft = ScriptRunner::new()
        .code("systemctl is-active firewalld", 3)
        .code("systemctl is-active nftables", 3)
        .code("nft list ruleset", 0);
    let fw = detect_firewall_with(&available_nft, &has(&["nft"]));
    assert_eq!(fw.backend, "nftables");
    assert_eq!(fw.state, "available");

    let failing_nft = ScriptRunner::new()
        .code("systemctl is-active firewalld", 3)
        .code("systemctl is-active nftables", 3)
        .code("nft list ruleset", 1);
    let fw = detect_firewall_with(&failing_nft, &has(&["nft"]));
    assert_eq!(fw.backend, "nftables");
    assert_eq!(fw.state, "unknown");

    let fw = detect_firewall_with(&ScriptRunner::new(), &has(&["iptables"]));
    assert_eq!(fw.backend, "iptables");
    assert_eq!(fw.state, "unknown");

    let fw = detect_firewall_with(&ScriptRunner::new(), &has(&[]));
    assert_eq!(fw.backend, "none");
    assert_eq!(fw.state, "unknown");
}

#[test]
fn ssh_detection_fixture_matrix() {
    let none = detect_ssh_with(&has(&[]));
    assert!(!none.server_installed);
    assert_eq!(none.config_path, "");

    let config_only = detect_ssh_with(&has(&["/etc/ssh/sshd_config"]));
    assert!(!config_only.server_installed);
    assert_eq!(config_only.config_path, "/etc/ssh/sshd_config");

    let binary_only = detect_ssh_with(&has(&["/usr/sbin/sshd"]));
    assert!(binary_only.server_installed);
    assert_eq!(binary_only.config_path, "");

    let both = detect_ssh_with(&has(&["/usr/bin/sshd", "/etc/ssh/sshd_config"]));
    assert!(both.server_installed);
    assert_eq!(both.config_path, "/etc/ssh/sshd_config");

    let usr_sbin = detect_ssh_with(&has(&["/usr/sbin/sshd", "/etc/ssh/sshd_config"]));
    assert!(usr_sbin.server_installed);
    assert_eq!(usr_sbin.config_path, "/etc/ssh/sshd_config");
}

#[test]
fn selinux_and_apparmor_status_fixture_matrix() {
    assert_eq!(classify_selinux(false, None), "unavailable");
    assert_eq!(classify_selinux(true, None), "disabled");
    assert_eq!(classify_selinux(true, Some("1\n")), "enforcing");
    assert_eq!(classify_selinux(true, Some("enforcing")), "enforcing");
    assert_eq!(classify_selinux(true, Some("0\n")), "permissive");
    assert_eq!(classify_selinux(true, Some("permissive")), "permissive");
    assert_eq!(classify_selinux(true, Some("")), "unknown");
    assert_eq!(classify_selinux(true, Some("2")), "unknown");
    assert_eq!(classify_selinux(true, Some("garbage")), "unknown");

    assert_eq!(classify_apparmor(None), "unavailable");
    assert_eq!(classify_apparmor(Some("Y\n")), "enabled");
    assert_eq!(classify_apparmor(Some("y")), "enabled");
    assert_eq!(classify_apparmor(Some("N\n")), "disabled");
    assert_eq!(classify_apparmor(Some("")), "unknown");
    assert_eq!(classify_apparmor(Some("maybe")), "unknown");
}
