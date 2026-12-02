//! One filter for external text printed to a terminal.
//! `printable` escapes every control char; `glyphs` shows game text the way CP866 draws its low codes.
mod invisible;

const CP866_LOW: &str = "\u{2400}☺☻♥♦♣♠•◘○◙♂♀♪♫☼►◄↕‼¶§▬↨↑↓→←∟↔▲▼";

fn is_control(c: char) -> bool {
    matches!(c as u32, 0..=0x1F | 0x7F..=0x9F)
}

/// A `Bidi_Control` code point or another invisible one (KOM-115 F5; the table and its source are in `invisible.rs`).
fn is_invisible(c: char) -> bool {
    invisible::INVISIBLE.iter().any(|&(a, b)| (a..=b).contains(&(c as u32)))
}

fn escape(c: char) -> String {
    if is_invisible(c) {
        format!("\\u{{{:04x}}}", c as u32)
    } else {
        format!("\\x{:02x}", c as u32)
    }
}

/// C0, 0x7F, C1 as `\xNN`, bidi controls and invisible characters as `\u{202e}`; everything else unchanged.
pub fn printable(s: &str) -> String {
    s.chars()
        .map(|c| if is_control(c) || is_invisible(c) { escape(c) } else { c.to_string() })
        .collect()
}

/// For text decoded from CP866: C0 and 0x7F become their glyphs (0x00 is U+2400, not blank); C1, bidi controls and invisible
/// characters are escaped.
pub fn glyphs(s: &str) -> String {
    s.chars()
        .map(|c| match c as u32 {
            n @ 0..=0x1F => CP866_LOW.chars().nth(n as usize).unwrap().to_string(),
            0x7F => "\u{2302}".to_string(),
            _ if is_control(c) || is_invisible(c) => escape(c),
            _ => c.to_string(),
        })
        .collect()
}

/// `printable` for a message of several lines: each line is filtered, the `\n` between them stays a real line break.
pub fn printable_lines(s: &str) -> String {
    s.split('\n').map(printable).collect::<Vec<_>>().join("\n")
}
