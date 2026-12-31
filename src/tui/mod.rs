mod keys;
mod paint;
#[cfg(test)]
mod state_tests;
mod term;
mod view;

use keys::read_keys as spawn_read_keys;
pub use keys::{key_name, read_keys, Key};

use crate::app::{self, App};
use crate::model::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// viewId identifies a TUI screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ViewId {
    Dashboard = 0,
    Findings = 1,
    Plan = 2,
    Rules = 3,
    History = 4,
}

const VIEW_COUNT: i32 = 5;

impl ViewId {
    fn from_i32(v: i32) -> ViewId {
        match v.rem_euclid(VIEW_COUNT) {
            0 => ViewId::Dashboard,
            1 => ViewId::Findings,
            2 => ViewId::Plan,
            3 => ViewId::Rules,
            _ => ViewId::History,
        }
    }
    fn title(self) -> &'static str {
        match self {
            ViewId::Dashboard => "Dashboard",
            ViewId::Findings => "Findings",
            ViewId::Plan => "Plan",
            ViewId::Rules => "Rules",
            ViewId::History => "History",
        }
    }
    fn icon(self) -> &'static str {
        match self {
            ViewId::Dashboard => "◈",
            ViewId::Findings => "✖",
            ViewId::Plan => "➜",
            ViewId::Rules => "▤",
            ViewId::History => "◷",
        }
    }
}

/// findingsFilter narrows the findings list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FindingsFilter {
    All,
    Fail,
    Warn,
    Error,
    NotApplicable,
    Unsupported,
}

const FILTER_COUNT: i32 = 6;

impl FindingsFilter {
    fn from_i32(v: i32) -> FindingsFilter {
        match v.rem_euclid(FILTER_COUNT) {
            0 => FindingsFilter::All,
            1 => FindingsFilter::Fail,
            2 => FindingsFilter::Warn,
            3 => FindingsFilter::Error,
            4 => FindingsFilter::NotApplicable,
            _ => FindingsFilter::Unsupported,
        }
    }
    fn idx(self) -> i32 {
        match self {
            FindingsFilter::All => 0,
            FindingsFilter::Fail => 1,
            FindingsFilter::Warn => 2,
            FindingsFilter::Error => 3,
            FindingsFilter::NotApplicable => 4,
            FindingsFilter::Unsupported => 5,
        }
    }
    fn label(self) -> &'static str {
        match self {
            FindingsFilter::Fail => "FAIL",
            FindingsFilter::Warn => "WARN",
            FindingsFilter::Error => "ERROR",
            FindingsFilter::NotApplicable => "N/A",
            FindingsFilter::Unsupported => "UNSUPPORTED",
            FindingsFilter::All => "ALL",
        }
    }
    fn matches(self, s: &str) -> bool {
        match self {
            FindingsFilter::Fail => s == STATUS_FAIL,
            FindingsFilter::Warn => s == STATUS_WARN,
            FindingsFilter::Error => s == STATUS_ERROR,
            FindingsFilter::NotApplicable => s == STATUS_NOT_APPLICABLE,
            FindingsFilter::Unsupported => s == STATUS_UNSUPPORTED,
            FindingsFilter::All => true,
        }
    }
}

/// tui holds the interactive state.
struct Tui {
    term: Option<term::Terminal>,
    a: Option<App>,
    w: i32,
    h: i32,
    current: ViewId,

    report: AuditReport,
    report_ok: bool,
    report_error: Option<String>,

    plan: Vec<PlanItem>,
    plan_ok: bool,
    plan_err: Option<String>,

    txns: Vec<Transaction>,
    txns_ok: bool,
    txns_err: Option<String>,

    rules: Vec<Rule>,
    rules_ok: bool,
    rules_err: Option<String>,

    rule_by_id: HashMap<String, Rule>,
    status_by_rule: HashMap<String, Status>,

    cursor: HashMap<ViewId, i32>,
    top: HashMap<ViewId, i32>,
    expanded: HashMap<String, bool>,
    filter: FindingsFilter,

    help: bool,
    quit: bool,
    ready: bool,
    loading: bool,
    spinner: usize,

    quit_armed_until: Option<Instant>,
    msg: String,
    msg_until: Option<Instant>,
    last_clock: String,
}

