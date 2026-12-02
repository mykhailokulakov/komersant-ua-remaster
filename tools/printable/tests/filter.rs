use printable::{glyphs, printable, printable_lines};

fn no_control(s: &str) -> bool {
    s.chars().all(|c| !matches!(c as u32, 0..=0x1F | 0x7F..=0x9F | 0x202A..=0x202E | 0x2066..=0x2069))
}

#[test]
fn osc_title_sequence_is_shown_not_sent() {
    let cases = [("\x1b]0;pwned\x07", "\\x1b]0;pwned\\x07"), ("\x1b]0;pwned\x07\x1b[2J", "\\x1b]0;pwned\\x07\\x1b[2J")];
    for (raw, shown) in cases {
        assert!(no_control(&printable(raw)));
        assert_eq!(printable(raw), shown);
    }
}

#[test]
fn c0_del_c1_and_bidi_are_escaped() {
    assert_eq!(printable("a\x00\x7f\u{85}\u{202e}\u{2069}b"), "a\\x00\\x7f\\x85\\u{202e}\\u{2069}b");
    assert_eq!(printable("Гробль"), "Гробль");
}

#[test]
fn glyphs_use_cp866_pictures_and_escape_the_rest() {
    assert_eq!(glyphs("\x00\x01\x1b\x1f\x7f"), "\u{2400}☺←▼\u{2302}");
    let out = glyphs("\x1b]0;pwned\x07\u{9b}\u{202e}");
    assert!(no_control(&out));
    assert!(out.ends_with("\\x9b\\u{202e}"));
}

#[test]
fn lines_keep_the_newline_and_escape_everything_else() {
    assert_eq!(printable_lines("a\x1b\nb\r\nc"), "a\\x1b\nb\\x0d\nc");
}

/// KOM-115 F5: every `Bidi_Control` code point of Unicode 17.0.0 (PropList.txt: 061C, 200E-200F, 202A-202E, 2066-2069) and the
/// invisible ones U+200B-200D, U+2028-2029, U+2060 and U+FEFF are escaped by both functions, never passed through.
#[test]
fn bidi_controls_and_invisible_characters_are_escaped() {
    let points = [0x061C, 0x200B, 0x200C, 0x200D, 0x200E, 0x200F, 0x2028, 0x2029, 0x202A, 0x202B, 0x202C, 0x202D, 0x202E, 0x2060, 0x2066, 0x2067, 0x2068, 0x2069, 0xFEFF];
    for p in points {
        let c = char::from_u32(p).unwrap();
        let s = format!("a{c}b");
        let want = format!("a\\u{{{p:04x}}}b");
        assert_eq!((printable(&s), glyphs(&s)), (want.clone(), want), "U+{p:04X}");
    }
    // the neighbours stay as they are
    for c in ['\u{061B}', '\u{200A}', '\u{2027}', '\u{2061}', '\u{FEFE}', 'Ї', 'ґ'] {
        assert_eq!(printable(&c.to_string()), c.to_string(), "U+{:04X}", c as u32);
    }
}
