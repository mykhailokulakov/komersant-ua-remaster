use alloc::string::String;
use alloc::vec::Vec;

pub use domain::high_scores::is_name_char as is_line_char;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Enter,
    Esc,
    Backspace,
    F(u8),
    Home,
    Del,
    Other(u8),
}

const CTRL_A: u8 = 0x01;
const CTRL_D: u8 = 0x04;
const CTRL_F: u8 = 0x06;
const CTRL_S: u8 = 0x13;

#[derive(Clone, Debug, Default)]
pub struct CrtLine {
    buf: Vec<char>,
    len: usize,
    end: usize,
    pub esc_cancels: bool,
    cancelled: bool,
}

impl CrtLine {
    pub fn start(&mut self) {
        self.len = 0;
        self.cancelled = false;
    }

    pub fn cancelled(&self) -> bool {
        self.cancelled
    }

    pub fn line(&self) -> String {
        self.buf[..self.len].iter().collect()
    }

    pub fn key(&mut self, key: Key, max: usize) -> bool {
        match key {
            Key::Enter => {
                self.put(self.len, '\r');
                self.put(self.len + 1, '\n');
                self.end = self.len + 2;
                return true;
            }
            Key::Esc if self.esc_cancels => {
                self.len = 0;
                self.cancelled = true;
                return true;
            }
            Key::Backspace | Key::Other(CTRL_S) => self.len = self.len.saturating_sub(1),
            Key::Esc | Key::Other(CTRL_A) => self.len = 0,
            Key::Other(CTRL_D) => self.retype(1),
            Key::Other(CTRL_F) => self.retype(usize::MAX),
            Key::Char(c) if is_line_char(c) && self.len < max => {
                self.put(self.len, c);
                self.len += 1;
                self.end = self.end.max(self.len);
            }
            _ => {}
        }
        false
    }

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

pub fn command_key(key: Key) -> Key {
    match key {
        Key::Char(d @ '1'..='9') => Key::F(d as u8 - b'0'),
        Key::Char('0') => Key::F(10),
        Key::Backspace => Key::Del,
        k => k,
    }
}

pub const NO_LIMIT: u32 = u32::MAX;

pub trait PlayerInput {
    fn next_key(&mut self, wait_ms: u32) -> Option<Key>;
    fn read_line(&mut self, max: usize) -> String;
    fn flush(&mut self);
    fn key_pressed(&mut self) -> bool;
    fn input_line(&mut self) -> &mut CrtLine;
}

pub fn wait_for_key(input: &mut dyn PlayerInput) -> Key {
    loop {
        if let Some(k) = input.next_key(NO_LIMIT) {
            return k;
        }
    }
}