const SIDEBAR_WIDTH: i32 = 30;
const WIDE_THRESHOLD: i32 = 104;
const TALL_THRESHOLD: i32 = 24;
const TOAST_DURATION: Duration = Duration::from_secs(3);
const QUIT_GRACE: Duration = Duration::from_secs(2);
const SPLASH_TICK_RATE: Duration = Duration::from_millis(80);

static WINCH_FLAG: AtomicBool = AtomicBool::new(false);
static EXIT_SIGNAL: AtomicI32 = AtomicI32::new(0);

extern "C" fn on_winch(_sig: libc::c_int) {
    WINCH_FLAG.store(true, Ordering::SeqCst);
}

extern "C" fn on_exit(sig: libc::c_int) {
    EXIT_SIGNAL.store(sig, Ordering::SeqCst);
}

fn install_signals() {
    unsafe {
        libc::signal(libc::SIGWINCH, on_winch as *const () as libc::sighandler_t);
        libc::signal(libc::SIGINT, on_exit as *const () as libc::sighandler_t);
        libc::signal(libc::SIGTERM, on_exit as *const () as libc::sighandler_t);
        libc::signal(libc::SIGHUP, on_exit as *const () as libc::sighandler_t);
    }
}

/// Run starts the interactive TUI. It returns nil on clean exit and an error
/// when the TUI cannot run at all.
pub fn run(cfg: app::Config) -> Result<(), String> {
    let application = App::new(cfg.clone())?;

    let term = term::open_terminal()?;
    let mut t = Tui {
        term: Some(term),
        a: None,
        w: 80,
        h: 24,
        current: ViewId::Dashboard,
        report: AuditReport::default(),
        report_ok: false,
        report_error: None,
        plan: Vec::new(),
        plan_ok: false,
        plan_err: None,
        txns: Vec::new(),
        txns_ok: false,
        txns_err: None,
        rules: Vec::new(),
        rules_ok: false,
        rules_err: None,
        rule_by_id: HashMap::new(),
        status_by_rule: HashMap::new(),
        cursor: HashMap::new(),
        top: HashMap::new(),
        expanded: HashMap::new(),
        filter: FindingsFilter::All,
        help: false,
        quit: false,
        ready: false,
        loading: false,
        spinner: 0,
        quit_armed_until: None,
        msg: String::new(),
        msg_until: None,
        last_clock: String::new(),
    };
    let (w, h) = t.size();
    t.w = w;
    t.h = h;

    if let Some(term) = t.term.as_mut() {
        term.raw()
            .map_err(|e| format!("cannot switch terminal to raw mode: {}", e))?;
    }

    t.enter_alt();
    t.hide_cursor();

    t.loading = true;
    t.paint();
    {
        let t_ref = &mut t;
        let (audit_res, rules_res) = std::thread::scope(|s| {
            let handle = s.spawn(|| (application.compute_audit(), application.load_rules()));
            while !handle.is_finished() {
                std::thread::sleep(SPLASH_TICK_RATE);
                t_ref.spinner += 1;
                t_ref.paint();
            }
            handle.join().unwrap()
        });
        t.apply_audit_result(audit_res);
        t.apply_rules_result(rules_res);
    }
    t.a = Some(application);
    t.loading = false;
    t.ready = true;
    t.paint();

    let in_file = t
        .term
        .as_ref()
        .unwrap()
        .in_file
        .try_clone()
        .map_err(|e| e.to_string())?;
    let (tx, rx) = mpsc::channel();
    let _reader = spawn_read_keys(in_file, tx);

    install_signals();

    let mut last_tick = Instant::now();
    let result = 'outer: loop {
        if EXIT_SIGNAL.load(Ordering::SeqCst) != 0 {
            let sig = EXIT_SIGNAL.load(Ordering::SeqCst);
            t.teardown();
            if sig == libc::SIGINT {
                std::process::exit(130);
            } else {
                std::process::exit(143);
            }
        }
        if WINCH_FLAG.swap(false, Ordering::SeqCst) {
            let (nw, nh) = t.size();
            t.w = nw;
            t.h = nh;
            t.clamp_cursor();
            t.paint();
        }

        match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(k) => {
                t.handle_key(k);
                if t.quit {
                    break 'outer Ok(());
                }
                t.paint();
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break 'outer Ok(()),
        }

        if last_tick.elapsed() >= Duration::from_secs(1) {
            last_tick = Instant::now();
            let clock = chrono::Local::now().format("%H:%M").to_string();
            let mut needs_paint = clock != t.last_clock;
            if t.toast_expired() || t.quit_expired() {
                needs_paint = true;
            }
            if needs_paint {
                t.paint();
            }
        }
    };
    t.teardown();
    result
}

