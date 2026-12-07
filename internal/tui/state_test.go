package tui

import (
	"testing"

	"github.com/cnaax/cnaax/internal/model"
)

func newTestTui(h int) *tui {
	tw := &tui{
		w:        100,
		h:        h,
		cursor:   map[viewId]int{},
		top:      map[viewId]int{},
		expanded: map[string]bool{},
	}
	tw.rules = make([]model.Rule, 20)
	for i := range tw.rules {
		tw.rules[i] = model.Rule{ID: "R", Name: "name"}
	}
	tw.rulesOK = true

	tw.report = model.AuditReport{Results: []model.CheckResult{
		{RuleID: "A", Status: model.StatusFail, Severity: model.SeverityHigh},
		{RuleID: "B", Status: model.StatusPass, Severity: model.SeverityLow},
		{RuleID: "C", Status: model.StatusWarn, Severity: model.SeverityMedium},
	}}
	tw.reportOK = true
	tw.current = viewRules
	return tw
}

func TestEntryCounts(t *testing.T) {
	tw := newTestTui(24)
	if got := tw.entryCount(viewRules); got != 20 {
		t.Errorf("entryCount(rules) = %d", got)
	}
	if got := tw.entryCount(viewFindings); got != 2 {
		t.Errorf("entryCount(findings) = %d", got)
	}
}

func TestClampCursor(t *testing.T) {
	tw := newTestTui(24)
	tw.current = viewRules

	tw.setCursor(100)
	if tw.cursor[viewRules] != 19 {
		t.Errorf("cursor above max = %d", tw.cursor[viewRules])
	}
	tw.setCursor(-5)
	if tw.cursor[viewRules] != 0 {
		t.Errorf("cursor below zero = %d", tw.cursor[viewRules])
	}
}

func TestEnsureVisibleTracksSelection(t *testing.T) {
	tw := newTestTui(16)
	tw.current = viewRules

	visible := tw.visibleEntries(viewRules)

	tw.setCursor(visible + 3)
	// The selection lands at the bottom of the window: top = cursor -
	// visible + 1.
	wantTop := visible + 3 - visible + 1
	if top := tw.top[viewRules]; top != wantTop {
		t.Errorf("top = %d, want %d", top, wantTop)
	}

	tw.setCursor(0)
	if top := tw.top[viewRules]; top != 0 {
		t.Errorf("top after rewind = %d", top)
	}
}

func TestFindingsOrderingAndFiltering(t *testing.T) {
	tw := newTestTui(24)
	tw.current = viewFindings

	found := tw.findings()
	if len(found) != 2 {
		t.Fatalf("findings = %d", len(found))
	}
	if found[0].RuleID != "A" || found[1].RuleID != "C" {
		t.Errorf("order = %s, %s", found[0].RuleID, found[1].RuleID)
	}
}
