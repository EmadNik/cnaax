package sysinfo

import "testing"

func TestDetectPackageManager(t *testing.T) {
	exists := func(paths ...string) func(string) bool {
		set := map[string]bool{}
		for _, p := range paths {
			set[p] = true
		}
		return func(p string) bool { return set[p] }
	}

	cases := []struct {
		name   string
		id     string
		idLike string
		exists func(string) bool
		want   string
	}{
		{
			name:   "fedora with foreign dpkg installed prefers dnf",
			id:     "fedora",
			idLike: "",
			exists: exists("/usr/bin/dnf", "/usr/bin/dpkg"),
			want:   "dnf",
		},
		{
			name:   "rhel-like falls back yum",
			id:     "rocky",
			idLike: "rhel centos fedora",
			exists: exists("/usr/bin/yum"),
			want:   "yum",
		},
		{
			name:   "debian uses apt",
			id:     "debian",
			idLike: "",
			exists: exists("/usr/bin/apt", "/usr/bin/dpkg"),
			want:   "dpkg/apt",
		},
		{
			name:   "ubuntu uses id_like match",
			id:     "some-derivative",
			idLike: "debian ubuntu",
			exists: exists("/usr/bin/dpkg"),
			want:   "dpkg/apt",
		},
		{
			name:   "alpine uses apk",
			id:     "alpine",
			idLike: "",
			exists: exists("/sbin/apk"),
			want:   "apk",
		},
		{
			name:   "arch uses pacman",
			id:     "arch",
			idLike: "",
			exists: exists("/usr/bin/pacman"),
			want:   "pacman",
		},
		{
			name:   "suse uses zypper",
			id:     "opensuse-tumbleweed",
			idLike: "suse opensuse",
			exists: exists("/usr/bin/zypper"),
			want:   "zypper",
		},
		{
			name:   "unknown dist probes apt first",
			id:     "",
			idLike: "",
			exists: exists("/usr/bin/dpkg", "/usr/bin/dnf"),
			want:   "dnf",
		},
		{
			name:   "unknown dist without dnf probes dpkg",
			id:     "",
			idLike: "",
			exists: exists("/usr/bin/dpkg"),
			want:   "dpkg/apt",
		},
		{
			name:   "unknown dist with nothing returns unknown",
			id:     "",
			idLike: "",
			exists: exists(),
			want:   "unknown",
		},
	}

	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			if got := detectPackageManager(c.id, c.idLike, c.exists); got != c.want {
				t.Fatalf("detectPackageManager(%q, %q) = %q, want %q", c.id, c.idLike, got, c.want)
			}
		})
	}
}
