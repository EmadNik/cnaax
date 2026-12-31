use super::{Tui, ViewId};
use crate::model::*;
use crate::ui;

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

fn min_i(a: i32, b: i32) -> i32 {
    if a < b {
        a
    } else {
        b
    }
}

fn risk_styled(r: &str) -> String {
    if r.trim().is_empty() {
        ui::FAINT.s("none")
    } else {
        ui::risk(r)
    }
}

fn availability_styled(v: bool) -> String {
    if v {
        ui::GOOD.s("available")
    } else {
        ui::FAINT.s("audit only")
    }
}

fn detail_field(label: &str, value: &str, width: i32) -> Vec<String> {
    let value = value.trim();
    let indent = "      ";
    let label_w = 11i32;
    let mut avail = width - ui::width(indent) as i32 - label_w - 1;
    if avail < 8 {
        avail = 8;
    }

    let mut parts = ui::wrap(value, u(avail));
    if parts.is_empty() {
        parts = vec![String::new()];
    }

    let mut out = vec![format!(
        "{}{}{}",
        indent,
        ui::FAINT.s(&ui::pad(label, u(label_w))),
        ui::plain_text(&parts[0])
    )];
    for cont in parts.iter().skip(1) {
        out.push(format!("{}{}{}", indent, " ".repeat(u(label_w)), cont));
    }
    out
}

fn action_lines(desc: &str, width: i32) -> Vec<String> {
    let desc = desc.trim();
    let indent = "      ";
    let mut avail = width - ui::width(indent) as i32 - 2;
    if avail < 8 {
        avail = 8;
    }
    let parts = ui::wrap(desc, u(avail));
    if parts.is_empty() {
        return Vec::new();
    }
    let mut out = vec![format!("{}{} {}", indent, ui::INFO.s("→"), parts[0])];
    for cont in parts.iter().skip(1) {
        out.push(format!("{}  {}", indent, cont));
    }
    out
}

fn category_title(s: &str) -> String {
    let lower = s.to_lowercase();
    let words: Vec<&str> = lower
        .split(['-', '_', ' '])
        .filter(|w| !w.is_empty())
        .collect();
    let mut out: Vec<String> = Vec::new();
    for w in words {
        if w.is_empty() {
            continue;
        }
        let up = match w {
            "ssh" => "SSH",
            "sudo" => "Sudo",
            "pam" => "PAM",
            "tls" => "TLS",
            "acl" => "ACL",
            "os" => "OS",
            "dns" => "DNS",
            "tcp" => "TCP",
            "udp" => "UDP",
            "ipv4" => "IPv4",
            "ipv6" => "IPv6",
            "mac" => "MAC",
            "fs" => "FS",
            _ => "",
        };
        if !up.is_empty() {
            out.push(up.to_string());
        } else {
            let mut chars = w.chars();
            let first = chars.next().unwrap().to_uppercase().to_string();
            out.push(format!("{}{}", first, chars.as_str()));
        }
    }
    out.join(" ")
}

fn firewall_label(snap: &SystemSnapshot) -> String {
    if snap.firewall.backend.trim().is_empty() {
        return "not detected".into();
    }
    let mut state = snap.firewall.state.clone();
    if state.is_empty() {
        state = "unknown".into();
    }
    match state.as_str() {
        "active" => format!("{} · {}", snap.firewall.backend, ui::GOOD.s("active")),
        "inactive" => format!("{} · {}", snap.firewall.backend, ui::WARNING.s("inactive")),
        _ => format!("{} · {}", snap.firewall.backend, state),
    }
}

impl Tui {
    pub(super) fn or_unknown(&self, s: &str) -> String {
        if s.trim().is_empty() {
            "not available".to_string()
        } else {
            s.to_string()
        }
    }

    pub(super) fn or_dash(&self, s: &str) -> String {
        if s.trim().is_empty() {
            "—".to_string()
        } else {
            s.to_string()
        }
    }

    fn or_none(&self, s: &str) -> String {
        if s.trim().is_empty() {
            "not available".to_string()
        } else {
            ui::plain_text(s)
        }
    }

    // -----------------------------------------------------------------------
    // dashboard
    // -----------------------------------------------------------------------

