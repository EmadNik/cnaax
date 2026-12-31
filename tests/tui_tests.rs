use cnaax::tui::{key_name, read_keys, Key};
use std::io::Cursor;
use std::sync::mpsc;
use std::time::Duration;

fn feed_keys(input: &[u8], n: usize) -> Vec<Key> {
    let cursor = Cursor::new(input.to_vec());
    let (tx, rx) = mpsc::channel();
    let _h = read_keys(cursor, tx);
    let mut keys = Vec::new();
    while keys.len() < n {
        match rx.recv_timeout(Duration::from_secs(2)) {
            Ok(k) => keys.push(k),
            Err(_) => panic!("timed out with {} keys", keys.len()),
        }
    }
    keys
}

#[test]
fn parse_keys_baseline() {
    let keys = feed_keys(b"qp", 2);
    assert_eq!(keys[0], Key::Quit);
    assert_eq!(keys[1], Key::ViewPlan);
}

#[test]
fn parse_arrow_keys() {
    let keys = feed_keys(b"\x1b[A\x1b[B\x1b[C\x1b[D", 4);
    assert_eq!(
        keys,
        vec![Key::Up, Key::Down, Key::Right, Key::Left]
    );
}

#[test]
fn parse_page_keys() {
    let keys = feed_keys(b"\x1b[5~\x1b[6~", 2);
    assert_eq!(keys, vec![Key::PageUp, Key::PageDown]);
}

#[test]
fn parse_home_end() {
    let keys = feed_keys(b"\x1b[H\x1b[F", 2);
    assert_eq!(keys, vec![Key::Home, Key::End]);
}

#[test]
fn parse_enter_tab() {
    let keys = feed_keys(b"\r\t", 2);
    assert_eq!(keys, vec![Key::Enter, Key::Tab]);
}

#[test]
fn parse_lone_escape() {
    let keys = feed_keys(&[27], 1);
    assert_eq!(keys[0], Key::Escape);
}

#[test]
fn view_shortcuts() {
    let input = b"adpbt";
    let keys = feed_keys(input, input.len());
    assert_eq!(
        keys,
        vec![
            Key::ViewDashboard,
            Key::ViewFindings,
            Key::ViewPlan,
            Key::ViewRules,
            Key::ViewHistory
        ]
    );
}

#[test]
fn key_names_for_help() {
    assert_eq!(key_name(Key::Up), "↑");
    assert_eq!(key_name(Key::Quit), "q");
}

#[test]
fn extra_key_parser_cases() {
    // CSI Z (backtab) maps to Left in the Go baseline.
    assert_eq!(feed_keys(b"\x1b[Z", 1), vec![Key::Left]);
    // Parameterised home/end variants and unknown tilde codes.
    assert_eq!(feed_keys(b"\x1b[1~\x1b[4~", 2), vec![Key::Home, Key::End]);
    assert_eq!(feed_keys(b"\x1b[9~", 1), vec![Key::Other]);
    // Ctrl-C, j/k, g/G, h and unknown byte handling.
    assert_eq!(
        feed_keys(b"\x03jkgGhx", 7),
        vec![
            Key::Interrupt,
            Key::Down,
            Key::Up,
            Key::Home,
            Key::End,
            Key::ViewHistory,
            Key::None
        ]
    );
    // Pushback after ESC followed by a non-'[' byte yields Escape then key.
    assert_eq!(feed_keys(b"\x1bq", 2), vec![Key::Escape, Key::Quit]);
}
