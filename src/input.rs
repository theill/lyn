use alacritty_terminal::term::TermMode;
use eframe::egui::{Key, Modifiers};

pub fn key_bytes(key: Key, m: Modifiers, mode: TermMode, option_as_alt: bool) -> Option<Vec<u8>> {
    if m.mac_cmd {
        return None;
    }
    if mode.intersects(TermMode::DISAMBIGUATE_ESC_CODES | TermMode::REPORT_ALL_KEYS_AS_ESC)
        && let Some(bytes) = kitty_key(key, m, mode, option_as_alt)
    {
        return Some(bytes);
    }
    let modifier = 1 + u8::from(m.shift) + 2 * u8::from(m.alt) + 4 * u8::from(m.ctrl);
    let arrow = match key {
        Key::ArrowUp => Some('A'),
        Key::ArrowDown => Some('B'),
        Key::ArrowRight => Some('C'),
        Key::ArrowLeft => Some('D'),
        Key::Home => Some('H'),
        Key::End => Some('F'),
        _ => None,
    };
    if let Some(letter) = arrow {
        return Some(
            if m.alt && !m.ctrl && !m.shift && matches!(key, Key::ArrowLeft | Key::ArrowRight) {
                if key == Key::ArrowLeft {
                    b"\x1bb".to_vec()
                } else {
                    b"\x1bf".to_vec()
                }
            } else if modifier > 1 {
                format!("\x1b[1;{modifier}{letter}").into_bytes()
            } else if mode.contains(TermMode::APP_CURSOR) {
                format!("\x1bO{letter}").into_bytes()
            } else {
                format!("\x1b[{letter}").into_bytes()
            },
        );
    }
    if m.ctrl {
        let name = key.name();
        if name.len() == 1 {
            let b = name.as_bytes()[0].to_ascii_uppercase();
            if (b'@'..=b'_').contains(&b) {
                return Some(vec![b & 0x1f]);
            }
        }
        match key {
            Key::Space | Key::Num2 => return Some(vec![0]),
            Key::OpenBracket => return Some(vec![27]),
            Key::Backslash => return Some(vec![28]),
            Key::CloseBracket => return Some(vec![29]),
            Key::Num6 => return Some(vec![30]),
            Key::Minus => return Some(vec![31]),
            _ => {}
        }
    }
    if modifier > 1 {
        let function = match key {
            Key::F1 => Some('P'),
            Key::F2 => Some('Q'),
            Key::F3 => Some('R'),
            Key::F4 => Some('S'),
            _ => None,
        };
        if let Some(c) = function {
            return Some(format!("\x1b[1;{modifier}{c}").into_bytes());
        }
        let number = match key {
            Key::Insert => Some(2),
            Key::Delete => Some(3),
            Key::PageUp => Some(5),
            Key::PageDown => Some(6),
            Key::F5 => Some(15),
            Key::F6 => Some(17),
            Key::F7 => Some(18),
            Key::F8 => Some(19),
            Key::F9 => Some(20),
            Key::F10 => Some(21),
            Key::F11 => Some(23),
            Key::F12 => Some(24),
            _ => None,
        };
        if let Some(n) = number {
            return Some(format!("\x1b[{n};{modifier}~").into_bytes());
        }
    }
    let sequence: &[u8] = match key {
        Key::Enter if m.alt => b"\x1b\r",
        Key::Enter => b"\r",
        Key::Space if m.alt && option_as_alt => b"\x1b ",
        Key::Backspace if m.ctrl => b"\x08",
        Key::Backspace if m.alt => b"\x1b\x7f",
        Key::Backspace => b"\x7f",
        Key::Tab if m.shift => b"\x1b[Z",
        Key::Tab => b"\t",
        Key::Escape => b"\x1b",
        Key::Insert => b"\x1b[2~",
        Key::Delete => b"\x1b[3~",
        Key::PageUp => b"\x1b[5~",
        Key::PageDown => b"\x1b[6~",
        Key::F1 => b"\x1bOP",
        Key::F2 => b"\x1bOQ",
        Key::F3 => b"\x1bOR",
        Key::F4 => b"\x1bOS",
        Key::F5 => b"\x1b[15~",
        Key::F6 => b"\x1b[17~",
        Key::F7 => b"\x1b[18~",
        Key::F8 => b"\x1b[19~",
        Key::F9 => b"\x1b[20~",
        Key::F10 => b"\x1b[21~",
        Key::F11 => b"\x1b[23~",
        Key::F12 => b"\x1b[24~",
        _ => {
            if option_as_alt && m.alt && key.name().len() == 1 {
                let c = if m.shift {
                    key.name().to_uppercase()
                } else {
                    key.name().to_lowercase()
                };
                return Some(format!("\x1b{c}").into_bytes());
            }
            return None;
        }
    };
    Some(sequence.to_vec())
}
/// A key in the Kitty keyboard protocol (CSI u), for programs that turned it on. Keys
/// it leaves to their legacy encoding, and plain text, come back as `None`.
fn kitty_key(key: Key, m: Modifiers, mode: TermMode, option_as_alt: bool) -> Option<Vec<u8>> {
    let alt = m.alt && option_as_alt;
    let modifier = 1 + u8::from(m.shift) + 2 * u8::from(alt) + 4 * u8::from(m.ctrl);
    let csi_u = |code: u32| {
        if modifier > 1 {
            format!("\x1b[{code};{modifier}u").into_bytes()
        } else {
            format!("\x1b[{code}u").into_bytes()
        }
    };
    let all = mode.contains(TermMode::REPORT_ALL_KEYS_AS_ESC);
    match key {
        Key::Escape => return Some(csi_u(27)),
        Key::Enter | Key::Tab | Key::Backspace if modifier > 1 || all => {
            let code = match key {
                Key::Enter => 13,
                Key::Tab => 9,
                _ => 127,
            };
            return Some(csi_u(code));
        }
        Key::F3 if modifier > 1 => return Some(format!("\x1b[13;{modifier}~").into_bytes()),
        Key::F3 => return Some(b"\x1b[13~".to_vec()),
        _ => {}
    }
    // Text keys with Ctrl or Alt: the unshifted character's code point and the modifiers.
    if m.ctrl || alt {
        let code = match key {
            Key::Space => Some(' '),
            Key::Minus => Some('-'),
            Key::Equals => Some('='),
            Key::OpenBracket => Some('['),
            Key::CloseBracket => Some(']'),
            Key::Backslash => Some('\\'),
            Key::Semicolon => Some(';'),
            Key::Quote => Some('\''),
            Key::Comma => Some(','),
            Key::Period => Some('.'),
            Key::Slash => Some('/'),
            Key::Backtick => Some('`'),
            _ => {
                let name = key.name();
                let mut chars = name.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None) if c.is_ascii_alphanumeric() => Some(c.to_ascii_lowercase()),
                    _ => None,
                }
            }
        };
        if let Some(c) = code {
            return Some(csi_u(c as u32));
        }
    }
    None
}

