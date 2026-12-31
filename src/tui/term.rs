use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::io::{AsRawFd, FromRawFd, RawFd};

/// Terminal encapsulates raw-mode handling and framebuffer flushing.
pub struct Terminal {
    pub in_file: File,
    out_file: File,
    orig: libc::termios,
    raw_on: bool,
    osaved: bool,
}

unsafe impl Send for Terminal {}

fn is_char_device_fd(fd: RawFd) -> bool {
    unsafe {
        let mut st: libc::stat = std::mem::zeroed();
        if libc::fstat(fd, &mut st) != 0 {
            return false;
        }
        (st.st_mode & libc::S_IFMT) == libc::S_IFCHR
    }
}

/// openTerminal prepares /dev/tty (falling back to stdin/stdout) for drawing.
pub fn open_terminal() -> Result<Terminal, String> {
    if let Ok(tty) = OpenOptions::new().read(true).write(true).open("/dev/tty") {
        let out = tty.try_clone().map_err(|e| e.to_string())?;
        let orig: libc::termios = unsafe { std::mem::zeroed() };
        return Ok(Terminal {
            in_file: tty,
            out_file: out,
            orig,
            raw_on: false,
            osaved: false,
        });
    }

    if !is_char_device_fd(0) || !is_char_device_fd(1) {
        return Err("interactive TUI requires a terminal (no TTY detected)".into());
    }

    let in_file = unsafe { File::from_raw_fd(libc::dup(0)) };
    let out_file = unsafe { File::from_raw_fd(libc::dup(1)) };
    let orig: libc::termios = unsafe { std::mem::zeroed() };
    Ok(Terminal {
        in_file,
        out_file,
        orig,
        raw_on: false,
        osaved: false,
    })
}

impl Terminal {
    /// raw enables 8-bit no-echo raw mode.
    pub fn raw(&mut self) -> Result<(), String> {
        let saved = get_termios(self.in_file.as_raw_fd())?;
        self.orig = saved;
        self.osaved = true;

        let mut cooked = self.orig;
        cooked.c_iflag &= !(libc::IGNBRK
            | libc::BRKINT
            | libc::PARMRK
            | libc::ISTRIP
            | libc::INLCR
            | libc::IGNCR
            | libc::ICRNL
            | libc::IXON);
        cooked.c_oflag &= !libc::OPOST;
        cooked.c_lflag &= !(libc::ECHO
            | libc::ECHONL
            | libc::ICANON
            | libc::ISIG
            | libc::IEXTEN);
        cooked.c_cflag &= !(libc::CSIZE | libc::PARENB);
        cooked.c_cflag |= libc::CS8;
        cooked.c_cc[libc::VMIN as usize] = 1;
        cooked.c_cc[libc::VTIME as usize] = 0;

        set_termios(self.in_file.as_raw_fd(), &cooked)?;
        self.raw_on = true;
        Ok(())
    }

    /// restore puts the terminal back into cooked mode.
    pub fn restore(&mut self) {
        if !self.raw_on || !self.osaved {
            return;
        }
        let _ = set_termios(self.in_file.as_raw_fd(), &self.orig);
        self.raw_on = false;
    }

    /// size returns the character-cell size of the output terminal.
    pub fn size(&self) -> Result<(i32, i32), String> {
        let mut ws: libc::winsize = unsafe { std::mem::zeroed() };
        let rc = unsafe { libc::ioctl(self.out_file.as_raw_fd(), libc::TIOCGWINSZ, &mut ws) };
        if rc != 0 {
            return Err(io::Error::last_os_error().to_string());
        }
        Ok((ws.ws_col as i32, ws.ws_row as i32))
    }

    /// write queues bytes for the output buffer.
    pub fn write(&self, s: &str) {
        let mut f = &self.out_file;
        let _ = f.write_all(s.as_bytes());
        let _ = f.flush();
    }
}

fn get_termios(fd: RawFd) -> Result<libc::termios, String> {
    let mut tio: libc::termios = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::tcgetattr(fd, &mut tio) };
    if rc != 0 {
        return Err(io::Error::last_os_error().to_string());
    }
    Ok(tio)
}

fn set_termios(fd: RawFd, tio: &libc::termios) -> Result<(), String> {
    let rc = unsafe { libc::tcsetattr(fd, libc::TCSANOW, tio) };
    if rc != 0 {
        return Err(io::Error::last_os_error().to_string());
    }
    Ok(())
}
