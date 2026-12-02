//! KOM-243 (R): the market's window «Ринок» and its cursor drawn into the 80 × 25 buffer (0000:299B-2C58, `spec/market.md`
//! rules 2 and 4, F-4, F-5). `DrawWindow(15, 17 - catalogue_size, 65, 22)` leaves the window from column 16 and from two rows
//! below its top, so window cell (x, y) is screen cell (x + 15, y + 18 - catalogue_size).
use adapter_terminal::draw::Canvas;
use app::ports::{MarketColumn, MarketRow, MessageError, MessageId, Messages, Param, View};

/// The market's rows as the uk catalogue holds them; R28: like `MessagesUk`, any other id is `UnknownId`.
struct Rows;
impl Messages for Rows {
    fn text(&self, id: MessageId, _: &[Param]) -> Result<String, MessageError> {
        Ok(match id.0 {
            "str_0000_284c" => "Ринок",
            "str_0000_2852" => "A. Автомобілі                    D. Будинки",
            "str_0000_287b" => "____________________________________________",
            "str_0000_28a8" => ". ",
            "str_0000_28ab" => "   I   ",
            "str_0000_28b3" => "-кімн. -",
            "str_0000_28bc" => "Вибір товару - CR, Вихід без покупки - ESC",
            "ds_1705" => "ЛуАЗ-969    ",
            "ds_1712" => "Москвич-412 ",
            "ds_171f" => "Москвич-2141",
            "ds_172c" => "ВАЗ-2106    ",
            "ds_1739" => "ВАЗ-2109    ",
            "ds_1746" => "ГАЗ-24      ",
            "ds_1753" => "ГАЗ-3102    ",
            "ds_1760" => "Ауді        ",
            "ds_176d" => "Мерседес    ",
            "ds_177a" => "Форд        ",
            "ds_1787" => "Роллс-Ройс  ",
            _ => return Err(MessageError::UnknownId(id)),
        }
        .into())
    }
    fn param(&self, p: &Param) -> Result<String, MessageError> {
        panic!("Rows: the market shows no parameter, got {p:?}")
    }
}

#[test]
#[should_panic(expected = "the market shows no parameter")]
fn the_stub_rejects_a_parameter() {
    let _ = Rows.param(&Param::Text("1".into()));
}

#[test]
fn the_stub_rejects_an_unknown_id() {
    let unknown = MessageId("test_unknown_row");
    assert_eq!(Rows.text(unknown, &[]), Err(MessageError::UnknownId(unknown)));
}

fn row(car: &str, house: &str) -> MarketRow {
    MarketRow { car_price: car.into(), house_price: house.into() }
}

fn market(rows: Vec<MarketRow>) -> Canvas {
    let mut c = Canvas::default();
    c.show(&View::Market { rows }, &Rows).unwrap();
    c
}

fn show(c: &mut Canvas, column: MarketColumn, item: u8, lit: bool) {
    c.show(&View::MarketCell { column, item, lit }, &Rows).unwrap();
}

/// Screen columns 16 to 64, the window's inside.
fn inside(c: &Canvas, row: u8) -> String {
    c.screen.row_text(row).chars().skip(15).take(49).collect::<String>().trim_end().into()
}

/// Checklist S5's list (`spec/checklist.md` line 44): 7 rows, so the window's inside starts on screen row 12; heading, underline,
/// rows 1 to 7 on screen rows 14 to 20, a blank row, the help line on row 22. The cursor's first cell is item 1 of the cars at
/// window (4, 3), black on grey; Right unlights it in 14 on 1 and lights «-кімн. -» at window column 31.
#[test]
fn the_seven_row_window_and_its_lit_cell() {
    let prices = [("  7918", "   6676"), (" 19563", "  15331"), (" 27056", "  16325"), (" 39482", "  27771"), (" 46029", "  31117"), (" 57050", "  44711"), (" 65233", "  35352")];
    let mut c = market(prices.iter().map(|(a, b)| row(a, b)).collect());
    assert!(c.screen.row_text(11).chars().skip(15).take(51).collect::<String>().contains(" Ринок "));
    assert_eq!(inside(&c, 12), "A. Автомобілі                    D. Будинки");
    assert_eq!(inside(&c, 13), "____________________________________________");
    assert_eq!(inside(&c, 14), "1. ЛуАЗ-969    -  7918   I   1-кімн. -   6676");
    assert_eq!(inside(&c, 20), "7. ГАЗ-3102    - 65233   I   7-кімн. -  35352");
    assert_eq!(inside(&c, 21), "");
    assert_eq!(inside(&c, 22), "Вибір товару - CR, Вихід без покупки - ESC");
    assert_eq!((c.screen.cell(16, 12).fg, c.screen.cell(16, 14).fg, c.screen.cell(16, 22).fg), (5, 14, 4));
    show(&mut c, MarketColumn::Cars, 1, true);
    let lit = c.screen.cell(19, 14);
    assert_eq!((lit.ch, lit.fg, lit.bg), ('Л', 0, 7)); // TextBackground keeps bits 0 to 2: 15 is 7
    assert_eq!(inside(&c, 14), "1. ЛуАЗ-969    -  7918   I   1-кімн. -   6676");
    show(&mut c, MarketColumn::Cars, 1, false);
    show(&mut c, MarketColumn::Houses, 1, true);
    let (was, now) = (c.screen.cell(19, 14), c.screen.cell(46, 14));
    assert_eq!((was.ch, was.fg, was.bg), ('Л', 14, 1));
    assert_eq!((now.ch, now.fg, now.bg), ('-', 0, 7));
}

/// F-4: rows 10 and 11 print their number one digit wider (`Write(k:0)`), but the cursor writes at the fixed window columns 4
/// and 31, so their lit text starts one column left of the row's own: on row 10 «Форд» covers the blank after «10.».
#[test]
fn rows_ten_and_eleven_are_lit_one_column_left() {
    let mut c = market((0..11).map(|_| row(" 99999", "  99999")).collect());
    let (nine, ten) = (20 - 11 + 9, 20 - 11 + 10); // item k on screen row 20 - catalogue_size + k
    assert_eq!(inside(&c, ten), "10. Форд        - 99999   I   10-кімн. -  99999");
    show(&mut c, MarketColumn::Cars, 9, true);
    assert_eq!(inside(&c, nine), "9. Мерседес    - 99999   I   9-кімн. -  99999");
    show(&mut c, MarketColumn::Cars, 10, true);
    assert_eq!(inside(&c, ten), "10.Форд         - 99999   I   10-кімн. -  99999");
    show(&mut c, MarketColumn::Houses, 10, true);
    assert_eq!(inside(&c, ten), "10.Форд         - 99999   I   -кімн. - -  99999");
}

/// F-5: with 0 rows the window is `DrawWindow(15, 17, 65, 22)`: heading, underline, the blank row and the help line; the
/// cursor's cell, item 1 of the cars at window row 3, writes «ЛуАЗ-969» on the blank row above the help line.
#[test]
fn a_zero_row_list_lights_car_1_on_the_blank_row() {
    let mut c = market(vec![]);
    assert_eq!((inside(&c, 19), inside(&c, 21), inside(&c, 22)), ("A. Автомобілі                    D. Будинки".into(), String::new(), "Вибір товару - CR, Вихід без покупки - ESC".into()));
    show(&mut c, MarketColumn::Cars, 1, true);
    assert_eq!(inside(&c, 21), "   ЛуАЗ-969");
    assert_eq!(inside(&c, 22), "Вибір товару - CR, Вихід без покупки - ESC");
}
