package tui

import (
	"fmt"
	"os"
	"os/signal"
	"sort"
	"syscall"
	"time"

	"github.com/cnaax/cnaax/internal/app"
	"github.com/cnaax/cnaax/internal/model"
	"github.com/cnaax/cnaax/internal/version"
)

// viewId identifies a TUI screen.
type viewId int

const (
	viewDashboard viewId = iota
	viewFindings
	viewPlan
	viewRules
	viewHistory
	viewCount
)

// viewTitles are used in the header, sidebar and status bar.
var viewTitles = map[viewId]string{
	viewDashboard: "Dashboard",
	viewFindings:  "Findings",
	viewPlan:      "Plan",
	viewRules:     "Rules",
	viewHistory:   "History",
}

// viewIcons are the glyphs shown in the sidebar.
var viewIcons = map[viewId]string{
	viewDashboard: "◈",
	viewFindings:  "✖",
	viewPlan:      "➜",
	viewRules:     "▤",
	viewHistory:   "◷",
}

// viewKeys are the single-letter shortcuts to each view.
var viewKeys = map[viewId]Key{
	viewDashboard: KeyViewDashboard,
	viewFindings:  KeyViewFindings,
	viewPlan:      KeyViewPlan,
	viewRules:     KeyViewRules,
	viewHistory:   KeyViewHistory,
}

// findingsFilter narrows the findings list.
type findingsFilter int

const (
	filterAll findingsFilter = iota
	filterFail
	filterWarn
	filterError
	filterNotApplicable
	filterUnsupported
	filterCount
)

func (f findingsFilter) String() string {
	switch f {
	case filterFail:
		return "FAIL"
	case filterWarn:
		return "WARN"
	case filterError:
		return "ERROR"
	case filterNotApplicable:
		return "N/A"
	case filterUnsupported:
		return "UNSUPPORTED"
	default:
		return "ALL"
	}
}

func (f findingsFilter) match(s model.Status) bool {
	switch f {
	case filterFail:
		return s == model.StatusFail
	case filterWarn:
		return s == model.StatusWarn
	case filterError:
		return s == model.StatusError
	case filterNotApplicable:
		return s == model.StatusNotApplicable
	case filterUnsupported:
		return s == model.StatusUnsupported
	}
	return true
}

// tui holds the interactive state.
type tui struct {
	term    *Terminal
	a       *app.App
	cfg     app.Config
	keys    chan Key
	w       int
	h       int
	current viewId

	report      model.AuditReport
	reportOK    bool
	reportError error

	plan    []model.PlanItem
	planOK  bool
	planErr error

	txns    []model.Transaction
	txnsOK  bool
	txnsErr error

	rules    []model.Rule
	rulesOK  bool
	rulesErr error

	ruleByID     map[string]model.Rule
	statusByRule map[string]model.Status

	cursor   map[viewId]int
	top      map[viewId]int
	expanded map[string]bool
	filter   findingsFilter

	help      bool
	quit      bool
	ready     bool
	loading   bool
	spinner   int
	startedAt time.Time

	quitArmedUntil time.Time
	msg            string
	msgUntil       time.Time
	lastClock      string
}

const (
	sidebarWidth   = 30
	wideThreshold  = 104
	tallThreshold  = 24
	toastDuration  = 3 * time.Second
	quitGrace      = 2 * time.Second
	splashTickRate = 80 * time.Millisecond
)