    pub(super) fn dashboard_lines(&mut self) -> Vec<String> {
        let iw = self.main_inner_width();

        if !self.report_ok {
            return self.error_block("audit pipeline failed", self.report_error.clone());
        }

        if iw >= 90 {
            let left_w = (iw - 2) * 58 / 100;
            let right_w = iw - 2 - left_w;
            let ncats = self.report.categories.len() as i32;
            let left = self.dashboard_left(left_w, ncats, false);
            let right = self.dashboard_right(right_w);
            let height = max_i(left.len() as i32, right.len() as i32);
            return ui::two_column(&left, &right, u(left_w), 2, u(height));
        }

        let inner_h = self.panel_inner_height();
        let findings = self.findings();

        let mut reserve = 0i32;
        if !findings.is_empty() {
            reserve = 2 + min_i(findings.len() as i32, 2);
        }

        let mut max_cats = inner_h - 8 - reserve;
        if max_cats < 0 {
            max_cats = 0;
            reserve = 0;
        }

        let mut out = self.dashboard_left(iw, max_cats, true);
        if reserve > 0 {
            let mut max_rows = inner_h - out.len() as i32 - 2;
            if max_rows > 2 {
                max_rows = 2;
            }
            if max_rows >= 1 {
                out.push(String::new());
                out.extend(self.dashboard_findings(iw, max_rows));
            }
        }
        out
    }

    fn dashboard_findings(&self, width: i32, max_rows: i32) -> Vec<String> {
        let findings = self.findings();
        let title = if findings.is_empty() {
            "OPEN FINDINGS".to_string()
        } else {
            format!("OPEN FINDINGS · {}", findings.len())
        };
        let mut out = vec![ui::rule_line(&title, u(width))];
        if findings.is_empty() {
            out.push(format!("  {}", ui::SUCCESS.s("✓ no findings")));
            return out;
        }

        let limit = min_i(findings.len() as i32, max_rows);
        for f in findings.iter().take(u(limit)) {
            let name = self.rule_name(&f.rule_id);
            let line = format!(
                "  {} {} {}  {}",
                ui::status_glyph(&f.status),
                ui::severity_pad(&f.severity, 8),
                ui::ACCENT.s(&ui::trim_to(&f.rule_id, 18)),
                ui::FAINT.s(&ui::truncate(&name, u(max_i(width - 38, 8))))
            );
            out.push(ui::fit(&line, u(width)));
        }
        out
    }

    fn dashboard_left(&self, width: i32, max_categories: i32, compact: bool) -> Vec<String> {
        let r = self.report.clone();
        let w = u(width);

        let mut out = vec![
            ui::rule_line("SECURITY POSTURE", w),
            String::new(),
            format!(
                "  {} {}   {}",
                ui::TITLE.s(&r.score.to_string()),
                ui::DIM.s("/ 100"),
                ui::score_style_with_coverage(r.score, &r.coverage)
                    .s(ui::score_label_with_coverage(r.score, &r.coverage))
            ),
            format!("  {}", ui::score_bar(r.score, u(max_i(width - 4, 6)))),
            format!("  {}", ui::FAINT.s(&ui::coverage_summary(&r.coverage))),
        ];
        if compact {
            out.push(format!(
                "  {} {}   {} {}",
                ui::FAINT.s("profile"),
                ui::WHITE.s(&self.or_dash(&r.profile)),
                ui::FAINT.s("role"),
                ui::WHITE.s(&self.or_dash(&r.role))
            ));
            out.push(ui::status_chips(&r.summary, width < 62));
            out.push(String::new());
            out.push(ui::rule_line("CHECKS BY CATEGORY", w));
        } else {
            out.push(String::new());
            out.push(format!(
                "  {} {}   {} {}",
                ui::FAINT.s("profile"),
                ui::WHITE.s(&self.or_dash(&r.profile)),
                ui::FAINT.s("role"),
                ui::WHITE.s(&self.or_dash(&r.role))
            ));
            out.push(String::new());
            out.push(ui::status_chips(&r.summary, width < 62));
            out.push(String::new());
            out.push(ui::rule_line("CHECKS BY CATEGORY", w));
        }

        if r.categories.is_empty() {
            out.push(ui::FAINT.s("  no category data"));
            return out;
        }

        let mut limit = r.categories.len() as i32;
        if max_categories < limit {
            limit = max_categories;
        }
        if limit < r.categories.len() as i32 {
            if limit > 0 {
                limit -= 1;
            }
            for cat in r.categories.iter().take(u(limit)) {
                out.push(self.category_row(cat, width));
            }
            if limit > 0 {
                out.push(format!(
                    "  {}",
                    ui::FAINT.s(&format!(
                        "+{} more categories",
                        r.categories.len() as i32 - limit
                    ))
                ));
            }
            return out;
        }
        for cat in r.categories.iter().take(u(limit)) {
            out.push(self.category_row(cat, width));
        }
        out
    }

