use super::banner::{banner, hero};
use super::confirm::plan_mode_line;
use super::layout::{box_panel, coverage_summary, hrule, section_title, stacked_bar, status_chips};
use super::plain::plain_text;
use super::summary::pad;
use super::text::{score_bar, truncate, width, wrap};
use super::theme::*;
use crate::model::*;
use std::sync::{Mutex, OnceLock};

pub const CONTENT_WIDTH: usize = 76;

fn version_const() -> &'static Mutex<String> {
    static V: OnceLock<Mutex<String>> = OnceLock::new();
    V.get_or_init(|| Mutex::new("CNAAX".to_string()))
}

pub fn set_version(v: &str) {
    let mut g = version_const().lock().unwrap();
    *g = v.to_string();
}

fn version_string() -> String {
    version_const().lock().unwrap().clone()
}

pub(crate) fn version_string_for_confirm() -> String {
    version_string()
}

fn or_unknown(s: &str) -> String {
    if s.trim().is_empty() {
        DIM.s("not available")
    } else {
        s.to_string()
    }
}

fn or_dash(s: &str) -> String {
    if s.trim().is_empty() {
        "—".to_string()
    } else {
        s.to_string()
    }
}

/// Section prints a bold section heading.
pub fn section(title: &str) {
    println!();
    println!("  {}", section_title(title));
}

/// Divider prints a rule line.
pub fn divider() {
    println!("  {}", hrule(78));
}

/// KV prints an aligned "Label: value" line.
pub fn kv(label: &str, value: &str) {
    let suffix = format!("{}:", label);
    println!("  {} {}", LABEL.s(&format!("{:<18}", suffix)), value);
}

/// Warnings prints an indented warning list.
pub fn warnings(prefix: &str, warnings: &[String]) {
    if warnings.is_empty() {
        return;
    }
    let trimmed = prefix.strip_suffix(':').unwrap_or(prefix);
    println!("  {}", WARNING.s(&format!("! {}", trimmed)));
    for w in warnings {
        println!("    {} {}", WARNING.s("!"), w);
    }
}

fn card_field(label: &str, value: &str, label_width: usize, width: usize) -> Vec<String> {
    let mut avail = width.saturating_sub(label_width).saturating_sub(1);
    if avail < 4 {
        avail = 4;
    }
    let plain = plain_text(value);
    let styled_ok = value.contains('\x1b') && super::text::width(value) <= avail;

    let mut parts = wrap(&plain, avail);
    if parts.is_empty() {
        parts.push(String::new());
    }
    let mut first = parts[0].clone();
    if styled_ok {
        first = value.to_string();
    }

    let mut rows = vec![format!(
        "{} {}",
        LABEL.s(&super::text::pad_right(label, label_width)),
        first
    )];
    for cont in parts.iter().skip(1) {
        rows.push(format!("{}{}", " ".repeat(label_width + 1), cont));
    }
    rows
}

fn print_card(title: &str, width: usize, lines: &[String]) {
    for line in box_panel(title, width, lines, false) {
        println!("  {}", line);
    }
}

fn is_yes(v: bool) -> String {
    bool_label(v, "yes", "no")
}

fn yes_no_label(v: bool) -> String {
    bool_label(v, "available", "not available")
}

fn bool_label(v: bool, yes: &str, no: &str) -> String {
    if v {
        GOOD.s(yes)
    } else {
        DIM.s(no)
    }
}

// ---------------------------------------------------------------------------
// detect
// ---------------------------------------------------------------------------

