package tui

import (
	"bytes"
	"testing"
	"time"
)

// feedKeys drives readKeys with a synthetic key stream and returns the first
// n keys it produced.
func feedKeys(t *testing.T, input []byte, n int) []Key {
	t.Helper()

	reader := bytes.NewReader(input)
	ch := make(chan Key, 64)
	readKeys(reader, ch)

	keys := []Key{}
	deadline := time.After(2 * time.Second)
	for len(keys) < n {
		select {
		case k, ok := <-ch:
			if !ok {
				t.Fatalf("channel closed after %d keys, want %d", len(keys), n)
			}
			keys = append(keys, k)
		case <-deadline:
			t.Fatalf("timed out with %d keys", len(keys))
		}
	}
	return keys
}

func TestParseKeysBaseline(t *testing.T) {
	keys := feedKeys(t, []byte("qp"), 2)
	if keys[0] != KeyQuit || keys[1] != KeyViewPlan {
		t.Fatalf("keys = %v", keys)
	}
}

func TestParseArrowKeys(t *testing.T) {
	keys := feedKeys(t, []byte("\x1b[A\x1b[B\x1b[C\x1b[D"), 4)
	want := []Key{KeyUp, KeyDown, KeyRight, KeyLeft}
	for i, w := range want {
		if keys[i] != w {
			t.Errorf("key %d = %v, want %v", i, keys[i], w)
		}
	}
}

func TestParsePageKeys(t *testing.T) {
	keys := feedKeys(t, []byte("\x1b[5~\x1b[6~"), 2)
	if keys[0] != KeyPageUp || keys[1] != KeyPageDown {
		t.Errorf("keys = %v, want PgUp, PgDn", keys)
	}
}

func TestParseHomeEnd(t *testing.T) {
	keys := feedKeys(t, []byte("\x1b[H\x1b[F"), 2)
	if keys[0] != KeyHome || keys[1] != KeyEnd {
		t.Errorf("keys = %v", keys)
	}
}

func TestParseEnterTab(t *testing.T) {
	keys := feedKeys(t, []byte("\r\t"), 2)
	if keys[0] != KeyEnter || keys[1] != KeyTab {
		t.Errorf("keys = %v", keys)
	}
}

func TestParseLoneEscape(t *testing.T) {
	keys := feedKeys(t, []byte{27}, 1)
	if keys[0] != KeyEscape {
		t.Errorf("lone ESC = %v", keys[0])
	}
}

func TestViewShortcuts(t *testing.T) {
	input := "adpbt"
	keys := feedKeys(t, []byte(input), len(input))
	want := []Key{KeyViewDashboard, KeyViewFindings, KeyViewPlan, KeyViewRules, KeyViewHistory}
	for i, w := range want {
		if keys[i] != w {
			t.Errorf("key %d = %v, want %v", i, keys[i], w)
		}
	}
}

func TestKeyNamesForHelp(t *testing.T) {
	if keyName(KeyUp) != "↑" || keyName(KeyQuit) != "q" {
		t.Errorf("keyName missing entries")
	}
}
