package sysinfo

import (
	"bufio"
	"context"
	"os"
	"os/exec"
	"strconv"
	"strings"
	"time"

	"github.com/cnaax/cnaax/internal/model"
	"github.com/cnaax/cnaax/internal/run"
)

func Discover(ctx context.Context, runner run.Runner) model.SystemSnapshot {
	snap := model.SystemSnapshot{
		CollectedAt: time.Now().UTC(),
	}

	snap.OS = readOSRelease()
	snap.Kernel = readKernel(ctx, runner)
	snap.Systemd = dirExists("/run/systemd/system")
	snap.PackageManager = detectPackageManager(snap.OS.ID, snap.OS.IDLike, fileExists)
	snap.Users = parsePasswd()
	snap.Services = listServices(ctx, runner)
	snap.Firewall = detectFirewall(ctx, runner)
	snap.SSH = detectSSH()
	snap.MAC = detectMAC()
	snap.Filesystems = parseMounts()

	hostname, err := os.Hostname()
	if err == nil {
		snap.Kernel.Hostname = hostname
		snap.OS.Hostname = hostname
	}

	return snap
}

func readOSRelease() model.OSInfo {
	info := model.OSInfo{}
	f, err := os.Open("/etc/os-release")
	if err != nil {
		return info
	}
	defer f.Close()

	sc := bufio.NewScanner(f)
	for sc.Scan() {
		line := strings.TrimSpace(sc.Text())
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		parts := strings.SplitN(line, "=", 2)
		if len(parts) != 2 {
			continue
		}
		key := strings.TrimSpace(parts[0])
		value := strings.Trim(strings.TrimSpace(parts[1]), `"'`)

		switch key {
		case "ID":
			info.ID = strings.ToLower(value)
		case "ID_LIKE":
			info.IDLike = strings.ToLower(value)
		case "NAME":
			info.Name = value
		case "VERSION_ID":
			info.Version = value
		case "PRETTY_NAME":
			info.Pretty = value
		}
	}

	return info
}

func readKernel(ctx context.Context, runner run.Runner) model.KernelInfo {
	k := model.KernelInfo{}

	res := runner.Run(ctx, "uname", "-r")
	if res.ExitCode == 0 {
		k.Release = strings.TrimSpace(res.Stdout)
	}

	res = runner.Run(ctx, "uname", "-m")
	if res.ExitCode == 0 {
		k.Architecture = strings.TrimSpace(res.Stdout)
	}

	return k
}

func dirExists(path string) bool {
	info, err := os.Stat(path)
	return err == nil && info.IsDir()
}

func fileExists(path string) bool {
	_, err := os.Stat(path)
	return err == nil
}

// detectPackageManager resolves the package manager from the distribution
// identity first. Foreign package tools that merely happen to be installed
// (for example dpkg on a Fedora host) must not shadow the native manager.
func detectPackageManager(id string, idLike string, exists func(string) bool) string {
	id = strings.ToLower(strings.TrimSpace(id))
	idLike = strings.ToLower(strings.TrimSpace(idLike))

	switch {
	case oneOf(id, idLike, "fedora", "rhel", "rocky", "almalinux", "centos", "ol", "amzn"):
		switch {
		case exists("/usr/bin/dnf"):
			return "dnf"
		case exists("/usr/bin/yum"):
			return "yum"
		case exists("/usr/bin/rpm"):
			return "rpm"
		}
	case oneOf(id, idLike, "debian", "ubuntu", "linuxmint", "kali", "pop", "elementary"):
		switch {
		case exists("/usr/bin/apt") || exists("/usr/bin/apt-get") || exists("/usr/bin/dpkg"):
			return "dpkg/apt"
		}
	case oneOf(id, idLike, "alpine"):
		if exists("/sbin/apk") || exists("/usr/sbin/apk") {
			return "apk"
		}
	case oneOf(id, idLike, "opensuse", "suse", "sled", "sles"):
		if exists("/usr/bin/zypper") {
			return "zypper"
		}
	case oneOf(id, idLike, "arch", "manjaro"):
		if exists("/usr/bin/pacman") {
			return "pacman"
		}
	}

	// Unknown distribution: probe candidates in a sensible order.
	switch {
	case exists("/usr/bin/dnf"):
		return "dnf"
	case exists("/usr/bin/apt") || exists("/usr/bin/apt-get") || exists("/usr/bin/dpkg"):
		return "dpkg/apt"
	case exists("/usr/bin/yum"):
		return "yum"
	case exists("/sbin/apk") || exists("/usr/sbin/apk"):
		return "apk"
	case exists("/usr/bin/zypper"):
		return "zypper"
	case exists("/usr/bin/pacman"):
		return "pacman"
	case exists("/usr/bin/rpm"):
		return "rpm"
	default:
		return "unknown"
	}
}

func oneOf(id string, idLike string, keys ...string) bool {
	for _, k := range keys {
		if id == k {
			return true
		}
		if idLike != "" {
			for _, part := range strings.Fields(idLike) {
				if part == k {
					return true
				}
			}
		}
	}
	return false
}