/// Detect renders the system snapshot report.
pub fn detect(snap: &SystemSnapshot, version: &str) {
    hero(version);
    println!();

    println!("  {}", section_title("System"));
    let mut host = Vec::new();
    host.extend(card_field(
        "OS",
        &or_unknown(&snap.os.pretty),
        16,
        CONTENT_WIDTH - 4,
    ));
    host.extend(card_field(
        "Distribution ID",
        &or_unknown(&snap.os.id),
        16,
        CONTENT_WIDTH - 4,
    ));
    host.extend(card_field(
        "Kernel",
        &or_unknown(&snap.kernel.release),
        16,
        CONTENT_WIDTH - 4,
    ));
    host.extend(card_field(
        "Architecture",
        &or_unknown(&snap.kernel.architecture),
        16,
        CONTENT_WIDTH - 4,
    ));
    host.extend(card_field(
        "Hostname",
        &or_unknown(&snap.kernel.hostname),
        16,
        CONTENT_WIDTH - 4,
    ));
    print_card("Host", CONTENT_WIDTH, &host);

    println!();
    let mut platform = Vec::new();
    platform.extend(card_field(
        "Systemd",
        &bool_value(snap.systemd),
        16,
        CONTENT_WIDTH - 4,
    ));
    platform.extend(card_field(
        "Package manager",
        &or_unknown(&snap.package_manager),
        16,
        CONTENT_WIDTH - 4,
    ));
    platform.extend(card_field(
        "SSH server",
        &yes_no_state(snap.ssh.server_installed),
        16,
        CONTENT_WIDTH - 4,
    ));
    print_card("Platform", CONTENT_WIDTH, &platform);

    println!();
    let mut controls = Vec::new();
    controls.extend(card_field(
        "Firewall",
        &firewall_display(&snap.firewall),
        16,
        CONTENT_WIDTH - 4,
    ));
    controls.extend(card_field(
        "SELinux",
        &mac_display(&snap.mac.selinux),
        16,
        CONTENT_WIDTH - 4,
    ));
    controls.extend(card_field(
        "AppArmor",
        &mac_display(&snap.mac.apparmor),
        16,
        CONTENT_WIDTH - 4,
    ));
    print_card("Security controls", CONTENT_WIDTH, &controls);
}

fn firewall_display(f: &FirewallInfo) -> String {
    match f.state.as_str() {
        "active" => format!("{} {} {}", f.backend, SEPARATOR.s("·"), SUCCESS.s("active")),
        "inactive" => format!(
            "{} {} {}",
            f.backend,
            SEPARATOR.s("·"),
            WARNING.s("inactive")
        ),
        _ => or_unknown(&format!("{} {}", f.backend, f.state)),
    }
}

fn mac_display(state: &str) -> String {
    match state.trim().to_lowercase().as_str() {
        "enforcing" | "enabled" => SUCCESS.s(state.trim().to_lowercase().as_str()),
        "permissive" => WARNING.s("permissive"),
        "disabled" => FAILURE.s("disabled"),
        "unavailable" => DIM.s("unavailable"),
        "unknown" => WARNING.s("unknown"),
        _ => or_unknown(state),
    }
}

fn yes_no_state(v: bool) -> String {
    if v {
        SUCCESS.s("installed")
    } else {
        DIM.s("not installed")
    }
}

fn bool_value(v: bool) -> String {
    if v {
        SUCCESS.s("enabled")
    } else {
        DIM.s("disabled")
    }
}

// ---------------------------------------------------------------------------
// audit
// ---------------------------------------------------------------------------

/// Audit renders the audit report.
pub fn audit(report: &AuditReport, version: &str) {
    hero(version);
    println!();

    let posture = vec![
        String::new(),
        format!(
            "   {} {}   {}",
            TITLE.s(&format!("{:>3}", report.score)),
            DIM.s("/ 100"),
            score_style_with_coverage(report.score, &report.coverage)
                .s(score_label_with_coverage(report.score, &report.coverage))
        ),
        format!("   {}", score_bar(report.score, 58)),
        format!("   {}", DIM.s(&coverage_summary(&report.coverage))),
        String::new(),
        format!(
            "   {} {}   {} {}",
            DIM.s("profile"),
            WHITE.s(&or_dash(&report.profile)),
            DIM.s("role"),
            WHITE.s(&or_dash(&report.role))
        ),
    ];
    print_card("Security posture", CONTENT_WIDTH, &posture);

    println!();
    println!("  {}", status_chips(&report.summary, false));

    if !report.categories.is_empty() {
        section("Categories");
        for cat in &report.categories {
            println!("  {}", category_bar(cat, 26, CONTENT_WIDTH));
        }
    }

    let results = report.results.as_deref().unwrap_or(&[]);
    let findings = non_passing(results);
    section(&format!(
        "Findings  {}",
        DIM.s(&format!("({})", findings.len()))
    ));

    if findings.is_empty() {
        print_card(
            "",
            CONTENT_WIDTH,
            &[SUCCESS.s("✔  No findings. Every evaluated control passed.")],
        );
    } else {
        for r in &findings {
            println!();
            print_finding(r);
        }
    }

    println!();
    println!(
        "  {}",
        DIM.s("This score is an indicator of evaluated controls only.")
    );
    println!("  {}", DIM.s("It is not proof that the system is secure."));
}

