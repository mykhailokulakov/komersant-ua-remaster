//! KOM-210 (R42, R44): the main screen's hint line for the keys the key bar does not show. It sits on screen row 1 between the
//! credit line's two texts, covers nothing else the main screen draws, and is back after every window that closes over it.
use adapter_messages::MessagesUk;
use adapter_terminal::draw::Canvas;
use adapter_terminal::screen::{Screen, COLS, ROWS};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use app::ports::presenter::{HINT_LINE, MAIN_TITLE};
use app::ports::{Line, MessageError, MessageId, Messages, Param, View};

/// The text R44, R52 and R54 rule, with the pause's key (KOM-246) and single spaces (R49 Q6), typed here rather than read from
/// the catalogue.
const HINT: &str = "Tab-Швидкість Del-Звук 8-Рекорди 0-Пауза";
/// The same four items two spaces apart, the form R49 Q6 keeps only if it fits.
const DOUBLE_SPACED: &str = "Tab-Швидкість  Del-Звук  8-Рекорди  0-Пауза";
/// The first column: centred in columns 20-60 (41 wide), the 40 characters leave 1, 0 of them before it.
const HINT_COL: usize = 20;
/// «Rada Ltd.» ends at column 10, «1991» starts at column 75.
const CREDIT_END: usize = 10;
const YEAR_COL: usize = 75;

