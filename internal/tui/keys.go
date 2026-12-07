package tui

import (
	"bufio"
	"io"
)

// Key represents a parsed key press.
type Key int

// Keys recognized by the TUI.
const (
	KeyNone Key = iota
	KeyUp
	KeyDown
	KeyLeft
	KeyRight
	KeyHome
	KeyEnd
	KeyPageUp
	KeyPageDown
	KeyTab
	KeyEnter
	KeySpace
	KeyEscape
	KeyInterrupt // Ctrl-C
	KeyQuit      // q
	KeyBack      // b
	KeyRefresh   // r
	KeyHelp      // ?
	KeyFilter    // f
	KeyViewDashboard
	KeyViewFindings
	KeyViewPlan
	KeyViewRules
	KeyViewHistory
	KeyOther
)

// keyNames maps printable keys for the help screen.
func keyName(k Key) string {
	switch k {
	case KeyUp:
		return "↑"
	case KeyDown:
		return "↓"
	case KeyLeft:
		return "←"
	case KeyRight:
		return "→"
	case KeyHome:
		return "Home"
	case KeyEnd:
		return "End"
	case KeyPageUp:
		return "PgUp"
	case KeyPageDown:
		return "PgDn"
	case KeyTab:
		return "Tab"
	case KeyEnter:
		return "Enter"
	case KeySpace:
		return "Space"
	case KeyEscape:
		return "Esc"
	case KeyInterrupt:
		return "Ctrl-C"
	case KeyQuit:
		return "q"
	case KeyRefresh:
		return "r"
	case KeyHelp:
		return "?"
	case KeyFilter:
		return "f"
	}
	return ""
}

// readKeys streams decoded escape sequences and shortcut keys.
func readKeys(r io.Reader, ch chan<- Key) *bufio.Reader {
	reader := bufio.NewReader(r)
	go func() {
		for {
			b, err := reader.ReadByte()
			if err != nil {
				close(ch)
				return
			}

			switch b {
			case 3: // Ctrl-C (raw mode disables ISIG)
				ch <- KeyInterrupt
			case 'q':
				ch <- KeyQuit
			case 'r':
				ch <- KeyRefresh
			case '?':
				ch <- KeyHelp
			case 'f':
				ch <- KeyFilter
			case 'G':
				ch <- KeyEnd
			case 'g':
				ch <- KeyHome
			case ' ':
				ch <- KeySpace
			case '\r', '\n':
				ch <- KeyEnter
			case '\t':
				ch <- KeyTab
			case 27: // ESC
				key, ok := parseEscape(reader)
				if !ok {
					ch <- KeyEscape
					continue
				}
				if key != KeyNone {
					ch <- key
				}
			default:
				// plain printable keys switch views
				switch b {
				case 'a', 'd', 'p', 'b', 't', 'h':
					ch <- viewKey(rune(b))
				case 'j':
					ch <- KeyDown
				case 'k':
					ch <- KeyUp
				default:
					// ignore other bytes silently
					ch <- KeyNone
				}
			}
		}
	}()
	return reader
}

// parseEscape disambiguates lone ESC from CSI sequences and reads the
// remainder of the sequence from the same buffered stream.
func parseEscape(reader *bufio.Reader) (Key, bool) {
	n, err := reader.ReadByte()
	if err != nil {
		return KeyOther, false
	}
	if n != '[' {
		// Not a CSI sequence: push the byte back so a lone ESC does not
		// swallow the next key press.
		_ = reader.UnreadByte()
		return KeyOther, false
	}

	var params []byte
	for {
		b, err := reader.ReadByte()
		if err != nil {
			return KeyOther, false
		}
		if (b >= '0' && b <= '9') || b == ';' {
			params = append(params, b)
			continue
		}

		switch b {
		case 'A':
			return KeyUp, true
		case 'B':
			return KeyDown, true
		case 'C':
			return KeyRight, true
		case 'D':
			return KeyLeft, true
		case 'H':
			return KeyHome, true
		case 'F':
			return KeyEnd, true
		case 'Z':
			// Shift-Tab travels as CSI Z and moves to the previous view.
			return KeyLeft, true
		case '~':
			switch string(params) {
			case "1", "7":
				return KeyHome, true
			case "4", "8":
				return KeyEnd, true
			case "5":
				return KeyPageUp, true
			case "6":
				return KeyPageDown, true
			}
			return KeyOther, true
		default:
			return KeyOther, true
		}
	}
}

// viewKey links single-letter shortcuts to views.
func viewKey(r rune) Key {
	switch r {
	case 'a':
		return KeyViewDashboard
	case 'd':
		return KeyViewFindings
	case 'p':
		return KeyViewPlan
	case 'b':
		return KeyViewRules
	case 't', 'h':
		return KeyViewHistory
	}
	return KeyOther
}
