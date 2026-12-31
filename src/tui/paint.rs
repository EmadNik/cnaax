use super::{Tui, ViewId};
use crate::model::*;
use crate::ui;
use crate::version;

const SPINNER_FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

fn u(n: i32) -> usize {
    if n < 0 {
        0
    } else {
        n as usize
    }
}

fn max_i(a: i32, b: i32) -> i32 {
    if a > b {
        a
    } else {
        b
    }
}

impl Tui {
    /// paint renders the full frame.
    pub(super) fn paint(&mut self) {
        if self.term.is_none() {
            return;
        }

        let rows = self.render_frame();
        let mut frame = String::new();
        frame.push_str("\x1b[?25l\x1b[H");

        for (i, row) in rows.iter().enumerate() {
            frame.push_str("\x1b[2K");
            frame.push_str(&clip_row(row, self.w));
            if i + 1 < rows.len() {
                frame.push_str("\r\n");
            }
        }

        if let Some(term) = self.term.as_ref() {
            term.write(&frame);
        }
    }

    // -----------------------------------------------------------------------
    // geometry
    // -----------------------------------------------------------------------

    pub(super) fn wide(&self) -> bool {
        self.w >= super::WIDE_THRESHOLD && self.h >= super::TALL_THRESHOLD
    }

    pub(super) fn header_height(&self) -> i32 {
        if self.wide() {
            1
        } else {
            2
        }
    }

    pub(super) fn content_height(&self) -> i32 {
        max_i(self.h - self.header_height() - 1, 1)
    }

    pub(super) fn panel_inner_height(&self) -> i32 {
        max_i(self.content_height() - 2, 1)
    }

    pub(super) fn main_panel_width(&self) -> i32 {
        if self.wide() {
            self.w - super::SIDEBAR_WIDTH - 1
        } else {
            self.w
        }
    }

    pub(super) fn main_inner_width(&self) -> i32 {
        max_i(self.main_panel_width() - 4, 1)
    }

    // -----------------------------------------------------------------------
    // frame composition
    // -----------------------------------------------------------------------

    fn render_frame(&mut self) -> Vec<String> {
        if self.w < 46 || self.h < 10 {
            return self.too_small_screen();
        }
        if !self.ready {
            return self.splash_screen();
        }
        if self.help {
            return self.help_screen();
        }
        if self.wide() {
            self.wide_screen()
        } else {
            self.narrow_screen()
        }
    }

    fn wide_screen(&mut self) -> Vec<String> {
        let content_h = self.content_height();
        let side = self.sidebar_lines(content_h);
        let main = self.main_lines(content_h);

        let mut rows: Vec<String> = Vec::with_capacity(u(self.h));
        rows.push(self.header_row());
        for i in 0..u(content_h) {
            rows.push(format!("{} {}", side[i], main[i]));
        }
        rows.push(self.footer_row());
        rows
    }

    fn narrow_screen(&mut self) -> Vec<String> {
        let mut rows: Vec<String> = Vec::with_capacity(u(self.h));
        rows.push(self.header_row());
        rows.push(self.tab_strip());
        rows.extend(self.main_lines(self.content_height()));
        rows.push(self.footer_row());
        rows
    }

    fn main_lines(&mut self, height: i32) -> Vec<String> {
        let width = self.main_panel_width();
        let inner_h = max_i(height - 2, 1);

        let lines = self.body_lines(self.current);
        let lines = self.clip_body(lines, inner_h);

        ui::box_sized(&self.panel_title(), u(width), u(height), &lines, true)
    }

    fn clip_body(&self, lines: Vec<String>, height: i32) -> Vec<String> {
        let h = u(height);
        if lines.len() <= h {
            return lines;
        }
        if h <= 1 {
            return lines[..h].to_vec();
        }
        let more = lines.len() - h + 1;
        let mut out: Vec<String> = Vec::with_capacity(h);
        out.extend_from_slice(&lines[..h - 1]);
        out.push(ui::FAINT.s(&format!("… {} more  ↓", more)));
        out
    }

    fn panel_title(&mut self) -> String {
        let mut title = self.current.title().to_string();
        match self.current {
            ViewId::Findings => {
                title.push_str(" · ");
                title.push_str(self.filter.label());
            }
            ViewId::Plan => {
                if self.plan_ok {
                    title.push_str(&format!(" · {} items", self.plan.len()));
                }
            }
            ViewId::Rules => {
                if self.rules_ok {
                    title.push_str(&format!(" · {} rules", self.rules.len()));
                }
            }
            ViewId::History => {
                if self.txns_ok {
                    title.push_str(&format!(" · {}", self.txns.len()));
                }
            }
            _ => {}
        }

        let count = self.entry_count(self.current);
        let visible = self.visible_entries(self.current);
        if count > visible && self.current != ViewId::Dashboard {
            let cur = *self.cursor.get(&self.current).unwrap_or(&0) + 1;
            title.push_str(&format!(" · {}/{}", cur, count));
        }
        title
    }

