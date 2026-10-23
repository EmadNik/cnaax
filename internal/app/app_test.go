package app

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/cnaax/cnaax/internal/engine"
	"github.com/cnaax/cnaax/internal/fsutil"
	"github.com/cnaax/cnaax/internal/run"
)

func testApp(t *testing.T) *App {
	t.Helper()
	return &App{
		engine: engine.New(fsutil.OSFS{}, run.NewFakeRunner(), t.TempDir()),
	}
}

func TestAcquireLockAudit(t *testing.T) {
	a := testApp(t)

	path, err := a.acquireLock()
	if err != nil {
		t.Fatalf("acquireLock failed: %v", err)
	}
	defer releaseLock(path)

	if _, err := os.Stat(path); err != nil {
		t.Fatalf("expected lock file to exist: %v", err)
	}

	if _, err := a.acquireLock(); err == nil {
		t.Fatal("expected second acquireLock attempt to fail while lock is held")
	}
}

func TestAcquireLockStaleRecovery(t *testing.T) {
	a := testApp(t)

	lockPath := filepath.Join(a.engine.StateDir, "cnaax.lock")

	// A lock from a long-dead process (idle PID above the pid_max limit on
	// Linux) must be detected as stale and recovered.
	if err := os.WriteFile(lockPath, []byte("999999999\n"), 0600); err != nil {
		t.Fatalf("write stale lock: %v", err)
	}

	path, err := a.acquireLock()
	if err != nil {
		t.Fatalf("acquireLock should recover stale lock, got error: %v", err)
	}
	defer releaseLock(path)

	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatalf("read lock: %v", err)
	}
	if !strings.Contains(string(data), fmt.Sprint(os.Getpid())) {
		t.Fatalf("expected lock file to contain current PID, got %q", string(data))
	}
}

func TestValidTransactionID(t *testing.T) {
	cases := []struct {
		id   string
		want bool
	}{
		{"20261023T120000Z-1234-ab12cd", true},
		{"CNAAX-1", true},
		{"", false},
		{"..", false},
		{"../etc", false},
		{"../../etc/shadow", false},
		{"a/b", false},
		{"a../b", false},
		{"a b", false},
		{"a\nb", false},
		{"a;b", false},
	}

	for _, c := range cases {
		if got := validTransactionID(c.id); got != c.want {
			t.Errorf("validTransactionID(%q) = %t, want %t", c.id, got, c.want)
		}
	}
}

func TestRequireValidRole(t *testing.T) {
	a := testApp(t)

	a.cfg.Role = "generic-server"
	if err := a.requireValidRole(); err != nil {
		t.Fatalf("valid role rejected: %v", err)
	}

	a.cfg.Role = "Web-Server"
	if err := a.requireValidRole(); err != nil {
		t.Fatalf("case-insensitive role rejected: %v", err)
	}

	a.cfg.Role = "webserver"
	if err := a.requireValidRole(); err == nil {
		t.Fatal("expected error for unknown role")
	} else if !strings.Contains(err.Error(), "webserver") {
		t.Fatalf("expected error to mention the offending role, got %v", err)
	}

	a.cfg.Role = ""
	if err := a.requireValidRole(); err != nil {
		t.Fatalf("empty role should fall back to the default, got %v", err)
	}
}
