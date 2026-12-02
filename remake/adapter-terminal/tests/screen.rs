//! KOM-110 test cases 2 and 3: views render into an 80 × 25 buffer, and what reaches the terminal is that buffer's text, with
//! no control byte but the escape sequences of crossterm's own commands.
use adapter_terminal::screen::{Screen, COLS, ROWS};
use adapter_terminal::terminal::render;

/// The rendered bytes with every `ESC [ … final` sequence taken out.
fn text_of(bytes: &[u8]) -> String {
    let s = String::from_utf8(bytes.to_vec()).unwrap();
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            assert_eq!(chars.next(), Some('['), "an escape that is not a CSI sequence");
            while let Some(c) = chars.next() {
                if ('\u{40}'..='\u{7e}').contains(&c) {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[test]
fn a_known_grid_renders_as_its_80_by_25_cells() {
    let mut s = Screen::default();
    s.window_box(10, 3, 40, 8, "Банк");
    s.write("Ваш рахунок");
    // the inside is 29 columns (11 to 39): "xy" ends row 6, and Crt wraps "z" to the window's left edge on row 7 (1400:0526-0534)
    s.write_at(28, 2, "xyz");
    let mut out = Vec::new();
    render(&s, &mut out).unwrap();
    let text = text_of(&out);
    let rows: String = (1..=ROWS).map(|r| s.row_text(r)).collect();
    assert_eq!(text, rows, "the terminal gets exactly the 25 rows of 80 cells");
    assert_eq!(rows.chars().count(), usize::from(COLS) * usize::from(ROWS));
    // DrawWindowBox (0DB6:0662): the frame one row down (Window(1, 2, 80, 25)), the title at x1 + (x2 - x1 - 6) div 2 = 22
    let top = format!("┌{} Банк {}┐", "─".repeat(11), "─".repeat(12));
    assert_eq!(s.row_text(4).chars().skip(9).take(31).collect::<String>(), top);
    assert!(s.row_text(5).contains("│Ваш рахунок"), "the inside starts on the row under the frame: {}", s.row_text(5));
    assert!(!text.chars().any(|c| c.is_control()), "a control character outside an escape sequence");
    assert_eq!((s.cell(38, 6).ch, s.cell(39, 6).ch, s.cell(11, 7).ch, s.cell(40, 6).ch), ('x', 'y', 'z', '│'));
}

/// `Window(11, 3, 20, 6)`: ten columns and four rows, filled with `.` so a blank can be told from an untouched cell.
fn small_window() -> Screen {
    let mut s = Screen::default();
    (3..=6).for_each(|row| s.write_at(11, row, ".........."));
    s.window(11, 3, 20, 6);
    s
}

fn window_rows(s: &Screen) -> Vec<String> {
    (3..=6).map(|r| s.row_text(r).chars().skip(10).take(10).collect()).collect()
}

/// Crt's `Write` steps the column after each character and, past WindMax.X, goes to WindMin.X on the next row at once
/// (1400:04A4-04B0, 1400:0526-0534): the wrap is not deferred to the next character.
#[test]
fn a_write_past_the_right_edge_wraps_to_the_next_row() {
    let mut s = small_window();
    s.write("ABCDEFGHIJ");
    assert_eq!(s.cursor(), (11, 4), "the cursor moves on as soon as the last column is written");
    s.write("KL");
    assert_eq!(window_rows(&s), ["ABCDEFGHIJ", "KL........", "..........", ".........."]);
    assert_eq!(s.cursor(), (13, 4));
    assert_eq!(s.cell(21, 3).ch, ' ', "nothing is written right of the window");
}

/// The bottom-right cell: the character is written, then the feed at 1400:04D4 scrolls the window up one row with INT 10h
/// AX=0601h and BH=TextAttr (1400:04DC-04EF), so the new last row is blank in the current colours. Cells outside the window stay.
#[test]
fn a_write_into_the_bottom_right_cell_scrolls_the_window() {
    let mut s = small_window();
    s.write_at(1, 1, "top");
    s.colour(2);
    s.background(1);
    s.write_at(1, 4, "0123456789");
    assert_eq!(window_rows(&s), ["..........", "..........", "0123456789", "          "]);
    assert_eq!((s.cell(11, 6).fg, s.cell(11, 6).bg), (2, 1));
    assert_eq!(s.cursor(), (11, 6), "the cursor stays on the last row, at the left edge");
    assert_eq!(s.row_text(2), " ".repeat(80), "the row above the window is not scrolled into");
    assert_eq!(s.cell(10, 5).ch, ' ');
}

/// `WriteLn` is CR LF through the same feed (1400:0474-0479, 1400:04D4): on the last row it scrolls.
#[test]
fn a_newline_on_the_bottom_row_scrolls_the_window() {
    let mut s = small_window();
    s.write_at(1, 1, "first");
    s.write_at(1, 4, "last");
    s.newline();
    assert_eq!(window_rows(&s), ["..........", "..........", "last......", "          "]);
    assert_eq!(s.cursor(), (11, 6));
}

/// Crt's line editor erases with BS, space, BS (1400:03EF-03FB). At WindMin.X the BS does not move (1400:04B9-04BD), so the
/// space blanks the cell under the cursor and the second BS brings the cursor back: after a wrap, Backspace blanks column 1 of
/// the new row and never reaches the row above (PR-148 r1 SPEC 2).
#[test]
fn backspace_at_the_left_edge_blanks_the_cell_and_stays() {
    let mut s = small_window();
    s.write("ABCDEFGHIJ");
    assert_eq!(s.cursor(), (11, 4));
    s.colour(2);
    s.back();
    assert_eq!(window_rows(&s), ["ABCDEFGHIJ", " .........", "..........", ".........."]);
    assert_eq!((s.cell(11, 4).fg, s.cursor()), (2, (11, 4)));
}

/// `GotoXY` ignores a position outside the window (1400:021F-0239); the cursor stays where it was (KOM-141 B9).
#[test]
fn goto_outside_the_window_is_ignored() {
    let mut s = small_window();
    s.goto(3, 2);
    for (x, y) in [(11, 1), (1, 5), (0, 1), (1, 0), (255, 255)] {
        s.goto(x, y);
        assert_eq!(s.cursor(), (13, 4), "goto({x}, {y})");
    }
    s.write_at(80, 25, "x");
    assert_eq!(s.cell(13, 4).ch, 'x', "the write goes to the cursor, as Write after an ignored GotoXY does");
}

#[test]
fn a_control_or_invisible_character_never_reaches_the_terminal_raw() {
    let mut s = Screen::default();
    s.write("\u{1b}]0;pwned\u{7}\u{9b}\u{202e}\u{2066}\u{feff}a");
    let mut out = Vec::new();
    render(&s, &mut out).unwrap();
    let text = text_of(&out);
    assert!(text.starts_with("←]0;pwned•\\x9b\\u{202e}\\u{2066}\\u{feff}a"), "{text}");
}

#[derive(Clone, Default)]
struct Shared(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
impl std::io::Write for Shared {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// No rows: every id is unknown, as `MessagesUk` answers an id it lacks. The cue test draws nothing.
struct NoRows;
impl app::ports::Messages for NoRows {
    fn text(&self, id: app::ports::MessageId, _: &[app::ports::Param]) -> Result<String, app::ports::MessageError> {
        Err(app::ports::MessageError::UnknownId(id))
    }
    fn param(&self, p: &app::ports::Param) -> Result<String, app::ports::MessageError> {
        panic!("NoRows: the cue test shows no parameter, got {p:?}")
    }
}

/// `Beep` is `Write(#7)` (0DB6:01BC): one BEL (KOM-143 Q3).
#[test]
fn the_beep_rings_the_bell_once() {
    use app::ports::{Presenter, SoundCue};
    let out = Shared::default();
    let terminal = adapter_terminal::Terminal::new(Box::new(NoRows), Box::new(out.clone()));
    terminal.presenter().cue(SoundCue::Beep);
    assert_eq!(*out.0.lock().unwrap(), b"\x07");
}

/// KOM-143 Q2: with no audio device the speaker rings one BEL each time sound starts from silence. A new pitch while a tone
/// runs and `Sound` of 18 Hz or less (which `Crt.Sound` ignores, 1400:02D2) ring nothing.
#[test]
fn the_terminal_speaker_rings_once_per_start_from_silence() {
    use app::ports::Speaker;
    let out = Shared::default();
    let terminal = adapter_terminal::Terminal::new(Box::new(NoRows), Box::new(out.clone()));
    let mut speaker = terminal.speaker();
    speaker.sound(10); // ignored, still silent
    speaker.no_sound();
    assert_eq!(out.0.lock().unwrap().len(), 0, "silence rings nothing");
    for hz in [1200, 1100, 1000] {
        speaker.sound(hz); // the year-end run: one start
    }
    speaker.no_sound();
    speaker.sound(1000); // a box click
    speaker.no_sound();
    speaker.no_sound();
    assert_eq!(*out.0.lock().unwrap(), b"\x07\x07");
}

/// R28: the cue test sends no parameter, so the stub refuses one (`MessagesUk` takes any).
#[test]
#[should_panic(expected = "NoRows:")]
fn the_stub_refuses_a_bare_parameter() {
    use app::ports::Messages;
    let _ = NoRows.param(&app::ports::Param::Int(3));
}
