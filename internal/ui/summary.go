package ui

// ValueStyled renders a field value (plain by design).
func ValueStyled(s string) string {
	return Label.S(s)
}

// StatusPad styles then pads a status token to width visible cells.
func StatusPad(status string, width int) string {
	return statusStyle(status).Sf("%-*s", width, status)
}

// SeverityPad styles then pads a severity token to width visible cells.
func SeverityPad(sev string, width int) string {
	return severityStyle(sev).Sf("%-*s", width, sev)
}

// RiskPad styles then pads a risk token to width visible cells.
func RiskPad(risk string, width int) string {
	return riskStyle(risk).Sf("%-*s", width, risk)
}

// Truncate shortens s to width visible cells, appending an ellipsis when the
// text had to be cut.
func Truncate(s string, width int) string {
	return truncate(s, width)
}

// Pad pads s (possibly styled) to width visible cells.
func Pad(s string, width int) string {
	return padRight(s, width)
}