pub fn paste_bytes(text: &str, mode: TermMode) -> Vec<u8> {
    // Remove escape characters so pasted text cannot terminate bracketed paste early.
    let text = text
        .replace(['\x1b', '\0'], "")
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    if mode.contains(TermMode::BRACKETED_PASTE) {
        format!("\x1b[200~{text}\x1b[201~").into_bytes()
    } else {
        text.replace('\n', "\r").into_bytes()
    }
}
/// Turn files dropped on the window into shell-ready text, the way other macOS
/// terminals do: each path backslash-escaped, separated by spaces, with a
/// trailing space so the next word can be typed straight after.
pub fn dropped_paths_text(paths: &[std::path::PathBuf]) -> Option<String> {
    let words: Vec<String> = paths
        .iter()
        .map(|path| shell_escape(&path.to_string_lossy()))
        .filter(|word| !word.is_empty())
        .collect();
    (!words.is_empty()).then(|| format!("{} ", words.join(" ")))
}
fn shell_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            // Control characters can't be escaped meaningfully; drop them.
            c if c.is_control() => continue,
            ' ' | '\\' | '\'' | '"' | '`' | '$' | '&' | ';' | '|' | '<' | '>' | '(' | ')' | '['
            | ']' | '{' | '}' | '*' | '?' | '!' | '#' | '~' | '=' | '%' | '^' => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
    }
    out
}
pub fn mouse_report(
    button: u8,
    column: usize,
    row: usize,
    release: bool,
    mode: TermMode,
) -> Option<Vec<u8>> {
    if mode.contains(TermMode::SGR_MOUSE) {
        Some(
            format!(
                "\x1b[<{};{};{}{}",
                button,
                column + 1,
                row + 1,
                if release { 'm' } else { 'M' }
            )
            .into_bytes(),
        )
    } else if mode.contains(TermMode::UTF8_MOUSE) && column < 2015 && row < 2015 {
        let button = 32 + if release { 3 | (button & 28) } else { button };
        Some(
            format!(
                "\x1b[M{}{}{}",
                char::from(button),
                char::from_u32(33 + column as u32)?,
                char::from_u32(33 + row as u32)?
            )
            .into_bytes(),
        )
    } else if !mode.contains(TermMode::UTF8_MOUSE) && column < 223 && row < 223 {
        Some(vec![
            27,
            b'[',
            b'M',
            32 + if release { 3 | (button & 28) } else { button },
            33 + column as u8,
            33 + row as u8,
        ])
    } else {
        None
    }
}
pub fn mouse_modifiers(modifiers: Modifiers) -> u8 {
    (u8::from(modifiers.shift) * 4)
        | (u8::from(modifiers.alt) * 8)
        | (u8::from(modifiers.ctrl) * 16)
}
/// Keep shell keys out of egui focus navigation (especially Tab and arrow keys).
pub fn capture_terminal_events(events: &mut Vec<eframe::egui::Event>) -> Vec<eframe::egui::Event> {
    use eframe::egui::Event;
    let mut captured = Vec::new();
    events.retain(|event| {
        let take = match event {
            Event::Key { modifiers, .. } => !modifiers.mac_cmd,
            Event::Text(_)
            | Event::Paste(_)
            | Event::Copy
            | Event::Ime(_)
            | Event::WindowFocused(_) => true,
            _ => false,
        };
        if take {
            captured.push(event.clone());
        }
        !take
    });
    captured
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn modified_function_keys_and_navigation() {
        assert_eq!(
            key_bytes(Key::F1, Modifiers::CTRL, TermMode::empty(), false).unwrap(),
            b"\x1b[1;5P"
        );
        assert_eq!(
            key_bytes(Key::F12, Modifiers::SHIFT, TermMode::empty(), false).unwrap(),
            b"\x1b[24;2~"
        );
        assert_eq!(
            key_bytes(Key::Delete, Modifiers::CTRL, TermMode::empty(), false).unwrap(),
            b"\x1b[3;5~"
        );
        assert_eq!(
            key_bytes(Key::Space, Modifiers::ALT, TermMode::empty(), true).unwrap(),
            b"\x1b "
        );
    }
    #[test]
    fn kitty_protocol_keys_when_a_program_asks_for_them() {
        let kitty = TermMode::DISAMBIGUATE_ESC_CODES;
        let shift = Modifiers {
            shift: true,
            ..Modifiers::NONE
        };
        let ctrl = Modifiers {
            ctrl: true,
            ..Modifiers::NONE
        };
        let key = |k, m| key_bytes(k, m, kitty, true);
        // Shift-Return and Ctrl-I no longer collapse into Return and Tab.
        assert_eq!(key(Key::Enter, shift).unwrap(), b"\x1b[13;2u");
        assert_eq!(key(Key::Enter, Modifiers::NONE).unwrap(), b"\r");
        assert_eq!(key(Key::I, ctrl).unwrap(), b"\x1b[105;5u");
        assert_eq!(key(Key::Tab, Modifiers::NONE).unwrap(), b"\t");
        assert_eq!(key(Key::Escape, Modifiers::NONE).unwrap(), b"\x1b[27u");
        assert_eq!(key(Key::C, ctrl).unwrap(), b"\x1b[99;5u");
        assert_eq!(key(Key::ArrowUp, shift).unwrap(), b"\x1b[1;2A");
        // Plain text stays text; without the protocol nothing changes.
        assert_eq!(key(Key::A, Modifiers::NONE), None);
        assert_eq!(
            key_bytes(Key::C, ctrl, TermMode::empty(), true).unwrap(),
            vec![3]
        );
        assert_eq!(
            key_bytes(Key::Enter, shift, TermMode::empty(), true).unwrap(),
            b"\r"
        );
    }

    #[test]
    fn cursor_modes_and_modifiers() {
        assert_eq!(
            key_bytes(Key::ArrowUp, Modifiers::NONE, TermMode::empty(), false).unwrap(),
            b"\x1b[A"
        );
        assert_eq!(
            key_bytes(Key::ArrowUp, Modifiers::NONE, TermMode::APP_CURSOR, false).unwrap(),
            b"\x1bOA"
        );
        assert_eq!(
            key_bytes(Key::C, Modifiers::CTRL, TermMode::empty(), false).unwrap(),
            [3]
        );
        assert_eq!(
            key_bytes(Key::ArrowRight, Modifiers::SHIFT, TermMode::empty(), false).unwrap(),
            b"\x1b[1;2C"
        );
    }
    #[test]
    fn bracketed_paste_cannot_be_terminated_by_clipboard() {
        assert_eq!(
            paste_bytes("echo ok\x1b[201~\r\n", TermMode::BRACKETED_PASTE),
            b"\x1b[200~echo ok[201~\n\x1b[201~"
        );
    }
    #[test]
    fn dropped_paths_are_escaped_and_space_separated() {
        use std::path::PathBuf;
        assert_eq!(dropped_paths_text(&[]), None);
        assert_eq!(
            dropped_paths_text(&[PathBuf::from("/tmp/plain.txt")]).unwrap(),
            "/tmp/plain.txt "
        );
        assert_eq!(
            dropped_paths_text(&[
                PathBuf::from("/Users/me/Screen Shot 2026-11-06 at 10.00.png"),
                PathBuf::from("/tmp/it's $HOME & (1)!"),
            ])
            .unwrap(),
            "/Users/me/Screen\\ Shot\\ 2026-11-06\\ at\\ 10.00.png /tmp/it\\'s\\ \\$HOME\\ \\&\\ \\(1\\)\\! "
        );
        assert_eq!(
            dropped_paths_text(&[PathBuf::from("/tmp/æøå/ünïcode\n.txt")]).unwrap(),
            "/tmp/æøå/ünïcode.txt "
        );
    }
    #[test]
    fn sgr_mouse_coordinates_are_one_based() {
        assert_eq!(
            mouse_report(0, 0, 4, false, TermMode::SGR_MOUSE).unwrap(),
            b"\x1b[<0;1;5M"
        );
        assert_eq!(
            mouse_report(0, 0, 4, true, TermMode::SGR_MOUSE).unwrap(),
            b"\x1b[<0;1;5m"
        );
    }
    #[test]
    fn mouse_buttons_modifiers_and_extended_coordinates() {
        let modifiers = mouse_modifiers(Modifiers::CTRL | Modifiers::ALT);
        assert_eq!(modifiers, 24);
        assert_eq!(
            mouse_report(2 | modifiers, 4, 8, true, TermMode::SGR_MOUSE).unwrap(),
            b"\x1b[<26;5;9m"
        );
        assert_eq!(
            mouse_report(2 | modifiers, 4, 8, true, TermMode::empty()).unwrap(),
            [27, 91, 77, 59, 37, 41]
        );
        assert_eq!(
            mouse_report(1, 300, 8, false, TermMode::UTF8_MOUSE).unwrap(),
            "\x1b[M!ō)".as_bytes()
        );
        assert!(mouse_report(0, 2015, 0, false, TermMode::UTF8_MOUSE).is_none());
    }
}
