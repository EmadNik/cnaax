use std::env;
use std::sync::{Mutex, OnceLock};

pub const ANSI_RESET: &str = "\x1b[0m";
pub const ANSI_BOLD: &str = "\x1b[1m";
pub const ANSI_DIM: &str = "\x1b[2m";
pub const ANSI_ITALIC: &str = "\x1b[3m";
pub const ANSI_UNDELINE: &str = "\x1b[4m";
pub const ANSI_REVERSE: &str = "\x1b[7m";
pub const ANSI_NOBOLD: &str = "\x1b[22m";
pub const ANSI_NO_ITALIC: &str = "\x1b[23m";

pub const ANSI_RED: &str = "\x1b[31m";
pub const ANSI_GREEN: &str = "\x1b[32m";
pub const ANSI_YELL: &str = "\x1b[33m";
pub const ANSI_BLUE: &str = "\x1b[34m";
pub const ANSI_MAG: &str = "\x1b[35m";
pub const ANSI_CYAN: &str = "\x1b[36m";
pub const ANSI_WHITE: &str = "\x1b[37m";
pub const ANSI_GRAY: &str = "\x1b[90m";
pub const ANSI_BR_RED: &str = "\x1b[91m";
pub const ANSI_BR_GRN: &str = "\x1b[92m";
pub const ANSI_BR_YEL: &str = "\x1b[93m";
pub const ANSI_BR_BLU: &str = "\x1b[94m";
pub const ANSI_BR_CYN: &str = "\x1b[96m";
pub const ANSI_BR_WHT: &str = "\x1b[97m";

pub const ANSI_BG_RED: &str = "\x1b[41m";
pub const ANSI_BG_GREEN: &str = "\x1b[42m";
pub const ANSI_BG_YELL: &str = "\x1b[43m";
pub const ANSI_BG_BLUE: &str = "\x1b[44m";
pub const ANSI_BG_MAG: &str = "\x1b[45m";
pub const ANSI_BG_CYAN: &str = "\x1b[46m";
pub const ANSI_BG_GRAY: &str = "\x1b[100m";
pub const ANSI_FG_BLACK: &str = "\x1b[30m";
pub const ANSI_FG_WHT: &str = "\x1b[97m";

#[derive(Default)]
struct ThemeState {
    resolved: bool,
    headless: bool,
    forced: bool,
    set: bool,
}

fn theme_state() -> &'static Mutex<ThemeState> {
    static STATE: OnceLock<Mutex<ThemeState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(ThemeState::default()))
}

fn is_tty() -> bool {
    // Mirrors Go's os.Stdout.Stat() ModeCharDevice check.
    unsafe {
        let mut st: libc::stat = std::mem::zeroed();
        if libc::fstat(libc::STDOUT_FILENO, &mut st) != 0 {
            return false;
        }
        (st.st_mode & libc::S_IFMT) == libc::S_IFCHR
    }
}

/// NoColor forces styling off from this point (used by --no-color and tests).
pub fn no_color() {
    let mut st = theme_state().lock().unwrap();
    st.set = true;
    st.forced = false;
    st.headless = true;
    st.resolved = true;
}

/// ForceColor forces styling on even when stdout is not a terminal.
pub fn force_color() {
    let mut st = theme_state().lock().unwrap();
    st.set = true;
    st.forced = true;
    st.headless = false;
    st.resolved = true;
}

/// Refresh re-runs environment detection from a clean state (used by tests).
pub fn refresh() {
    let mut st = theme_state().lock().unwrap();
    *st = ThemeState::default();
}

/// Enabled reports whether ANSI styling is active.
pub fn enabled() -> bool {
    !resolved_headless()
}

fn resolved_headless() -> bool {
    let mut st = theme_state().lock().unwrap();
    if !st.resolved {
        st.resolved = true;
        if !st.set {
            resolve_theme(&mut st);
        }
    }
    st.headless
}

