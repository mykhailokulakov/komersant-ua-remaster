use app::ports::Key;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Key(Key),
    Interrupt,
}

pub fn press(ev: KeyEvent) -> Option<Press> {
    if ev.kind != KeyEventKind::Press {
        return None;
    }
    let m = ev.modifiers;
    if m.contains(KeyModifiers::SUPER) || m.contains(KeyModifiers::CONTROL | KeyModifiers::ALT) {
        return None;
    }
    if m.contains(KeyModifiers::CONTROL) {
        return ctrl(ev.code);
    }
    if m.contains(KeyModifiers::ALT) {
        return alt(ev.code).map(Press::Key);
    }
    let key = match ev.code {
        KeyCode::F(n @ 1..=10) if m.contains(KeyModifiers::SHIFT) => Key::Other(0xD3 + n),
        KeyCode::F(n @ 1..=10) => Key::F(n),
        KeyCode::Home | KeyCode::Tab => Key::Home,
        KeyCode::Delete => Key::Del,
        KeyCode::Esc => Key::Esc,
        KeyCode::Enter => Key::Enter,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Char(c) if !c.is_control() => Key::Char(c),
        code => Key::Other(0x80 + plain_scan(code)?),
    };
    Some(Press::Key(key))
}

fn plain_scan(code: KeyCode) -> Option<u8> {
    Some(match code {
        KeyCode::BackTab => 0x0F,
        KeyCode::Up => 0x48,
        KeyCode::PageUp => 0x49,
        KeyCode::Left => 0x4B,
        KeyCode::Right => 0x4D,
        KeyCode::End => 0x4F,
        KeyCode::Down => 0x50,
        KeyCode::PageDown => 0x51,
        KeyCode::Insert => 0x52,
        _ => return None,
    })
}

fn ctrl(code: KeyCode) -> Option<Press> {
    let key = match code {
        KeyCode::Char('c' | 'C') => return Some(Press::Interrupt),
        KeyCode::Char('h' | 'H') => Key::Backspace,
        KeyCode::Char('i' | 'I') => Key::Home,
        KeyCode::Char('m' | 'M') => Key::Enter,
        KeyCode::Char(c) if c.is_ascii_alphabetic() => Key::Other(c.to_ascii_lowercase() as u8 - 0x60),
        KeyCode::Char('\\' | '4') => Key::Other(0x1C),
        KeyCode::Char(']' | '5') => Key::Other(0x1D),
        KeyCode::Char('6' | '^') => Key::Other(0x1E),
        KeyCode::Char('-' | '_' | '7') => Key::Other(0x1F),
        KeyCode::Char('2' | '@') => Key::Other(0x83),
        KeyCode::Char(' ') => return None,
        KeyCode::Enter => Key::Other(0x0A),
        KeyCode::Backspace => Key::Other(0x7F),
        KeyCode::F(n @ 1..=10) => Key::Other(0xDD + n),
        KeyCode::Left => Key::Other(0xF3),
        KeyCode::Right => Key::Other(0xF4),
        KeyCode::End => Key::Other(0xF5),
        KeyCode::PageDown => Key::Other(0xF6),
        KeyCode::Home => Key::Other(0xF7),
        _ => return None,
    };
    Some(Press::Key(key))
}

const LETTER_ROWS: [(&str, u8); 3] = [("qwertyuiop", 0x10), ("asdfghjkl", 0x1E), ("zxcvbnm", 0x2C)];

fn alt(code: KeyCode) -> Option<Key> {
    let byte = match code {
        KeyCode::Char(' ') => return Some(Key::Char(' ')),
        KeyCode::Char(d @ '1'..='8') => 0xF7 + (d as u8 - b'0'),
        KeyCode::Char(c) => {
            let c = c.to_ascii_lowercase();
            LETTER_ROWS.iter().find_map(|(row, first)| row.find(c).map(|i| 0x80 + first + i as u8))?
        }
        KeyCode::F(n @ 1..=10) => 0xE7 + n,
        _ => return None,
    };
    Some(Key::Other(byte))
}

pub fn is_other_byte(b: u8) -> bool {
    matches!(b, 0x01..=0x1A if !matches!(b, 0x03 | 0x08 | 0x09 | 0x0D))
        || matches!(b, 0x1C..=0x1F | 0x7F | 0x83 | 0x8F..=0x99 | 0x9E..=0xA6 | 0xAC..=0xB2)
        || matches!(b, 0xC8 | 0xC9 | 0xCB | 0xCD | 0xCF..=0xD2 | 0xD4..=0xF1 | 0xF3..=0xFF)
}