impl Tui {
    fn app(&self) -> &App {
        self.a.as_ref().expect("app is initialized")
    }

    fn size(&self) -> (i32, i32) {
        if let Some(term) = self.term.as_ref() {
            if let Ok((w, h)) = term.size() {
                if w > 0 && h > 0 {
                    return (w, h);
                }
            }
        }
        (80, 24)
    }

    fn enter_alt(&self) {
        if let Some(term) = self.term.as_ref() {
            term.write("\x1b[?1049h\x1b[2J\x1b[H");
        }
    }

    fn hide_cursor(&self) {
        if let Some(term) = self.term.as_ref() {
            term.write("\x1b[?25l");
        }
    }

    fn teardown(&mut self) {
        if self.term.is_none() {
            return;
        }
        if self.loading {
            self.loading = false;
        }
        if let Some(term) = self.term.as_mut() {
            term.write("\x1b[0m\x1b[?25h\x1b[?1049l");
            term.restore();
        }
        self.term = None;
    }

    fn apply_audit_result(&mut self, res: Result<AuditReport, String>) {
        match res {
            Ok(report) => {
                self.status_by_rule = HashMap::new();
                for r in report.results.as_deref().unwrap_or(&[]) {
                    self.status_by_rule
                        .insert(r.rule_id.clone(), r.status.clone());
                }
                self.report = report;
                self.report_error = None;
                self.report_ok = true;
            }
            Err(e) => {
                self.report = AuditReport::default();
                self.report_error = Some(e);
                self.report_ok = false;
                self.status_by_rule = HashMap::new();
            }
        }
    }

    fn apply_rules_result(&mut self, res: Result<Vec<Rule>, String>) {
        match res {
            Ok(mut rules) => {
                self.rule_by_id = HashMap::new();
                for r in &rules {
                    self.rule_by_id.insert(r.id.clone(), r.clone());
                }
                rules.sort_by(|a, b| a.id.cmp(&b.id));
                self.rules = rules;
                self.rules_err = None;
                self.rules_ok = true;
            }
            Err(e) => {
                self.rules = Vec::new();
                self.rules_err = Some(e);
                self.rules_ok = false;
                self.rule_by_id = HashMap::new();
            }
        }
    }

