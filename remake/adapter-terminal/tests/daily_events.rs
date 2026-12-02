//! KOM-162 case 9 (R): tick step 4.8 saves the screen before the daily events and puts it back after them
//! (`spec/turn-calendar.md` rule 4.8, 0000:198E-19CF), so the main screen comes back after the chain.
use adapter_terminal::draw::Canvas;
use adapter_terminal::screen::ROWS;
use app::ports::{Line, MessageError, MessageId, Messages, Panel, Param, View};
use domain::money::format_money;
use domain::real48::Real48;

/// The ids these views show. R28: like `MessagesUk`, an id outside its catalogue is `UnknownId`.
const KNOWN: [&str; 10] =
    ["rmk_hint_line", "str_0000_1a55", "str_0000_10e3", "ds_0570", "ds_0544", "str_0000_1106", "str_05d0_0dce", "str_05d0_0de5", "str_05d0_143c", "str_05d0_147d"];

/// Each known row's text is its id, so every view draws something.
struct Ids;
impl Messages for Ids {
    fn text(&self, id: MessageId, _: &[Param]) -> Result<String, MessageError> {
        if KNOWN.contains(&id.0) {
            Ok(id.0.to_string())
        } else {
            Err(MessageError::UnknownId(id))
        }
    }
    fn param(&self, p: &Param) -> Result<String, MessageError> {
        match p {
            Param::Money(m) => Ok(m.number().to_string()),
            _ => panic!("Ids: only money parameters are scripted here, got {p:?}"),
        }
    }
}

/// R28: the stub refuses an id it does not hold, and a view that shows one fails to draw.
#[test]
fn the_stub_rejects_an_unknown_id() {
    let unknown = MessageId("test_unknown_row");
    assert_eq!(Ids.text(unknown, &[]), Err(MessageError::UnknownId(unknown)));
    let mistyped = View::MessageBox { title: Line::msg("str_05d0_0dce"), text: Line::msg("test_unknown_row") };
    assert_eq!(Canvas::default().show(&mistyped, &Ids), Err(MessageError::UnknownId(unknown)));
}

fn rows(c: &Canvas) -> Vec<String> {
    (1..=ROWS).map(|r| c.screen.row_text(r)).collect()
}

fn main_screen() -> Canvas {
    let mut c = Canvas::default();
    c.show(&View::MainScreen, &Ids).unwrap();
    let panel = Panel { day: 10, month: 3, year: 2000, weekday: 5, weekday_colour: 5, blank_rows: false, stats: vec![Line::msg("str_0000_1106")] };
    c.show(&View::Panel(panel), &Ids).unwrap();
    c
}

/// A box drawn and still open when the chain ends (as a box of a later arm, or any window an arm draws) is gone after
/// `RestoreScreen`: all 25 rows are the main screen's again, and the window is (2,3,79,23) with the cursor at its home.
#[test]
fn the_main_screen_comes_back_after_the_chain() {
    let mut c = main_screen();
    let before = rows(&c);
    c.show(&View::SaveScreen, &Ids).unwrap();
    let condolences = View::MessageBox { title: Line::msg("str_05d0_0dce"), text: Line::msg("str_05d0_0de5") };
    c.show(&condolences, &Ids).unwrap();
    assert_ne!(rows(&c), before, "the box is drawn over the main screen");
    c.show(&View::RestoreScreen, &Ids).unwrap();
    assert_eq!(rows(&c), before);
    assert_eq!(c.screen.cursor(), (2, 3), "Window(2, 3, 79, 23) homes the cursor (0000:19B7)");
    // the window is 78 columns by 21 rows: its last cell is window (78, 21), screen (79, 23); one more column or row is outside
    c.screen.goto(79, 21);
    c.screen.goto(78, 22);
    assert_eq!(c.screen.cursor(), (2, 3), "GotoXY outside the window is ignored");
    c.screen.goto(78, 21);
    assert_eq!(c.screen.cursor(), (79, 23), "the window's bottom-right corner");
}

/// KOM-169 (R, coordinator on KOM-169): a text that starts with a parameter, E29's «Сводка» / `FormatMoney(lost, 0)` + « акр.
/// земли …» (05D0:3B34-3B62), draws the parameter first, at the box's text column (one blank after the left border,
/// `Write(' ' + text)`, 0DB6:08B1), then the row. The number has no width padding in a box (KOM-207, R40 item 1).
#[test]
fn a_box_text_that_starts_with_a_number_draws_the_number_first() {
    let mut c = main_screen();
    let lost = format_money(Real48::from_i32(3), false).unwrap();
    let text = Line::param(Param::Money(lost.clone())).then(Line::msg("str_05d0_147d"));
    c.show(&View::MessageBox { title: Line::msg("str_05d0_143c"), text }, &Ids).unwrap();
    let want = format!("│ {}str_05d0_147d", lost.number().trim_start());
    assert!(rows(&c).iter().any(|r| r.contains(&want)), "{want:?} in {:#?}", rows(&c));
}

/// R28: the stub formats only money parameters, which is all these views send.
#[test]
#[should_panic(expected = "only money parameters")]
fn the_stub_rejects_a_parameter_it_is_not_given() {
    let _ = Ids.param(&Param::Int(3));
}
