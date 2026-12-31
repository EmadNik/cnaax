use super::plain::plain_text;
use super::text::{fit, pad_right, truncate, width as text_width};
use super::theme::*;
use crate::model::{EvaluationCoverage, Summary};

const BOX_TL: &str = "╭";
const BOX_TR: &str = "╮";
const BOX_BL: &str = "╰";
const BOX_BR: &str = "╯";
const BOX_H: &str = "─";
const BOX_V: &str = "│";

/// FullRow paints content across exactly width cells using a style.
pub fn full_row(content: &str, width: usize, style: Style) -> String {
    let mut body = fit(content, width);
    let seq = style.sequence();
    if seq.is_empty() {
        return body;
    }
    body = body.replace(ANSI_RESET, &format!("{}{}", ANSI_RESET, seq));
    format!("{}{}{}", seq, body, ANSI_RESET)
}

/// BoxTop draws the top border of a panel with an optional embedded title.
pub fn box_top(title: &str, width: usize, focus: bool) -> String {
    if width < 4 {
        return SEPARATOR.s(&BOX_H.repeat(width));
    }

    let border = if focus { BORDER_FOCUS } else { BORDER };

    if title.trim().is_empty() {
        return border.s(&format!("{}{}{}", BOX_TL, BOX_H.repeat(width - 2), BOX_TR));
    }

    let mut title_text = format!(" {} ", title);
    if text_width(&title_text) > width - 4 {
        let plain = truncate(&plain_text(title), width.saturating_sub(6).max(1));
        title_text = format!(" {} ", plain);
    }
    if !title_text.contains('\x1b') || !enabled() {
        title_text = PANEL_TITLE.s(&title_text);
    }

    let fill = (width.saturating_sub(3)).saturating_sub(text_width(&title_text));
    format!(
        "{}{}{}{}",
        border.s(&format!("{}{}", BOX_TL, BOX_H)),
        title_text,
        border.s(&format!("{}{}", BOX_H.repeat(fill), BOX_TR)),
        ""
    )
}

/// BoxBottom draws the bottom border of a panel.
pub fn box_bottom(width: usize, focus: bool) -> String {
    if width < 4 {
        return SEPARATOR.s(&BOX_H.repeat(width));
    }
    let border = if focus { BORDER_FOCUS } else { BORDER };
    border.s(&format!("{}{}{}", BOX_BL, BOX_H.repeat(width - 2), BOX_BR))
}

/// BoxRow draws one content row inside a panel.
pub fn box_row(content: &str, width: usize, focus: bool) -> String {
    box_row_glyph(content, width, BOX_V, focus)
}

/// BoxRowGlyph draws a content row with a custom right border glyph.
pub fn box_row_glyph(content: &str, width: usize, right: &str, focus: bool) -> String {
    if width < 4 {
        return fit(content, width);
    }
    let border = if focus { BORDER_FOCUS } else { BORDER };
    let inner = width - 4;
    format!(
        "{} {} {}",
        border.s(BOX_V),
        fit(content, inner),
        border.s(right)
    )
}

/// Box draws a full panel.
pub fn box_panel(title: &str, width: usize, lines: &[String], focus: bool) -> Vec<String> {
    let mut out = vec![box_top(title, width, focus)];
    for line in lines {
        out.push(box_row(line, width, focus));
    }
    out.push(box_bottom(width, focus));
    out
}

/// BoxSized draws a panel of exactly height rows, clipping or padding content.
pub fn box_sized(
    title: &str,
    width: usize,
    height: usize,
    lines: &[String],
    focus: bool,
) -> Vec<String> {
    if height < 2 {
        return box_panel(title, width, lines, focus);
    }
    let inner = height - 2;
    let lines: &[String] = if lines.len() > inner {
        &lines[..inner]
    } else {
        lines
    };
    let mut out = Vec::with_capacity(height);
    out.push(box_top(title, width, focus));
    for line in lines {
        out.push(box_row(line, width, focus));
    }
    while out.len() < height - 1 {
        out.push(box_row("", width, focus));
    }
    out.push(box_bottom(width, focus));
    out
}

