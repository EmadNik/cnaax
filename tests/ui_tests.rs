use cnaax::model::Summary;
use cnaax::ui::*;

fn guard() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn width_ignores_ansi() {
    let _g = guard();
    no_color();
    let cases = [
        ("plain", 5),
        (&format!("{}fail{}", ANSI_RED, ANSI_RESET), 4),
        ("", 0),
    ];
    for (input, want) in cases {
        assert_eq!(width(input), want, "width({:?})", input);
    }
}

#[test]
fn truncate_baseline() {
    let _g = guard();
    no_color();
    assert_eq!(truncate("filesystem", 6), "files…");
    assert_eq!(truncate("short", 10), "short");
    assert_eq!(truncate("", 5), "");
    force_color();
    let styled = CRITICAL.s("CRITICAL");
    let got = truncate(&styled, 5);
    assert!(
        width(&got) <= 5,
        "styled truncate too wide: {}",
        width(&got)
    );
    refresh();
}

#[test]
fn pad_right_is_ansi_aware() {
    let _g = guard();
    force_color();
    let styled = WARNING.s("WARN");
    assert_eq!(pad_right(&styled, 8), format!("{}    ", styled));
    refresh();
}

#[test]
fn gauge_boundaries() {
    let _g = guard();
    no_color();
    for w in (10..=40).step_by(6) {
        let g = gauge(100, w);
        assert_eq!(width(&g), w, "Gauge(100,{}) width", w);
        assert!(g.contains('█'), "Gauge(100,{}) has no filled block", w);
    }
    let g = gauge(0, 12);
    assert!(
        !g.chars().any(|c| c == '█'),
        "Gauge(0) should have no filled block: {}",
        g
    );
    refresh();
}

#[test]
fn mini_bar_baseline() {
    let _g = guard();
    no_color();
    assert_eq!(width(&mini_bar(2, 4, 10)), 10);
    refresh();
}

#[test]
fn plain_text_strips_ansi() {
    let _g = guard();
    force_color();
    let input = format!("{} rest", CRITICAL.s("CRITICAL"));
    assert_eq!(plain_text(&input), "CRITICAL rest");
    assert_eq!(plain_text("no escapes"), "no escapes");
    refresh();
}

#[test]
fn status_and_severity_styles() {
    let _g = guard();
    no_color();
    assert_eq!(st("PASS"), "PASS");
    refresh();
    force_color();
    assert_ne!(st("PASS"), "PASS");
    assert_ne!(sv("CRITICAL"), "CRITICAL");
    assert_ne!(rk("HIGH"), "HIGH");
    refresh();
}

#[test]
fn rule_align_helpers() {
    let _g = guard();
    no_color();
    assert_eq!(status_pad("FAIL", 14), "FAIL          ");
    assert_eq!(width(&status_pad("FAIL", 14)), 14);
    refresh();
}

#[test]
fn text_width_cut_fit_center_wrap() {
    let _g = guard();
    no_color();
    // Go treats CJK as width 1 and only emoji blocks as width 2.
    assert_eq!(width("中"), 1);
    assert_eq!(width("😀"), 2);
    assert_eq!(width("e\u{0301}"), 1);
    assert_eq!(width("\u{200b}"), 0);
    assert_eq!(cut("hello world", 5), "hello");
    assert_eq!(cut("hello", 0), "");
    assert_eq!(truncate("hello", 3), "he…");
    assert_eq!(fit("hi", 5), "hi   ");
    assert_eq!(fit("hello", 3), "he…");
    assert_eq!(center("x", 4), " x  ");
    assert_eq!(center("abc", 2), "a…");
    assert_eq!(wrap("one two three", 7), vec!["one two", "three"]);
    assert_eq!(wrap("abcdefgh", 3), vec!["abc", "def", "gh"]);
    assert_eq!(wrap("a\n\nb", 5), vec!["a", "", "b"]);
    assert!(wrap("abc", 0).is_empty());
    assert_eq!(trim_to("abcdef", 4), "abc…");
    refresh();
}

#[test]
fn layout_boxes_and_rules() {
    let _g = guard();
    no_color();
    let width_selected = width;
    assert_eq!(width_selected(&box_top("Title", 20, false)), 20);
    assert_eq!(width_selected(&box_bottom(20, false)), 20);
    assert_eq!(width_selected(&box_row("hello", 20, false)), 20);
    assert_eq!(width_selected(&rule_line("Label", 20)), 20);
    assert_eq!(width_selected(&hrule(12)), 12);
    let rows = box_sized("Panel", 30, 5, &["a".into(), "b".into(), "c".into()], false);
    assert_eq!(rows.len(), 5);
    for r in &rows {
        assert_eq!(width_selected(r), 30);
    }
    assert_eq!(width_selected(&kv_line("Label", "value", 10, 30)), 30);
    assert_eq!(width_selected(&full_row("hello", 12, BOLD)), 12);
    let cols = two_column(&["a".into()], &["b".into()], 5, 2, 2);
    assert_eq!(cols.len(), 2);
    assert_eq!(cols[0], "a      b");
    // Edge widths below panel minimum do not panic and fill width.
    assert_eq!(width_selected(&box_top("t", 2, false)), 2);
    assert_eq!(width_selected(&box_row("abc", 2, false)), 2);
    refresh();
}

