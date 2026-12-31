use super::layout::hrule;
use super::theme::*;

/// logoLines is the ANSI Shadow "CNAAX" wordmark. Every line is 46 cells.
const LOGO_LINES: [&str; 6] = [
    " ██████╗███╗   ██╗ █████╗  █████╗ ██╗  ██╗",
    "██╔════╝████╗  ██║██╔══██╗██╔══██╗╚██╗██╔╝",
    "██║     ██╔██╗ ██║███████║███████║ ╚███╔╝ ",
    "██║     ██║╚██╗██║██╔══██║██╔══██║ ██╔██╗ ",
    "╚██████╗██║ ╚████║██║  ██║██║  ██║██╔╝ ██╗",
    " ╚═════╝╚═╝  ╚═══╝╚═╝  ╚═╝╚═╝  ╚═╝╚═╝  ╚═╝",
];

const LOGO_WIDTH: usize = 46;

const LOGO_GRADIENT: [i32; 6] = [51, 45, 39, 33, 99, 135];

/// Wordmark returns the plain CNAAX wordmark rows.
pub fn wordmark() -> Vec<String> {
    LOGO_LINES.iter().map(|s| s.to_string()).collect()
}

/// WordmarkWidth is the visible width of the wordmark.
pub const WORDMARK_WIDTH: usize = LOGO_WIDTH;

/// WordmarkStyled returns the wordmark with a vertical color gradient.
pub fn wordmark_styled() -> Vec<String> {
    LOGO_LINES
        .iter()
        .enumerate()
        .map(|(i, line)| {
            if !enabled() {
                line.to_string()
            } else {
                format!(
                    "{}{}{}",
                    fg(LOGO_GRADIENT[i % LOGO_GRADIENT.len()], ANSI_CYAN),
                    line,
                    ANSI_RESET
                )
            }
        })
        .collect()
}

/// Banner prints the compact branded header used by every command.
pub fn banner(version: &str) {
    let name = gradient_brand("CNAAX");
    let tag = DIM.s("Linux security audit & hardening");
    if !version.is_empty() {
        let v = version.strip_prefix("CNAAX ").unwrap_or(version);
        println!(
            "  {} {}  {} {}",
            name,
            WHITE.s(v),
            SEPARATOR.s("·"),
            tag
        );
    } else {
        println!("  {}  {} {}", name, SEPARATOR.s("·"), tag);
    }
    println!("  {}", hrule(76));
}

/// Hero prints the large wordmark plus tagline.
pub fn hero(version: &str) {
    for line in wordmark_styled() {
        println!("  {}", line);
    }

    println!();
    let tag = DIM.s("Linux security audit & hardening");
    let mut ver = String::new();
    if !version.is_empty() {
        let v = version.strip_prefix("CNAAX ").unwrap_or(version);
        ver = BRAND.s(v);
    }
    if !ver.is_empty() {
        println!("  {}  {}  {}", tag, SEPARATOR.s("·"), ver);
    } else {
        println!("  {}", tag);
    }
    println!("  {}", hrule(76));
}