fn category_bar(cat: &CategorySummary, bar_width: usize, width: usize) -> String {
    let name = titleize(&cat.category);
    let s = &cat.summary;
    let _total: i64 =
        s.pass + s.fail + s.warn + s.not_applicable + s.unsupported + s.error + s.skipped;

    let stat = if s.fail > 0 {
        FAILURE.s(&format!("{} fail", s.fail))
    } else if s.warn > 0 {
        WARNING.s(&format!("{} warn", s.warn))
    } else {
        SUCCESS.s(&format!("{} pass", s.pass))
    };

    let mut line = format!(
        "{} {}  {}",
        ACCENT.pad_to(&truncate(&name, 16), 17),
        stacked_bar(s, bar_width),
        stat
    );

    if s.pass > 0 && (s.fail > 0 || s.warn > 0) {
        line.push_str(&DIM.s(&format!("  · {} pass", s.pass)));
    }
    truncate(&line, width)
}

fn print_finding(r: &CheckResult) {
    let title = format!(
        "{} {} {}",
        status_pill(&r.status),
        severity_pill(&r.severity),
        ACCENT.s(&r.rule_id)
    );
    let mut lines = Vec::new();
    let cw = CONTENT_WIDTH - 4;

    if !r.details.trim().is_empty() {
        lines.push(BOLD.s(&truncate(&r.details, cw)));
    }
    lines.extend(card_field("Current", &or_unknown(&r.current), 10, cw));
    lines.extend(card_field("Expected", &or_unknown(&r.expected), 10, cw));
    lines.push(String::new());
    lines.push(format!(
        "{} {}   {} {}   {} {}",
        DIM.s("change"),
        rk(&r.change_risk),
        DIM.s("lockout"),
        risk_display(&r.lockout_risk),
        DIM.s("remediation"),
        remediation_display(r.remediation_available)
    ));
    if !r.error.trim().is_empty() {
        lines.push(String::new());
        lines.extend(card_field(
            "Error",
            &FAILURE.s(&plain_text(&r.error)),
            10,
            cw,
        ));
    }

    print_card(&title, CONTENT_WIDTH, &lines);
}

fn risk_display(risk: &str) -> String {
    if risk.trim().is_empty() {
        DIM.s("none")
    } else {
        rk(risk)
    }
}

fn remediation_display(available: bool) -> String {
    if available {
        GOOD.s("available")
    } else {
        DIM.s("audit only")
    }
}

fn non_passing(results: &[CheckResult]) -> Vec<CheckResult> {
    results
        .iter()
        .filter(|r| r.status != STATUS_PASS)
        .cloned()
        .collect()
}

