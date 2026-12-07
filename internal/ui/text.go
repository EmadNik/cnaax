package ui

import (
	"strings"
	"unicode"
	"unicode/utf8"
)

// padRight pads s with spaces to width, counting visible cells (ANSI
// sequences are zero width).
func padRight(s string, width int) string {
	w := Width(s)
	if w >= width {
		return s
	}
	return s + strings.Repeat(" ", width-w)
}

// PadLeft pads s on the left to width visible cells.
func PadLeft(s string, width int) string {
	w := Width(s)
	if w >= width {
		return s
	}
	return strings.Repeat(" ", width-w) + s
}

// Cut returns the longest prefix of s that fits in width visible cells.
// ANSI escape sequences are preserved whole; a reset is appended if styling
// was cut short so color can never leak past the returned string.
func Cut(s string, width int) string {
	if width <= 0 {
		return ""
	}

	var (
		out      strings.Builder
		w        int
		sawEsc   bool
		endsStop bool
	)

	for i := 0; i < len(s); {
		if s[i] == '\x1b' {
			j := i + 1
			switch {
			case j < len(s) && s[j] == '[':
				j++
				for j < len(s) && (s[j] < 0x40 || s[j] > 0x7e) {
					j++
				}
				if j < len(s) {
					j++
				}
			case j < len(s):
				j++
			}
			out.WriteString(s[i:j])
			sawEsc = true
			endsStop = j-i >= 4 && s[j-1] == 'm' && s[i:j] == ansiReset
			i = j
			continue
		}

		r, size := utf8.DecodeRuneInString(s[i:])
		rw := runeWidth(r)
		if w+rw > width {
			if sawEsc && !endsStop {
				out.WriteString(ansiReset)
			}
			return out.String()
		}
		out.WriteString(s[i : i+size])
		w += rw
		i += size
	}

	return out.String()
}

// truncate shortens s to width visible cells, appending an ellipsis when the
// text had to be cut.
func truncate(s string, width int) string {
	if width <= 0 {
		return ""
	}
	if Width(s) <= width {
		return s
	}
	if width == 1 {
		plain := PlainText(s)
		r, _ := utf8.DecodeRuneInString(plain)
		return string(r)
	}

	prefix := Cut(s, width-1)
	if strings.HasSuffix(prefix, ansiReset) {
		return strings.TrimSuffix(prefix, ansiReset) + "…" + ansiReset
	}
	return prefix + "…"
}

// Fit truncates or pads s to exactly width visible cells.
func Fit(s string, width int) string {
	if width <= 0 {
		return ""
	}
	if Width(s) > width {
		return padRight(truncate(s, width), width)
	}
	return padRight(s, width)
}

// Center centers s in width cells, adding an extra space to the right when
// the remainder is odd.
func Center(s string, width int) string {
	w := Width(s)
	if w >= width {
		return Fit(s, width)
	}
	left := (width - w) / 2
	return strings.Repeat(" ", left) + s + strings.Repeat(" ", width-w-left)
}

// Wrap splits plain text into lines no wider than width cells. Words longer
// than width are hard-split. The returned lines never contain trailing
// spaces.
func Wrap(text string, width int) []string {
	if width < 1 {
		return nil
	}

	var lines []string
	for _, paragraph := range strings.Split(text, "\n") {
		words := strings.Fields(paragraph)
		if len(words) == 0 {
			lines = append(lines, "")
			continue
		}

		current := ""
		currentW := 0
		for _, word := range words {
			wordW := Width(word)
			if currentW == 0 {
				if wordW <= width {
					current, currentW = word, wordW
					continue
				}
				// Hard-split an oversized word.
				for wordW > width {
					part := Cut(word, width)
					lines = append(lines, part)
					word = strings.TrimPrefix(word, part)
					wordW = Width(word)
				}
				current, currentW = word, wordW
				continue
			}

			if currentW+1+wordW <= width {
				current += " " + word
				currentW += 1 + wordW
				continue
			}

			lines = append(lines, current)
			for wordW > width {
				part := Cut(word, width)
				lines = append(lines, part)
				word = strings.TrimPrefix(word, part)
				wordW = Width(word)
			}
			current, currentW = word, wordW
		}
		if currentW > 0 {
			lines = append(lines, current)
		}
	}

	return lines
}

// TrimTo returns s shortened to width with an ellipsis and no padding.
func TrimTo(s string, width int) string {
	return truncate(s, width)
}

// RuneLen returns the number of visible cells in s.
func RuneLen(s string) int { return Width(s) }

// runeWidth returns the display width of r (half for combining marks).
func runeWidth(r rune) int {
	if r == 0 {
		return 0
	}
	if unicode.Is(unicode.Mn, r) || unicode.Is(unicode.Me, r) {
		return 0
	}
	if r < 32 {
		return 0
	}
	switch {
	case r == 0x200B: // zero width space
		return 0
	case r == 0xFE0F: // variation selector
		return 0
	case r >= 0x1F300 && r <= 0x1FAFF: // emoji blocks
		return 2
	}
	return 1
}

// Width returns the number of visible cells in s, ignoring ANSI escapes.
func Width(s string) int {
	var (
		w   int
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
			w += runeWidth(r)
		}
	}

	return w
}

// block gauge -------------------------------------------------------------- //

// Gauge renders a horizontal score bar such as:
//
//	[██████████░░░░░░░░░░]  score
//
// width includes the bracket ends.
func Gauge(score, width int) string {
	inner := width - 2
	if inner < 1 {
		inner = 1
	}
	score = clampScore(score)

	filled := inner * score / 100

	var sb strings.Builder
	sb.WriteString(Separator.S("["))

	var bar strings.Builder
	for i := 0; i < inner; i++ {
		if i < filled {
			bar.WriteString("█")
		} else {
			bar.WriteString("░")
		}
	}

	if Enabled() {
		color := fg(42, ansiGreen)
		switch {
		case score < 50:
			color = fg(203, ansiRed)
		case score < 80:
			color = fg(214, ansiYell)
		}
		sb.WriteString(color + bar.String() + ansiReset)
	} else {
		sb.WriteString(bar.String())
	}

	sb.WriteString(Separator.S("]"))
	return sb.String()
}

// ScoreBar renders an open-ended score bar (no bracket ends) whose width is
// exactly width cells. It is used by the dashboard hero.
func ScoreBar(score, width int) string {
	if width < 1 {
		return ""
	}
	score = clampScore(score)
	filled := width * score / 100

	fill, empty := "█", "░"
	color := fg(42, ansiGreen)
	switch {
	case score < 50:
		color = fg(203, ansiRed)
	case score < 80:
		color = fg(214, ansiYell)
	}

	if !Enabled() {
		return strings.Repeat(fill, filled) + strings.Repeat(empty, width-filled)
	}
	// A subtle two-tone fill gives the bar depth without a gradient library.
	return color + strings.Repeat(fill, filled) +
		fg(238, ansiDim) + strings.Repeat(empty, width-filled) + ansiReset
}

func clampScore(score int) int {
	if score < 0 {
		return 0
	}
	if score > 100 {
		return 100
	}
	return score
}

// miniBar is used in category summaries (share of passing checks).
func miniBar(pass, total, width int) string {
	inner := width - 2
	if inner < 1 {
		inner = 1
	}
	if total <= 0 {
		return Gauge(0, width)
	}

	filled := inner * pass / total
	var bar strings.Builder
	for i := 0; i < inner; i++ {
		if i < filled {
			bar.WriteString("▮")
		} else {
			bar.WriteString("▯")
		}
	}

	out := Separator.S("[") + bar.String() + Separator.S("]")
	return out
}