    // -----------------------------------------------------------------------
    // header, tabs, footer
    // -----------------------------------------------------------------------

    fn header_row(&mut self) -> String {
        let clock = chrono::Local::now().format("%H:%M").to_string();
        self.last_clock = clock.clone();

        let left = format!(
            "  {} {}   {}   {}",
            ui::gradient_brand("◆ CNAAX"),
            ui::DIM.s(version::SHORT),
            ui::SEPARATOR.s("│"),
            ui::PANEL_TITLE.s(self.current.title())
        );

        let mut right = ui::DIM.s(&clock);
        if self.report_ok && self.w >= 96 {
            let profile = self.or_dash(&self.report.profile);
            let role = self.or_dash(&self.report.role);
            right = format!(
                "{}{}{}{}{}",
                ui::DIM.s(&profile),
                ui::SEPARATOR.s(" · "),
                ui::DIM.s(&role),
                ui::SEPARATOR.s("   │   "),
                ui::DIM.s(&clock)
            );
        }
        if self.w < 72 {
            right = ui::DIM.s(&clock);
        }

        let mut content = left.clone();
        if u(self.w) >= ui::width(&left) + ui::width(&right) + 2 {
            let gap = u(self.w) - ui::width(&left) - ui::width(&right) - 2;
            content = format!("{}{}{}  ", left, " ".repeat(gap), right);
        }
        ui::full_row(&content, u(self.w), ui::BAR)
    }

    fn tab_strip(&mut self) -> String {
        let tabs = [
            ("a", "Dashboard", "Dash", ViewId::Dashboard),
            ("d", "Findings", "Find", ViewId::Findings),
            ("p", "Plan", "Plan", ViewId::Plan),
            ("b", "Rules", "Rules", ViewId::Rules),
            ("t", "History", "Hist", ViewId::History),
        ];

        let build = |with_labels: bool, current: ViewId| -> String {
            let mut parts: Vec<String> = Vec::new();
            for (key, label, short, view) in tabs {
                let label = if with_labels { label } else { short };
                let text = format!(" {} {} ", key, label);
                if view == current {
                    parts.push(ui::SELECTION.s(&text));
                } else {
                    parts.push(ui::SEPARATOR.s(&text));
                }
            }
            format!(" {}", parts.join(&ui::FAINT.s("·")))
        };

        let mut line = build(true, self.current);
        if ui::width(&line) > u(self.w) {
            line = build(false, self.current);
        }
        if ui::width(&line) > u(self.w) {
            line = format!(
                " {} {}",
                ui::SELECTION.s(&format!(" {} ", self.current.title())),
                ui::DIM.s("   Tab next  ·  ? help")
            );
        }
        ui::fit(&line, u(self.w))
    }

    fn footer_row(&mut self) -> String {
        let left = self.footer_hints();
        let mut right = String::new();

        let now = chrono::Local::now();
        // The toast timeout is tracked with Instant; use the same expiry check
        // used by the event loop.
        if !self.msg.is_empty() && !self.toast_expired() {
            let style = if self.msg.starts_with('✓') {
                ui::SUCCESS
            } else if self.msg.starts_with("press q") {
                ui::WARNING
            } else {
                ui::INFO
            };
            right = style.s(&self.msg.clone());
        } else if let Some(until) = self.quit_armed_until {
            if std::time::Instant::now() < until {
                right = ui::WARNING.s("q again to quit");
            }
        } else if self.current != ViewId::Dashboard {
            let count = self.entry_count(self.current);
            if count > 0 {
                let cur = *self.cursor.get(&self.current).unwrap_or(&0) + 1;
                right = ui::FAINT.s(&format!("{}/{}", cur, count));
            }
        }
        let _ = now;

        if right.is_empty() {
            return ui::fit(&format!(" {}", left), u(self.w));
        }
        let gap_i = self.w - ui::width(&left) as i32 - ui::width(&right) as i32 - 2;
        if gap_i < 1 {
            return ui::fit(&format!(" {}", left), u(self.w));
        }
        ui::fit(
            &format!(" {}{}{} ", left, " ".repeat(u(gap_i)), right),
            u(self.w),
        )
    }