    fn dashboard_right(&self, width: i32) -> Vec<String> {
        let r = self.report.clone();
        let mut out = vec![ui::rule_line("SYSTEM", u(width))];

        let rows = [
            ("OS", self.or_unknown(&r.system.os.pretty)),
            ("Kernel", self.or_unknown(&r.system.kernel.release)),
            ("Host", self.or_unknown(&r.system.kernel.hostname)),
            ("Firewall", firewall_label(&r.system)),
            ("SELinux", self.or_unknown(&r.system.mac.selinux)),
        ];
        for (label, value) in rows {
            out.push(format!(
                "  {}{}",
                ui::FAINT.s(&ui::pad(label, 9)),
                ui::fit(&value, u(max_i(width - 11, 0)))
            ));
        }

        out.push(String::new());
        out.push(ui::rule_line("OPEN FINDINGS", u(width)));

        let findings = self.findings();
        if findings.is_empty() {
            out.push(format!("  {}", ui::SUCCESS.s("✓ no findings")));
            out.push(format!(
                "  {}",
                ui::FAINT.s("every evaluated control passed")
            ));
        } else {
            let limit = 4i32;
            for (i, f) in findings.iter().enumerate() {
                if i as i32 >= limit {
                    out.push(format!(
                        "  {}",
                        ui::FAINT.s(&format!("+{} more", findings.len() as i32 - limit))
                    ));
                    break;
                }
                let name = self.rule_name(&f.rule_id);
                let head = format!(
                    "  {} {} {}",
                    ui::status_glyph(&f.status),
                    ui::severity_pad(&f.severity, 8),
                    ui::ACCENT.s(&ui::trim_to(&f.rule_id, 18))
                );
                out.push(head);
                if !name.is_empty() {
                    out.push(format!(
                        "    {}",
                        ui::FAINT.s(&ui::truncate(&name, u(max_i(width - 4, 0))))
                    ));
                }
            }
        }

        out.push(String::new());
        out.push(ui::FAINT.s("press p to inspect the remediation plan"));
        out
    }

    fn category_row(&self, cat: &CategorySummary, width: i32) -> String {
        let inner = width - 2;
        let mut name_w = 13i32;
        if inner < 40 {
            name_w = 10;
        }
        let counts_w = 14i32;
        let bar_w = (inner - name_w - counts_w - 3).clamp(6, 26);

        let s = &cat.summary;
        let mut counts = ui::SUCCESS.s(&format!("{}P", s.pass));
        if s.fail > 0 {
            counts.push_str(&format!(" {}", ui::FAILURE.s(&format!("{}F", s.fail))));
        }
        if s.warn > 0 {
            counts.push_str(&format!(" {}", ui::WARNING.s(&format!("{}W", s.warn))));
        }
        if s.fail == 0 && s.warn == 0 {
            counts.push_str(&format!(" {}", ui::FAINT.s("ok")));
        }

        format!(
            "  {}{}  {}",
            ui::ACCENT.s(&ui::pad(&category_title(&cat.category), u(name_w))),
            ui::stacked_bar(s, u(bar_w)),
            counts
        )
    }

    // -----------------------------------------------------------------------
    // findings
    // -----------------------------------------------------------------------

    pub(super) fn findings_lines(&mut self) -> Vec<String> {
        let iw = self.main_inner_width();

        if !self.report_ok {
            return self.error_block("audit pipeline failed", self.report_error.clone());
        }

        let mut out = vec![self.filter_strip(iw), String::new()];

        let results = self.findings();
        if results.is_empty() {
            out.push(String::new());
            out.push(format!(
                "  {}",
                ui::SUCCESS.s("✓ No findings match this filter.")
            ));
            out.push(String::new());
            out.push(format!(
                "  {}",
                ui::FAINT
                    .s("press f to cycle filters: ALL → FAIL → WARN → ERROR → N/A → UNSUPPORTED")
            ));
            return out;
        }

        let top = *self.top.get(&ViewId::Findings).unwrap_or(&0);
        if top < 0 {
            return out;
        }
        let cur = *self.cursor.get(&ViewId::Findings).unwrap_or(&0);
        for (i, r) in results.iter().enumerate().skip(u(top)) {
            let selected = i as i32 == cur;
            let key = self.expand_key(ViewId::Findings, &r.rule_id);
            let expanded = *self.expanded.get(&key).unwrap_or(&false);
            out.extend(self.finding_entry(r, selected, expanded, iw));
        }
        out
    }

