package main

import (
	"flag"
	"fmt"
	"os"
	"path/filepath"
	"strings"

	"github.com/cnaax/cnaax/internal/app"
	"github.com/cnaax/cnaax/internal/model"
	"github.com/cnaax/cnaax/internal/tui"
	"github.com/cnaax/cnaax/internal/ui"
	"github.com/cnaax/cnaax/internal/version"
)

func main() {
	if len(os.Args) < 2 {
		usage()
		os.Exit(2)
	}

	cmd := os.Args[1]

	fs := flag.NewFlagSet(cmd, flag.ExitOnError)
	rulesDir := fs.String("rules", defaultRulesDir(), "rules directory")
	profilesDir := fs.String("profiles", defaultProfilesDir(), "profiles directory")
	profile := fs.String("profile", "standard", "security profile")
	role := fs.String("role", "generic-server", "server role")
	jsonOut := fs.Bool("json", false, "machine-readable JSON output")
	dryRun := fs.Bool("dry-run", false, "preview changes without applying them")
	safe := fs.Bool("safe", false, "apply only controls accepted by the centralized safety policy")
	yes := fs.Bool("yes", false, "assume confirmation for permitted operations")
	noColor := fs.Bool("no-color", false, "disable terminal colors (also honors NO_COLOR)")

	if err := fs.Parse(os.Args[2:]); err != nil {
		fmt.Fprintf(os.Stderr, "Error: %v\n", err)
		os.Exit(1)
	}

	// Apply --no-color before any command, including help and version.
	if *noColor {
		ui.NoColor()
	}

	// The version and help commands must not require an application
	// context (they would otherwise create state directories and fail on
	// unsuitable environments).
	switch cmd {
	case "version":
		fmt.Println(version.Human)
		return

	case "help", "-h", "--help":
		usage()
		return
	}

	cfg := app.Config{
		RulesDir:    *rulesDir,
		ProfilesDir: *profilesDir,
		Profile:     *profile,
		Role:        *role,
		JSON:        *jsonOut,
		DryRun:      *dryRun,
		Safe:        *safe,
		Yes:         *yes,
		NoColor:     *noColor,
	}

	application, err := app.New(cfg)
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error: %v\n", err)
		os.Exit(1)
	}

	switch cmd {
	case "detect":
		if err = requireNoArgs(cmd, fs.Args()); err == nil {
			err = application.Detect()
		}

	case "audit":
		if err = requireNoArgs(cmd, fs.Args()); err == nil {
			err = application.Audit()
		}

	case "plan":
		if err = requireNoArgs(cmd, fs.Args()); err == nil {
			err = application.Plan()
		}

	case "apply":
		if err = requireNoArgs(cmd, fs.Args()); err == nil {
			err = application.Apply()
		}

	case "verify":
		if err = requireNoArgs(cmd, fs.Args()); err == nil {
			err = application.Verify()
		}

	case "rollback":
		if fs.NArg() < 1 {
			fmt.Fprintln(os.Stderr, "Usage: cnaax rollback <transaction-id>")
			os.Exit(2)
		}
		if err = requireNoArgs(cmd, fs.Args()[1:]); err == nil {
			err = application.Rollback(fs.Arg(0))
		}

	case "history":
		if err = requireNoArgs(cmd, fs.Args()); err == nil {
			err = application.History()
		}

	case "show":
		if fs.NArg() < 1 {
			fmt.Fprintln(os.Stderr, "Usage: cnaax show <transaction-id>")
			os.Exit(2)
		}
		if err = requireNoArgs(cmd, fs.Args()[1:]); err == nil {
			err = application.Show(fs.Arg(0))
		}

	case "rules":
		sub := "list"
		if fs.NArg() > 0 {
			sub = fs.Arg(0)
		}
		if err = requireNoArgs(cmd, fs.Args()[1:]); err != nil {
			break
		}
		switch sub {
		case "list":
			err = application.RulesList()
		case "validate":
			err = application.RulesValidate()
		default:
			err = fmt.Errorf("unknown rules subcommand %q", sub)
		}

	case "profile":
		sub := "list"
		if fs.NArg() > 0 {
			sub = fs.Arg(0)
		}
		if err = requireNoArgs(cmd, fs.Args()[1:]); err != nil {
			break
		}
		switch sub {
		case "list":
			err = application.ProfileList()
		case "validate":
			err = application.ProfileValidate()
		default:
			err = fmt.Errorf("unknown profile subcommand %q", sub)
		}

	case "tui":
		if err = requireNoArgs(cmd, fs.Args()); err == nil {
			err = tui.Run(cfg)
		}

	default:
		err = fmt.Errorf("unknown command %q", cmd)
		usage()
	}

	if err != nil {
		fmt.Fprintf(os.Stderr, "Error: %v\n", err)
		os.Exit(1)
	}
}