    fn footer_hints(&mut self) -> String {
        let mut hints: Vec<(&str, &str)> = vec![
            ("↑↓", "move"),
            ("⏎", "details"),
            ("r", "refresh"),
            ("?", "help"),
            ("q", "quit"),
        ];
        let count_at_cursor = self.count_at_cursor();
        if self.current == ViewId::Dashboard
            || (count_at_cursor == 0 && self.current != ViewId::Findings)
        {
            hints = vec![("?", "help"), ("r", "refresh"), ("q", "quit")];
        } else if self.current == ViewId::Findings {
            hints = vec![
                hints[0],
                hints[1],
                ("f", "filter"),
                hints[2],
                hints[3],
                hints[4],
            ];
        }

        let mut parts: Vec<String> = Vec::new();
        for (key, desc) in &hints {
            parts.push(format!(
                "{} {}",
                ui::KEYCAP.s(&format!(" {} ", key)),
                ui::DIM.s(desc)
            ));
        }

        if self.w < 64 {
            parts.clear();
            for (key, _) in &hints {
                parts.push(ui::KEYCAP.s(&format!(" {} ", key)));
            }
        }
        parts.join("  ")
    }

    fn count_at_cursor(&self) -> i32 {
        match self.current {
            ViewId::Findings => self.findings().len() as i32,
            ViewId::Plan => self.plan.len() as i32,
            ViewId::Rules => self.rules.len() as i32,
            ViewId::History => self.txns.len() as i32,
            _ => 0,
        }
    }

    // -----------------------------------------------------------------------
    // sidebar
    // -----------------------------------------------------------------------

    fn sidebar_lines(&mut self, height: i32) -> Vec<String> {
        let mut nav_h = 10;
        if height < 24 {
            nav_h = 8;
        }
        let max_nav = height - 5;
        if nav_h > max_nav {
            nav_h = max_nav;
        }
        if nav_h < 5 {
            nav_h = 5;
        }

        let nav = ui::box_sized(
            "Navigation",
            u(super::SIDEBAR_WIDTH),
            u(nav_h),
            &self.nav_lines(nav_h - 2),
            false,
        );
        let mut posture_h = height - nav_h - 1;
        if posture_h < 3 {
            posture_h = 3;
        }

        let posture = ui::box_sized(
            "Security posture",
            u(super::SIDEBAR_WIDTH),
            u(posture_h),
            &self.posture_lines(posture_h - 2),
            false,
        );

        let mut out: Vec<String> = Vec::with_capacity(u(height));
        out.extend(nav);
        out.push(" ".repeat(u(super::SIDEBAR_WIDTH)));
        out.extend(posture);
        while out.len() < u(height) {
            out.push(" ".repeat(u(super::SIDEBAR_WIDTH)));
        }
        out.truncate(u(height));
        out
    }

    fn nav_lines(&mut self, inner_h: i32) -> Vec<String> {
        let inner = super::SIDEBAR_WIDTH - 4;
        let views = [
            ViewId::Dashboard,
            ViewId::Findings,
            ViewId::Plan,
            ViewId::Rules,
            ViewId::History,
        ];
        let keys = ["a", "d", "p", "b", "t"];

        let mut lines: Vec<String> = Vec::new();
        for (i, v) in views.iter().enumerate() {
            let active = *v == self.current;
            let marker = if active { "▸" } else { " " };
            let mut line = format!(
                "{} {}  {}  {}",
                marker,
                v.icon(),
                keys[i],
                v.title()
            );

            let badge = self.view_badge(*v);
            if !badge.is_empty() {
                let mut avail = inner - ui::width(&badge) as i32 - 1;
                if avail < 1 {
                    avail = 1;
                }
                line = format!("{} {}", ui::fit(&line, u(avail)), badge);
            }

            if active {
                lines.push(ui::full_row(&line, u(inner), ui::SELECTION));
            } else {
                lines.push(super::paint::fit_plain(&line, u(inner)));
            }
        }

        if lines.len() < u(inner_h) {
            lines.push(String::new());
        }
        if lines.len() < u(inner_h) {
            lines.push(format!(
                "{}{}",
                ui::FAINT.s("? help"),
                ui::FAINT.s("   q quit")
            ));
        }

        lines.truncate(u(inner_h));
        lines
    }