    fn filter_strip(&self, width: i32) -> String {
        let filters = [
            super::FindingsFilter::All,
            super::FindingsFilter::Fail,
            super::FindingsFilter::Warn,
            super::FindingsFilter::Error,
            super::FindingsFilter::NotApplicable,
            super::FindingsFilter::Unsupported,
        ];

        let mut parts: Vec<String> = Vec::new();
        for f in filters {
            let label = f.label();
            if f == self.filter {
                parts.push(ui::pill("INFO", label));
            } else {
                parts.push(ui::FAINT.s(&format!(" {} ", label)));
            }
        }

        let line = format!("{}  {}", ui::FAINT.s("filter"), parts.join(" "));
        ui::fit(&line, u(width))
    }

    fn finding_entry(
        &self,
        r: &CheckResult,
        selected: bool,
        expanded: bool,
        width: i32,
    ) -> Vec<String> {
        let name = self.rule_name(&r.rule_id);
        let marker = if selected { "▸ " } else { "  " };

        let mut head = format!(
            "{}{} {} {} {} ",
            marker,
            ui::status_glyph(&r.status),
            ui::status_pad(&r.status, 8),
            ui::severity_pad(&r.severity, 8),
            ui::ACCENT.s(&ui::pad(&r.rule_id, 18))
        );

        let mut avail = width - ui::width(&head) as i32 - 1;
        if avail < 8 {
            avail = 8;
        }
        head.push_str(&ui::DIM.s(&ui::truncate(&name, u(avail))));

        let row = if selected {
            ui::full_row(&head, u(width), ui::SELECTION)
        } else {
            ui::fit(&head, u(width))
        };

        let mut out = vec![row];
        if expanded {
            out.extend(detail_field("current", &self.or_none(&r.current), width));
            out.extend(detail_field("expected", &self.or_none(&r.expected), width));
            if !r.details.trim().is_empty() {
                out.extend(detail_field("details", &ui::plain_text(&r.details), width));
            }
            let meta = format!(
                "{} {}{} {}{} {}",
                ui::FAINT.s("change"),
                ui::risk(&r.change_risk),
                ui::FAINT.s("   lockout"),
                risk_styled(&r.lockout_risk),
                ui::FAINT.s("   remediation"),
                availability_styled(r.remediation_available)
            );
            out.push(format!(
                "      {}{}",
                ui::FAINT.s(&ui::pad("risk", 11)),
                meta
            ));
            if !r.error.trim().is_empty() {
                out.extend(detail_field("error", &ui::plain_text(&r.error), width));
            }
        }
        out
    }

    // -----------------------------------------------------------------------
    // plan
    // -----------------------------------------------------------------------

    pub(super) fn plan_lines(&mut self) -> Vec<String> {
        let iw = self.main_inner_width();

        if let Some(e) = self.plan_err.clone() {
            return self.error_block("plan pipeline failed", Some(e));
        }

        if self.plan.is_empty() {
            return vec![
                String::new(),
                ui::SUCCESS.s("  ✓ Nothing to apply. The system matches the selected profile."),
                String::new(),
                ui::FAINT.s("  the remediation plan is computed from failed and warning checks"),
            ];
        }

        let mut actions = 0usize;
        let mut warnings = 0usize;
        let mut high_critical = 0usize;
        for item in &self.plan {
            actions += item.actions.len();
            warnings += item.warnings.len();
            if item.rule.change_risk == RISK_HIGH || item.rule.change_risk == RISK_CRITICAL {
                high_critical += 1;
            }
        }

        let summary = format!(
            "  {} {}   {} {}   {} {}",
            ui::ACCENT.s(&self.plan.len().to_string()),
            ui::FAINT.s("items"),
            ui::INFO.s(&actions.to_string()),
            ui::FAINT.s("actions"),
            ui::WARNING.s(&warnings.to_string()),
            ui::FAINT.s("warnings")
        );

        let mut out = vec![summary, String::new()];
        if high_critical > 0 {
            out.push(format!(
                "  {}",
                ui::WARNING.s(&format!(
                    "{} high/critical change-risk item(s)",
                    high_critical
                ))
            ));
            out.push(String::new());
        }

        let top = *self.top.get(&ViewId::Plan).unwrap_or(&0);
        let cur = *self.cursor.get(&ViewId::Plan).unwrap_or(&0);
        if top < 0 {
            return out;
        }
        for i in u(top)..self.plan.len() {
            let item = self.plan[i].clone();
            let selected = i as i32 == cur;
            let key = self.expand_key(ViewId::Plan, &item.rule.id);
            let expanded = *self.expanded.get(&key).unwrap_or(&false);
            out.extend(self.plan_entry(&item, selected, expanded, iw));
        }
        out
    }