func unexpectedArgs(cmd string, args []string) error {
	return fmt.Errorf("unexpected argument(s) for %q: %v (flags must come before positional arguments)", cmd, args)
}

func requireNoArgs(cmd string, args []string) error {
	if len(args) > 0 {
		return unexpectedArgs(cmd, args)
	}
	return nil
}

func usage() {
	ui.Banner(version.Human)
	fmt.Println()
	fmt.Println("  " + ui.SectionTitle("Usage"))
	fmt.Println("  cnaax detect")
	fmt.Println("  cnaax audit [--profile standard] [--role generic-server] [--json]")
	fmt.Println("  cnaax plan [--profile strict] [--dry-run] [--json]")
	fmt.Println("  cnaax apply [--safe] [--dry-run] [--yes] [--role generic-server]")
	fmt.Println("  cnaax verify [--json]")
	fmt.Println("  cnaax rollback <transaction-id> [--json]")
	fmt.Println("  cnaax history [--json]")
	fmt.Println("  cnaax show <transaction-id> [--json]")
	fmt.Println("  cnaax rules list|validate [--rules DIR]")
	fmt.Println("  cnaax profile list|validate [--profiles DIR]")
	fmt.Println("  cnaax tui [--profile standard] [--role generic-server]")
	fmt.Println("  cnaax version")
	fmt.Println()
	fmt.Println("  " + ui.Faint.S("Install: make install · Remove: make uninstall (scripts/install.sh, scripts/uninstall.sh)"))
	fmt.Println("  " + ui.Faint.S("Tab switches TUI views · ? opens help · q twice quits"))
	fmt.Println()
	fmt.Println("  Flags are parsed in Go standard form and must be given before positional")
	fmt.Println("  arguments, for example: cnaax rollback --json <transaction-id>.")
	fmt.Println()
	fmt.Printf("  Valid roles: %s\n", strings.Join(model.KnownRoles, ", "))
}

func defaultRulesDir() string {
	if v := os.Getenv("CNAAX_RULES_DIR"); v != "" {
		return v
	}
	if info, err := os.Stat("rules"); err == nil && info.IsDir() {
		return "rules"
	}
	return systemRulesDir()
}

func defaultProfilesDir() string {
	if v := os.Getenv("CNAAX_PROFILES_DIR"); v != "" {
		return v
	}
	if info, err := os.Stat("profiles"); err == nil && info.IsDir() {
		return "profiles"
	}
	return systemProfilesDir()
}

// systemRulesDir resolves the installed rules location. System-wide installs
// use /usr/share/cnaax; user installs use the XDG data home
// (~/.local/share/cnaax by default).
func systemRulesDir() string {
	return filepath.Join(systemDataDir(), "rules")
}

func systemProfilesDir() string {
	return filepath.Join(systemDataDir(), "profiles")
}

func systemDataDir() string {
	if os.Geteuid() == 0 {
		return "/usr/share/cnaax"
	}

	if v := os.Getenv("XDG_DATA_HOME"); v != "" {
		return filepath.Join(v, "cnaax")
	}

	home, err := os.UserHomeDir()
	if err != nil || home == "" {
		return "/usr/share/cnaax"
	}
	return filepath.Join(home, ".local", "share", "cnaax")
}
