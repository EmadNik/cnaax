// Package ui implements the CNAAX terminal color scheme and the styled CLI
// output shared by every command. Colors are detected once: NO_COLOR,
// CNAAX_NO_COLOR, CLICOLOR=0, a non-TTY stdout, or TERM=dumb turn them off;
// CNAAX_COLOR=1 turns them on explicitly.
package ui

import (
	"fmt"
	"os"
	"strconv"
	"strings"
	"sync"
)

// ANSI SGR sequences used by the theme.
const (
	ansiReset    = "\x1b[0m"
	ansiBold     = "\x1b[1m"
	ansiDim      = "\x1b[2m"
	ansiItalic   = "\x1b[3m"
	ansiUndline  = "\x1b[4m"
	ansiReverse  = "\x1b[7m"
	ansiNobold   = "\x1b[22m"
	ansiNoItalic = "\x1b[23m"

	ansiRed   = "\x1b[31m"
	ansiGreen = "\x1b[32m"
	ansiYell  = "\x1b[33m"
	ansiBlue  = "\x1b[34m"
	ansiMag   = "\x1b[35m"
	ansiCyan  = "\x1b[36m"
	ansiWhite = "\x1b[37m"
	ansiGray  = "\x1b[90m"
	ansiBrRed = "\x1b[91m"
	ansiBrGrn = "\x1b[92m"
	ansiBrYel = "\x1b[93m"
	ansiBrBlu = "\x1b[94m"
	ansiBrCyn = "\x1b[96m"
	ansiBrWht = "\x1b[97m"

	ansiBgRed   = "\x1b[41m"
	ansiBgGreen = "\x1b[42m"
	ansiBgYell  = "\x1b[43m"
	ansiBgBlue  = "\x1b[44m"
	ansiBgMag   = "\x1b[45m"
	ansiBgCyan  = "\x1b[46m"
	ansiBgGray  = "\x1b[100m"
	ansiFgBlack = "\x1b[30m"
	ansiFgWht   = "\x1b[97m"
)

// Theme tracks whether styling output is enabled.
type Theme struct {
	once     sync.Once
	headless bool
	forced   bool
	set      bool
}

var theme Theme

// isTTY reports whether stdout is attached to a character device.
func isTTY() bool {
	info, err := os.Stdout.Stat()
	if err != nil {
		return false
	}
	return info.Mode()&os.ModeCharDevice != 0
}

// NoColor forces styling off from this point (used by --no-color and tests).
func NoColor() {
	theme.set = true
	theme.forced = false
	theme.headless = true
}

// ForceColor forces styling on even when stdout is not a terminal.
func ForceColor() {
	theme.set = true
	theme.forced = true
	theme.headless = false
}

// Refresh re-runs environment detection from a clean state (used by tests).
func Refresh() {
	theme = Theme{}
}

// Enabled reports whether ANSI styling is active.
func Enabled() bool {
	return !resolvedHeadless()
}

func resolvedHeadless() bool {
	theme.once.Do(resolveTheme)
	return theme.headless
}

// resolveTheme decides color support from the environment exactly once.
func resolveTheme() {
	// A programmatic override wins.
	if theme.set {
		return
	}

	// NO_COLOR: https://no-color.org/ -- any non-empty value disables.
	if _, ok := lookupEnvNotEmpty("NO_COLOR"); ok {
		theme.headless = true
		return
	}
	if v, ok := lookupEnvNotEmpty("CNAAX_NO_COLOR"); ok && truthy(v) {
		theme.headless = true
		return
	}
	if v, ok := lookupEnvNotEmpty("CNAAX_COLOR"); ok && truthy(v) {
		return
	}
	if v, ok := lookupEnvNotEmpty("CLICOLOR_FORCE"); ok && truthy(v) {
		return
	}
	if v, ok := lookupEnvNotEmpty("CLICOLOR"); ok && strings.TrimSpace(v) == "0" {
		theme.headless = true
		return
	}
	if !isTTY() {
		theme.headless = true
		return
	}
	term := strings.ToLower(strings.TrimSpace(os.Getenv("TERM")))
	if term == "" || term == "dumb" {
		theme.headless = true
	}
}

func truthy(v string) bool {
	switch strings.ToLower(strings.TrimSpace(v)) {
	case "1", "on", "yes", "true":
		return true
	}
	return false
}

// lookupEnvNotEmpty returns the first non-empty environment variable value.
func lookupEnvNotEmpty(names ...string) (string, bool) {
	for _, n := range names {
		if v := strings.TrimSpace(os.Getenv(n)); v != "" {
			return v, true
		}
	}
	return "", false
}

