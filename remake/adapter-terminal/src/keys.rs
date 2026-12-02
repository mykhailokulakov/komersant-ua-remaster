//! Terminal keys to the keys the original reads (DC4): F1 to F10 (`BBh` to `C4h`), Home (`C7h`), Del (`D3h`), Esc, Enter,
//! Backspace and printable characters, and every other key `ReadKeyExt` (0DB6:01E4) returns, as `Key::Other` with its byte
//! (KOM-237).
use app::ports::Key;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// What a key press means to the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Key(Key),
    /// Ctrl-C: in raw mode it is a key, not SIGINT, and it ends the game as SIGINT would.
    Interrupt,
}

/// The game's meaning of `ev`, or `None` for a key the original never gets (F11, F12, Cmd chords, chords INT 16h AH=00h
/// discards, and the five chords whose scan code is above 7Fh) and for releases and repeats.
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
        KeyCode::F(n @ 1..=10) if m.contains(KeyModifiers::SHIFT) => Key::Other(0xD3 + n), // Shift+F1 is scan 54h
        KeyCode::F(n @ 1..=10) => Key::F(n),
        // R36: Tab is Home; the original's line editors drop 09h as they drop Home, and any-key reads take either, so only
        // the speed toggle sees a difference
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

/// BIOS scan codes of the unmodified keys that no command reads, but for the arrows, which the market's cursor reads
/// (`spec/market.md` rule 4).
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

/// Ctrl chords: Ctrl+letter is its control code; Ctrl+F1 to F10 and Ctrl+Left, Right, End, PgDn, Home are extended keys.
/// Ctrl+PgUp (scan 84h) is dropped: `ReadKeyExt` would swallow the next key (0DB6:0208-022B; owner, R48).
fn ctrl(code: KeyCode) -> Option<Press> {
    let key = match code {
        KeyCode::Char('c' | 'C') => return Some(Press::Interrupt),
        // a terminal set to send 08h for ⌫ gives Ctrl+H (R36); Ctrl+I and Ctrl+M are 09h and 0Dh, Tab and Enter
        KeyCode::Char('h' | 'H') => Key::Backspace,
        KeyCode::Char('i' | 'I') => Key::Home,
        KeyCode::Char('m' | 'M') => Key::Enter,
        KeyCode::Char(c) if c.is_ascii_alphabetic() => Key::Other(c.to_ascii_lowercase() as u8 - 0x60),
        // a terminal sends 1Ch to 1Fh for Ctrl+\ ] 6 -, reported as Ctrl+4 to 7; Ctrl+2 reported as itself is 0300h in the
        // BIOS (#0, then scan 03h)
        KeyCode::Char('\\' | '4') => Key::Other(0x1C),
        KeyCode::Char(']' | '5') => Key::Other(0x1D),
        KeyCode::Char('6' | '^') => Key::Other(0x1E),
        KeyCode::Char('-' | '_' | '7') => Key::Other(0x1F),
        KeyCode::Char('2' | '@') => Key::Other(0x83),
        // 00h may be Ctrl+2 (83h) or Ctrl+Space (a space), which a stray space would turn into a typed blank or the year-end
        // rules box: it gives no key (coordinator, R31, KOM-237)
        KeyCode::Char(' ') => return None,
        KeyCode::Enter => Key::Other(0x0A),     // 1C0Ah
        KeyCode::Backspace => Key::Other(0x7F), // 0E7Fh; R36's ⌫ = Del is the plain key only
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

/// The US QWERTY letter rows and their first scan codes.
const LETTER_ROWS: [(&str, u8); 3] = [("qwertyuiop", 0x10), ("asdfghjkl", 0x1E), ("zxcvbnm", 0x2C)];

/// Alt chords: Alt+letter and Alt+1 to 8 give scan + 80h, Alt+F1 to F10 E8h to F1h, Alt+Space a space (3920h). Alt+9, 0, - and
/// = (scans 80h to 83h) are dropped, as Ctrl+PgUp is (R48). shortcut: Alt with a non-Latin letter (another layout) gives
/// nothing, as crossterm reports the character and not the key (gap G17); upgrade if a player needs it.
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

/// Whether `press` can give `Key::Other(b)`, for the fakes' R28 checks: Ctrl+letter but C, H, I, M (01h to 1Ah less 03h, 08h,
/// 09h, 0Dh), 1Ch to 1Fh, 7Fh, 83h (Ctrl+2), and scan + 80h of Shift+Tab, the Alt letters, the arrows, Ins, End, PgUp, PgDn,
/// Shift, Ctrl and Alt F1 to F10, Ctrl+Left, Right, End, PgDn, Home and Alt+1 to 8.
pub fn is_other_byte(b: u8) -> bool {
    matches!(b, 0x01..=0x1A if !matches!(b, 0x03 | 0x08 | 0x09 | 0x0D))
        || matches!(b, 0x1C..=0x1F | 0x7F | 0x83 | 0x8F..=0x99 | 0x9E..=0xA6 | 0xAC..=0xB2)
        || matches!(b, 0xC8 | 0xC9 | 0xCB | 0xCD | 0xCF..=0xD2 | 0xD4..=0xF1 | 0xF3..=0xFF)
}