    fn plan_entry(
        &self,
        item: &PlanItem,
        selected: bool,
        expanded: bool,
        width: i32,
    ) -> Vec<String> {
        let marker = if selected { "▸ " } else { "  " };

        let action_text = match item.actions.len() {
            0 => ui::FAILURE.s("no actions"),
            1 => ui::INFO.s("1 action"),
            n => ui::INFO.s(&format!("{} actions", n)),
        };

        let mut badge = String::new();
        if !item.warnings.is_empty() {
            badge = format!(" {}", ui::WARNING.s(&format!("!{}", item.warnings.len())));
        }

        let mut head = format!("{}{} ", marker, ui::severity_pad(&item.rule.severity, 8));
        head.push_str(&format!("{} ", ui::risk_pad(&item.rule.change_risk, 7)));
        head.push_str(&format!("{} ", ui::ACCENT.s(&ui::pad(&item.rule.id, 18))));
        head.push_str(&ui::pad(&action_text, 11));
        head.push_str(&badge);
        head.push(' ');

        let mut avail = width - ui::width(&head) as i32 - 1;
        if avail < 8 {
            avail = 8;
        }
        let mut name = item.rule.name.clone();
        if name.is_empty() {
            name = item.rule.id.clone();
        }
        head.push_str(&ui::DIM.s(&ui::truncate(&name, u(avail))));

        let row = if selected {
            ui::full_row(&head, u(width), ui::SELECTION)
        } else {
            ui::fit(&head, u(width))
        };
        let mut out = vec![row];

        if expanded {
            if !item.rule.description.trim().is_empty() {
                let joined = ui::wrap(&item.rule.description, u(max_i(width - 20, 1))).join(" ");
                out.extend(detail_field("about", &joined, width));
            }
            if item.actions.is_empty() {
                out.extend(detail_field(
                    "actions",
                    "no remediation actions available",
                    width,
                ));
            }
            for act in &item.actions {
                out.extend(action_lines(&act.description, width));
            }
            for f in &item.affected_files {
                out.extend(detail_field("file", f, width));
            }
            for svc in &item.affected_services {
                out.extend(detail_field("service", svc, width));
            }
            for w in &item.warnings {
                out.extend(detail_field("warning", w, width));
            }
        }
        out
    }

    // -----------------------------------------------------------------------
    // rules
    // -----------------------------------------------------------------------

    pub(super) fn rules_lines(&mut self) -> Vec<String> {
        let iw = self.main_inner_width();

        if let Some(e) = self.rules_err.clone() {
            return self.error_block("rules failed to load", Some(e));
        }
        if self.rules.is_empty() {
            return vec![ui::FAINT.s("  No rules loaded.")];
        }

        let mut out = vec![
            format!(
                "  {}",
                ui::FAINT.s(&format!(
                    "{} rules · {} categories · select Enter for details",
                    self.rules.len(),
                    self.rule_category_count()
                ))
            ),
            String::new(),
        ];

        let top = *self.top.get(&ViewId::Rules).unwrap_or(&0);
        let cur = *self.cursor.get(&ViewId::Rules).unwrap_or(&0);
        if top < 0 {
            return out;
        }
        for i in u(top)..self.rules.len() {
            let rule = self.rules[i].clone();
            let selected = i as i32 == cur;
            let key = self.expand_key(ViewId::Rules, &rule.id);
            let expanded = *self.expanded.get(&key).unwrap_or(&false);
            out.extend(self.rules_row(&rule, selected, expanded, iw));
        }
        out
    }

