package policy

import (
	"os"
	"path/filepath"
	"testing"

	"github.com/cnaax/cnaax/internal/model"
)

func TestResolveRules(t *testing.T) {
	dir := t.TempDir()

	basic := `
name: basic
rules:
  - CNAAX-TEST-001
`

	standard := `
name: standard
inherits:
  - basic
rules:
  - CNAAX-TEST-002
`

	if err := os.WriteFile(filepath.Join(dir, "basic.yaml"), []byte(basic), 0600); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "standard.yaml"), []byte(standard), 0600); err != nil {
		t.Fatal(err)
	}

	profiles, err := LoadDir(dir)
	if err != nil {
		t.Fatalf("LoadDir failed: %v", err)
	}

	ruleIDs := map[string]bool{
		"CNAAX-TEST-001": true,
		"CNAAX-TEST-002": true,
	}

	resolved, err := ResolveRules(profiles["standard"], profiles, ruleIDs)
	if err != nil {
		t.Fatalf("ResolveRules failed: %v", err)
	}

	if len(resolved) != 2 {
		t.Fatalf("expected 2 rules, got %d", len(resolved))
	}
}

func TestRejectUnknownRule(t *testing.T) {
	profiles := map[string]model.Profile{
		"bad": {
			Name:  "bad",
			Rules: []string{"CNAAX-MISSING"},
		},
	}

	_, err := ResolveRules(profiles["bad"], profiles, map[string]bool{})
	if err == nil {
		t.Fatal("expected error for unknown rule")
	}
}
