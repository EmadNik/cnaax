use super::theme::*;

/// ValueStyled renders a field value (plain by design).
pub fn value_styled(s: &str) -> String {
    LABEL.s(s)
}

/// StatusPad styles then pads a status token to width visible cells.
pub fn status_pad(status: &str, width: usize) -> String {
    let padded = format!("{:<width$}", status, width = width);
    status_style(status).s(&padded)
}

/// SeverityPad styles then pads a severity token to width visible cells.
pub fn severity_pad(sev: &str, width: usize) -> String {
    let padded = format!("{:<width$}", sev, width = width);
    severity_style(sev).s(&padded)
}

/// RiskPad styles then pads a risk token to width visible cells.
pub fn risk_pad(risk: &str, width: usize) -> String {
    let padded = format!("{:<width$}", risk, width = width);
    risk_style(risk).s(&padded)
}

/// Pad pads s (possibly styled) to width visible cells.
pub fn pad(s: &str, width: usize) -> String {
    super::text::pad_right(s, width)
}