// ---------------------------------------------------------------------------
// color capability
// ---------------------------------------------------------------------------

var (
	extOnce  sync.Once
	ext256   bool
	extTrue  bool
	lightBG  bool
	lightSet bool
)

// detectExtended runs once and records the terminal's color capabilities.
// It intentionally does not consider Enabled(): capability and enablement are
// separate concerns.
func detectExtended() {
	term := strings.ToLower(os.Getenv("TERM"))
	ct := strings.ToLower(os.Getenv("COLORTERM"))

	extTrue = strings.Contains(ct, "truecolor") || strings.Contains(ct, "24bit")
	ext256 = extTrue || strings.Contains(term, "256color") || strings.Contains(term, "truecolor")

	// COLORFGBG is commonly "fg;bg" (0-15). A bright background number means
	// the user runs a light theme; decorations adapt to stay readable.
	if v, ok := lookupEnvNotEmpty("COLORFGBG"); ok {
		parts := strings.Split(v, ";")
		if n, err := strconv.Atoi(parts[len(parts)-1]); err == nil {
			lightBG = n >= 7 && n != 8
			lightSet = true
		}
	}
}

func has256() bool {
	extOnce.Do(detectExtended)
	return ext256
}

func hasTrueColor() bool {
	extOnce.Do(detectExtended)
	return extTrue
}

func isLight() bool {
	extOnce.Do(detectExtended)
	return lightSet && lightBG
}

// fg picks a 256-color foreground when supported, falling back to a classic
// SGR sequence otherwise.
func fg(n int, fallback string) string {
	if has256() {
		return fmt.Sprintf("\x1b[38;5;%dm", n)
	}
	return fallback
}

// bg picks a 256-color background when supported, falling back to a classic
// SGR sequence otherwise.
func bg(n int, fallback string) string {
	if has256() {
		return fmt.Sprintf("\x1b[48;5;%dm", n)
	}
	return fallback
}

// palette makes simple light/dark aware selections.
func palette(dark, light, fallback string) string {
	if has256() {
		if isLight() {
			return light
		}
		return dark
	}
	return fallback
}

// Style is a pair of ANSI sequences applied when styling is enabled. A style
// may be static or resolved lazily so that color capability detection happens
// at render time rather than at package initialization.
type Style struct {
	seq string
	mk  func() string
}

// S wraps text with this style.
func (s Style) S(text string) string {
	if !Enabled() {
		return text
	}
	seq := s.seq
	if s.mk != nil {
		seq = s.mk()
	}
	if seq == "" {
		return text
	}
	return seq + text + ansiReset
}

// Sf formats then wraps.
func (s Style) Sf(format string, args ...interface{}) string {
	return s.S(fmt.Sprintf(format, args...))
}

// sequence returns the raw SGR sequence for composition helpers.
func (s Style) sequence() string {
	if !Enabled() {
		return ""
	}
	if s.mk != nil {
		return s.mk()
	}
	return s.seq
}

func newStyle(parts ...string) Style {
	return Style{seq: strings.Join(parts, "")}
}

func dynStyle(fn func() string) Style {
	return Style{mk: fn}
}

// PadTo applies this style then pads to width visible cells.
func (s Style) PadTo(text string, width int) string {
	return padRight(s.S(text), width)
}

// Palette ---------------------------------------------------------------- //
// Core styles used by CLI rendering and the TUI.

