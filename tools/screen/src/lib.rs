//! Decoder for a text-mode video page dump: 25 rows of 80 (CP866 byte, attribute byte) pairs.
use std::fmt::Write;

pub const COLS: usize = 80;
pub const ROWS: usize = 25;
pub const SCREEN_BYTES: usize = COLS * ROWS * 2;

#[derive(Debug, PartialEq, Eq)]
pub struct Screen {
    /// One string per row, 80 characters, not trimmed.
    pub text: Vec<String>,
    pub attrs: Vec<[u8; COLS]>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct TooShort(pub usize);

/// Reads the first `SCREEN_BYTES` of `dump` (MEMDUMPBIN writes a whole 16 KiB page; the rest is ignored).
/// Bytes below 0x20 (graphic glyphs in video memory) become a space.
pub fn decode(dump: &[u8]) -> Result<Screen, TooShort> {
    if dump.len() < SCREEN_BYTES {
        return Err(TooShort(dump.len()));
    }
    let mut text = Vec::with_capacity(ROWS);
    let mut attrs = Vec::with_capacity(ROWS);
    for row in dump[..SCREEN_BYTES].chunks(COLS * 2) {
        let chars: Vec<u8> = row.iter().step_by(2).map(|&c| if c < 0x20 { b' ' } else { c }).collect();
        text.push(encoding_rs::IBM866.decode_without_bom_handling(&chars).0.into_owned());
        let mut a = [0u8; COLS];
        for (i, v) in row.iter().skip(1).step_by(2).enumerate() {
            a[i] = *v;
        }
        attrs.push(a);
    }
    Ok(Screen { text, attrs })
}

impl Screen {
    /// Rows with trailing spaces removed, each ended by a newline.
    pub fn text_block(&self) -> String {
        self.text.iter().map(|r| format!("{}\n", r.trim_end())).collect()
    }

    /// One line of 80 hex byte pairs per row.
    pub fn attr_block(&self) -> String {
        let mut s = String::new();
        for row in &self.attrs {
            for b in row {
                write!(s, "{b:02x}").unwrap();
            }
            s.push('\n');
        }
        s
    }
}
