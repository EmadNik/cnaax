// Package tui implements the CNAAX interactive terminal UI.
//
// It is dependency-free: raw terminal mode is set with termios ioctls and the
// interface is drawn with ANSI escape sequences, so it works over SSH and in
// any modern terminal without additional native libraries.
//
// The TUI always runs on the alternate screen buffer and restores the
// terminal state on exit, including on signals and panics.
package tui

import (
	"fmt"
	"os"
	"syscall"
	"unsafe"
)

// Terminal encapsulates raw-mode handling and framebuffer flushing.
type Terminal struct {
	in     *os.File
	out    *os.File
	orig   syscall.Termios
	rawOn  bool
	osaved bool
}

// openTerminal prepares /dev/tty (falling back to stdin/stdout) for drawing.
func openTerminal() (*Terminal, error) {
	tty, err := os.OpenFile("/dev/tty", os.O_RDWR, 0)
	if err == nil {
		return &Terminal{in: tty, out: tty}, nil
	}

	if !isCharDevice(os.Stdin) || !isCharDevice(os.Stdout) {
		return nil, fmt.Errorf("interactive TUI requires a terminal (no TTY detected)")
	}

	return &Terminal{in: os.Stdin, out: os.Stdout}, nil
}

func isCharDevice(f *os.File) bool {
	info, err := f.Stat()
	if err != nil {
		return false
	}
	return info.Mode()&os.ModeCharDevice != 0
}

// raw enables 8-bit no-echo raw mode. The previous termios is stored so a
// single restore() always returns the terminal to its original state.
func (t *Terminal) raw() error {
	saved, err := getTermios(t.inFD())
	if err != nil {
		return err
	}

	t.orig = *saved
	t.osaved = true

	cooked := t.orig
	cooked.Iflag &^= syscall.IGNBRK | syscall.BRKINT | syscall.PARMRK | syscall.ISTRIP |
		syscall.INLCR | syscall.IGNCR | syscall.ICRNL | syscall.IXON
	cooked.Oflag &^= syscall.OPOST
	cooked.Lflag &^= syscall.ECHO | syscall.ECHONL | syscall.ICANON | syscall.ISIG | syscall.IEXTEN
	cooked.Cflag &^= syscall.CSIZE | syscall.PARENB
	cooked.Cflag |= syscall.CS8
	cooked.Cc[syscall.VMIN] = 1
	cooked.Cc[syscall.VTIME] = 0

	if err := setTermios(t.inFD(), &cooked); err != nil {
		return err
	}

	t.rawOn = true
	return nil
}

// restore puts the terminal back into cooked mode.
func (t *Terminal) restore() {
	if !t.rawOn || !t.osaved {
		return
	}
	_ = setTermios(t.inFD(), &t.orig)
	t.rawOn = false
}

func (t *Terminal) inFD() int  { return int(t.in.Fd()) }
func (t *Terminal) outFD() int { return int(t.out.Fd()) }

func getTermios(fd int) (*syscall.Termios, error) {
	var tio syscall.Termios
	_, _, errno := syscall.Syscall6(syscall.SYS_IOCTL, uintptr(fd),
		uintptr(syscall.TCGETS), uintptr(unsafe.Pointer(&tio)), 0, 0, 0)
	if errno != 0 {
		return nil, errno
	}
	return &tio, nil
}

func setTermios(fd int, tio *syscall.Termios) error {
	_, _, errno := syscall.Syscall6(syscall.SYS_IOCTL, uintptr(fd),
		uintptr(syscall.TCSETS), uintptr(unsafe.Pointer(tio)), 0, 0, 0)
	if errno != 0 {
		return errno
	}
	return nil
}

type widthHeight struct {
	W int
	H int
}

// size returns the character-cell size of the output terminal.
func (t *Terminal) size() (widthHeight, error) {
	var ws struct {
		Row, Col, Xpixel, Ypixel uint16
	}

	_, _, errno := syscall.Syscall6(syscall.SYS_IOCTL, uintptr(t.outFD()),
		uintptr(syscall.TIOCGWINSZ), uintptr(unsafe.Pointer(&ws)), 0, 0, 0)
	if errno != 0 {
		return widthHeight{}, errno
	}

	return widthHeight{W: int(ws.Col), H: int(ws.Row)}, nil
}

// write queues bytes for the output buffer.
func (t *Terminal) write(s string) {
	fmt.Fprint(t.out, s)
}
