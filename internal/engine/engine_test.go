package engine

import (
	"context"
	"os"
	"path/filepath"
	"testing"

	"github.com/cnaax/cnaax/internal/fsutil"
	"github.com/cnaax/cnaax/internal/model"
	"github.com/cnaax/cnaax/internal/run"
)

func TestFilePermissionCheckAndRemediation(t *testing.T) {
	tmp := t.TempDir()
	target := filepath.Join(tmp, "file.txt")

	if err := os.WriteFile(target, []byte("test"), 0644); err != nil {
		t.Fatalf("write fixture: %v", err)
	}

	eng := New(fsutil.OSFS{}, run.NewFakeRunner(), tmp)

	rule := model.Rule{
		ID:         "CNAAX-TEST-FS-001",
		Name:       "Test file permission",
		Category:   "filesystem",
		Severity:   model.SeverityMedium,
		ChangeRisk: model.RiskLow,
		Check: model.Step{
			Handler: "file.permission",
			Params: map[string]interface{}{
				"path": target,
				"mode": "0600",
			},
		},
		Remediation: model.Step{
			Handler: "file.permission",
			Params: map[string]interface{}{
				"path": target,
				"mode": "0600",
			},
		},
	}

	snap := model.SystemSnapshot{}
	ctx := context.Background()

	cr := eng.Evaluate(ctx, rule, snap, "generic-server")
	if cr.Status != model.StatusFail {
		t.Fatalf("expected FAIL before remediation, got %s", cr.Status)
	}

	plan := eng.PlanRule(ctx, rule, snap, cr)
	if len(plan.Actions) != 1 {
		t.Fatalf("expected 1 planned action, got %d", len(plan.Actions))
	}

	tx, err := eng.ApplyPlan(ctx, ApplyOptions{
		Profile: "test",
		Role:    "generic-server",
	}, snap, []model.PlanItem{plan})
	if err != nil {
		t.Fatalf("ApplyPlan failed: %v", err)
	}

	if tx.Status != model.StatusCompleted {
		t.Fatalf("expected transaction COMPLETED, got %s", tx.Status)
	}

	if len(tx.Items) != 1 {
		t.Fatalf("expected 1 transaction item, got %d", len(tx.Items))
	}

	if tx.Items[0].Status != model.StatusPass {
		t.Fatalf("expected transaction item PASS, got %s: %s", tx.Items[0].Status, tx.Items[0].Error)
	}

	info, err := os.Stat(target)
	if err != nil {
		t.Fatalf("stat target: %v", err)
	}

	if info.Mode().Perm() != 0600 {
		t.Fatalf("expected mode 0600, got %04o", info.Mode().Perm())
	}
}

// TestRestrictiveModeNeverWidens guards against remediation loosening
// permissions that are already tighter than the rule expectation.
func TestRestrictiveModeNeverWidens(t *testing.T) {
	tmp := t.TempDir()
	target := filepath.Join(tmp, "shadow-like")

	// Simulate a system where the file is more restrictive than the rule
	// expects (mode 0000 versus the commonly accepted 0640).
	if err := os.WriteFile(target, []byte("root:x:0:0:root:/root:/bin/bash"), 0000); err != nil {
		t.Fatalf("write fixture: %v", err)
	}

	eng := New(fsutil.OSFS{}, run.NewFakeRunner(), tmp)

	rule := model.Rule{
		ID:         "CNAAX-TEST-FS-002",
		Name:       "Restrict shadow-like file",
		Category:   "filesystem",
		Severity:   model.SeverityHigh,
		ChangeRisk: model.RiskLow,
		Check: model.Step{
			Handler: "file.permission",
			Params: map[string]interface{}{
				"compare": "restrictive",
				"path":    target,
				"mode":    "0640",
			},
		},
		Remediation: model.Step{
			Handler: "file.permission",
			Params: map[string]interface{}{
				"path": target,
				"mode": "0640",
			},
		},
	}

	snap := model.SystemSnapshot{}
	ctx := context.Background()

	cr := eng.Evaluate(ctx, rule, snap, "generic-server")
	if cr.Status != model.StatusPass {
		t.Fatalf("expected PASS for a file more restrictive than the rule (0000), got %s (%s)", cr.Status, cr.Details)
	}

	// A file with extra group/other bits must FAIL and be restricted to the
	// advertised mode without gaining permissions it did not have.
	if err := os.Chmod(target, 0666); err != nil {
		t.Fatalf("chmod fixture: %v", err)
	}

	cr = eng.Evaluate(ctx, rule, snap, "generic-server")
	if cr.Status != model.StatusFail {
		t.Fatalf("expected FAIL for 0666 against restrictive 0640, got %s", cr.Status)
	}

	plan := eng.PlanRule(ctx, rule, snap, cr)
	if len(plan.Actions) != 1 {
		t.Fatalf("expected 1 planned action, got %d", len(plan.Actions))
	}
	if !plan.Actions[0].Restrict {
		t.Fatal("expected restrictive action")
	}

	tx, err := eng.ApplyPlan(ctx, ApplyOptions{Profile: "test", Role: "generic-server"}, snap, []model.PlanItem{plan})
	if err != nil {
		t.Fatalf("ApplyPlan failed: %v", err)
	}
	if tx.Status != model.StatusCompleted {
		t.Fatalf("expected transaction COMPLETED, got %s", tx.Status)
	}
	if tx.Items[0].Status != model.StatusPass {
		t.Fatalf("expected item PASS, got %s: %s", tx.Items[0].Status, tx.Items[0].Error)
	}

	info, err := os.Stat(target)
	if err != nil {
		t.Fatalf("stat target: %v", err)
	}
	if info.Mode().Perm() != 0640 {
		t.Fatalf("expected 0666 restricted to 0640, got %04o", info.Mode().Perm())
	}
}