#[test]
fn stacked_bar_and_minibar_widths() {
    let _g = guard();
    no_color();
    let summary = Summary {
        pass: 3,
        fail: 1,
        warn: 1,
        error: 0,
        unsupported: 1,
        not_applicable: 1,
        skipped: 0,
        ..Default::default()
    };
    for w in [1usize, 5, 10, 31] {
        assert_eq!(width(&stacked_bar(&summary, w)), w, "stacked width {}", w);
    }
    assert_eq!(width(&mini_bar(2, 4, 10)), 10);
    let zero = Summary::default();
    assert_eq!(stacked_bar(&zero, 5), "░░░░░");
    refresh();
}

#[test]
fn theme_environment_precedence() {
    let _g = guard();
    // Helper clears all color-related environment variables.
    fn clear() {
        for k in [
            "NO_COLOR",
            "CNAAX_NO_COLOR",
            "CNAAX_COLOR",
            "CLICOLOR_FORCE",
            "CLICOLOR",
            "TERM",
            "COLORTERM",
        ] {
            std::env::remove_var(k);
        }
        refresh();
    }
    clear();
    // Non-TTY test stdout with no overrides disables color.
    assert!(!enabled());

    std::env::set_var("CNAAX_COLOR", "1");
    refresh();
    assert!(enabled());

    // NO_COLOR wins over CNAAX_COLOR.
    std::env::set_var("NO_COLOR", "0");
    refresh();
    assert!(!enabled());

    clear();
    std::env::set_var("CNAAX_NO_COLOR", "yes");
    refresh();
    assert!(!enabled());

    clear();
    std::env::set_var("CLICOLOR_FORCE", "on");
    refresh();
    assert!(enabled());

    clear();
    std::env::set_var("CLICOLOR", "0");
    refresh();
    assert!(!enabled());

    // Programmatic overrides bypass environment detection.
    std::env::set_var("NO_COLOR", "1");
    force_color();
    assert!(enabled());
    no_color();
    assert!(!enabled());
    clear();
}

#[test]
fn coverage_helpers_never_overstate_partial_reports() {
    use cnaax::model::EvaluationCoverage;
    let _g = guard();
    no_color();
    assert_eq!(
        coverage_summary(&EvaluationCoverage::default()),
        "coverage 0% (no controls selected)"
    );
    let complete = EvaluationCoverage {
        total: 4,
        evaluated: 4,
        percent: 100,
        pass: 3,
        fail: 1,
        ..Default::default()
    };
    assert_eq!(coverage_summary(&complete), "coverage 100% (4/4 evaluated)");
    let partial = EvaluationCoverage {
        total: 4,
        evaluated: 2,
        percent: 50,
        pass: 1,
        fail: 1,
        unsupported: 1,
        not_applicable: 1,
        ..Default::default()
    };
    assert_eq!(
        coverage_summary(&partial),
        "coverage 50% (2/4 evaluated; N/A 1, UNS 1)"
    );

    // The human and TUI renderers share these helpers, so partial coverage
    // cannot claim EXCELLENT in either surface.
    assert_eq!(score_label_with_coverage(95, &complete), "EXCELLENT");
    assert_eq!(score_label_with_coverage(95, &partial), "GOOD (PARTIAL)");
    assert_eq!(score_label_with_coverage(85, &complete), "GOOD");
    assert_eq!(score_label_with_coverage(85, &partial), "GOOD (PARTIAL)");
    assert_eq!(score_label_with_coverage(70, &partial), "FAIR (PARTIAL)");
    assert_eq!(score_label_with_coverage(50, &partial), "AT RISK (PARTIAL)");
    assert_eq!(
        score_label_with_coverage(30, &partial),
        "CRITICAL (PARTIAL)"
    );
    assert_eq!(
        score_label_with_coverage(100, &EvaluationCoverage::default()),
        "NOT EVALUATED"
    );
    assert_eq!(
        score_label_with_coverage(
            100,
            &EvaluationCoverage {
                total: 2,
                evaluated: 0,
                ..Default::default()
            }
        ),
        "NO EVALUATED CONTROLS"
    );
    refresh();
}
