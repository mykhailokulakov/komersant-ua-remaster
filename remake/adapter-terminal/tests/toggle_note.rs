//! KOM-331 (R67): the speed and sound toggles' note, one line on screen row 22, centred, in colour 14 on black, and the cells
//! under it put back when it ends, when a second note replaces it, or before any other view but the panel draws.
use adapter_terminal::draw::Canvas;
use app::ports::{MessageError, MessageId, Messages, Param, View, SOUND_OFF_NOTE, SPEED_NORMAL_NOTE};

struct Rows;
impl Messages for Rows {
    fn text(&self, id: MessageId, _: &[Param]) -> Result<String, MessageError> {
        Ok(match id.0 {
            "rmk_speed_normal" => "Швидкість: звичайна",
            "rmk_sound_off" => "Звук вимкнено",
            _ => return Err(MessageError::UnknownId(id)),
        }
        .into())
    }
    fn param(&self, p: &Param) -> Result<String, MessageError> {
        panic!("Rows: the note shows no parameter, got {p:?}")
    }
}

#[test]
fn the_stub_rejects_an_unknown_id() {
    let unknown = MessageId("test_unknown_row");
    assert_eq!(Rows.text(unknown, &[]), Err(MessageError::UnknownId(unknown)));
}

/// A screen of «▒» on blue, as the main screen's background, so every cell the note touches is known.
fn background() -> Canvas {
    let mut c = Canvas::default();
    c.screen.background(1);
    c.screen.colour(7);
    c.screen.write(&"▒".repeat(80 * 25 - 1));
    c
}

fn cols(c: &Canvas, row: u8, from: u8, to: u8) -> String {
    c.screen.row_text(row).chars().skip(usize::from(from) - 1).take(usize::from(to - from + 1)).collect()
}

/// « Швидкість: звичайна » is 21 cells: (80 - 21) div 2 + 1 = 30, so columns 30 to 50, in 14 on 0; columns 29 and 51 and the
/// rows around it are untouched. The end puts every cell back.
#[test]
fn the_note_is_centred_on_row_22_and_its_end_restores_the_screen() {
    let mut c = background();
    let before = c.screen.clone();
    c.show(&View::ToggleNote { text: SPEED_NORMAL_NOTE }, &Rows).unwrap();
    assert_eq!(cols(&c, 22, 29, 51), "▒ Швидкість: звичайна ▒");
    assert!((30..=50).all(|x| (c.screen.cell(x, 22).fg, c.screen.cell(x, 22).bg) == (14, 0)));
    assert_eq!(c.screen.cell(29, 22), before.cell(29, 22));
    assert_eq!((c.screen.row_text(21), c.screen.row_text(23)), (before.row_text(21), before.row_text(23)));
    c.show(&View::ToggleNoteEnd, &Rows).unwrap();
    assert_eq!(c.screen, before);
    c.show(&View::ToggleNoteEnd, &Rows).unwrap();
    assert_eq!(c.screen, before, "an end without a note draws nothing");
}

/// A second press replaces the note: « Звук вимкнено » (15 cells) at columns 33 to 47, and columns 30 to 32 and 48 to 50 are
/// back to what they were.
#[test]
fn a_second_note_replaces_the_first() {
    let mut c = background();
    let before = c.screen.clone();
    c.show(&View::ToggleNote { text: SPEED_NORMAL_NOTE }, &Rows).unwrap();
    c.show(&View::ToggleNote { text: SOUND_OFF_NOTE }, &Rows).unwrap();
    assert_eq!(cols(&c, 22, 30, 50), "▒▒▒ Звук вимкнено ▒▒▒");
    c.show(&View::ToggleNoteEnd, &Rows).unwrap();
    assert_eq!(c.screen, before);
}

/// Any other view but the panel first puts the cells back, so a saved screen never holds the note; the note stays live and is
/// drawn again after the restore (the daily `SaveScreen` … `RestoreScreen`, review round 1 blocking 1), and its end then gives
/// the screen before it.
#[test]
fn another_view_hides_the_note_and_the_restore_brings_it_back() {
    let mut c = background();
    let before = c.screen.clone();
    c.show(&View::ToggleNote { text: SOUND_OFF_NOTE }, &Rows).unwrap();
    let cells = |s: &adapter_terminal::screen::Screen| -> Vec<_> { (1..=25).flat_map(|y| (1..=80).map(move |x| (x, y))).map(|(x, y)| s.cell(x, y)).collect() };
    let with_note = cells(&c.screen);
    c.show(&View::SaveScreen, &Rows).unwrap();
    assert_eq!(cells(&c.screen), cells(&before));
    c.show(&View::RestoreScreen, &Rows).unwrap();
    assert_eq!(cells(&c.screen), with_note, "the note is drawn again");
    c.show(&View::ToggleNoteEnd, &Rows).unwrap();
    assert_eq!(cells(&c.screen), cells(&before));
}