// TestRollbackRemovesCreatedFiles verifies that rollback removes files that
// were created by a transaction (for example an SSH drop-in) instead of
// leaving CNAAX configuration behind.
func TestRollbackRemovesCreatedFiles(t *testing.T) {
	tmp := t.TempDir()
	target := filepath.Join(tmp, "99-cnaax-test.conf")

	eng := New(fsutil.OSFS{}, run.NewFakeRunner(), tmp)

	rule := model.Rule{
		ID:         "CNAAX-TEST-TX-001",
		Name:       "Write managed file",
		Category:   "test",
		Severity:   model.SeverityMedium,
		ChangeRisk: model.RiskLow,
		Check: model.Step{
			Handler: "file.permission",
			Params: map[string]interface{}{
				"path": filepath.Join(tmp, "always-pass.txt"),
			},
		},
	}

	if err := os.WriteFile(rule.Check.Params["path"].(string), []byte("x"), 0644); err != nil {
		t.Fatalf("write fixture: %v", err)
	}

	item := model.PlanItem{
		Rule: rule,
		Check: model.CheckResult{
			RuleID: rule.ID,
			Status: model.StatusFail,
		},
		Actions: []model.PlanAction{
			{
				Type:    "file_write",
				Path:    target,
				Content: "# Managed by CNAAX\ntest = 1\n",
				Mode:    "0644",
				UID:     -1,
				GID:     -1,
			},
		},
	}

	ctx := context.Background()

	tx, err := eng.ApplyPlan(ctx, ApplyOptions{Profile: "test", Role: "generic-server"}, model.SystemSnapshot{}, []model.PlanItem{item})
	if err != nil {
		t.Fatalf("ApplyPlan failed: %v", err)
	}

	if _, err := os.Stat(target); err != nil {
		t.Fatalf("expected created file to exist after apply: %v", err)
	}

	rolled, err := eng.Rollback(ctx, tx.ID)
	if err != nil {
		t.Fatalf("Rollback failed: %v", err)
	}
	if rolled.Status != model.StatusRollbackCompleted {
		t.Fatalf("expected ROLLBACK_COMPLETED, got %s", rolled.Status)
	}

	if _, err := os.Stat(target); !os.IsNotExist(err) {
		t.Fatalf("expected created file to be removed by rollback, got err=%v", err)
	}
}

func TestValidRole(t *testing.T) {
	cases := []struct {
		role string
		want bool
	}{
		{"generic-server", true},
		{"web-server", true},
		{"database-server", true},
		{"reverse-proxy", true},
		{"bastion", true},
		{"container-host", true},
		{"vpn-server", true},
		{"", false},
		{"webserver", false},
		{"prod-bastion", false},
		{"../../etc", false},
	}

	for _, c := range cases {
		if got := model.ValidRole(c.role); got != c.want {
			t.Errorf("ValidRole(%q) = %t, want %t", c.role, got, c.want)
		}
	}
}