var (
	// Title is used for the CNAAX banner headline.
	Title = dynStyle(func() string { return ansiBold + fg(51, ansiCyan) })
	// Header styles section headings.
	Header = dynStyle(func() string { return ansiBold + fg(252, ansiWhite) })
	// Label styles field labels.
	Label = dynStyle(func() string { return fg(250, ansiWhite) })
	// Value styles field values (plain by design).
	Value = newStyle("")
	// Dim styles secondary text.
	Dim = dynStyle(func() string { return fg(245, ansiDim) })
	// Faint is quieter than Dim, for chrome that should disappear.
	Faint = dynStyle(func() string { return fg(240, ansiDim) })
	// Bold styles emphasis.
	Bold = newStyle(ansiBold)
	// Success marks positive results.
	Success = dynStyle(func() string { return ansiBold + fg(42, ansiBrGrn) })
	// Failure marks failing or errored results.
	Failure = dynStyle(func() string { return ansiBold + fg(203, ansiBrRed) })
	// Warning marks warnings and medium risks.
	Warning = dynStyle(func() string { return ansiBold + fg(214, ansiBrYel) })
	// Info marks informational highlights.
	Info = dynStyle(func() string { return fg(45, ansiBrCyn) })
	// Critical marks the most severe findings.
	Critical = dynStyle(func() string { return ansiBold + fg(200, ansiBrRed) })
	// Good marks mild positive states (booleans, availability).
	Good = dynStyle(func() string { return fg(114, ansiGreen) })
	// Separator styles dividers and footer notes.
	Separator = dynStyle(func() string { return fg(240, ansiDim) })
	// Accent is a secondary highlight (counts, gauges).
	Accent = dynStyle(func() string { return ansiBold + fg(39, ansiBlue) })
	// Brand is the product name in the header.
	Brand = dynStyle(func() string { return ansiBold + fg(51, ansiCyan) })
	// BrandAlt is the cool end of the brand gradient.
	BrandAlt = dynStyle(func() string { return ansiBold + fg(99, ansiMag) })
	// Neutral marks non-findings like NOT_APPLICABLE or SKIPPED.
	Neutral = dynStyle(func() string { return fg(245, ansiDim) })
	// White is a high-contrast text style for dark bars.
	White = dynStyle(func() string { return ansiBold + fg(255, ansiBrWht) })
	// Underline marks an active tab without relying on background color.
	Underline = newStyle(ansiBold, ansiUndline)

	// Border draws panel frames.
	Border = dynStyle(func() string { return palette("", "", ansiDim) + fg(238, "") })
	// BorderFocus draws the frame of the focused panel.
	BorderFocus = dynStyle(func() string { return fg(39, ansiCyan) })
	// PanelTitle styles a title embedded in a frame.
	PanelTitle = dynStyle(func() string { return ansiBold + fg(51, ansiCyan) })
	// BoxText is the default content style inside framed panels.
	BoxText = dynStyle(func() string { return fg(252, "") })
	// Bar is the full-width top header bar.
	Bar = dynStyle(func() string {
		return bg(236, ansiReverse) + fg(252, ansiWhite)
	})
	// BarDim is muted content on the header bar.
	BarDim = dynStyle(func() string {
		return bg(236, ansiReverse) + fg(245, ansiWhite)
	})
	// Selection is a full-row cursor highlight.
	Selection = dynStyle(func() string {
		return bg(237, ansiReverse) + ansiBold + fg(255, ansiWhite)
	})
	// Keycap styles keyboard hints.
	Keycap = dynStyle(func() string {
		return bg(238, ansiReverse) + fg(255, ansiBrWht)
	})
	// ScrollThumb marks the visible window in a scrollbar.
	ScrollThumb = dynStyle(func() string { return fg(45, ansiBrCyn) })
)

// GradientBrand renders each letter of s with a cool-to-violet gradient.
func GradientBrand(s string) string {
	if !Enabled() {
		return s
	}
	colors := []int{51, 45, 39, 33, 99, 135}
	var b strings.Builder
	i := 0
	for _, r := range s {
		c := colors[i%len(colors)]
		b.WriteString(fg(c, ansiCyan))
		b.WriteRune(r)
		i++
	}
	b.WriteString(ansiReset)
	return b.String()
}

// statusStyle maps result and transaction statuses to a style.
func statusStyle(status string) Style {
	switch status {
	case "PASS", "COMPLETED", "ROLLBACK_COMPLETED", "OK", "ACTIVE":
		return Success
	case "FAIL", "FAILED", "ERROR", "ROLLBACK_FAILED":
		return Failure
	case "WARN":
		return Warning
	case "UNSUPPORTED", "RUNNING", "PENDING":
		return Info
	case "NOT_APPLICABLE", "SKIPPED":
		return Neutral
	default:
		return Label
	}
}

// severityStyle maps rule severities to a style.
func severityStyle(sev string) Style {
	switch strings.ToUpper(strings.TrimSpace(sev)) {
	case "CRITICAL":
		return Critical
	case "HIGH":
		return Failure
	case "MEDIUM":
		return Warning
	case "LOW":
		return Info
	default:
		return Label
	}
}

// riskStyle maps change/lockout risk levels to a style.
func riskStyle(risk string) Style {
	switch strings.ToUpper(strings.TrimSpace(risk)) {
	case "CRITICAL":
		return Critical
	case "HIGH":
		return Failure
	case "MEDIUM":
		return Warning
	case "LOW":
		return Good
	default:
		return Label
	}
}

func st(status string) string { return statusStyle(status).S(status) }
func sv(sev string) string    { return severityStyle(sev).S(sev) }
func rk(risk string) string   { return riskStyle(risk).S(risk) }