/// RuleLine renders a section rule with an embedded label.
pub fn rule_line(label: &str, width: usize) -> String {
    let label = label.trim();
    if label.is_empty() {
        return SEPARATOR.s(&BOX_H.repeat(width));
    }
    let head = format!(" {} ", HEADER.s(label));
    let n = width.saturating_sub(text_width(&head)).saturating_sub(2);
    format!(
        "{}{}{}",
        SEPARATOR.s(&BOX_H.repeat(2)),
        head,
        SEPARATOR.s(&BOX_H.repeat(n))
    )
}

/// HRule renders a horizontal rule of exactly width cells.
pub fn hrule(width: usize) -> String {
    SEPARATOR.s(&BOX_H.repeat(width))
}

/// SectionTitle renders a CLI section heading with a short accent bar.
pub fn section_title(title: &str) -> String {
    format!("{} {}", ACCENT.s("▌"), HEADER.s(title))
}

/// KVLine renders an aligned "label value" line used in panels.
pub fn kv_line(label: &str, value: &str, label_width: usize, width: usize) -> String {
    let label = label.trim();
    let plain = LABEL.s(&pad_right(label, label_width));
    let avail = width.saturating_sub(label_width).saturating_sub(1);
    if avail < 1 {
        return truncate(&format!("{} {}", plain, value), width);
    }
    format!("{} {}", plain, fit(value, avail))
}

/// TwoColumn joins two column blocks into lines of a shared height.
pub fn two_column(
    left: &[String],
    right: &[String],
    left_width: usize,
    gap: usize,
    height: usize,
) -> Vec<String> {
    let mut out = Vec::with_capacity(height);
    for i in 0..height {
        let l = left.get(i).map(|s| s.as_str()).unwrap_or("");
        let r = right.get(i).map(|s| s.as_str()).unwrap_or("");
        out.push(format!("{}{}{}", fit(l, left_width), " ".repeat(gap), r));
    }
    out
}

/// StackedBar renders the full status mix of a summary as a single bar.
pub fn stacked_bar(s: &Summary, width: usize) -> String {
    if width < 1 {
        return String::new();
    }

    struct Seg {
        count: i64,
        style: Style,
    }
    let segs = [
        Seg {
            count: s.pass,
            style: SUCCESS,
        },
        Seg {
            count: s.fail,
            style: FAILURE,
        },
        Seg {
            count: s.warn,
            style: WARNING,
        },
        Seg {
            count: s.error,
            style: CRITICAL,
        },
        Seg {
            count: s.unsupported,
            style: INFO,
        },
        Seg {
            count: s.not_applicable + s.skipped,
            style: NEUTRAL,
        },
    ];

    let total: i64 = segs.iter().map(|s| s.count).sum();
    if total == 0 {
        return SEPARATOR.s(&"░".repeat(width));
    }

    if !enabled() {
        let filled = (width as i64 * s.pass / total) as usize;
        return format!(
            "{}{}",
            "█".repeat(filled),
            SEPARATOR.s(&"░".repeat(width - filled))
        );
    }

    let mut parts = vec![0usize; segs.len()];
    let mut rem = vec![0i64; segs.len()];
    let mut used = 0usize;
    for (i, seg) in segs.iter().enumerate() {
        parts[i] = (width as i64 * seg.count / total) as usize;
        rem[i] = (width as i64 * seg.count) % total;
        used += parts[i];
    }
    while used < width {
        let mut best: Option<usize> = None;
        for i in 0..segs.len() {
            if segs[i].count == 0 || parts[i] as i64 >= segs[i].count {
                continue;
            }
            if best.is_none() || rem[i] > rem[best.unwrap()] {
                best = Some(i);
            }
        }
        match best {
            Some(b) => {
                parts[b] += 1;
                rem[b] = -1;
                used += 1;
            }
            None => break,
        }
    }

    let mut b = String::new();
    for (i, seg) in segs.iter().enumerate() {
        if parts[i] == 0 {
            continue;
        }
        let glyph = if seg.count == 0 { "░" } else { "█" };
        b.push_str(&seg.style.s(&glyph.repeat(parts[i])));
    }
    if width > used {
        b.push_str(&SEPARATOR.s(&"░".repeat(width - used)));
    }
    b
}

