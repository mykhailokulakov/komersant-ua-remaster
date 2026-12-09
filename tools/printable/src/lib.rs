mod invisible;

const CP866_LOW: &str = "\u{2400}☺☻♥♦♣♠•◘○◙♂♀♪♫☼►◄↕‼¶§▬↨↑↓→←∟↔▲▼";

fn is_control(c: char) -> bool {
    matches!(c as u32, 0..=0x1F | 0x7F..=0x9F)
}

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

pub fn printable(s: &str) -> String {
    s.chars()
        .map(|c| if is_control(c) || is_invisible(c) { escape(c) } else { c.to_string() })
        .collect()
}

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

pub fn printable_lines(s: &str) -> String {
    s.split('\n').map(printable).collect::<Vec<_>>().join("\n")
}
