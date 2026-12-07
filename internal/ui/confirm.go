package ui

import (
	"bufio"
	"fmt"
	"os"
	"strings"
)

// OrUnknown renders a value or the standard NOT AVAILABLE placeholder.
func OrUnknown(s string) string {
	if strings.TrimSpace(s) == "" {
		return Dim.S("NOT AVAILABLE")
	}
	return s
}

// Severity returns the styled severity token.
func Severity(sev string) string { return sv(sev) }

// Risk returns the styled risk token.
func Risk(risk string) string { return rk(risk) }

// Status returns the styled status token.
func Status(status string) string { return st(status) }

// PlanHeader prints the plan banner and mode. Callers that have items use
// the full Plan renderer instead.
func PlanHeader(dryRun bool) {
	Banner(versionConst)
	fmt.Println()
	planModeLine(dryRun)
}

func planModeLine(dryRun bool) {
	mode := "PLAN"
	kind := "INFO"
	if dryRun {
		mode = "DRY RUN"
	}
	line := "  " + Dim.S("mode") + "  " + Pill(kind, mode)
	if dryRun {
		line += "   " + Dim.S("No persistent changes will be made.")
	}
	fmt.Println(line)
}

// Confirmation prompt ------------------------------------------------------ //

// ConfirmDivider prints the separator shown before each confirmation.
func ConfirmDivider() {
	fmt.Println()
	fmt.Println("  " + HRule(78))
}

// ConfirmHeader prints the confirmation headline for a rule.
func ConfirmHeader(ruleID string) {
	fmt.Println("  " + Warning.S("! CONFIRMATION REQUIRED") + "  " + Accent.S(ruleID))
	fmt.Println("  " + Dim.S("This change is outside the centralized safe-mode policy."))
}

// ConfirmPrompt asks the user for consent and returns the parsed answer.
// EOF is treated as "no".
func ConfirmPrompt() (bool, error) {
	fmt.Printf("  %s %s ", Warning.S("→"), Bold.S("Apply this change? [y/N]"))

	reader := bufio.NewReader(os.Stdin)
	answer, err := reader.ReadString('\n')
	if err != nil {
		if err.Error() == "EOF" {
			fmt.Println()
			return false, nil
		}
		return false, err
	}

	answer = strings.ToLower(strings.TrimSpace(answer))
	return answer == "y" || answer == "yes", nil
}

// rules table labels ------------------------------------------------------- //

// RulesEmpty prints the message shown when no rules are found.
func RulesEmpty(dir string) {
	fmt.Println(Dim.Sf("  No rules found under %s.", dir))
}