    fn view_badge(&mut self, v: ViewId) -> String {
        match v {
            ViewId::Findings => {
                if self.report_ok {
                    let n = self
                        .report
                        .results
                        .as_deref()
                        .unwrap_or(&[])
                        .iter()
                        .filter(|r| r.status != STATUS_PASS)
                        .count();
                    if n == 0 {
                        return ui::GOOD.s("✓");
                    }
                    return ui::FAILURE.s(&n.to_string());
                }
            }
            ViewId::Plan => {
                if self.plan_ok {
                    if self.plan.is_empty() {
                        return ui::GOOD.s("✓");
                    }
                    return ui::ACCENT.s(&self.plan.len().to_string());
                }
                if self.report_ok {
                    let n = self.report.summary.fail + self.report.summary.warn;
                    if n == 0 {
                        return ui::GOOD.s("✓");
                    }
                    return ui::ACCENT.s(&n.to_string());
                }
            }
            ViewId::Rules => {
                if self.rules_ok {
                    return ui::FAINT.s(&self.rules.len().to_string());
                }
            }
            ViewId::History => {
                if self.txns_ok {
                    return ui::FAINT.s(&self.txns.len().to_string());
                }
            }
            _ => {}
        }
        String::new()
    }

    fn posture_lines(&mut self, inner_h: i32) -> Vec<String> {
        let inner = super::SIDEBAR_WIDTH - 4;
        if !self.report_ok {
            let msg = match &self.report_error {
                Some(e) => e.clone(),
                None => "audit unavailable".to_string(),
            };
            return vec![
                ui::FAILURE.s("audit error"),
                String::new(),
                ui::FAINT.s(&ui::truncate(&msg, u(inner))),
            ];
        }

        let r = self.report.clone();
        let mut lines = vec![
            format!(
                "{} {}   {}",
                ui::WHITE.s(&r.score.to_string()),
                ui::DIM.s(" / 100   "),
                ui::score_style(r.score).s(ui::score_label(r.score))
            ),
            ui::score_bar(r.score, u(inner)),
            String::new(),
        ];

        lines.push(self.fit_pair("profile", &self.or_dash(&r.profile), inner));
        lines.push(self.fit_pair("role", &self.or_dash(&r.role), inner));
        lines.push(String::new());

        let s = &r.summary;
        lines.push(format!(
            "{} {}",
            ui::SUCCESS.s(&format!("PASS {:<3}", s.pass)),
            ui::FAILURE.s(&format!("FAIL {:<3}", s.fail))
        ));
        lines.push(format!(
            "{} {}",
            ui::WARNING.s(&format!("WARN {:<3}", s.warn)),
            ui::NEUTRAL.s(&format!("N/A  {:<3}", s.not_applicable))
        ));
        if s.error > 0 || s.unsupported > 0 || s.skipped > 0 {
            lines.push(format!(
                "{} {} {}",
                ui::FAILURE.s(&format!("ERR {:<2}", s.error)),
                ui::INFO.s(&format!("UNS {:<2}", s.unsupported)),
                ui::NEUTRAL.s(&format!("SKIP {}", s.skipped))
            ));
        }

        lines.push(String::new());
        lines.push(ui::FAINT.s("SYSTEM"));
        lines.push(format!(
            "{}     {}",
            ui::FAINT.s("OS"),
            ui::fit(&self.or_unknown(&r.system.os.pretty), u(max_i(inner - 7, 0)))
        ));
        lines.push(format!(
            "{} {}",
            ui::FAINT.s("Kernel"),
            ui::fit(&self.or_unknown(&r.system.kernel.release), u(max_i(inner - 7, 0)))
        ));

        lines.push(String::new());
        lines.push(ui::FAINT.s("PLATFORM"));
        lines.push(format!(
            "{} {}",
            ui::FAINT.s("Package"),
            ui::fit(
                &self.or_unknown(&r.system.package_manager),
                u(max_i(inner - 8, 0))
            )
        ));
        lines.push(format!(
            "{} {}",
            ui::FAINT.s("Systemd"),
            bool_sidebar(r.system.systemd)
        ));
        lines.push(format!(
            "{}     {}",
            ui::FAINT.s("SSH"),
            bool_sidebar(r.system.ssh.server_installed)
        ));

        lines.truncate(u(inner_h));
        lines
    }

    fn fit_pair(&self, label: &str, value: &str, width: i32) -> String {
        let lw = 8;
        if width < 16 {
            return ui::FAINT.s(&ui::truncate(value, u(width)));
        }
        format!(
            "{}{}",
            ui::FAINT.s(&ui::pad(label, u(lw))),
            ui::fit(value, u(width - lw))
        )
    }