fn resolve_theme(st: &mut ThemeState) {
    if lookup_env_not_empty(&["NO_COLOR"]).is_some() {
        st.headless = true;
        return;
    }
    if let Some(v) = lookup_env_not_empty(&["CNAAX_NO_COLOR"]) {
        if truthy(&v) {
            st.headless = true;
            return;
        }
    }
    if let Some(v) = lookup_env_not_empty(&["CNAAX_COLOR"]) {
        if truthy(&v) {
            return;
        }
    }
    if let Some(v) = lookup_env_not_empty(&["CLICOLOR_FORCE"]) {
        if truthy(&v) {
            return;
        }
    }
    if let Some(v) = lookup_env_not_empty(&["CLICOLOR"]) {
        if v.trim() == "0" {
            st.headless = true;
            return;
        }
    }
    if !is_tty() {
        st.headless = true;
        return;
    }
    let term = env::var("TERM").unwrap_or_default().trim().to_lowercase();
    if term.is_empty() || term == "dumb" {
        st.headless = true;
    }
}

fn truthy(v: &str) -> bool {
    matches!(
        v.trim().to_lowercase().as_str(),
        "1" | "on" | "yes" | "true"
    )
}

fn lookup_env_not_empty(names: &[&str]) -> Option<String> {
    for n in names {
        if let Ok(v) = env::var(n) {
            let t = v.trim().to_string();
            if !t.is_empty() {
                return Some(t);
            }
        }
    }
    None
}

#[derive(Default)]
struct ExtState {
    resolved: bool,
    ext256: bool,
    ext_true: bool,
    light_bg: bool,
    light_set: bool,
}

fn ext_state() -> &'static Mutex<ExtState> {
    static STATE: OnceLock<Mutex<ExtState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(ExtState::default()))
}

fn detect_extended(st: &mut ExtState) {
    let term = env::var("TERM").unwrap_or_default().to_lowercase();
    let ct = env::var("COLORTERM").unwrap_or_default().to_lowercase();
    st.ext_true = ct.contains("truecolor") || ct.contains("24bit");
    st.ext256 = st.ext_true || term.contains("256color") || term.contains("truecolor");
    if let Some(v) = lookup_env_not_empty(&["COLORFGBG"]) {
        let parts: Vec<&str> = v.split(';').collect();
        if let Some(last) = parts.last() {
            if let Ok(n) = last.parse::<i32>() {
                st.light_bg = n >= 7 && n != 8;
                st.light_set = true;
            }
        }
    }
}

fn with_ext<T>(f: impl FnOnce(&ExtState) -> T) -> T {
    let mut st = ext_state().lock().unwrap();
    if !st.resolved {
        st.resolved = true;
        detect_extended(&mut st);
    }
    f(&st)
}

pub fn has256() -> bool {
    with_ext(|s| s.ext256)
}

pub fn has_true_color() -> bool {
    with_ext(|s| s.ext_true)
}

pub fn is_light() -> bool {
    with_ext(|s| s.light_set && s.light_bg)
}

pub fn fg(n: i32, fallback: &str) -> String {
    if has256() {
        format!("\x1b[38;5;{}m", n)
    } else {
        fallback.to_string()
    }
}

pub fn bg(n: i32, fallback: &str) -> String {
    if has256() {
        format!("\x1b[48;5;{}m", n)
    } else {
        fallback.to_string()
    }
}

fn palette(dark: &str, light: &str, fallback: &str) -> String {
    if has256() {
        if is_light() {
            light.to_string()
        } else {
            dark.to_string()
        }
    } else {
        fallback.to_string()
    }
}

#[derive(Clone, Copy)]
pub struct Style {
    f: fn() -> String,
}

impl Style {
    pub fn s(&self, text: &str) -> String {
        if !enabled() {
            return text.to_string();
        }
        let seq = (self.f)();
        if seq.is_empty() {
            return text.to_string();
        }
        format!("{}{}{}", seq, text, ANSI_RESET)
    }

    pub fn sequence(&self) -> String {
        if !enabled() {
            return String::new();
        }
        (self.f)()
    }

