use adapter_terminal::screen::Screen;
use adapter_terminal::terminal::edit_line;
use app::ports::{CrtLine, Key};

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

#[test]
fn esc_clears_the_line_unless_it_cancels() {
    let mut s = Screen::default();
    s.window(1, 7, 80, 7);
    let mut line = CrtLine::default();
    for k in [Key::Char('1'), Key::Char('2'), Key::Esc] {
        assert!(!edit_line(&mut line, k, 126, &mut s), "{k:?} does not end the line");
    }
    assert_eq!((line.line(), line.cancelled()), (String::new(), false));
    edit_line(&mut line, Key::Char('3'), 126, &mut s);
    assert_eq!(line.line(), "3");
    line.esc_cancels = true;
    assert!(edit_line(&mut line, Key::Esc, 126, &mut s), "Esc ends the line");
    assert!(line.cancelled());
}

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
