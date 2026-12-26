use alacritty_terminal::term::TermMode;
use eframe::egui::{Key, Modifiers};
pub fn key(k: Key, m: Modifiers, mode: TermMode) -> Option<String> {
    use Key::*;
    let code = 1 + m.shift as u8 + 2 * m.alt as u8 + 4 * m.ctrl as u8;
    let seq = |c: char| {
        if code != 1 {
            format!("\x1b[1;{code}{c}")
        } else if mode.contains(TermMode::APP_CURSOR) || "PQRS".contains(c) {
            format!("\x1bO{c}")
        } else {
            format!("\x1b[{c}")
        }
    };
    let tilde = |n: u8| {
        if code == 1 {
            format!("\x1b[{n}~")
        } else {
            format!("\x1b[{n};{code}~")
        }
    };
    let result = match k {
        ArrowUp => seq('A'),
        ArrowDown => seq('B'),
        ArrowLeft => seq('D'),
        ArrowRight => seq('C'),
        Home => seq('H'),
        End => seq('F'),
        Insert => tilde(2),
        Delete => tilde(3),
        PageUp => tilde(5),
        PageDown => tilde(6),
        F1 => seq('P'),
        F2 => seq('Q'),
        F3 => seq('R'),
        F4 => seq('S'),
        F5 => tilde(15),
        F6 => tilde(17),
        F7 => tilde(18),
        F8 => tilde(19),
        F9 => tilde(20),
        F10 => tilde(21),
        F11 => tilde(23),
        F12 => tilde(24),
        Tab if m.shift => "\x1b[Z".into(),
        Tab => "\t".into(),
        Enter => "\r".into(),
        Escape => "\x1b".into(),
        Backspace if m.ctrl => "\x08".into(),
        Backspace if m.alt => "\x1b\x7f".into(),
        Backspace => "\x7f".into(),
        Space if m.ctrl => "\0".into(),
        OpenBracket if m.ctrl => "\x1b".into(),
        CloseBracket if m.ctrl => "\x1d".into(),
        Backslash if m.ctrl => "\x1c".into(),
        _ if m.ctrl
            && !m.alt
            && k.name().len() == 1
            && k.name().as_bytes()[0].is_ascii_alphabetic() =>
        {
            ((k.name().as_bytes()[0] & 31) as char).to_string()
        }
        _ => return None,
    };
    Some(result)
}

pub const ACTIONS: &[(&str, &str)] = &[
    ("New tab", "T"),
    ("Close pane", "W"),
    ("Duplicate tab", "D"),
    ("Split right", "E"),
    ("Split below", "O"),
    ("Next pane", "J"),
    ("Previous pane", "K"),
    ("Zoom pane", "Z"),
    ("Rotate split", "R"),
    ("Equalize panes", "U"),
    ("Rename tab", "N"),
    ("Reopen tab", "Y"),
    ("Move tab left", "Left"),
    ("Move tab right", "Right"),
    ("Command palette", "P"),
    ("Settings", "Comma"),
    ("Find", "F"),
    ("Quick copy", "G"),
    ("Select all", "A"),
    ("Clear history", "L"),
    ("Save transcript", "S"),
    ("Lock input", "I"),
    ("Focus mode", "M"),
    ("New window", "B"),
    ("Copy selection", ""),
    ("Copy screen", ""),
    ("Copy history", ""),
    ("Paste", ""),
    ("Scroll to top", ""),
    ("Scroll to bottom", ""),
    ("Set bookmark", ""),
    ("Jump to bookmark", ""),
    ("Restart shell", ""),
    ("Close tab", ""),
    ("Close other tabs", ""),
    ("Next tab", ""),
    ("Previous tab", ""),
    ("Pin tab", ""),
    ("Cycle tab color", ""),
    ("Fullscreen", ""),
    ("Always on top", ""),
    ("Reset zoom", ""),
    ("Zoom in", ""),
    ("Zoom out", ""),
    ("Save workspace", ""),
    ("Refresh profiles", ""),
    ("Toggle status bar", ""),
    ("Copy launch folder", ""),
    ("Send interrupt", ""),
    ("Send EOF", ""),
    ("Clear screen", ""),
    ("Toggle bell", ""),
    ("Toggle clock", ""),
    ("Toggle scrollbar", ""),
    ("Reset terminal", ""),
    ("Toggle mouse reporting", ""),
    ("Copy shell path", ""),
];
pub fn binding<'a>(s: &'a crate::config::Settings, name: &str, default: &'a str) -> &'a str {
    s.keys
        .iter()
        .find(|(a, _)| a == name)
        .map_or(default, |(_, k)| k)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vt_keys() {
        let send = |k, m| key(k, m, TermMode::NONE).unwrap();
        assert_eq!(send(Key::C, Modifiers::CTRL), "\x03");
        assert_eq!(send(Key::Z, Modifiers::CTRL), "\x1a");
        assert_eq!(send(Key::Tab, Modifiers::SHIFT), "\x1b[Z");
        assert_eq!(send(Key::ArrowLeft, Modifiers::CTRL), "\x1b[1;5D");
        assert_eq!(
            key(Key::ArrowLeft, Modifiers::NONE, TermMode::APP_CURSOR).unwrap(),
            "\x1bOD"
        );
        assert_eq!(send(Key::F12, Modifiers::NONE), "\x1b[24~");
    }
    #[test]
    fn no_conflicts() {
        let mut keys = std::collections::HashSet::new();
        for (_, k) in ACTIONS {
            assert!(k.is_empty() || keys.insert(k));
        }
    }
}