    pub fn pad_to(&self, text: &str, width: usize) -> String {
        let s = self.s(text);
        crate::ui::pad_right(&s, width)
    }
}

fn empty_seq() -> String {
    String::new()
}

fn bold_seq() -> String {
    ANSI_BOLD.to_string()
}

fn title_seq() -> String {
    format!("{}{}", ANSI_BOLD, fg(51, ANSI_CYAN))
}
fn header_seq() -> String {
    format!("{}{}", ANSI_BOLD, fg(252, ANSI_WHITE))
}
fn label_seq() -> String {
    fg(250, ANSI_WHITE)
}
fn dim_seq() -> String {
    fg(245, ANSI_DIM)
}
fn faint_seq() -> String {
    fg(240, ANSI_DIM)
}
fn success_seq() -> String {
    format!("{}{}", ANSI_BOLD, fg(42, ANSI_BR_GRN))
}
fn failure_seq() -> String {
    format!("{}{}", ANSI_BOLD, fg(203, ANSI_BR_RED))
}
fn warning_seq() -> String {
    format!("{}{}", ANSI_BOLD, fg(214, ANSI_BR_YEL))
}
fn info_seq() -> String {
    fg(45, ANSI_BR_CYN)
}
fn critical_seq() -> String {
    format!("{}{}", ANSI_BOLD, fg(200, ANSI_BR_RED))
}
fn good_seq() -> String {
    fg(114, ANSI_GREEN)
}
fn separator_seq() -> String {
    fg(240, ANSI_DIM)
}
fn accent_seq() -> String {
    format!("{}{}", ANSI_BOLD, fg(39, ANSI_BLUE))
}
fn brand_seq() -> String {
    format!("{}{}", ANSI_BOLD, fg(51, ANSI_CYAN))
}
fn brand_alt_seq() -> String {
    format!("{}{}", ANSI_BOLD, fg(99, ANSI_MAG))
}
fn neutral_seq() -> String {
    fg(245, ANSI_DIM)
}
fn white_seq() -> String {
    format!("{}{}", ANSI_BOLD, fg(255, ANSI_BR_WHT))
}
fn underline_seq() -> String {
    format!("{}{}", ANSI_BOLD, ANSI_UNDELINE)
}
fn border_seq() -> String {
    let mut s = palette("", "", ANSI_DIM);
    s.push_str(&fg(238, ""));
    s
}
fn border_focus_seq() -> String {
    fg(39, ANSI_CYAN)
}
fn panel_title_seq() -> String {
    format!("{}{}", ANSI_BOLD, fg(51, ANSI_CYAN))
}
fn box_text_seq() -> String {
    fg(252, "")
}
fn bar_seq() -> String {
    format!("{}{}", bg(236, ANSI_REVERSE), fg(252, ANSI_WHITE))
}
fn bar_dim_seq() -> String {
    format!("{}{}", bg(236, ANSI_REVERSE), fg(245, ANSI_WHITE))
}
fn selection_seq() -> String {
    format!(
        "{}{}{}",
        bg(237, ANSI_REVERSE),
        ANSI_BOLD,
        fg(255, ANSI_WHITE)
    )
}
fn keycap_seq() -> String {
    format!("{}{}", bg(238, ANSI_REVERSE), fg(255, ANSI_BR_WHT))
}
fn scroll_thumb_seq() -> String {
    fg(45, ANSI_BR_CYN)
}

