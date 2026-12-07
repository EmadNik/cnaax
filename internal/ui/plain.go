package ui

import (
	"strings"
)

// PlainText strips any ANSI escape sequences from s.
func PlainText(s string) string {
	if !Enabled() && !strings.ContainsRune(s, '\x1b') {
		return s
	}
	if !strings.ContainsRune(s, '\x1b') {
		return s
	}

	var (
		out strings.Builder
		inE bool
	)
	for _, r := range s {
		switch {
		case !inE && r == '\x1b':
			inE = true
		case inE:
			if (r >= 'a' && r <= 'z') || (r >= 'A' && r <= 'Z') {
				inE = false
			}
		default:
			out.WriteRune(r)
		}
	}
	return out.String()
}