// Run starts the interactive TUI. It returns nil on clean exit and an error
// when the TUI cannot run at all.
func Run(cfg app.Config) error {
	application, err := app.New(cfg)
	if err != nil {
		return err
	}

	t := &tui{
		a:            application,
		cfg:          cfg,
		cursor:       map[viewId]int{},
		top:          map[viewId]int{},
		expanded:     map[string]bool{},
		ruleByID:     map[string]model.Rule{},
		statusByRule: map[string]model.Status{},
		keys:         make(chan Key, 32),
		startedAt:    time.Now(),
	}

	term, err := openTerminal()
	if err != nil {
		return err
	}
	t.term = term
	t.w, t.h = t.size()

	// Never leave the terminal broken, even on panic or signal.
	defer t.teardown()

	if err := t.term.raw(); err != nil {
		return fmt.Errorf("cannot switch terminal to raw mode: %w", err)
	}

	t.enterAlt()
	t.hideCursor()

	// Animated splash while the first audit is computed.
	t.loading = true
	t.paint()
	stopSpin, spinDone := t.startSpinner()
	loadErr := t.loadDashboard()
	t.loadRules()
	close(stopSpin)
	<-spinDone
	t.loading = false
	t.ready = true
	if loadErr != nil {
		// Data failures surface inside the views; the TUI stays usable.
		_ = loadErr
	}
	t.paint()

	go readKeys(t.term.in, t.keys)

	winch := make(chan os.Signal, 1)
	signal.Notify(winch, syscall.SIGWINCH)

	sigExit := make(chan os.Signal, 1)
	signal.Notify(sigExit, syscall.SIGINT, syscall.SIGTERM, syscall.SIGHUP)

	ticker := time.NewTicker(time.Second)
	defer ticker.Stop()

	for {
		select {
		case k, ok := <-t.keys:
			if !ok {
				return nil
			}
			t.handleKey(k)
			if t.quit {
				return nil
			}
			t.paint()

		case <-winch:
			t.w, t.h = t.size()
			t.clampCursor()
			t.paint()

		case now := <-ticker.C:
			clock := now.Format("15:04")
			needsPaint := clock != t.lastClock
			if t.toastExpired(now) || t.quitExpired(now) {
				needsPaint = true
			}
			if needsPaint {
				t.paint()
			}

		case s := <-sigExit:
			t.teardown()
			switch s {
			case syscall.SIGINT:
				os.Exit(130)
			default:
				os.Exit(143)
			}
		}
	}
}

// startSpinner animates the splash screen until stop is closed. It is only
// used before the event loop starts, so it paints while the audit runs.
func (t *tui) startSpinner() (chan struct{}, chan struct{}) {
	stop := make(chan struct{})
	done := make(chan struct{})

	go func() {
		defer close(done)
		ticker := time.NewTicker(splashTickRate)
		defer ticker.Stop()
		for {
			select {
			case <-ticker.C:
				t.spinner++
				t.paint()
			case <-stop:
				return
			}
		}
	}()

	return stop, done
}

// size queries the current terminal dimensions, with sane fallbacks.
func (t *tui) size() (int, int) {
	wh, err := t.term.size()
	if err != nil || wh.W <= 0 || wh.H <= 0 {
		return 80, 24
	}
	return wh.W, wh.H
}

// enterAlt switches to the alternate screen buffer.
func (t *tui) enterAlt() {
	t.term.write("\x1b[?1049h\x1b[2J\x1b[H")
}

// hideCursor hides the text cursor during rendering.
func (t *tui) hideCursor() {
	t.term.write("\x1b[?25l")
}

// teardown restores the terminal to its original mode and screen.
func (t *tui) teardown() {
	if t.term == nil {
		return
	}
	if t.loading {
		t.loading = false
	}
	t.term.write("\x1b[0m\x1b[?25h\x1b[?1049l")
	t.term.restore()
	t.term = nil
}

// loadDashboard computes the audit report powering the dashboard.
func (t *tui) loadDashboard() error {
	report, err := t.a.ComputeAudit()
	t.report = report
	t.reportError = err
	t.reportOK = err == nil

	t.statusByRule = map[string]model.Status{}
	if t.reportOK {
		for _, r := range report.Results {
			t.statusByRule[r.RuleID] = r.Status
		}
	}
	return err
}

// loadRules fills the rules catalog used by the rules view.
func (t *tui) loadRules() {
	rules, err := t.a.LoadRules()
	t.rules = rules
	t.rulesErr = err
	t.rulesOK = err == nil

	t.ruleByID = map[string]model.Rule{}
	for _, r := range rules {
		t.ruleByID[r.ID] = r
	}

	sort.SliceStable(t.rules, func(i, j int) bool {
		return t.rules[i].ID < t.rules[j].ID
	})
}

// ensurePlan computes the plan lazily on first use.
func (t *tui) ensurePlan() {
	if t.planOK {
		return
	}
	items, _, err := t.a.ComputePlan()
	t.plan = items
	t.planErr = err
	t.planOK = true
}

// ensureHistory loads transactions lazily on first use.
func (t *tui) ensureHistory() {
	if t.txnsOK {
		return
	}
	txns, err := t.a.ComputeHistory()
	t.txns = txns
	t.txnsErr = err
	t.txnsOK = true
}

