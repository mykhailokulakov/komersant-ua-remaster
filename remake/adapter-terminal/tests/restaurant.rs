use adapter_terminal::draw::Canvas;
use app::ports::{MessageError, MessageId, Messages, Param, View};

struct Title;
impl Messages for Title {
    fn text(&self, id: MessageId, _: &[Param]) -> Result<String, MessageError> {
        match id.0 {
            "str_05d0_01f4" => Ok("Color Music".into()),
            _ => Err(MessageError::UnknownId(id)),
        }
    }
    fn param(&self, p: &Param) -> Result<String, MessageError> {
        panic!("Title: the window shows no parameter, got {p:?}")
    }
}

#[test]
fn the_stub_rejects_an_unknown_id() {
    let unknown = MessageId("test_unknown_row");
    assert_eq!(Title.text(unknown, &[]), Err(MessageError::UnknownId(unknown)));
}

fn window() -> Canvas {
    let mut c = Canvas::default();
    c.show(&View::ColorMusic, &Title).unwrap();
    c
}

fn colours(c: &mut Canvas, colour: u8, spots: &[(u8, u8)]) {
    c.show(&View::MusicColours { colour, spots: spots.to_vec() }, &Title).unwrap();
}

#[test]
fn the_window_is_drawn_with_its_title() {
    let c = window();
    let row = |r| c.screen.row_text(r).chars().skip(29).take(21).collect::<String>();
    assert_eq!(row(13), format!("┌──{}────┐", " Color Music "));
    assert_eq!(row(21), format!("└{}┘", "─".repeat(19)));
    assert_eq!(row(14), format!("│{}│", " ".repeat(19)));
}

#[test]
fn a_note_paints_its_row_and_its_spots() {
    let mut c = window();
    let before = c.screen.cell(35, 15);
    colours(&mut c, 3, &[(2, 1)]);
    assert!((31..=49).all(|x| c.screen.cell(x, 16).bg == 3 && c.screen.cell(x, 16).ch == ' '));
    assert_eq!((c.screen.cell(32, 14).ch, c.screen.cell(32, 14).bg, c.screen.cell(32, 14).fg), (' ', 3, 3));
    assert_eq!(c.screen.cell(35, 15), before);
    assert_ne!(c.screen.cell(31, 14).bg, 3);
}

#[test]
fn row_0_clears_from_the_cursor_and_colour_9_is_background_1() {
    let mut c = window();
    colours(&mut c, 3, &[(2, 1)]);
    colours(&mut c, 0, &[]);
    assert_eq!(c.screen.cell(32, 14).bg, 3, "the spot before the cursor stays");
    assert!((33..=49).all(|x| c.screen.cell(x, 14).bg == 0));
    colours(&mut c, 9, &[(5, 2)]);
    assert_eq!(c.screen.cell(35, 15).bg, 1);
}

#[test]
fn an_outside_spot_lands_at_the_cursor_and_the_last_cell_scrolls() {
    let mut c = window();
    colours(&mut c, 2, &[(4, 5), (20, 1)]);
    assert_eq!((c.screen.cell(34, 18).bg, c.screen.cell(35, 18).bg), (2, 2), "x = 20 writes after (4, 5)");
    colours(&mut c, 4, &[(19, 7)]);
    assert_eq!(c.screen.cell(49, 19).bg, 4, "scrolled up from row 20");
    assert_eq!(c.screen.cell(35, 17).bg, 2, "the (20, 1) spot moved up a row with the scroll");
    assert_eq!(c.screen.cell(49, 20).bg, 4, "the new last row is blank in the current background");
}

#[test]
fn text_background_sets_the_background_of_what_follows() {
    let mut c = window();
    colours(&mut c, 3, &[]);
    let before = c.screen.clone();
    c.show(&View::TextBackground(1), &Title).unwrap();
    assert_eq!((1..=25).map(|r| c.screen.row_text(r)).collect::<Vec<_>>(), (1..=25).map(|r| before.row_text(r)).collect::<Vec<_>>());
    assert_eq!(c.screen.bg, 1);
    let (x, y) = c.screen.cursor();
    c.show(&View::Text(app::ports::Line::msg("str_05d0_01f4")), &Title).unwrap();
    assert_eq!(c.screen.cell(x, y).bg, 1);
}

#[test]
#[should_panic(expected = "Title:")]
fn the_stub_refuses_a_bare_parameter() {
    let _ = Title.param(&Param::Int(3));
}