    // -----------------------------------------------------------------------
    // splash and degraded screens
    // -----------------------------------------------------------------------

    fn splash_screen(&self) -> Vec<String> {
        let mut rows: Vec<String> = vec![String::new(); u(self.h)];

        let mut block: Vec<String> = Vec::new();
        if self.w >= 56 {
            block.extend(ui::wordmark_styled());
        } else {
            block.push(ui::gradient_brand("CNAAX"));
        }

        block.push(String::new());
        block.push(ui::DIM.s("Linux security audit & hardening"));
        block.push(ui::BRAND.s(version::SHORT));
        block.push(String::new());

        let frame = SPINNER_FRAMES[self.spinner % SPINNER_FRAMES.len()];
        block.push(format!(
            "{} {}",
            ui::ACCENT.s(frame),
            ui::WHITE.s("Running system audit…")
        ));
        block.push(ui::FAINT.s("loading rules, profiles and controls"));

        let mut start = (self.h - block.len() as i32) / 2;
        if start < 0 {
            start = 0;
        }
        for (i, line) in block.iter().enumerate() {
            let row = start + i as i32;
            if row >= 0 && row < self.h {
                rows[u(row)] = ui::center(line, u(self.w));
            }
        }

        if self.h >= 8 {
            rows[u(self.h - 2)] =
                ui::center(&ui::FAINT.s("CNAAX does not claim that a system is secure."), u(self.w));
            rows[u(self.h - 1)] = String::new();
        }
        rows
    }

    fn too_small_screen(&self) -> Vec<String> {
        let mut rows: Vec<String> = vec![String::new(); u(self.h)];
        let msg = vec![
            ui::gradient_brand("CNAAX"),
            String::new(),
            ui::WARNING.s("Terminal too small"),
            ui::FAINT.s(&format!(
                "resize to at least 46 × 10 (now {} × {})",
                self.w, self.h
            )),
        ];
        let mut start = (self.h - msg.len() as i32) / 2;
        if start < 0 {
            start = 0;
        }
        for (i, line) in msg.iter().enumerate() {
            let idx = start + i as i32;
            if idx < self.h {
                rows[u(idx)] = ui::center(line, u(self.w));
            }
        }
        rows
    }

    // -----------------------------------------------------------------------
    // help overlay
    // -----------------------------------------------------------------------

    fn help_screen(&mut self) -> Vec<String> {
        let mut body_h = self.content_height();
        if !self.wide() {
            body_h = self.h - 2;
        }

        let mut rows: Vec<String> = Vec::with_capacity(u(self.h));
        rows.push(self.header_row());

        let mut content = self.help_lines();
        let mut modal_w = 92;
        if self.w - 4 < modal_w {
            modal_w = self.w - 4;
        }
        if modal_w < 30 {
            modal_w = self.w;
        }

        let max_content = max_i(body_h - 2, 1);
        if content.len() > u(max_content) {
            content.truncate(u(max_content));
        }

        let modal_h = content.len() as i32 + 2;
        let box_rows = ui::box_sized(
            "Keyboard shortcuts",
            u(modal_w),
            u(modal_h),
            &content,
            true,
        );

        let mut left_pad = (self.w - modal_w) / 2;
        if left_pad < 0 {
            left_pad = 0;
        }
        let mut top_pad = (body_h - box_rows.len() as i32) / 2;
        if top_pad < 0 {
            top_pad = 0;
        }

        for _ in 0..u(body_h) {
            rows.push(String::new());
        }
        for (i, line) in box_rows.iter().enumerate() {
            let idx = 1 + top_pad + i as i32;
            if idx >= 1 && idx < 1 + body_h && u(idx) < rows.len() {
                rows[u(idx)] = format!("{}{}", " ".repeat(u(left_pad)), line);
            }
        }

        rows.push(ui::fit(
            &format!(
                " {} {}",
                ui::KEYCAP.s(" Esc "),
                ui::DIM.s("close help")
            ),
            u(self.w),
        ));
        rows
    }
}

fn clip_row(row: &str, width: i32) -> String {
    if width <= 0 {
        return String::new();
    }
    if ui::width(row) <= u(width) {
        return row.to_string();
    }
    ui::fit(row, u(width))
}

/// FitPlain pads a styled line to width, used by sidebar navigation rows.
pub(super) fn fit_plain(s: &str, width: usize) -> String {
    ui::fit(s, width)
}

fn bool_sidebar(v: bool) -> String {
    if v {
        ui::GOOD.s("enabled")
    } else {
        ui::FAINT.s("disabled")
    }
}