// handleKey processes a key into state transitions.
func (t *tui) handleKey(k Key) {
	// Any interaction dismisses the transient toast.
	t.clearToast()

	// Ctrl-C exits immediately, even from the help overlay.
	if k == KeyInterrupt {
		t.quit = true
		return
	}

	if t.help {
		switch k {
		case KeyQuit, KeyEscape, KeyHelp, KeyEnter, KeySpace, KeyNone, KeyOther:
			t.help = false
		}
		return
	}

	switch k {
	case KeyQuit, KeyEscape:
		t.requestQuit()
		return
	case KeyHelp:
		t.help = true
	case KeyViewDashboard:
		t.show(viewDashboard)
	case KeyViewFindings:
		t.show(viewFindings)
	case KeyViewPlan:
		t.ensurePlan()
		t.show(viewPlan)
	case KeyViewRules:
		t.show(viewRules)
	case KeyViewHistory:
		t.ensureHistory()
		t.show(viewHistory)
	case KeyTab, KeyRight:
		t.show((t.current + 1) % viewCount)
	case KeyLeft:
		t.show((t.current - 1 + viewCount) % viewCount)
	case KeyEnter, KeySpace:
		t.toggleExpandedAtCursor()
	case KeyUp:
		t.move(-1)
	case KeyDown:
		t.move(1)
	case KeyPageUp:
		t.move(-t.pageSize())
	case KeyPageDown:
		t.move(t.pageSize())
	case KeyHome:
		t.setCursor(0)
	case KeyEnd:
		t.setCursor(t.maxCursor())
	case KeyFilter:
		t.cycleFilter()
	case KeyRefresh:
		t.reloadAll()
	case KeyOther, KeyNone:
		// unhandled
	}
}

// requestQuit implements the two-press quit guard.
func (t *tui) requestQuit() {
	now := time.Now()
	if now.Before(t.quitArmedUntil) {
		t.quit = true
		return
	}
	t.quitArmedUntil = now.Add(quitGrace)
	t.setToast("press q again to quit", quitGrace)
}

// show switches the active view and clears transient messages.
func (t *tui) show(v viewId) {
	t.current = v
	t.clearToast()
	t.clampCursor()
}

// pageSize returns how many entries PgUp/PgDn move by.
func (t *tui) pageSize() int {
	n := t.visibleEntries(t.current) - 1
	if n < 1 {
		return 1
	}
	return n
}

func (t *tui) maxCursor() int { return t.entryCount(t.current) - 1 }

func (t *tui) setCursor(n int) {
	t.cursor[t.current] = n
	t.clampCursor()
	t.ensureVisible(t.current)
}

func (t *tui) move(delta int) {
	t.setCursor(t.cursor[t.current] + delta)
}

// clampCursor keeps the selection inside the entry list.
func (t *tui) clampCursor() {
	max := t.maxCursor()
	if max < 0 {
		max = 0
	}
	cur := t.cursor[t.current]
	if cur < 0 {
		cur = 0
	}
	if cur > max {
		cur = max
	}
	t.cursor[t.current] = cur
	t.ensureVisible(t.current)
}

// visibleEntries returns how many entries fit in the body at once.
func (t *tui) visibleEntries(v viewId) int {
	n := t.panelInnerHeight()
	if n < 1 {
		n = 1
	}
	return n
}

// ensureVisible keeps the selected entry inside the rendered window.
func (t *tui) ensureVisible(v viewId) {
	view := t.visibleEntries(v)
	top := t.top[v]

	if top < 0 {
		top = 0
	}
	if t.cursor[v] < top {
		top = t.cursor[v]
	}
	if t.cursor[v] >= top+view {
		top = t.cursor[v] - view + 1
	}

	count := t.entryCount(v)
	maxTop := count - view
	if maxTop < 0 {
		maxTop = 0
	}
	if top > maxTop {
		top = maxTop
	}
	t.top[v] = top
}

// toggleExpandedAtCursor flips detail expansion for the selected entry.
func (t *tui) toggleExpandedAtCursor() {
	id := t.entryIDAtCursor()
	if id == "" {
		return
	}
	key := t.expandKey(t.current, id)
	t.expanded[key] = !t.expanded[key]
}

// expandKey scopes expansion state to a view so that expanding a rule in one
// screen does not unfold the same rule in another.
func (t *tui) expandKey(v viewId, id string) string {
	if id == "" {
		return ""
	}
	return fmt.Sprintf("%d:%s", v, id)
}

// cycleFilter advances the findings filter and rewinds the list.
func (t *tui) cycleFilter() {
	if t.current != viewFindings {
		return
	}
	t.filter = (t.filter + 1) % filterCount
	t.cursor[viewFindings] = 0
	t.top[viewFindings] = 0
	t.setToast("filter: "+t.filter.String(), toastDuration)
}