/// StatusChips renders a row of status pills.
pub fn status_chips(s: &Summary, _compact: bool) -> String {
    struct Chip {
        kind: &'static str,
        label: &'static str,
        count: i64,
        keep: bool,
    }
    let chips = [
        Chip {
            kind: "PASS",
            label: "PASS",
            count: s.pass,
            keep: true,
        },
        Chip {
            kind: "FAIL",
            label: "FAIL",
            count: s.fail,
            keep: true,
        },
        Chip {
            kind: "WARN",
            label: "WARN",
            count: s.warn,
            keep: false,
        },
        Chip {
            kind: "ERROR",
            label: "ERROR",
            count: s.error,
            keep: false,
        },
        Chip {
            kind: "NOT_APPLICABLE",
            label: "N/A",
            count: s.not_applicable,
            keep: false,
        },
        Chip {
            kind: "UNSUPPORTED",
            label: "UNS",
            count: s.unsupported,
            keep: false,
        },
        Chip {
            kind: "SKIPPED",
            label: "SKIP",
            count: s.skipped,
            keep: false,
        },
    ];
    let mut out = Vec::new();
    for c in chips {
        if c.count == 0 && !c.keep {
            continue;
        }
        let label = format!("{} {}", c.label, c.count);
        out.push(pill(c.kind, &label));
    }
    out.join(" ")
}

/// coverage_summary formats evaluation coverage as a single line.
pub fn coverage_summary(c: &EvaluationCoverage) -> String {
    if c.total == 0 {
        return "coverage 0% (no controls selected)".to_string();
    }
    if c.evaluated == c.total {
        return format!("coverage 100% ({}/{} evaluated)", c.evaluated, c.total);
    }
    let mut parts: Vec<String> = Vec::new();
    if c.not_applicable > 0 {
        parts.push(format!("N/A {}", c.not_applicable));
    }
    if c.unsupported > 0 {
        parts.push(format!("UNS {}", c.unsupported));
    }
    if c.skipped > 0 {
        parts.push(format!("skip {}", c.skipped));
    }
    if c.error > 0 {
        parts.push(format!("err {}", c.error));
    }
    if parts.is_empty() {
        parts.push(format!("{} not evaluated", c.total - c.evaluated));
    }
    format!(
        "coverage {}% ({}/{} evaluated; {})",
        c.percent,
        c.evaluated,
        c.total,
        parts.join(", ")
    )
}

/// CountsRow renders the status counters as one themed line.
pub fn counts_row(s: &Summary) -> String {
    status_chips(s, false)
}

/// SeverityRow renders the severity counters as one themed line.
pub fn severity_row(s: &Summary) -> String {
    let cells = [
        pill("CRITICAL", &format!("CRIT {}", s.critical)),
        pill("HIGH", &format!("HIGH {}", s.high)),
        pill("MEDIUM", &format!("MED {}", s.medium)),
        pill("LOW", &format!("LOW {}", s.low)),
    ];
    cells.join(" ")
}

/// CountsRowCompact renders narrowed status counters for narrow terminals.
pub fn counts_row_compact(s: &Summary) -> String {
    status_chips(s, true)
}

/// MiniBar renders the category pass share bar.
pub fn mini_bar(pass: i64, total: i64, width: usize) -> String {
    super::text::mini_bar_inner(pass, total, width)
}
