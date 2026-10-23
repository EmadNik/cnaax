package rules

import (
	"os"
	"path/filepath"
	"testing"
)

func TestLoadRule(t *testing.T) {
	dir := t.TempDir()

	content := `
id: CNAAX-TEST-001
name: Test rule
description: Test rule description
category: test
severity: LOW
change_risk: LOW
check:
  handler: file.permission
  params:
    path: /etc/hostname
    mode: "0644"
`

	path := filepath.Join(dir, "test-rule.yaml")
	if err := os.WriteFile(path, []byte(content), 0600); err != nil {
		t.Fatalf("write fixture: %v", err)
	}

	rules, err := LoadDir(dir)
	if err != nil {
		t.Fatalf("LoadDir failed: %v", err)
	}

	if len(rules) != 1 {
		t.Fatalf("expected 1 rule, got %d", len(rules))
	}

	if rules[0].ID != "CNAAX-TEST-001" {
		t.Fatalf("unexpected rule ID: %s", rules[0].ID)
	}
}
