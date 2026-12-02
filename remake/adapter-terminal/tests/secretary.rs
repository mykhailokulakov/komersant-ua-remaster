//! KOM-245 (R): the secretary's report (`spec/turn-calendar.md` rule 28, 0000:5294-5747) drawn into the 80 × 25 buffer.
//! The remake's `DrawWindow(8, 9, 72, 22)` (`U0DB6.DrawWindow`, 0DB6:0662) (R57; the original's y2 is 19) draws one row down, so the frame is on rows 10 to 23
//! and the inside is `Window(9, 11, 71, 22)`: window cell (x, y) is screen cell (x + 8, y + 10), 63 columns and 12 rows.
use adapter_terminal::draw::Canvas;
use app::ports::{Line, MessageError, MessageId, Messages, Param, View};

/// The report's rows as the uk catalogue holds them; R28: like `MessagesUk`, any other id is `UnknownId`.
struct Rows;
impl Messages for Rows {
    fn text(&self, id: MessageId, params: &[Param]) -> Result<String, MessageError> {
        let row = match id.0 {
            "str_0000_50dd" => "Секретар",
            "str_0000_50e7" => "На ",
            "str_0000_510b" => "опалення будинку й ",
            "str_0000_511d" => "енергетичну установку в цьому місяці",
            "str_0000_5144" => "знадобиться ",
            "str_0000_5151" => " барелів нафти",
            "str_0000_515f" => "Вам мають повернути гроші ",
            "str_0000_517a" => "-го числа.",
            "str_0000_5182" => "Ви маєте повернути гроші ",
            "str_0000_519c" => "Вашу справу розглядає суд",
            "str_0000_51c7" => "Ваш день народження ",
            "str_0000_51da" => "Лікар каже, що Вам треба полежати ще ",
            "str_0000_5217" => " деньків.",
            "str_0000_5221" => "---------------------------------------------",
            "str_0000_524f" => "              Куплено       Продано        Результат",
            "str_0000_5284" => "Нафта  ",
            "str_0000_528c" => "Земля  ",
            _ => return Err(MessageError::UnknownId(id)),
        };
        let mut out = String::from(row);
        for p in params {
            out.push_str(&self.param(p)?);
        }
        Ok(out)
    }
    fn param(&self, p: &Param) -> Result<String, MessageError> {
        match p {
            Param::Int(n) => Ok(n.to_string()),
            Param::Text(t) => Ok(t.clone()),
            Param::Money(m) => panic!("Rows: these tests give the table as text, got {m:?}"),
        }
    }
}

#[test]
fn the_stub_rejects_an_unknown_id() {
    let unknown = MessageId("str_0000_5206");
    assert_eq!(Rows.text(unknown, &[]), Err(MessageError::UnknownId(unknown)));
}

#[test]
#[should_panic(expected = "give the table as text")]
fn the_stub_rejects_money() {
    let _ = Rows.param(&Param::Money(domain::money::format_money(domain::real48::Real48::ZERO, false).unwrap()));
}

fn text(s: &str) -> Param {
    Param::Text(s.into())
}

fn oil_line() -> Line {
    Line::with("str_0000_5144", vec![text("  7")]).then(Line::msg("str_0000_5151"))
}

fn birthday() -> Line {
    Line::with("str_0000_51c7", vec![text("14-12")])
}

fn draw(reminders: Vec<Line>) -> Canvas {
    let oil = [text("    12"), text("     3"), text("-1234 гривні")];
    let land = [text("     0"), text("     0"), text("0 гривень")];
    let mut c = Canvas::default();
    c.show(&View::Secretary { reminders, oil, land }, &Rows).unwrap();
    c
}

/// The window's row `y` (1 to 12), its 63 columns.
fn window_row(c: &Canvas, y: u8) -> String {
    c.screen.row_text(y + 10).chars().skip(8).take(63).collect()
}

fn padded(s: &str) -> String {
    format!("{s:<63}")
}

/// A short report: the frame and its title, the lines in colour 3, the table in colour 0 with the widths 14, 14 and 15
/// (0000:5613, 5645, 5677), so the three numbers end at window columns 21, 35 and 50.
#[test]
fn a_seven_line_report_fills_the_window_from_its_top() {
    let heating = Line::msg("str_0000_50e7").then(Line::msg("str_0000_511d"));
    let c = draw(vec![heating, oil_line(), birthday()]);
    let s = &c.screen;
    assert_eq!((s.cell(8, 10).ch, s.cell(72, 10).ch, s.cell(8, 23).ch, s.cell(72, 23).ch), ('┌', '┐', '└', '┘'));
    assert!(s.row_text(10).contains(" Секретар "), "{}", s.row_text(10));
    let want = [
        "На енергетичну установку в цьому місяці",
        "знадобиться   7 барелів нафти",
        "Ваш день народження 14-12",
        "---------------------------------------------",
        "              Куплено       Продано        Результат",
        "Нафта              12             3   -1234 гривні",
        "Земля               0             0      0 гривень",
        "",
        "",
    ];
    for (y, line) in (1..).zip(want) {
        assert_eq!(window_row(&c, y), padded(line), "window row {y}");
    }
    let row6 = window_row(&c, 6);
    let up_to = |n: usize| row6.chars().take(n).collect::<String>();
    assert!(up_to(21).ends_with("12") && up_to(35).ends_with(" 3") && up_to(50).ends_with("гривні"), "{row6:?}");
    assert_eq!((s.cell(9, 11).fg, s.cell(9, 14).fg, s.cell(9, 15).fg), (3, 3, 0), "colour 3, then 0 from the header");
}

/// R57 (rule 28.3's departure): the longest report, 11 lines, shows every line, first to last, and nothing scrolls; the
/// original's 9-row window lost lines 1 to 3. The frame's bottom stays on row 23, above the key bar.
#[test]
fn an_eleven_line_report_shows_every_line() {
    let heating = Line::msg("str_0000_50e7").then(Line::msg("str_0000_510b")).then(Line::msg("str_0000_511d"));
    let lent = Line::with("str_0000_515f", vec![Param::Int(5)]).then(Line::msg("str_0000_517a"));
    let credit = Line::with("str_0000_5182", vec![Param::Int(6)]).then(Line::msg("str_0000_517a"));
    let court = Line::msg("str_0000_519c");
    let sick = Line::with("str_0000_51da", vec![Param::Int(5)]).then(Line::msg("str_0000_5217"));
    let c = draw(vec![heating, oil_line(), lent, credit, court, birthday(), sick]);
    let want = [
        "На опалення будинку й енергетичну установку в цьому місяці",
        "знадобиться   7 барелів нафти",
        "Вам мають повернути гроші 5-го числа.",
        "Ви маєте повернути гроші 6-го числа.",
        "Вашу справу розглядає суд",
        "Ваш день народження 14-12",
        "Лікар каже, що Вам треба полежати ще 5 деньків.",
        "---------------------------------------------",
        "              Куплено       Продано        Результат",
        "Нафта              12             3   -1234 гривні",
        "Земля               0             0      0 гривень",
        "",
    ];
    for (y, line) in (1..).zip(want) {
        assert_eq!(window_row(&c, y), padded(line), "window row {y}");
    }
    assert_eq!(c.screen.cell(8, 23).ch, '└', "the frame's bottom");
}
