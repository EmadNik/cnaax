use cnaax::sysinfo::detect_package_manager;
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
        ("arch uses pacman", "arch", "", vec!["/usr/bin/pacman"], "pacman"),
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
