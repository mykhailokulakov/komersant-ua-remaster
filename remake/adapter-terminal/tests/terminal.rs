//! KOM-148 item 2 (Hunt 19 F4): the bank's amount and term line keeps only what the one line-character rule keeps, the rule
//! the name editor uses (`app::ports::is_line_char`, R29).
use adapter_terminal::screen::Screen;
use adapter_terminal::terminal::edit_line;
use app::ports::{CrtLine, Key};

/// The hunter's characters: a fullwidth digit, an emoji (both two cells wide), a soft hyphen, a tag letter and an invisible
/// plus (default-ignorable, zero width), and a combining acute (zero width).
const REFUSED: [char; 6] = ['\u{FF11}', '\u{1F600}', '\u{00AD}', '\u{E0041}', '\u{2064}', '\u{0301}'];

#[test]
fn wide_zero_width_and_ignorable_characters_are_dropped_as_typed() {
    let mut s = Screen::default();
    s.window(1, 7, 80, 7);
    let mut line = CrtLine::default();
    for c in REFUSED {
        let before = s.clone();
        assert!(!edit_line(&mut line, Key::Char(c), 126, &mut s));
        assert_eq!(line.line(), "", "U+{:04X} was kept", c as u32);
        assert_eq!(s, before, "U+{:04X} changed the screen", c as u32);
    }
}

#[test]
fn the_characters_val_reads_are_kept_and_echoed() {
    let mut s = Screen::default();
    s.window(1, 7, 80, 7);
    let mut line = CrtLine::default();
    for c in "1.5E3".chars().chain(REFUSED) {
        edit_line(&mut line, Key::Char(c), 126, &mut s);
    }
    assert_eq!(&s.row_text(7)[..6], "1.5E3 ", "the echo, and nothing after it");
    assert!(edit_line(&mut line, Key::Enter, 126, &mut s));
    assert_eq!(line.line(), "1.5E3");
}

/// Every character `Val` reads in an amount or a term is kept and echoed: digits, the point, both exponent letters, both signs,
/// `$` (hexadecimal in `ValLong`) and the space (PR-148 r1 QUAL 3).
#[test]
fn every_character_val_reads_is_kept() {
    let typed = "0123456789.eE+-$ ";
    let mut s = Screen::default();
    s.window(1, 7, 80, 7);
    let mut line = CrtLine::default();
    for c in typed.chars() {
        edit_line(&mut line, Key::Char(c), 126, &mut s);
    }
    assert_eq!(line.line(), typed);
    assert_eq!(s.row_text(7).chars().take(typed.len()).collect::<String>(), typed);
}

/// R36: ⌫ is Del only at command reads; in the bank's line it still erases the last character.
#[test]
fn backspace_still_erases_in_the_bank_line() {
    let mut s = Screen::default();
    s.window(1, 7, 80, 7);
    let mut line = CrtLine::default();
    for k in [Key::Char('1'), Key::Char('2'), Key::Backspace] {
        edit_line(&mut line, k, 126, &mut s);
    }
    assert_eq!(line.line(), "1");
    assert_eq!(&s.row_text(7)[..2], "1 ");
}

/// KOM-237 B1: the bank's line is Crt's editor too (1400:03B7-03CE): Ctrl-A erases the line, Ctrl-S one character, Ctrl-F
/// re-types the buffer, and the echo follows.
#[test]
fn ctrl_arms_edit_the_bank_line() {
    let mut s = Screen::default();
    s.window(1, 7, 80, 7);
    let mut line = CrtLine::default();
    for k in [Key::Char('9'), Key::Other(0x01), Key::Char('1'), Key::Char('2'), Key::Char('3'), Key::Other(0x13)] {
        edit_line(&mut line, k, 126, &mut s);
    }
    assert_eq!(line.line(), "12");
    assert_eq!(&s.row_text(7)[..3], "12 ");
    edit_line(&mut line, Key::Other(0x06), 126, &mut s);
    assert_eq!(line.line(), "123");
    assert_eq!(&s.row_text(7)[..4], "123 ");
}