func parsePasswd() []model.UserInfo {
	var users []model.UserInfo

	f, err := os.Open("/etc/passwd")
	if err != nil {
		return users
	}
	defer f.Close()

	sc := bufio.NewScanner(f)
	for sc.Scan() {
		line := strings.TrimSpace(sc.Text())
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, ":")
		if len(fields) < 7 {
			continue
		}

		uid, err1 := strconv.Atoi(fields[2])
		gid, err2 := strconv.Atoi(fields[3])
		if err1 != nil || err2 != nil {
			continue
		}

		users = append(users, model.UserInfo{
			Username: fields[0],
			UID:      uid,
			GID:      gid,
			Home:     fields[5],
			Shell:    fields[6],
		})
	}

	return users
}

func listServices(ctx context.Context, runner run.Runner) []model.ServiceInfo {
	var services []model.ServiceInfo

	if _, err := exec.LookPath("systemctl"); err != nil {
		return services
	}

	res := runner.Run(ctx, "systemctl", "list-units", "--type=service", "--all", "--no-legend", "--no-pager")
	if res.ExitCode != 0 {
		return services
	}

	sc := bufio.NewScanner(strings.NewReader(res.Stdout))
	for sc.Scan() {
		line := strings.TrimSpace(sc.Text())
		if line == "" {
			continue
		}
		fields := strings.Fields(line)
		if len(fields) < 4 {
			continue
		}

		name := strings.TrimSuffix(fields[0], ".service")
		services = append(services, model.ServiceInfo{
			Name:   name,
			Active: fields[2],
			State:  fields[3],
		})
	}

	return services
}

func serviceActive(ctx context.Context, runner run.Runner, name string) bool {
	res := runner.Run(ctx, "systemctl", "is-active", name)
	return res.ExitCode == 0
}

func detectFirewall(ctx context.Context, runner run.Runner) model.FirewallInfo {
	fw := model.FirewallInfo{
		Backend: "none",
		State:   "unknown",
	}

	if _, err := exec.LookPath("firewalld"); err == nil || serviceActive(ctx, runner, "firewalld") {
		fw.Backend = "firewalld"
		if serviceActive(ctx, runner, "firewalld") {
			fw.State = "active"
		} else {
			fw.State = "inactive"
		}
		return fw
	}

	if _, err := exec.LookPath("nft"); err == nil {
		fw.Backend = "nftables"
		if serviceActive(ctx, runner, "nftables") {
			fw.State = "active"
			return fw
		}

		res := runner.Run(ctx, "nft", "list", "ruleset")
		if res.ExitCode == 0 {
			fw.State = "available"
		} else {
			fw.State = "unknown"
		}
		return fw
	}

	if _, err := exec.LookPath("iptables"); err == nil {
		fw.Backend = "iptables"
		fw.State = "unknown"
		return fw
	}

	return fw
}

func detectSSH() model.SSHInfo {
	info := model.SSHInfo{
		ServerInstalled: false,
		ConfigPath:      "/etc/ssh/sshd_config",
	}

	candidates := []string{
		"/usr/sbin/sshd",
		"/usr/bin/sshd",
	}

	for _, c := range candidates {
		if fileExists(c) {
			info.ServerInstalled = true
			break
		}
	}

	if !fileExists(info.ConfigPath) {
		info.ConfigPath = ""
	}

	return info
}

func detectMAC() model.MACInfo {
	mac := model.MACInfo{
		SELinux:  "not available",
		AppArmor: "not available",
	}

	if dirExists("/sys/fs/selinux") {
		mac.SELinux = "available"
		enforce := readFirstLine("/sys/fs/selinux/enforce")
		if enforce == "1" {
			mac.SELinux = "enforcing"
		} else if enforce == "0" {
			mac.SELinux = "permissive"
		}
	}

	if fileExists("/sys/module/apparmor/parameters/enabled") {
		enabled := strings.TrimSpace(readFirstLine("/sys/module/apparmor/parameters/enabled"))
		if enabled == "Y" {
			mac.AppArmor = "enabled"
		} else {
			mac.AppArmor = "disabled"
		}
	}

	return mac
}

func readFirstLine(path string) string {
	f, err := os.Open(path)
	if err != nil {
		return ""
	}
	defer f.Close()

	sc := bufio.NewScanner(f)
	if sc.Scan() {
		return strings.TrimSpace(sc.Text())
	}
	return ""
}

func parseMounts() []model.FilesystemInfo {
	var mounts []model.FilesystemInfo

	f, err := os.Open("/proc/mounts")
	if err != nil {
		return mounts
	}
	defer f.Close()

	sc := bufio.NewScanner(f)
	for sc.Scan() {
		fields := strings.Fields(sc.Text())
		if len(fields) < 3 {
			continue
		}
		mounts = append(mounts, model.FilesystemInfo{
			Mountpoint: fields[1],
			Type:       fields[2],
		})
	}

	return mounts
}
