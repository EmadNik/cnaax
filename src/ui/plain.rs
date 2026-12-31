/// PlainText strips any ANSI escape sequences from s.
pub fn plain_text(s: &str) -> String {
    if !crate::ui::enabled() && !s.contains('\x1b') {
        return s.to_string();
    }
    if !s.contains('\x1b') {
        return s.to_string();
    }

    let mut out = String::new();
    let mut in_e = false;
    for r in s.chars() {
        if !in_e && r == '\x1b' {
            in_e = true;
        } else if in_e {
            if r.is_ascii_alphabetic() {
                in_e = false;
            }
        } else {
            out.push(r);
        }
    }
    out
}