// ---------------------------------------------------------------------------
// pills, icons, chrome
// ---------------------------------------------------------------------------

// pillPalette returns foreground, background, and no-color text for a status.
func pillPalette(kind string) (fgc, bgc string, plain string) {
	switch strings.ToUpper(strings.TrimSpace(kind)) {
	case "PASS", "COMPLETED", "ACTIVE", "OK", "ROLLBACK_COMPLETED":
		return fg(255, ansiFgWht), bg(22, ansiBgGreen), ansiFgBlack + ansiBgGreen
	case "FAIL", "FAILED":
		return fg(255, ansiFgWht), bg(124, ansiBgRed), ansiFgWht + ansiBgRed
	case "ERROR", "ROLLBACK_FAILED":
		return fg(255, ansiFgWht), bg(160, ansiBgRed), ansiFgWht + ansiBgRed
	case "WARN", "MEDIUM":
		return fg(0, ansiFgBlack), bg(214, ansiBgYell), ansiFgBlack + ansiBgYell
	case "CRITICAL":
		return fg(255, ansiFgWht), bg(90, ansiBgMag), ansiFgWht + ansiBgMag
	case "HIGH", "UNSUPPORTED":
		return fg(255, ansiFgWht), bg(24, ansiBgBlue), ansiFgWht + ansiBgBlue
	case "LOW", "INFO", "PENDING":
		return fg(255, ansiFgWht), bg(24, ansiBgBlue), ansiFgWht + ansiBgBlue
	case "NOT_APPLICABLE", "SKIPPED", "NOT_AVAILABLE":
		return fg(250, ansiFgWht), bg(238, ansiBgGray), ansiFgWht + ansiBgGray
	default:
		return fg(252, ansiFgWht), bg(240, ansiBgGray), ansiFgWht + ansiBgGray
	}
}

// Pill renders a compact badge such as " PASS ". Without color it degrades
// to a bracketed token so layouts stay readable.
func Pill(kind, label string) string {
	if !Enabled() {
		return "[" + label + "]"
	}
	fgc, bgc, _ := pillPalette(kind)
	return ansiBold + fgc + bgc + " " + label + " " + ansiReset
}

// PillInline renders a badge without leading/trailing padding.
func PillInline(kind, label string) string {
	if !Enabled() {
		return label
	}
	fgc, bgc, _ := pillPalette(kind)
	return ansiBold + fgc + bgc + label + ansiReset
}

// StatusPill renders a status token as a colored badge.
func StatusPill(status string) string {
	return Pill(status, strings.ToUpper(strings.TrimSpace(status)))
}

// SeverityPill renders a severity token as a colored badge.
func SeverityPill(sev string) string {
	return Pill(sev, strings.ToUpper(strings.TrimSpace(sev)))
}

// StatusIcon returns a compact glyph for a status.
func StatusIcon(status string) string {
	switch strings.ToUpper(strings.TrimSpace(status)) {
	case "PASS", "COMPLETED", "ROLLBACK_COMPLETED", "ACTIVE", "OK":
		return "✔"
	case "FAIL", "FAILED", "ERROR", "ROLLBACK_FAILED":
		return "✖"
	case "WARN":
		return "▲"
	case "UNSUPPORTED":
		return "?"
	case "NOT_APPLICABLE":
		return "–"
	case "SKIPPED":
		return "·"
	case "PENDING":
		return "◷"
	default:
		return "•"
	}
}

// StatusGlyph renders a colored status icon.
func StatusGlyph(status string) string {
	return statusStyle(status).S(StatusIcon(status))
}

// SeverityDot renders a compact colored severity marker.
func SeverityDot(sev string) string {
	return severityStyle(sev).S("●")
}

// KeyHint renders "key description" with the key emphasized.
func KeyHint(key, description string) string {
	if !Enabled() {
		return "[" + key + "] " + description
	}
	return Keycap.S(" "+key+" ") + " " + Dim.S(description)
}

// Spark renders a small score band label.
func ScoreLabel(score int) string {
	switch {
	case score >= 90:
		return "EXCELLENT"
	case score >= 80:
		return "GOOD"
	case score >= 60:
		return "FAIR"
	case score >= 40:
		return "AT RISK"
	default:
		return "CRITICAL"
	}
}

// ScoreStyle returns the semantic style for a score band.
func ScoreStyle(score int) Style {
	switch {
	case score >= 80:
		return Success
	case score >= 60:
		return Warning
	default:
		return Failure
	}
}