    fn rule_category_count(&self) -> usize {
        let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::new();
        for r in &self.rules {
            seen.insert(r.category.as_str());
        }
        seen.len()
    }

    fn rules_row(&self, rule: &Rule, selected: bool, expanded: bool, width: i32) -> Vec<String> {
        let marker = if selected { "▸ " } else { "  " };

        let status = match self.status_by_rule.get(&rule.id) {
            Some(st) => ui::status_glyph(st),
            None => "·".to_string(),
        };

        let mut head = format!(
            "{}{} {} {} {} ",
            marker,
            status,
            ui::severity_pad(&rule.severity, 8),
            ui::FAINT.s(&ui::pad(
                &ui::truncate(&category_title(&rule.category), 11),
                11
            )),
            ui::ACCENT.s(&ui::pad(&rule.id, 18))
        );

        let mut avail = width - ui::width(&head) as i32 - 1;
        if avail < 8 {
            avail = 8;
        }
        head.push_str(&ui::truncate(&rule.name, u(avail)));

        let row = if selected {
            ui::full_row(&head, u(width), ui::SELECTION)
        } else {
            ui::fit(&head, u(width))
        };
        let mut out = vec![row];

        if expanded {
            if !rule.description.trim().is_empty() {
                out.extend(detail_field("about", &rule.description, width));
            }
            out.extend(detail_field("check", &rule.check.handler, width));
            if !rule.remediation.handler.is_empty() {
                out.extend(detail_field("remediate", &rule.remediation.handler, width));
            } else {
                out.extend(detail_field("remediate", "audit only", width));
            }
            out.extend(detail_field(
                "profiles",
                &if rule.profiles.is_empty() {
                    "—".to_string()
                } else {
                    rule.profiles.join(", ")
                },
                width,
            ));
            if !rule.tags.is_empty() {
                out.extend(detail_field("tags", &rule.tags.join(", "), width));
            }
            let roles = if !rule.role_constraints.allowed.is_empty() {
                format!("allowed: {}", rule.role_constraints.allowed.join(", "))
            } else if !rule.role_constraints.excluded.is_empty() {
                format!("excluded: {}", rule.role_constraints.excluded.join(", "))
            } else {
                "all roles".to_string()
            };
            out.extend(detail_field("roles", &roles, width));
        }
        out
    }

    // -----------------------------------------------------------------------
    // history
    // -----------------------------------------------------------------------

    pub(super) fn history_lines(&mut self) -> Vec<String> {
        let iw = self.main_inner_width();

        if let Some(e) = self.txns_err.clone() {
            return self.error_block("history failed to load", Some(e));
        }
        if self.txns.is_empty() {
            return vec![
                String::new(),
                ui::FAINT.s("  No CNAAX transactions recorded yet."),
                String::new(),
                ui::FAINT.s("  apply a plan to create the first transaction"),
            ];
        }

        let mut out = vec![
            format!(
                "  {}",
                ui::FAINT.s(&format!(
                    "{} transaction(s) · newest first",
                    self.txns.len()
                ))
            ),
            String::new(),
        ];

        let top = *self.top.get(&ViewId::History).unwrap_or(&0);
        let cur = *self.cursor.get(&ViewId::History).unwrap_or(&0);
        if top < 0 {
            return out;
        }
        for i in u(top)..self.txns.len() {
            let tx = self.txns[i].clone();
            let selected = i as i32 == cur;
            let key = self.expand_key(ViewId::History, &tx.id);
            let expanded = *self.expanded.get(&key).unwrap_or(&false);
            out.extend(self.history_entry(&tx, selected, expanded, iw));
        }
        out
    }