// reloadAll recomputes every cached artifact.
func (t *tui) reloadAll() {
	t.setToast("refreshing…", toastDuration)
	t.paint()

	t.planOK = false
	t.txnsOK = false
	t.rulesOK = false
	_ = t.loadDashboard()
	t.loadRules()

	if t.current == viewPlan {
		t.ensurePlan()
	}
	if t.current == viewHistory {
		t.ensureHistory()
	}

	t.clampCursor()
	t.setToast("✓ refreshed", toastDuration)
}

// setToast shows a transient footer message.
func (t *tui) setToast(msg string, d time.Duration) {
	t.msg = msg
	if d <= 0 {
		t.msgUntil = time.Time{}
		return
	}
	t.msgUntil = time.Now().Add(d)
}

func (t *tui) clearToast() {
	t.msg = ""
	t.msgUntil = time.Time{}
}

func (t *tui) toastExpired(now time.Time) bool {
	if t.msg == "" {
		return false
	}
	if t.msgUntil.IsZero() || now.After(t.msgUntil) {
		t.msg = ""
		return true
	}
	return false
}

func (t *tui) quitExpired(now time.Time) bool {
	if t.quitArmedUntil.IsZero() {
		return false
	}
	if now.After(t.quitArmedUntil) {
		t.quitArmedUntil = time.Time{}
		return true
	}
	return false
}

// bodyLines renders the body rows for the active view.
func (t *tui) bodyLines(v viewId) []string {
	switch v {
	case viewDashboard:
		return t.dashboardLines()
	case viewFindings:
		return t.findingsLines()
	case viewPlan:
		return t.planLines()
	case viewRules:
		return t.rulesLines()
	case viewHistory:
		return t.historyLines()
	}
	return nil
}

// entryCount returns the number of selectable entries in a view.
func (t *tui) entryCount(v viewId) int {
	switch v {
	case viewFindings:
		return len(t.findings())
	case viewPlan:
		t.ensurePlan()
		return len(t.plan)
	case viewRules:
		return len(t.rules)
	case viewHistory:
		t.ensureHistory()
		return len(t.txns)
	}
	return 1
}

// findings returns non-passing results sorted by severity, honoring the
// active filter.
func (t *tui) findings() []model.CheckResult {
	if !t.reportOK {
		return nil
	}

	var out []model.CheckResult
	for _, r := range t.report.Results {
		if r.Status == model.StatusPass {
			continue
		}
		if !t.filter.match(r.Status) {
			continue
		}
		out = append(out, r)
	}

	return sortFindings(out)
}

// sortFindings orders results by severity rank then rule id.
func sortFindings(rs []model.CheckResult) []model.CheckResult {
	rank := func(s model.Severity) int {
		switch s {
		case model.SeverityCritical:
			return 0
		case model.SeverityHigh:
			return 1
		case model.SeverityMedium:
			return 2
		case model.SeverityLow:
			return 3
		default:
			return 4
		}
	}

	sorted := make([]model.CheckResult, len(rs))
	copy(sorted, rs)
	sort.SliceStable(sorted, func(i, j int) bool {
		a, b := sorted[i], sorted[j]
		if rank(a.Severity) != rank(b.Severity) {
			return rank(a.Severity) < rank(b.Severity)
		}
		return a.RuleID < b.RuleID
	})
	return sorted
}

// entryIDAtCursor returns the expansion key of the selected entry.
func (t *tui) entryIDAtCursor() string {
	idx := t.cursor[t.current]
	switch t.current {
	case viewFindings:
		f := t.findings()
		if idx < len(f) {
			return f[idx].RuleID
		}
	case viewPlan:
		t.ensurePlan()
		if idx < len(t.plan) {
			return t.plan[idx].Rule.ID
		}
	case viewRules:
		if idx < len(t.rules) {
			return t.rules[idx].ID
		}
	case viewHistory:
		t.ensureHistory()
		if idx < len(t.txns) {
			return t.txns[idx].ID
		}
	}
	return ""
}

// ruleName resolves a display name for a rule ID.
func (t *tui) ruleName(id string) string {
	if r, ok := t.ruleByID[id]; ok && r.Name != "" {
		return r.Name
	}
	return ""
}

// versionLabel exposes the app version for the header.
func versionLabel() string {
	return version.Human
}
