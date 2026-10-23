package main

import (
	"flag"
	"fmt"
	"os"

	"github.com/cnaax/cnaax/internal/app"
)

const version = "CNAAX Beta 0.0.1"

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

	if err := fs.Parse(os.Args[2:]); err != nil {
		fmt.Fprintf(os.Stderr, "Error: %v\n", err)
		os.Exit(1)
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
	}

	application, err := app.New(cfg)
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error: %v\n", err)
		os.Exit(1)
	}

	switch cmd {
	case "detect":
		err = application.Detect()

	case "audit":
		err = application.Audit()

	case "plan":
		err = application.Plan()

	case "apply":
		err = application.Apply()

	case "verify":
		err = application.Verify()

	case "rollback":
		if fs.NArg() < 1 {
			fmt.Fprintln(os.Stderr, "Usage: cnaax rollback <transaction-id>")
			os.Exit(2)
		}
		err = application.Rollback(fs.Arg(0))

	case "history":
		err = application.History()

	case "show":
		if fs.NArg() < 1 {
			fmt.Fprintln(os.Stderr, "Usage: cnaax show <transaction-id>")
			os.Exit(2)
		}
		err = application.Show(fs.Arg(0))

	case "rules":
		sub := "list"
		if fs.NArg() > 0 {
			sub = fs.Arg(0)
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
		switch sub {
		case "list":
			err = application.ProfileList()
		case "validate":
			err = application.ProfileValidate()
		default:
			err = fmt.Errorf("unknown profile subcommand %q", sub)
		}

	case "version":
		fmt.Println(version)

	case "help", "-h", "--help":
		usage()

	default:
		fmt.Fprintf(os.Stderr, "Unknown command %q\n", cmd)
		usage()
		os.Exit(2)
	}

	if err != nil {
		fmt.Fprintf(os.Stderr, "Error: %v\n", err)
		os.Exit(1)
	}
}

func usage() {
	fmt.Println(version)
	fmt.Println()
	fmt.Println("Usage:")
	fmt.Println("  cnaax detect")
	fmt.Println("  cnaax audit [--profile standard] [--role generic-server] [--json]")
	fmt.Println("  cnaax plan [--profile strict] [--dry-run]")
	fmt.Println("  cnaax apply [--safe] [--dry-run] [--yes]")
	fmt.Println("  cnaax verify")
	fmt.Println("  cnaax rollback <transaction-id>")
	fmt.Println("  cnaax history")
	fmt.Println("  cnaax show <transaction-id>")
	fmt.Println("  cnaax rules list")
	fmt.Println("  cnaax rules validate")
	fmt.Println("  cnaax profile list")
	fmt.Println("  cnaax profile validate")
	fmt.Println("  cnaax version")
}

func defaultRulesDir() string {
	if v := os.Getenv("CNAAX_RULES_DIR"); v != "" {
		return v
	}
	if info, err := os.Stat("rules"); err == nil && info.IsDir() {
		return "rules"
	}
	return "/usr/share/cnaax/rules"
}

func defaultProfilesDir() string {
	if v := os.Getenv("CNAAX_PROFILES_DIR"); v != "" {
		return v
	}
	if info, err := os.Stat("profiles"); err == nil && info.IsDir() {
		return "profiles"
	}
	return "/usr/share/cnaax/profiles"
}