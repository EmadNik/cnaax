package ui

import (
	"fmt"
	"strings"
)

// logoLines is the ANSI Shadow "CNAAX" wordmark. Every line is 46 cells.
var logoLines = []string{
	" ██████╗███╗   ██╗ █████╗  █████╗ ██╗  ██╗",
	"██╔════╝████╗  ██║██╔══██╗██╔══██╗╚██╗██╔╝",
	"██║     ██╔██╗ ██║███████║███████║ ╚███╔╝ ",
	"██║     ██║╚██╗██║██╔══██║██╔══██║ ██╔██╗ ",
	"╚██████╗██║ ╚████║██║  ██║██║  ██║██╔╝ ██╗",
	" ╚═════╝╚═╝  ╚═══╝╚═╝  ╚═╝╚═╝  ╚═╝╚═╝  ╚═╝",
}

const logoWidth = 46

// logoGradient colors each wordmark row from cyan to violet.
var logoGradient = []int{51, 45, 39, 33, 99, 135}

// Wordmark returns the plain CNAAX wordmark rows.
func Wordmark() []string {
	out := make([]string, len(logoLines))
	copy(out, logoLines)
	return out
}

// WordmarkWidth is the visible width of the wordmark.
const WordmarkWidth = logoWidth

// WordmarkStyled returns the wordmark with a vertical color gradient.
func WordmarkStyled() []string {
	out := make([]string, len(logoLines))
	for i, line := range logoLines {
		if !Enabled() {
			out[i] = line
			continue
		}
		out[i] = fg(logoGradient[i%len(logoGradient)], ansiCyan) + line + ansiReset
	}
	return out
}

// Banner prints the compact branded header used by every command.
func Banner(version string) {
	name := GradientBrand("CNAAX")
	tag := Dim.S("Linux security audit & hardening")
	if version != "" {
		version = strings.TrimPrefix(version, "CNAAX ")
		fmt.Printf("  %s %s  %s %s\n", name, White.S(version), Separator.S("·"), tag)
	} else {
		fmt.Printf("  %s  %s %s\n", name, Separator.S("·"), tag)
	}
	fmt.Println("  " + HRule(76))
}

// Hero prints the large wordmark plus tagline. It is used by the two
// dashboard-style commands (detect and audit).
func Hero(version string) {
	for _, line := range WordmarkStyled() {
		fmt.Println("  " + line)
	}

	fmt.Println()
	tag := Dim.S("Linux security audit & hardening")
	ver := ""
	if version != "" {
		ver = Brand.S(strings.TrimPrefix(version, "CNAAX "))
	}
	if ver != "" {
		fmt.Printf("  %s  %s  %s\n", tag, Separator.S("·"), ver)
	} else {
		fmt.Printf("  %s\n", tag)
	}
	fmt.Println("  " + HRule(76))
}
