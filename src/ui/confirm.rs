use super::layout::hrule;
use super::render::{set_version, CONTENT_WIDTH};
use super::theme::*;
use std::io::{self, Write};

/// OrUnknown renders a value or the standard NOT AVAILABLE placeholder.
pub fn or_unknown(s: &str) -> String {
    if s.trim().is_empty() {
        return DIM.s("NOT AVAILABLE");
    }
    s.to_string()
}

/// Severity returns the styled severity token.
pub fn severity(sev: &str) -> String {
    sv(sev)
}

/// Risk returns the styled risk token.
pub fn risk(risk: &str) -> String {
    rk(risk)
}

/// Status returns the styled status token.
pub fn status(status: &str) -> String {
    st(status)
}

/// PlanHeader prints the plan banner and mode.
pub fn plan_header(dry_run: bool) {
    super::banner::banner(&version_const());
    println!();
    plan_mode_line(dry_run);
}

fn version_const() -> String {
    // Keep in sync with render.rs via a helper; SetVersion updates render.
    // The banner argument is cosmetic only when set by the app.
    super::render::version_string_for_confirm()
}

pub(crate) fn plan_mode_line(dry_run: bool) {
    let mut mode = "PLAN";
    let kind = "INFO";
    if dry_run {
        mode = "DRY RUN";
    }
    let mut line = format!("  {}  {}", DIM.s("mode"), pill(kind, mode));
    if dry_run {
        line.push_str(&format!(
            "   {}",
            DIM.s("No persistent changes will be made.")
        ));
    }
    println!("{}", line);
}

// Confirmation prompt ------------------------------------------------------

/// ConfirmDivider prints the separator shown before each confirmation.
pub fn confirm_divider() {
    println!();
    println!("  {}", hrule(78));
}

/// ConfirmHeader prints the confirmation headline for a rule.
pub fn confirm_header(rule_id: &str) {
    println!(
        "  {}  {}",
        WARNING.s("! CONFIRMATION REQUIRED"),
        ACCENT.s(rule_id)
    );
    println!(
        "  {}",
        DIM.s("This change is outside the centralized safe-mode policy.")
    );
}

/// ConfirmPrompt asks the user for consent and returns the parsed answer.
pub fn confirm_prompt() -> Result<bool, String> {
    print!(
        "  {} {} ",
        WARNING.s("→"),
        BOLD.s("Apply this change? [y/N]")
    );
    let _ = io::stdout().flush();

    let mut answer = String::new();
    let n = match io::stdin().read_line(&mut answer) {
        Ok(n) => n,
        Err(e) => return Err(e.to_string()),
    };
    if n == 0 || !answer.ends_with('\n') {
        println!();
        return Ok(false);
    }

    let answer = answer.trim().to_lowercase();
    Ok(answer == "y" || answer == "yes")
}

// rules table labels -------------------------------------------------------

/// RulesEmpty prints the message shown when no rules are found.
pub fn rules_empty(dir: &str) {
    println!("{}", DIM.s(&format!("  No rules found under {}.", dir)));
}

// Silence unused import warning; CONTENT_WIDTH is not used here but kept
// available for callers that mirror the Go package layout.
#[allow(dead_code)]
const _CONTENT_WIDTH: usize = CONTENT_WIDTH;
#[allow(dead_code)]
fn _keep_set_version() {
    set_version("CNAAX");
}
