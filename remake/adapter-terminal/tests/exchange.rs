//! KOM-244 (R): the exchange's window «Біржа» drawn into the 80 × 25 buffer (0000:33B1-35D5, `spec/exchange.md` rules 1 and 25),
//! from checklist S4 (`spec/checklist.md` S4, run `checklist-s04`): on 1 January 2000 the window shows land 227 and oil 36, then
//! the holiday box. `DrawWindow(7, 9, 73, 20)` inside the main loop's window puts the frame on screen row 10 and the inside from column 8 and row 11,
//! as the recorded screen has them.
use adapter_terminal::draw::Canvas;
use adapter_terminal::terminal::edit_line;
use app::ports::{CrtLine, Key, Line, MessageError, MessageId, Messages, Param, View};

/// The exchange's and the greeting's rows as the uk catalogue holds them; R28: like `MessagesUk`, any other id is `UnknownId`.
struct Rows;
impl Messages for Rows {
    fn text(&self, id: MessageId, _: &[Param]) -> Result<String, MessageError> {
        Ok(match id.0 {
            "str_0000_31da" => "Біржа",
            "str_0000_31e0" => "  ",
            "str_0000_31e3" => "____________________________________________________",
            "str_0000_3218" => "Z. Земля   -  ",
            "str_0000_3227" => " за акр",
            "str_0000_322f" => "N. Нафта   -  ",
            "str_0000_323e" => " за барель",
            "str_0000_3287" => "ESC - вихід без покупки; Z, N - покупка",
            "str_0000_32cf" => "Скільки акрів:",
            "str_0000_3374" => "Скільки барелів:",
            "str_0000_0041" => "Зі святом!",
            "str_0000_004f" => "З ",
            "ds_0002" => "Новим роком!",
            _ => return Err(MessageError::UnknownId(id)),
        }
        .into())
    }
    fn param(&self, p: &Param) -> Result<String, MessageError> {
        panic!("Rows: the exchange shows no parameter, got {p:?}")
    }
}

#[test]
#[should_panic(expected = "the exchange shows no parameter")]
fn the_stub_rejects_a_parameter() {
    let _ = Rows.param(&Param::Text("1".into()));
}

#[test]
fn the_stub_rejects_an_unknown_id() {
    let unknown = MessageId("test_unknown_row");
    assert_eq!(Rows.text(unknown, &[]), Err(MessageError::UnknownId(unknown)));
}

/// Screen columns 8 to 72, the window's inside.
fn inside(c: &Canvas, row: u8) -> String {
    c.screen.row_text(row).chars().skip(7).take(65).collect::<String>().trim_end().into()
}

/// Checklist S4's window: the month numbers, the January land and oil entries, the underline, the two price lines (the
/// recorded screen's rows, in uk), each number `:5`; the header in colour 0, the rows in 7, the price lines in 14. Then the
/// holiday box «Зі святом!» / «З Новим роком!» over it.
#[test]
fn checklist_s4_window_and_the_holiday_box() {
    let mut c = Canvas::default();
    c.show(&View::Exchange { land: vec![227], oil: vec![36], land_price: 227, oil_price: 36 }, &Rows).unwrap();
    assert!(c.screen.row_text(10).chars().skip(6).take(67).collect::<String>().contains(" Біржа "));
    assert_eq!(inside(&c, 11), "    1    2    3    4    5    6    7    8    9   10   11   12");
    assert_eq!(inside(&c, 12), "    227");
    assert_eq!(inside(&c, 13), "     36");
    assert_eq!(inside(&c, 14), "____________________________________________________");
    assert_eq!(inside(&c, 15), "Z. Земля   -    227 за акр");
    assert_eq!(inside(&c, 16), "N. Нафта   -     36 за барель");
    assert_eq!((c.screen.cell(12, 11).fg, c.screen.cell(12, 12).fg, c.screen.cell(8, 15).fg), (0, 7, 14));
    c.show(&View::Text(Line::msg("str_0000_3287")), &Rows).unwrap();
    assert_eq!(inside(&c, 18), "ESC - вихід без покупки; Z, N - покупка", "after the blank row");
    let greeting = Line::msg("str_0000_004f").then(Line::msg("ds_0002"));
    c.show(&View::MessageBox { title: Line::msg("str_0000_0041"), text: greeting }, &Rows).unwrap();
    let screen: Vec<String> = (1..=25).map(|r| c.screen.row_text(r)).collect();
    assert!(screen.iter().any(|r| r.contains(" Зі святом! ")) && screen.iter().any(|r| r.contains("З Новим роком!")), "{screen:#?}");
}

/// KOM-335: the hint ends its row (`WriteLn`) and each amount prompt does not (`WriteString`, `WriteEnd`; 0000:37FA, 0000:3C89),
/// so the amount typed through the real `edit_line` stays on the prompt's row, right after its colon.
#[test]
fn the_typed_amount_stays_on_the_prompts_row() {
    for (prompt, text) in [("str_0000_32cf", "Скільки акрів:"), ("str_0000_3374", "Скільки барелів:")] {
        let mut c = Canvas::default();
        c.show(&View::Exchange { land: vec![227], oil: vec![36], land_price: 227, oil_price: 36 }, &Rows).unwrap();
        c.show(&View::Text(Line::msg("str_0000_3287")), &Rows).unwrap();
        c.show(&View::Text(Line::msg(prompt)), &Rows).unwrap();
        c.start_entry();
        let mut line = CrtLine::default();
        line.start();
        for k in [Key::Char('2'), Key::Char('5'), Key::Enter] {
            edit_line(&mut line, k, 126, &mut c.screen);
        }
        let hint_row = (1..=25).find(|&r| inside(&c, r) == "ESC - вихід без покупки; Z, N - покупка").unwrap();
        let rows: Vec<String> = (hint_row..hint_row + 3).map(|r| inside(&c, r)).collect();
        assert_eq!(rows, ["ESC - вихід без покупки; Z, N - покупка".to_string(), format!("{text}25"), String::new()]);
    }
}