    /// loadDashboard computes the audit report powering the dashboard.
    fn load_dashboard(&mut self) -> Result<(), String> {
        let res = self.app().compute_audit();
        let err = res.as_ref().err().cloned();
        self.apply_audit_result(res);
        match err {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }

    /// loadRules fills the rules catalog used by the rules view.
    fn load_rules(&mut self) {
        let res = self.app().load_rules();
        self.apply_rules_result(res);
    }

    /// ensurePlan computes the plan lazily on first use.
    fn ensure_plan(&mut self) {
        if self.plan_ok {
            return;
        }
        let res = self.app().compute_plan();
        match res {
            Ok(items) => {
                self.plan = items;
                self.plan_err = None;
            }
            Err(e) => {
                self.plan = Vec::new();
                self.plan_err = Some(e);
            }
        }
        self.plan_ok = true;
    }

    /// ensureHistory loads transactions lazily on first use.
    fn ensure_history(&mut self) {
        if self.txns_ok {
            return;
        }
        let res = self.app().compute_history();
        match res {
            Ok(txns) => {
                self.txns = txns;
                self.txns_err = None;
            }
            Err(e) => {
                self.txns = Vec::new();
                self.txns_err = Some(e);
            }
        }
        self.txns_ok = true;
    }

    /// handleKey processes a key into state transitions.
    fn handle_key(&mut self, k: Key) {
        self.clear_toast();

        if k == Key::Interrupt {
            self.quit = true;
            return;
        }

        if self.help {
            match k {
                Key::Quit
                | Key::Escape
                | Key::Help
                | Key::Enter
                | Key::Space
                | Key::None
                | Key::Other => {
                    self.help = false;
                }
                _ => {}
            }
            return;
        }

        match k {
            Key::Quit | Key::Escape => {
                self.request_quit();
            }
            Key::Help => self.help = true,
            Key::ViewDashboard => self.show(ViewId::Dashboard),
            Key::ViewFindings => self.show(ViewId::Findings),
            Key::ViewPlan => {
                self.ensure_plan();
                self.show(ViewId::Plan);
            }
            Key::ViewRules => self.show(ViewId::Rules),
            Key::ViewHistory => {
                self.ensure_history();
                self.show(ViewId::History);
            }
            Key::Tab | Key::Right => {
                let next = ViewId::from_i32(self.current as i32 + 1);
                self.show(next);
            }
            Key::Left => {
                let next = ViewId::from_i32(self.current as i32 - 1 + VIEW_COUNT);
                self.show(next);
            }
            Key::Enter | Key::Space => self.toggle_expanded_at_cursor(),
            Key::Up => self.move_cursor(-1),
            Key::Down => self.move_cursor(1),
            Key::PageUp => {
                let n = self.page_size();
                self.move_cursor(-n);
            }
            Key::PageDown => {
                let n = self.page_size();
                self.move_cursor(n);
            }
            Key::Home => self.set_cursor(0),
            Key::End => {
                let m = self.max_cursor();
                self.set_cursor(m);
            }
            Key::Filter => self.cycle_filter(),
            Key::Refresh => self.reload_all(),
            _ => {}
        }
    }

    fn request_quit(&mut self) {
        let now = Instant::now();
        if let Some(until) = self.quit_armed_until {
            if now < until {
                self.quit = true;
                return;
            }
        }
        self.quit_armed_until = Some(now + QUIT_GRACE);
        self.set_toast("press q again to quit", QUIT_GRACE);
    }

    fn show(&mut self, v: ViewId) {
        self.current = v;
        self.clear_toast();
        self.clamp_cursor();
    }

    fn page_size(&mut self) -> i32 {
        let (n, _) = (self.visible_entries(ViewId::Dashboard) - 1, ());
        if n < 1 {
            1
        } else {
            n
        }
    }

    fn max_cursor(&mut self) -> i32 {
        self.entry_count(self.current) - 1
    }

    fn set_cursor(&mut self, n: i32) {
        let cur = self.current;
        self.cursor.insert(cur, n);
        self.clamp_cursor();
        self.ensure_visible(cur);
    }

    fn move_cursor(&mut self, delta: i32) {
        let c = *self.cursor.get(&self.current).unwrap_or(&0);
        self.set_cursor(c + delta);
    }

    fn clamp_cursor(&mut self) {
        let mut max = self.max_cursor();
        if max < 0 {
            max = 0;
        }
        let cur_view = self.current;
        let mut cur = *self.cursor.get(&cur_view).unwrap_or(&0);
        if cur < 0 {
            cur = 0;
        }
        if cur > max {
            cur = max;
        }
        self.cursor.insert(cur_view, cur);
        self.ensure_visible(cur_view);
    }

    fn visible_entries(&self, _v: ViewId) -> i32 {
        let mut n = self.panel_inner_height();
        if n < 1 {
            n = 1;
        }
        n
    }

    fn ensure_visible(&mut self, v: ViewId) {
        let view = self.visible_entries(v);
        let mut top = *self.top.get(&v).unwrap_or(&0);
        let cur = *self.cursor.get(&v).unwrap_or(&0);

        if top < 0 {
            top = 0;
        }
        if cur < top {
            top = cur;
        }
        if cur >= top + view {
            top = cur - view + 1;
        }

        let count = self.entry_count(v);
        let max_top = (count - view).max(0);
        if top > max_top {
            top = max_top;
        }
        self.top.insert(v, top);
    }

    fn toggle_expanded_at_cursor(&mut self) {
        let id = self.entry_id_at_cursor();
        if id.is_empty() {
            return;
        }
        let key = self.expand_key(self.current, &id);
        let old = *self.expanded.get(&key).unwrap_or(&false);
        self.expanded.insert(key, !old);
    }

    fn expand_key(&self, v: ViewId, id: &str) -> String {
        if id.is_empty() {
            return String::new();
        }
        format!("{}:{}", v as i32, id)
    }

    fn cycle_filter(&mut self) {
        if self.current != ViewId::Findings {
            return;
        }
        self.filter = FindingsFilter::from_i32(self.filter.idx() + 1);
        self.cursor.insert(ViewId::Findings, 0);
        self.top.insert(ViewId::Findings, 0);
        let toast = format!("filter: {}", self.filter.label());
        self.set_toast(&toast, TOAST_DURATION);
    }

    fn reload_all(&mut self) {
        self.set_toast("refreshing…", TOAST_DURATION);
        self.paint();

        self.plan_ok = false;
        self.txns_ok = false;
        self.rules_ok = false;
        let _ = self.load_dashboard();
        self.load_rules();

        if self.current == ViewId::Plan {
            self.ensure_plan();
        }
        if self.current == ViewId::History {
            self.ensure_history();
        }

        self.clamp_cursor();
        self.set_toast("✓ refreshed", TOAST_DURATION);
    }

    fn set_toast(&mut self, msg: &str, d: Duration) {
        self.msg = msg.to_string();
        if d.is_zero() {
            self.msg_until = None;
            return;
        }
        self.msg_until = Some(Instant::now() + d);
    }

    fn clear_toast(&mut self) {
        self.msg.clear();
        self.msg_until = None;
    }

    fn toast_expired(&mut self) -> bool {
        if self.msg.is_empty() {
            return false;
        }
        let expired = match self.msg_until {
            None => true,
            Some(until) => Instant::now() > until,
        };
        if expired {
            self.msg.clear();
            return true;
        }
        false
    }

    fn quit_expired(&mut self) -> bool {
        let until = match self.quit_armed_until {
            None => return false,
            Some(u) => u,
        };
        if Instant::now() > until {
            self.quit_armed_until = None;
            return true;
        }
        false
    }

    fn body_lines(&mut self, v: ViewId) -> Vec<String> {
        match v {
            ViewId::Dashboard => self.dashboard_lines(),
            ViewId::Findings => self.findings_lines(),
            ViewId::Plan => self.plan_lines(),
            ViewId::Rules => self.rules_lines(),
            ViewId::History => self.history_lines(),
        }
    }

    fn entry_count(&mut self, v: ViewId) -> i32 {
        match v {
            ViewId::Findings => self.findings().len() as i32,
            ViewId::Plan => {
                self.ensure_plan();
                self.plan.len() as i32
            }
            ViewId::Rules => self.rules.len() as i32,
            ViewId::History => {
                self.ensure_history();
                self.txns.len() as i32
            }
            _ => 1,
        }
    }

    fn findings(&self) -> Vec<CheckResult> {
        if !self.report_ok {
            return Vec::new();
        }
        let mut out: Vec<CheckResult> = Vec::new();
        for r in self.report.results.as_deref().unwrap_or(&[]) {
            if r.status == STATUS_PASS {
                continue;
            }
            if !self.filter.matches(&r.status) {
                continue;
            }
            out.push(r.clone());
        }
        sort_findings(out)
    }

    fn entry_id_at_cursor(&mut self) -> String {
        let idx = *self.cursor.get(&self.current).unwrap_or(&0);
        if idx < 0 {
            return String::new();
        }
        let idx = idx as usize;
        match self.current {
            ViewId::Findings => {
                let f = self.findings();
                if idx < f.len() {
                    return f[idx].rule_id.clone();
                }
            }
            ViewId::Plan => {
                self.ensure_plan();
                if idx < self.plan.len() {
                    return self.plan[idx].rule.id.clone();
                }
            }
            ViewId::Rules => {
                if idx < self.rules.len() {
                    return self.rules[idx].id.clone();
                }
            }
            ViewId::History => {
                self.ensure_history();
                if idx < self.txns.len() {
                    return self.txns[idx].id.clone();
                }
            }
            _ => {}
        }
        String::new()
    }

    fn rule_name(&self, id: &str) -> String {
        if let Some(r) = self.rule_by_id.get(id) {
            if !r.name.is_empty() {
                return r.name.clone();
            }
        }
        String::new()
    }
}

fn sort_findings(rs: Vec<CheckResult>) -> Vec<CheckResult> {
    fn rank(s: &str) -> i32 {
        match s {
            SEV_CRITICAL => 0,
            SEV_HIGH => 1,
            SEV_MEDIUM => 2,
            SEV_LOW => 3,
            _ => 4,
        }
    }
    let mut sorted = rs;
    sorted.sort_by(|a, b| {
        let ra = rank(&a.severity);
        let rb = rank(&b.severity);
        if ra != rb {
            ra.cmp(&rb)
        } else {
            a.rule_id.cmp(&b.rule_id)
        }
    });
    sorted
}
