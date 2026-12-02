use alloc::string::String;
use alloc::vec::Vec;

/// The one rule of characters a line entry keeps, for the name editor and the bank's amount and term line alike (R29, KOM-148).
pub use domain::high_scores::is_name_char as is_line_char;

/// Keys the original reads: printable characters, Enter, Esc, Backspace, F1 to F10, Home, Del (DC4), and every other key
/// `ReadKeyExt` (0DB6:01E4) returns, which only the market's cursor tests as a command (the arrows, `spec/market.md` rule 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Any character that is not a control code. Both line editors keep only `is_line_char` and drop the rest as it is typed:
    /// control, bidi, invisible, zero-width and wide characters (`spec/intro-credits.md` rule 11, R29).
    Char(char),
    Enter,
    Esc,
    Backspace,
    F(u8),
    Home,
    Del,
    /// Any other key, with the byte `ReadKeyExt` returns for it: scan code + 80h for an extended key such as an arrow (Up C8h),
    /// the control code 01h to 1Ah for Ctrl+letter. Any-key reads take it (KOM-237); the market's cursor reads the arrows C8h, D0h,
    /// CBh and CDh (`spec/market.md` rule 4, KOM-243), and no other command tests it.
    Other(u8),
}

/// The control codes of Crt's line editor arms (1400:03B7-03C8).
const CTRL_A: u8 = 0x01;
const CTRL_D: u8 = 0x04;
const CTRL_F: u8 = 0x06;
const CTRL_S: u8 = 0x13;

/// Crt's input line (1400:0391) over `Input`'s buffer, which keeps the previous line for Ctrl-D and Ctrl-F. `len` is the line
/// so far (BX), `end` how far the buffer holds a line (SI: the previous line's end after its CR LF, or further once typed over).
#[derive(Clone, Debug, Default)]
pub struct CrtLine {
    buf: Vec<char>,
    len: usize,
    end: usize,
    /// R69 (`spec/departures.md`): while set, Esc ends the line as cancelled in place of clearing it; only the amount reads set it.
    pub esc_cancels: bool,
    cancelled: bool,
}

impl CrtLine {
    /// A new read: the line starts empty (BX, 1400:03A5) and the buffer keeps what it holds; SI is `BufPos` (1400:039D), which
    /// `ReadLn` left past the previous line's LF (1462:1771).
    pub fn start(&mut self) {
        self.len = 0;
        self.cancelled = false;
    }

    /// Whether Esc ended the last line (R69).
    pub fn cancelled(&self) -> bool {
        self.cancelled
    }

    pub fn line(&self) -> String {
        self.buf[..self.len].iter().collect()
    }

    /// One key; true when Enter ends the line. Characters are kept by `is_line_char` (R29) up to `max`.
    pub fn key(&mut self, key: Key, max: usize) -> bool {
        match key {
            Key::Enter => {
                self.put(self.len, '\r'); // orig: 1400:0426
                self.put(self.len + 1, '\n');
                self.end = self.len + 2;
                return true;
            }
            Key::Esc if self.esc_cancels => {
                self.len = 0;
                self.cancelled = true;
                return true;
            }
            Key::Backspace | Key::Other(CTRL_S) => self.len = self.len.saturating_sub(1), // orig: 1400:03B3, 1400:03B7
            Key::Esc | Key::Other(CTRL_A) => self.len = 0,                               // orig: 1400:03C0, 1400:03C4
            Key::Other(CTRL_D) => self.retype(1),                                        // orig: 1400:03BB
            Key::Other(CTRL_F) => self.retype(usize::MAX),                               // orig: 1400:03C8
            Key::Char(c) if is_line_char(c) && self.len < max => {
                self.put(self.len, c); // orig: 1400:03D8-03E7
                self.len += 1;
                self.end = self.end.max(self.len);
            }
            // Ctrl-Z (1400:03CC) needs CheckEOF, which Crt sets to 0 (1400:0059) and the game never sets; other codes and
            // extended keys are dropped (1400:03D4, 1400:03A7). Ctrl+Backspace (7Fh) is not below 20h, so Crt stores it
            // (1400:03DC) as CP866's «⌂», which the line rule drops as the name editor drops it (R29)
            _ => {}
        }
        false
    }

    /// Re-types up to `n` characters from the buffer, stopping at its end or at a code below 20h (1400:0403-0414).
    fn retype(&mut self, n: usize) {
        for _ in 0..n {
            match self.buf.get(self.len) {
                Some(&c) if self.len != self.end && c >= ' ' => self.len += 1,
                _ => break,
            }
        }
    }

    fn put(&mut self, at: usize, c: char) {
        if at < self.buf.len() {
            self.buf[at] = c;
        } else {
            self.buf.push(c);
        }
    }
}

/// The key a command read sees (R36, `spec/departures.md` Digit keys): digit N is FN, 0 is F10, and ⌫ is Del. Only the reads
/// that test F-keys or Del as commands call it, so line editors and digit answers keep their digits and ⌫.
pub fn command_key(key: Key) -> Key {
    match key {
        Key::Char(d @ '1'..='9') => Key::F(d as u8 - b'0'),
        Key::Char('0') => Key::F(10),
        Key::Backspace => Key::Del,
        k => k,
    }
}

/// The wait of a key read without a time limit (`ReadKeyExt`, 0DB6:01E4).
pub const NO_LIMIT: u32 = u32::MAX;

pub trait PlayerInput {
    /// A key, or `None` after `wait_ms` milliseconds (0 polls once; `NO_LIMIT` never times out).
    fn next_key(&mut self, wait_ms: u32) -> Option<Key>;
    /// Raw text of a line or number entry, at most `max` characters; the use case applies the range rules.
    fn read_line(&mut self, max: usize) -> String;
    /// Discards every key typed and not yet read, as `MessageBox` does before it draws (0DB6:0940-0950). A Ctrl-C among them ends
    /// the game (the terminal restored, exit 130) and does not return; the race relies on it (KOM-230).
    fn flush(&mut self);
    /// `Crt.KeyPressed`: whether a key is waiting, without waiting and without reading it; the next `next_key` returns it, and a
    /// `flush` drops it (the phone's wrong-number loop, 05D0:44EA).
    fn key_pressed(&mut self) -> bool;
    /// `Input`'s buffer: the one Crt line editor (1400:0391) under every line read, the name editor's and `read_line`'s alike,
    /// so Ctrl-D and Ctrl-F re-type the last line read anywhere (KOM-149 F2, KOM-237).
    fn input_line(&mut self) -> &mut CrtLine;
}

/// Waits for a key without a time limit.
pub fn wait_for_key(input: &mut dyn PlayerInput) -> Key {
    loop {
        if let Some(k) = input.next_key(NO_LIMIT) {
            return k;
        }
    }
}