/// titleize converts "web-server" style category names to "Web server".
pub fn titleize(s: &str) -> String {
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
            "usb" => "USB",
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

// ---------------------------------------------------------------------------
// plan
// ---------------------------------------------------------------------------

/// Plan renders the hardening plan.
pub fn plan(items: &[PlanItem], dry_run: bool) {
    banner(&version_string());
    println!();
    plan_mode_line(dry_run);

    if items.is_empty() {
        println!();
        print_card(
            "",
            CONTENT_WIDTH,
            &[SUCCESS.s("✔  Nothing to apply. The system matches the selected profile.")],
        );
        return;
    }

    for (i, item) in items.iter().enumerate() {
        println!();
        print_plan_item(i + 1, item);
    }

    println!();
    println!(
        "  {}",
        DIM.s(&format!(
            "{} planned item(s). Apply runs inside a transaction with backups and verification.",
            items.len()
        ))
    );
}

fn print_plan_item(n: usize, item: &PlanItem) {
    let title = format!(
        "{} {} {}",
        DIM.s(&n.to_string()),
        ACCENT.s(&item.rule.id),
        severity_pill(&item.rule.severity)
    );

    let cw = CONTENT_WIDTH - 4;
    let mut lines = Vec::new();
    if !item.rule.name.trim().is_empty() {
        lines.push(BOLD.s(&truncate(&item.rule.name, cw)));
    }
    lines.push(format!(
        "{} {}   {} {}   {} {}",
        DIM.s("risk"),
        rk(&item.rule.change_risk),
        DIM.s("lockout"),
        risk_display(&item.check.lockout_risk),
        DIM.s("confirmation"),
        bool_label(item.confirmation_required, "required", "not required")
    ));
    lines.push(String::new());
    lines.extend(card_field(
        "Current",
        &or_unknown(&item.check.current),
        12,
        cw,
    ));
    lines.extend(card_field(
        "Desired",
        &or_unknown(&item.check.expected),
        12,
        cw,
    ));
    lines.extend(card_field("Backup", &is_yes(item.backup_required), 12, cw));
    lines.extend(card_field(
        "Rollback",
        &yes_no_label(item.rollback_available),
        12,
        cw,
    ));

    if !item.affected_files.is_empty() {
        lines.push(String::new());
        lines.push(LABEL.s("Affected files"));
        for f in &item.affected_files {
            lines.push(format!("  {} {}", DIM.s("•"), plain_text(f)));
        }
    }
    if !item.affected_services.is_empty() {
        lines.push(String::new());
        lines.push(LABEL.s("Affected services"));
        for s in &item.affected_services {
            lines.push(format!("  {} {}", DIM.s("•"), s));
        }
    }

    lines.push(String::new());
    lines.push(LABEL.s("Planned actions"));
    if item.actions.is_empty() {
        lines.push(format!(
            "  {}",
            FAILURE.s("no remediation actions available")
        ));
    }
    for action in &item.actions {
        for (i, part) in wrap(&action.description, CONTENT_WIDTH - 10)
            .iter()
            .enumerate()
        {
            if i == 0 {
                lines.push(format!("  {} {}", INFO.s("→"), part));
            } else {
                lines.push(format!("    {}", part));
            }
        }
    }

    for w in &item.warnings {
        lines.push(String::new());
        for (i, part) in wrap(w, CONTENT_WIDTH - 10).iter().enumerate() {
            if i == 0 {
                lines.push(format!("  {} {}", WARNING.s("!"), part));
            } else {
                lines.push(format!("    {}", part));
            }
        }
    }

    print_card(&title, CONTENT_WIDTH, &lines);
}

// ---------------------------------------------------------------------------
// transactions
// ---------------------------------------------------------------------------

fn format_time(t: &chrono::DateTime<chrono::Utc>) -> String {
    t.format("%Y-%m-%d %H:%M:%S UTC").to_string()
}

/// Transaction renders a transaction record.
pub fn transaction(tx: &Transaction) {
    banner(&version_string());
    println!();

    let cw = CONTENT_WIDTH - 4;
    let mut head = Vec::new();
    head.extend(card_field("ID", &ACCENT.s(&tx.id), 12, cw));
    head.extend(card_field("Status", &status_pill(&tx.status), 12, cw));
    head.extend(card_field("Profile", &or_unknown(&tx.profile), 12, cw));
    head.extend(card_field("Role", &or_unknown(&tx.role), 12, cw));
    head.extend(card_field("Started", &format_time(&tx.started_at), 12, cw));
    if tx.completed_at != zero_time() {
        head.extend(card_field(
            "Completed",
            &format_time(&tx.completed_at),
            12,
            cw,
        ));
    }
    head.extend(card_field(
        "Mode",
        &format!(
            "safe {}   dry-run {}   items {}",
            is_yes(tx.safe),
            is_yes(tx.dry_run),
            tx.items.len()
        ),
        12,
        cw,
    ));
    head.extend(card_field("Backups", &tx.backups.len().to_string(), 12, cw));
    print_card("Transaction", CONTENT_WIDTH, &head);

    if !tx.items.is_empty() {
        section("Items");
        for item in &tx.items {
            let mut lines = vec![format!(
                "{} {}",
                status_pill(&item.status),
                ACCENT.s(&item.rule_id)
            )];
            if !item.description.is_empty() {
                lines.push(DIM.s(&item.description));
            }
            lines.push(format!(
                "{} {}   {} {}",
                DIM.s("verify"),
                super::theme::st(&item.verify_status),
                DIM.s("backups"),
                DIM.s(&item.backups.len().to_string())
            ));
            if !item.error.is_empty() {
                lines.push(FAILURE.s(&format!("error  {}", item.error)));
            }
            println!();
            print_card("", CONTENT_WIDTH, &lines);
        }
    }
}

// ---------------------------------------------------------------------------
// catalogs
// ---------------------------------------------------------------------------

/// RulesTable renders the rule catalog.
pub fn rules_table(rules: &[Rule]) {
    banner(&version_string());
    println!();
    println!(
        "  {}  {}",
        section_title("Rule catalog"),
        DIM.s(&format!("{} rules", rules.len()))
    );

    const COLS: usize = 18 + 1 + 12 + 1 + 10 + 1 + 9 + 1;

    let mut name_width = width("NAME");
    for rule in rules {
        let w = width(&rule.name);
        if w > name_width {
            name_width = w;
        }
    }
    let mut rule_width = COLS + name_width;
    if rule_width < CONTENT_WIDTH {
        rule_width = CONTENT_WIDTH;
    }

    let header = format!(
        "{} {} {} {} NAME",
        pad("ID", 18),
        pad("CATEGORY", 12),
        pad("SEVERITY", 10),
        pad("RISK", 9)
    );
    println!();
    println!("  {}", HEADER.s(&header));
    println!("  {}", hrule(rule_width));

    for rule in rules {
        println!(
            "  {} {} {} {} {}",
            ACCENT.s(&pad(&rule.id, 18)),
            pad(&plain_text(&rule.category), 12),
            pad(&severity_style(&rule.severity).s(&rule.severity), 10),
            pad(&risk_style(&rule.change_risk).s(&rule.change_risk), 9),
            rule.name
        );
    }
}

/// ProfilesTable renders the profile catalog.
pub fn profiles_table(profiles: &std::collections::BTreeMap<String, Profile>) {
    banner(&version_string());
    println!();
    println!(
        "  {}  {}",
        section_title("Profiles"),
        DIM.s(&format!("{} profiles", profiles.len()))
    );

    for (name, p) in profiles {
        let mut lines = Vec::new();
        if !p.description.trim().is_empty() {
            for line in wrap(&p.description, CONTENT_WIDTH - 4) {
                lines.push(line);
            }
        }
        let meta = format!(
            "{} {}   {} {}",
            DIM.s("rules"),
            WHITE.s(&p.rules.as_ref().map(|r| r.len()).unwrap_or(0).to_string()),
            DIM.s("inherits"),
            DIM.s(&or_dash(&p.inherits.join(", ")))
        );
        lines.push(String::new());
        lines.push(meta);
        println!();
        print_card(&ACCENT.s(name), CONTENT_WIDTH, &lines);
    }
}

/// HistoryTable renders the transaction history.
pub fn history_table(txns: &[Transaction]) {
    if txns.is_empty() {
        banner(&version_string());
        println!();
        print_card(
            "",
            CONTENT_WIDTH,
            &[
                DIM.s("No CNAAX transactions recorded yet."),
                DIM.s("Apply a plan to create the first transaction."),
            ],
        );
        return;
    }

    banner(&version_string());
    println!();
    println!(
        "  {}  {}",
        section_title("Transaction history"),
        DIM.s(&txns.len().to_string())
    );
    println!();
    println!(
        "  {} {} {} {}",
        HEADER.s(&pad("TRANSACTION", 34)),
        HEADER.s(&pad("STATUS", 24)),
        HEADER.s(&pad("PROFILE", 12)),
        HEADER.s("ROLE")
    );
    println!("  {}", hrule(88));

    for (i, tx) in txns.iter().enumerate() {
        let profile = or_dash(&tx.profile);
        let role = or_dash(&tx.role);
        println!(
            "  {} {} {} {}",
            pad(&WHITE.s(&truncate(&tx.id, 34)), 34),
            pad(&status_pill(&tx.status), 24),
            pad(&DIM.s(&truncate(&profile, 12)), 12),
            DIM.s(&role)
        );
        if i + 1 < txns.len() {
            println!("  {}", FAINT.s(&"─".repeat(84)));
        }
    }
}

/// ValidationOK renders a positive validation summary card.
pub fn validation_ok(message: &str, n: usize) {
    banner(&version_string());
    println!();
    print_card(
        "Validation",
        CONTENT_WIDTH,
        &[
            SUCCESS.s(&format!("✔  {}", message)),
            String::new(),
            DIM.s(&format!(
                "{} entries checked  ·  no invalid entries detected",
                n
            )),
        ],
    );
}
