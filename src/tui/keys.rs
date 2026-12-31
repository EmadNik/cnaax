use std::io::{BufRead, BufReader, Read};
use std::sync::mpsc::Sender;
use std::thread::{self, JoinHandle};

/// Key represents a parsed key press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    None,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    Tab,
    Enter,
    Space,
    Escape,
    Interrupt,
    Quit,
    Back,
    Refresh,
    Help,
    Filter,
    ViewDashboard,
    ViewFindings,
    ViewPlan,
    ViewRules,
    ViewHistory,
    Other,
}

/// keyName maps printable keys for the help screen.
pub fn key_name(k: Key) -> &'static str {
    match k {
        Key::Up => "↑",
        Key::Down => "↓",
        Key::Left => "←",
        Key::Right => "→",
        Key::Home => "Home",
        Key::End => "End",
        Key::PageUp => "PgUp",
        Key::PageDown => "PgDn",
        Key::Tab => "Tab",
        Key::Enter => "Enter",
        Key::Space => "Space",
        Key::Escape => "Esc",
        Key::Interrupt => "Ctrl-C",
        Key::Quit => "q",
        Key::Refresh => "r",
        Key::Help => "?",
        Key::Filter => "f",
        _ => "",
    }
}

struct ByteReader<R: Read> {
    reader: BufReader<R>,
    pushback: Option<u8>,
}

impl<R: Read> ByteReader<R> {
    fn new(r: R) -> Self {
        Self {
            reader: BufReader::new(r),
            pushback: None,
        }
    }

    fn read_byte(&mut self) -> Option<u8> {
        if let Some(b) = self.pushback.take() {
            return Some(b);
        }
        match self.reader.fill_buf() {
            Ok(buf) if !buf.is_empty() => {
                let b = buf[0];
                self.reader.consume(1);
                Some(b)
            }
            _ => None,
        }
    }

    fn unread_byte(&mut self, b: u8) {
        self.pushback = Some(b);
    }
}

/// readKeys streams decoded escape sequences and shortcut keys.
pub fn read_keys<R: Read + Send + 'static>(r: R, tx: Sender<Key>) -> JoinHandle<()> {
    thread::spawn(move || {
        let mut reader = ByteReader::new(r);
        loop {
            let b = match reader.read_byte() {
                Some(b) => b,
                None => break,
            };

            let send = |k: Key| -> bool { tx.send(k).is_ok() };
            let ok = match b {
                3 => send(Key::Interrupt),
                b'q' => send(Key::Quit),
                b'r' => send(Key::Refresh),
                b'?' => send(Key::Help),
                b'f' => send(Key::Filter),
                b'G' => send(Key::End),
                b'g' => send(Key::Home),
                b' ' => send(Key::Space),
                b'\r' | b'\n' => send(Key::Enter),
                b'\t' => send(Key::Tab),
                27 => {
                    let (key, ok) = parse_escape(&mut reader);
                    if !ok {
                        send(Key::Escape)
                    } else if key != Key::None {
                        send(key)
                    } else {
                        true
                    }
                }
                _ => match b {
                    b'a' | b'd' | b'p' | b'b' | b't' | b'h' => {
                        send(view_key(b as char))
                    }
                    b'j' => send(Key::Down),
                    b'k' => send(Key::Up),
                    _ => send(Key::None),
                },
            };
            if !ok {
                break;
            }
        }
    })
}

fn parse_escape<R: Read>(reader: &mut ByteReader<R>) -> (Key, bool) {
    let n = match reader.read_byte() {
        Some(b) => b,
        None => return (Key::Other, false),
    };
    if n != b'[' {
        reader.unread_byte(n);
        return (Key::Other, false);
    }

    let mut params: Vec<u8> = Vec::new();
    loop {
        let b = match reader.read_byte() {
            Some(b) => b,
            None => return (Key::Other, false),
        };
        if b.is_ascii_digit() || b == b';' {
            params.push(b);
            continue;
        }

        return match b {
            b'A' => (Key::Up, true),
            b'B' => (Key::Down, true),
            b'C' => (Key::Right, true),
            b'D' => (Key::Left, true),
            b'H' => (Key::Home, true),
            b'F' => (Key::End, true),
            b'Z' => (Key::Left, true),
            b'~' => {
                let p = String::from_utf8_lossy(&params);
                let key = match p.as_ref() {
                    "1" | "7" => Key::Home,
                    "4" | "8" => Key::End,
                    "5" => Key::PageUp,
                    "6" => Key::PageDown,
                    _ => Key::Other,
                };
                (key, true)
            }
            _ => (Key::Other, true),
        };
    }
}

fn view_key(r: char) -> Key {
    match r {
        'a' => Key::ViewDashboard,
        'd' => Key::ViewFindings,
        'p' => Key::ViewPlan,
        'b' => Key::ViewRules,
        't' | 'h' => Key::ViewHistory,
        _ => Key::Other,
    }
}
