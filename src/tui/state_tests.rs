use super::*;

fn new_test_tui(h: i32) -> Tui {
    let mut tw = Tui {
        term: None,
        a: None,
        w: 100,
        h,
        current: ViewId::Rules,
        report: AuditReport::default(),
        report_ok: true,
        report_error: None,
        plan: Vec::new(),
        plan_ok: true,
        plan_err: None,
        txns: Vec::new(),
        txns_ok: true,
        txns_err: None,
        rules: vec![
            Rule {
                id: "R".into(),
                name: "name".into(),
                ..Default::default()
            };
            20
        ],
        rules_ok: true,
        rules_err: None,
        rule_by_id: HashMap::new(),
        status_by_rule: HashMap::new(),
        cursor: HashMap::new(),
        top: HashMap::new(),
        expanded: HashMap::new(),
        filter: FindingsFilter::All,
        help: false,
        quit: false,
        ready: true,
        loading: false,
        spinner: 0,
        quit_armed_until: None,
        msg: String::new(),
        msg_until: None,
        last_clock: String::new(),
    };
    tw.report.results = Some(vec![
        CheckResult {
            rule_id: "A".into(),
            status: STATUS_FAIL.into(),
            severity: SEV_HIGH.into(),
            ..Default::default()
        },
        CheckResult {
            rule_id: "B".into(),
            status: STATUS_PASS.into(),
            severity: SEV_LOW.into(),
            ..Default::default()
        },
        CheckResult {
            rule_id: "C".into(),
            status: STATUS_WARN.into(),
            severity: SEV_MEDIUM.into(),
            ..Default::default()
        },
    ]);
    tw
}

#[test]
fn entry_counts() {
    let mut tw = new_test_tui(24);
    assert_eq!(tw.entry_count(ViewId::Rules), 20);
    assert_eq!(tw.entry_count(ViewId::Findings), 2);
}

#[test]
fn clamp_cursor() {
    let mut tw = new_test_tui(24);
    tw.show(ViewId::Rules);
    tw.set_cursor(100);
    assert_eq!(tw.cursor[&ViewId::Rules], 19);
    tw.set_cursor(-5);
    assert_eq!(tw.cursor[&ViewId::Rules], 0);
}

#[test]
fn ensure_visible_tracks_selection() {
    let mut tw = new_test_tui(16);
    tw.show(ViewId::Rules);
    let visible = tw.visible_entries(ViewId::Rules);
    tw.set_cursor(visible + 3);
    let want_top = visible + 3 - visible + 1;
    assert_eq!(tw.top[&ViewId::Rules], want_top);
    tw.set_cursor(0);
    assert_eq!(tw.top[&ViewId::Rules], 0);
}

#[test]
fn findings_ordering_and_filtering() {
    let mut tw = new_test_tui(24);
    tw.show(ViewId::Findings);
    let found = tw.findings();
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].rule_id, "A");
    assert_eq!(found[1].rule_id, "C");

    // Filter cycling narrows findings.
    tw.filter = FindingsFilter::Warn;
    let found = tw.findings();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].rule_id, "C");
    tw.filter = FindingsFilter::All;
}

#[test]
fn geometry_thresholds() {
    let mut tw = new_test_tui(24);
    tw.w = 104;
    assert!(tw.wide());
    assert_eq!(tw.header_height(), 1);
    assert_eq!(tw.main_panel_width(), 104 - SIDEBAR_WIDTH - 1);

    tw.w = 103;
    assert!(!tw.wide());
    assert_eq!(tw.header_height(), 2);
    assert_eq!(tw.main_panel_width(), 103);

    tw.h = 1;
    assert_eq!(tw.content_height(), 1);
    assert_eq!(tw.panel_inner_height(), 1);
}
