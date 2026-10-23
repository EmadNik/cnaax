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