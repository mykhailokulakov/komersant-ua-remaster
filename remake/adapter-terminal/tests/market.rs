use adapter_terminal::draw::Canvas;
use app::ports::{MarketColumn, MarketRow, MessageError, MessageId, Messages, Param, View};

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
            "ds_1705" => "ЗАЗ-968М    ",
            "ds_1712" => "ЛуАЗ-969М   ",
            "ds_171f" => "ЗАЗ-1102    ",
            "ds_172c" => "ВАЗ-2109    ",
            "ds_1739" => "Volvo 940   ",
            "ds_1746" => "BMW 535i    ",
            "ds_1753" => "Mercedes 600",
            "ds_1760" => "Audi 200    ",
            "ds_176d" => "Ford Scorpio",
            "ds_177a" => "Jaguar XJ   ",
            "ds_1787" => "Rolls-Royce ",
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

fn inside(c: &Canvas, row: u8) -> String {
    c.screen.row_text(row).chars().skip(15).take(49).collect::<String>().trim_end().into()
}

#[test]
fn the_seven_row_window_and_its_lit_cell() {
    let prices = [("  7918", "   6676"), (" 19563", "  15331"), (" 27056", "  16325"), (" 39482", "  27771"), (" 46029", "  31117"), (" 57050", "  44711"), (" 65233", "  35352")];
    let mut c = market(prices.iter().map(|(a, b)| row(a, b)).collect());
    assert!(c.screen.row_text(11).chars().skip(15).take(51).collect::<String>().contains(" Ринок "));
    assert_eq!(inside(&c, 12), "A. Автомобілі                    D. Будинки");
    assert_eq!(inside(&c, 13), "____________________________________________");
    assert_eq!(inside(&c, 14), "1. ЗАЗ-968М    -  7918   I   1-кімн. -   6676");
    assert_eq!(inside(&c, 20), "7. Mercedes 600- 65233   I   7-кімн. -  35352");
    assert_eq!(inside(&c, 21), "");
    assert_eq!(inside(&c, 22), "Вибір товару - CR, Вихід без покупки - ESC");
    assert_eq!((c.screen.cell(16, 12).fg, c.screen.cell(16, 14).fg, c.screen.cell(16, 22).fg), (5, 14, 4));
    show(&mut c, MarketColumn::Cars, 1, true);
    let lit = c.screen.cell(19, 14);
    assert_eq!((lit.ch, lit.fg, lit.bg), ('З', 0, 7));
    assert_eq!(inside(&c, 14), "1. ЗАЗ-968М    -  7918   I   1-кімн. -   6676");
    show(&mut c, MarketColumn::Cars, 1, false);
    show(&mut c, MarketColumn::Houses, 1, true);
    let (was, now) = (c.screen.cell(19, 14), c.screen.cell(46, 14));
    assert_eq!((was.ch, was.fg, was.bg), ('З', 14, 1));
    assert_eq!((now.ch, now.fg, now.bg), ('-', 0, 7));
}

#[test]
fn rows_ten_and_eleven_light_their_own_cells() {
    let mut c = market((0..11).map(|_| row(" 99999", "  99999")).collect());
    for (item, name) in [(10u8, "Jaguar XJ"), (11, "Rolls-Royce")] {
        let y = 20 - 11 + item;
        let text = inside(&c, y);
        assert_eq!(text, format!("{item}. {name:<12}- 99999   I   {item}-кімн. -  99999"));
        for (column, x, first) in [(MarketColumn::Cars, 15 + 5, name.chars().next().unwrap()), (MarketColumn::Houses, 15 + 33, '-')] {
            show(&mut c, column, item, true);
            assert_eq!(inside(&c, y), text, "item {item} {column:?} lit");
            let (before, lit) = (c.screen.cell(x - 1, y), c.screen.cell(x, y));
            assert_eq!(((before.fg, before.bg), (lit.ch, lit.fg, lit.bg)), ((14, 1), (first, 0, 7)), "item {item} {column:?} lit");
            show(&mut c, column, item, false);
            assert_eq!(inside(&c, y), text, "item {item} {column:?} unlit");
            assert_eq!((c.screen.cell(x, y).fg, c.screen.cell(x, y).bg), (14, 1), "item {item} {column:?} unlit");
        }
    }
}

#[test]
fn a_zero_row_list_lights_car_1_on_the_blank_row() {
    let mut c = market(vec![]);
    assert_eq!((inside(&c, 19), inside(&c, 21), inside(&c, 22)), ("A. Автомобілі                    D. Будинки".into(), String::new(), "Вибір товару - CR, Вихід без покупки - ESC".into()));
    show(&mut c, MarketColumn::Cars, 1, true);
    assert_eq!(inside(&c, 21), "   ЗАЗ-968М");
    assert_eq!(inside(&c, 22), "Вибір товару - CR, Вихід без покупки - ESC");
}