pub static TITLE: Style = Style { f: title_seq };
pub static HEADER: Style = Style { f: header_seq };
pub static LABEL: Style = Style { f: label_seq };
pub static VALUE: Style = Style { f: empty_seq };
pub static DIM: Style = Style { f: dim_seq };
pub static FAINT: Style = Style { f: faint_seq };
pub static BOLD: Style = Style { f: bold_seq };
pub static SUCCESS: Style = Style { f: success_seq };
pub static FAILURE: Style = Style { f: failure_seq };
pub static WARNING: Style = Style { f: warning_seq };
pub static INFO: Style = Style { f: info_seq };
pub static CRITICAL: Style = Style { f: critical_seq };
pub static GOOD: Style = Style { f: good_seq };
pub static SEPARATOR: Style = Style { f: separator_seq };
pub static ACCENT: Style = Style { f: accent_seq };
pub static BRAND: Style = Style { f: brand_seq };
pub static BRAND_ALT: Style = Style { f: brand_alt_seq };
pub static NEUTRAL: Style = Style { f: neutral_seq };
pub static WHITE: Style = Style { f: white_seq };
pub static UNDERLINE: Style = Style { f: underline_seq };
pub static BORDER: Style = Style { f: border_seq };
pub static BORDER_FOCUS: Style = Style {
    f: border_focus_seq,
};
pub static PANEL_TITLE: Style = Style { f: panel_title_seq };
pub static BOX_TEXT: Style = Style { f: box_text_seq };
pub static BAR: Style = Style { f: bar_seq };
pub static BAR_DIM: Style = Style { f: bar_dim_seq };
pub static SELECTION: Style = Style { f: selection_seq };
pub static KEYCAP: Style = Style { f: keycap_seq };
pub static SCROLL_THUMB: Style = Style {
    f: scroll_thumb_seq,
};

/// GradientBrand renders each letter of s with a cool-to-violet gradient.
pub fn gradient_brand(s: &str) -> String {
    if !enabled() {
        return s.to_string();
    }
    let colors = [51, 45, 39, 33, 99, 135];
    let mut b = String::new();
    for (i, r) in s.chars().enumerate() {
        let c = colors[i % colors.len()];
        b.push_str(&fg(c, ANSI_CYAN));
        b.push(r);
    }
    b.push_str(ANSI_RESET);
    b
}

pub fn status_style(status: &str) -> Style {
    match status {
        "PASS" | "COMPLETED" | "ROLLBACK_COMPLETED" | "OK" | "ACTIVE" => SUCCESS,
        "FAIL" | "FAILED" | "ERROR" | "ROLLBACK_FAILED" => FAILURE,
        "WARN" => WARNING,
        "UNSUPPORTED" | "RUNNING" | "PENDING" => INFO,
        "NOT_APPLICABLE" | "SKIPPED" => NEUTRAL,
        _ => LABEL,
    }
}

pub fn severity_style(sev: &str) -> Style {
    match sev.trim().to_uppercase().as_str() {
        "CRITICAL" => CRITICAL,
        "HIGH" => FAILURE,
        "MEDIUM" => WARNING,
        "LOW" => INFO,
        _ => LABEL,
    }
}

pub fn risk_style(risk: &str) -> Style {
    match risk.trim().to_uppercase().as_str() {
        "CRITICAL" => CRITICAL,
        "HIGH" => FAILURE,
        "MEDIUM" => WARNING,
        "LOW" => GOOD,
        _ => LABEL,
    }
}

pub fn st(status: &str) -> String {
    status_style(status).s(status)
}
pub fn sv(sev: &str) -> String {
    severity_style(sev).s(sev)
}
pub fn rk(risk: &str) -> String {
    risk_style(risk).s(risk)
}