/// `MessagesUk` with the hint line's text replaced by a stand-in. R28: it refuses every text the catalogue refuses for that row.
/// The stand-in goes into the real `rmk_hint_line` row (its context, so its stated window, and its speaker), and the row is
/// put through the catalogue tool's own `check_remake` and `lint`: no uk, a Russian letter, too wide for the window.
struct Hint(MessagesUk, &'static str);
impl Hint {
    fn new(text: &'static str) -> Hint {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/catalogue");
        let mut row = catalogue::load_remake(&dir).unwrap().into_iter().find(|r| r.id == HINT_LINE.0).expect("rmk_hint_line row");
        row.uk = text.into();
        let rows = [row];
        let mut errors = catalogue::check_remake(&rows, &[]);
        errors.extend(catalogue::lint(&rows, &[], &BTreeMap::new(), &BTreeSet::new()).errors);
        assert!(errors.is_empty(), "Hint: the catalogue refuses {text:?}: {errors:?}");
        Hint(uk(), text)
    }
}
impl Messages for Hint {
    fn text(&self, id: MessageId, params: &[Param]) -> Result<String, MessageError> {
        if id == HINT_LINE {
            Ok(self.1.into())
        } else {
            self.0.text(id, params)
        }
    }
    fn param(&self, p: &Param) -> Result<String, MessageError> {
        self.0.param(p)
    }
}

/// The credit line (`DrawCreditsAndKeyBar`, 0AB6:0C5C), before `DrawMainScreen`.
fn credits(m: &dyn Messages) -> Canvas {
    let mut c = Canvas::default();
    for id in ["str_0ab6_0c4b", "str_0ab6_0c55"] {
        c.show(&View::Text(Line::msg(id)), m).unwrap();
    }
    c
}

/// The credit line, then `DrawMainScreen`.
fn main_screen(m: &dyn Messages) -> Canvas {
    let mut c = credits(m);
    c.show(&View::MainScreen, m).unwrap();
    c
}

fn uk() -> MessagesUk {
    MessagesUk::new().unwrap()
}

#[test]
fn the_catalogue_holds_the_ruled_text() {
    assert_eq!(uk().text(HINT_LINE, &[]).unwrap(), HINT);
}

/// R49 Q6's condition: the double-spaced line (43) does not fit the 41 columns, so the items are one space apart (40).
#[test]
fn the_double_spaced_line_does_not_fit_so_single_spaces_are_used() {
    assert_eq!((DOUBLE_SPACED.chars().count(), HINT.chars().count()), (43, 40));
    assert_eq!(DOUBLE_SPACED.replace("  ", " "), HINT);
    assert!(std::panic::catch_unwind(|| Hint::new(DOUBLE_SPACED)).is_err(), "the catalogue refuses the double-spaced line");
}

/// The main screen lists the line's id with its title, in print order: the line is drawn first.
#[test]
fn the_main_screen_view_lists_the_line_first() {
    assert_eq!(View::MainScreen.ids(), [HINT_LINE, MAIN_TITLE]);
}

#[test]
#[should_panic(expected = "has no uk")]
fn the_fake_refuses_an_empty_text() {
    Hint::new("");
}

#[test]
#[should_panic(expected = "Russian letter")]
fn the_fake_refuses_a_russian_letter() {
    Hint::new("Звук ы");
}

#[test]
#[should_panic(expected = "the limit is 41")]
fn the_fake_refuses_a_text_wider_than_the_span() {
    Hint::new("123456789012345678901234567890123456789012");
}

/// Row 1 is « Rada Ltd.», the hint at column 20 in colour 7 on 0, and «1991» at column 75. Every other cell of rows 1 and 25,
/// which `DrawMainScreen` does not draw, is what it was before the main screen; rows 2 to 24 are what the main screen draws
/// with a one-blank line.
#[test]
fn the_line_sits_between_the_credits_and_covers_nothing() {
    let c = main_screen(&uk());
    let mut row1 = format!(" Rada Ltd.{}", " ".repeat(HINT_COL - CREDIT_END - 1));
    row1.push_str(HINT);
    row1.push_str(&" ".repeat(YEAR_COL - 1 - row1.chars().count()));
    row1.push_str("1991 ");
    row1.push(' ');
    assert_eq!(c.screen.row_text(1), row1);
    for col in HINT_COL..HINT_COL + HINT.chars().count() {
        let cell = c.screen.cell(col as u8, 1);
        assert_eq!((cell.fg, cell.bg), (7, 0), "column {col}");
    }
    let (before, without) = (credits(&uk()), main_screen(&Hint::new(" ")));
    for row in 1..=ROWS {
        let expected = if row == 1 || row == ROWS { &before } else { &without };
        for col in 1..=COLS {
            let in_line = row == 1 && (HINT_COL..HINT_COL + HINT.chars().count()).contains(&usize::from(col));
            if !in_line {
                assert_eq!(c.screen.cell(col, row), expected.screen.cell(col, row), "cell {col}, {row}");
            }
        }
    }
}

/// The views that follow the main screen see the window and colours `DrawMainScreen` leaves (0000:5B36-5B4C), as before.
#[test]
fn the_line_leaves_the_main_window_and_colours_as_they_were() {
    let (c, without) = (main_screen(&uk()), main_screen(&Hint::new(" ")));
    let state = |s: &Screen| (s.fg, s.bg, s.cursor(), s.where_xy());
    assert_eq!(state(&c.screen), state(&without.screen));
}

/// A text of the full span (41) starts at column 20 and ends at 60.
#[test]
fn a_full_span_line_fills_columns_20_to_60() {
    let c = main_screen(&Hint::new("12345678901234567890123456789012345678901"));
    let row: Vec<char> = c.screen.row_text(1).chars().collect();
    assert_eq!((row[18], row[19], row[59], row[60]), (' ', '1', '1', ' '));
}

/// Every cell, character and colours, is the main screen's (the restores copy cells; the window and cursor may differ).
fn same_cells(a: &Screen, b: &Screen) -> bool {
    (1..=ROWS).all(|row| (1..=COLS).all(|col| a.cell(col, row) == b.cell(col, row)))
}

/// The windows that close over the main screen: a message box (0DB6:0A56-0A9C), the year end's charts (0AB6:1A3C), the
/// score table (0DB6:43CF), tick step 4.8's restore (0000:19BC) and the pause (KOM-246). Each draws over the screen and puts the main screen back,
/// line and all: every cell is compared, so a restore that is skipped leaves the window and fails.
#[test]
fn the_line_is_back_after_each_window_closes() {
    let m = uk();
    let mut c = main_screen(&m);
    let main = c.screen.clone();
    assert!(main.row_text(1).contains(HINT));

    c.show(&View::MessageBox { title: Line::msg("str_05d0_0dce"), text: Line::msg("str_05d0_0de5") }, &m).unwrap();
    c.close_box();
    assert!(same_cells(&c.screen, &main), "message box");

    c.show(&View::Text(Line::msg("str_0ab6_12e1")), &m).unwrap();
    c.show(&View::MainScreenRestore, &m).unwrap();
    assert!(same_cells(&c.screen, &main), "charts");

    c.show(&View::SaveScreen, &m).unwrap();
    c.show(&View::HighScores { year: 1999, rows: vec![], highlight: None }, &m).unwrap();
    c.show(&View::HighScoresClose, &m).unwrap();
    assert!(same_cells(&c.screen, &main), "score table");

    c.show(&View::MessageBox { title: Line::msg("str_05d0_0dce"), text: Line::msg("str_05d0_0de5") }, &m).unwrap();
    c.show(&View::RestoreScreen, &m).unwrap();
    assert!(same_cells(&c.screen, &main), "tick step 4.8");

    c.show(&View::PauseBegin, &m).unwrap();
    c.show(&View::Pause { secs: 3 }, &m).unwrap();
    assert!(!c.screen.row_text(12).eq(&main.row_text(12)), "the pause drew over the screen");
    c.show(&View::PauseEnd, &m).unwrap();
    assert!(same_cells(&c.screen, &main), "the pause (0000:59D3-5A10)");
}