    fn history_entry(
        &self,
        tx: &Transaction,
        selected: bool,
        expanded: bool,
        width: i32,
    ) -> Vec<String> {
        let marker = if selected { "▸ " } else { "  " };

        let status_text = ui::trim_to(&tx.status, 12);
        let profile = self.or_dash(&tx.profile);
        let started = tx.started_at.format("%Y-%m-%d %H:%M").to_string();

        let mut head = format!(
            "{}{} {} {}  {}",
            marker,
            ui::status_glyph(&tx.status),
            ui::status_pad(&status_text, 13),
            ui::FAINT.s(&started),
            ui::FAINT.s(&ui::pad(&profile, 10))
        );

        let mut avail = width - ui::width(&head) as i32 - 2;
        if avail < 8 {
            avail = 8;
        }
        head.push_str(&format!(
            " {}",
            ui::ACCENT.s(&ui::truncate(&tx.id, u(avail)))
        ));

        let row = if selected {
            ui::full_row(&head, u(width), ui::SELECTION)
        } else {
            ui::fit(&head, u(width))
        };
        let mut out = vec![row];

        if expanded {
            out.extend(detail_field(
                "started",
                &tx.started_at.format("%Y-%m-%d %H:%M:%S UTC").to_string(),
                width,
            ));
            if tx.completed_at != zero_time() {
                out.extend(detail_field(
                    "completed",
                    &tx.completed_at.format("%Y-%m-%d %H:%M:%S UTC").to_string(),
                    width,
                ));
            }
            out.extend(detail_field(
                "mode",
                &format!(
                    "safe {} · dry-run {} · items {} · backups {}",
                    tx.safe,
                    tx.dry_run,
                    tx.items.len(),
                    tx.backups.len()
                ),
                width,
            ));
            for item in &tx.items {
                let line = format!("{}  {}", ui::trim_to(&item.rule_id, 18), item.status);
                out.extend(detail_field("item", &line, width));
            }
        }
        out
    }

    // -----------------------------------------------------------------------
    // shared helpers
    // -----------------------------------------------------------------------

    fn error_block(&self, title: &str, err: Option<String>) -> Vec<String> {
        let msg = err.unwrap_or_else(|| "unknown error".to_string());
        let mut lines = vec![
            String::new(),
            format!("  {}", ui::FAILURE.s(&format!("✖ {}", title))),
            String::new(),
        ];
        let w = max_i(self.main_inner_width() - 6, 1);
        for part in ui::wrap(&msg, u(w)) {
            lines.push(format!("  {}", ui::FAINT.s(&part)));
        }
        lines.push(String::new());
        lines.push(format!("  {}", ui::FAINT.s("press r to retry")));
        lines
    }

    // -----------------------------------------------------------------------
    // help
    // -----------------------------------------------------------------------

    pub(super) fn help_lines(&self) -> Vec<String> {
        struct Entry {
            key: &'static str,
            desc: &'static str,
        }
        let groups: [(&str, Vec<Entry>); 3] = [
            (
                "NAVIGATION",
                vec![
                    Entry {
                        key: "a d p b t",
                        desc: "dashboard / findings / plan / rules / history",
                    },
                    Entry {
                        key: "Tab  ← →",
                        desc: "next / previous view",
                    },
                ],
            ),
            (
                "LISTS",
                vec![
                    Entry {
                        key: "↑ ↓ / k j",
                        desc: "move selection",
                    },
                    Entry {
                        key: "PgUp PgDn",
                        desc: "page up / page down",
                    },
                    Entry {
                        key: "Home End",
                        desc: "first / last entry (also g / G)",
                    },
                    Entry {
                        key: "Enter Space",
                        desc: "expand or collapse details",
                    },
                    Entry {
                        key: "f",
                        desc: "cycle the findings filter",
                    },
                ],
            ),
            (
                "GENERAL",
                vec![
                    Entry {
                        key: "r",
                        desc: "re-run the audit pipeline",
                    },
                    Entry {
                        key: "?",
                        desc: "toggle this help",
                    },
                    Entry {
                        key: "q / Esc",
                        desc: "quit (press twice to confirm)",
                    },
                ],
            ),
        ];

        let mut out: Vec<String> = Vec::new();
        for (gi, (title, entries)) in groups.iter().enumerate() {
            if gi > 0 {
                out.push(String::new());
            }
            out.push(ui::section_title(title));
            for e in entries {
                let key = ui::KEYCAP.s(&format!(" {} ", e.key));
                out.push(format!("  {} {}", ui::pad(&key, 16), e.desc));
            }
        }

        out.push(String::new());
        out.push(ui::FAINT.s("CNAAX does not claim that a system is secure."));
        out.push(ui::FAINT.s("Reports whether selected controls passed, failed, or were N/A."));
        out
    }
}