fn pill_palette(kind: &str) -> (String, String, &'static str) {
    match kind.trim().to_uppercase().as_str() {
        "PASS" | "COMPLETED" | "ACTIVE" | "OK" | "ROLLBACK_COMPLETED" => (
            fg(255, ANSI_FG_WHT),
            bg(22, ANSI_BG_GREEN),
            "\x1b[30m\x1b[42m",
        ),
        "FAIL" | "FAILED" => (
            fg(255, ANSI_FG_WHT),
            bg(124, ANSI_BG_RED),
            "\x1b[97m\x1b[41m",
        ),
        "ERROR" | "ROLLBACK_FAILED" => (
            fg(255, ANSI_FG_WHT),
            bg(160, ANSI_BG_RED),
            "\x1b[97m\x1b[41m",
        ),
        "WARN" | "MEDIUM" => (
            fg(0, ANSI_FG_BLACK),
            bg(214, ANSI_BG_YELL),
            "\x1b[30m\x1b[43m",
        ),
        "CRITICAL" => (
            fg(255, ANSI_FG_WHT),
            bg(90, ANSI_BG_MAG),
            "\x1b[97m\x1b[45m",
        ),
        "HIGH" | "UNSUPPORTED" => (
            fg(255, ANSI_FG_WHT),
            bg(24, ANSI_BG_BLUE),
            "\x1b[97m\x1b[44m",
        ),
        "LOW" | "INFO" | "PENDING" => (
            fg(255, ANSI_FG_WHT),
            bg(24, ANSI_BG_BLUE),
            "\x1b[97m\x1b[44m",
        ),
        "NOT_APPLICABLE" | "SKIPPED" | "NOT_AVAILABLE" => (
            fg(250, ANSI_FG_WHT),
            bg(238, ANSI_BG_GRAY),
            "\x1b[97m\x1b[100m",
        ),
        _ => (
            fg(252, ANSI_FG_WHT),
            bg(240, ANSI_BG_GRAY),
            "\x1b[97m\x1b[100m",
        ),
    }
}

pub fn pill(kind: &str, label: &str) -> String {
    if !enabled() {
        return format!("[{}]", label);
    }
    let (fgc, bgc, _) = pill_palette(kind);
    format!("{}{}{} {} {}", ANSI_BOLD, fgc, bgc, label, ANSI_RESET)
}

pub fn pill_inline(kind: &str, label: &str) -> String {
    if !enabled() {
        return label.to_string();
    }
    let (fgc, bgc, _) = pill_palette(kind);
    format!("{}{}{}{}{}", ANSI_BOLD, fgc, bgc, label, ANSI_RESET)
}

pub fn status_pill(status: &str) -> String {
    pill(status, &status.trim().to_uppercase())
}

pub fn severity_pill(sev: &str) -> String {
    pill(sev, &sev.trim().to_uppercase())
}

pub fn status_icon(status: &str) -> &'static str {
    match status.trim().to_uppercase().as_str() {
        "PASS" | "COMPLETED" | "ROLLBACK_COMPLETED" | "ACTIVE" | "OK" => "✔",
        "FAIL" | "FAILED" | "ERROR" | "ROLLBACK_FAILED" => "✖",
        "WARN" => "▲",
        "UNSUPPORTED" => "?",
        "NOT_APPLICABLE" => "–",
        "SKIPPED" => "·",
        "PENDING" => "◷",
        _ => "•",
    }
}

pub fn status_glyph(status: &str) -> String {
    status_style(status).s(status_icon(status))
}

pub fn severity_dot(sev: &str) -> String {
    severity_style(sev).s("●")
}

pub fn key_hint(key: &str, description: &str) -> String {
    if !enabled() {
        return format!("[{}] {}", key, description);
    }
    format!("{} {}", KEYCAP.s(&format!(" {} ", key)), DIM.s(description))
}

pub fn score_label(score: i64) -> &'static str {
    if score >= 90 {
        "EXCELLENT"
    } else if score >= 80 {
        "GOOD"
    } else if score >= 60 {
        "FAIR"
    } else if score >= 40 {
        "AT RISK"
    } else {
        "CRITICAL"
    }
}

pub fn score_label_with_coverage(
    score: i64,
    coverage: &crate::model::EvaluationCoverage,
) -> &'static str {
    crate::model::score_rating(score, coverage)
}

pub fn score_style_with_coverage(score: i64, coverage: &crate::model::EvaluationCoverage) -> Style {
    if coverage.total > 0 && coverage.evaluated == 0 {
        return INFO;
    }
    if coverage.total > 0 && !coverage.is_complete() && score >= 80 {
        return WARNING;
    }
    score_style(score)
}

pub fn score_style(score: i64) -> Style {
    if score >= 80 {
        SUCCESS
    } else if score >= 60 {
        WARNING
    } else {
        FAILURE
    }
}
