use adapter_terminal::draw::Canvas;
use adapter_terminal::terminal::edit_line;
use app::ports::{CrtLine, Key, Line, MessageError, MessageId, Messages, Param, View};

struct Rows;
impl Messages for Rows {
    fn text(&self, id: MessageId, params: &[Param]) -> Result<String, MessageError> {
        assert!(params.is_empty(), "Rows: the window's rows take no parameter, got {params:?}");
        Ok(match id.0 {
            "str_0000_412d" => "Ваша Власність",
            "str_0000_4140" => "      Назва               Ціна / Кількість",
            "str_0000_4163" => "__________________________________________",
            "str_0000_4183" => "D. Будинок ",
            "str_0000_418b" => "-кімнатний    ",
            "str_0000_419e" => "A. Автомобіль ",
            "ds_1739" => "Volvo 940   ",
            "str_0000_41ad" => "Z. Земля",
            "str_0000_41c5" => " акрів",
            "str_0000_41cc" => "N. Нафта",
            "str_0000_41e4" => " барелів",
            "str_0000_41ee" => "ESC - вихід без продажу; D, A, Z, N - продаж",
            "str_0000_4295" => "Скільки акрів:",
            "str_0000_4358" => "Скільки барелів:",
            _ => return Err(MessageError::UnknownId(id)),
        }
        .into())
    }
    fn param(&self, p: &Param) -> Result<String, MessageError> {
        match p {
            Param::Text(t) => Ok(t.clone()),
            p => panic!("Rows: these tests give the amounts as text, got {p:?}"),
        }
    }
}

#[test]
fn the_stub_rejects_an_unknown_id() {
    let unknown = MessageId("test_unknown_row");
    assert_eq!(Rows.text(unknown, &[]), Err(MessageError::UnknownId(unknown)));
}

#[test]
#[should_panic(expected = "give the amounts as text")]
fn the_stub_rejects_a_number() {
    let _ = Rows.param(&Param::Int(1));
}

#[test]
#[should_panic(expected = "take no parameter")]
fn the_stub_rejects_a_row_with_a_parameter() {
    let _ = Rows.text(MessageId("str_0000_41c5"), &[Param::Text("1".into())]);
}

fn text(s: &str) -> Param {
    Param::Text(s.into())
}

fn inside(c: &Canvas, row: u8) -> String {
    c.screen.row_text(row).chars().skip(10).take(59).collect::<String>().trim_end().into()
}

#[test]
fn checklist_s6_window() {
    let mut c = Canvas::default();
    let view = View::Property {
        house: Some((1, text("  6676 гривень"))),
        car: Some((5, text(" 46029 гривень"))),
        land: text("    84"),
        oil: text("   177"),
    };
    c.show(&view, &Rows).unwrap();
    assert!(c.screen.row_text(9).chars().skip(9).take(61).collect::<String>().contains(" Ваша Власність "));
    assert_eq!(inside(&c, 10), "      Назва               Ціна / Кількість");
    assert_eq!(inside(&c, 11), "__________________________________________");
    assert_eq!(inside(&c, 12), "D. Будинок 1-кімнатний      6676 гривень");
    assert_eq!(inside(&c, 13), "A. Автомобіль Volvo 940    46029 гривень");
    assert_eq!(inside(&c, 14), "Z. Земля                      84 акрів");
    assert_eq!(inside(&c, 15), "N. Нафта                     177 барелів");
    assert_eq!(inside(&c, 16), "");
    assert_eq!(inside(&c, 17), "ESC - вихід без продажу; D, A, Z, N - продаж");
    assert_eq!(c.screen.cell(11, 17).fg, 5);
}

#[test]
fn the_rows_share_one_name_column_and_one_number_column() {
    let mut c = Canvas::default();
    let view = View::Property {
        house: Some((1, text("  6676 гривень"))),
        car: Some((5, text(" 46029 гривень"))),
        land: text("    84"),
        oil: text("   177"),
    };
    c.show(&view, &Rows).unwrap();
    for (row, name, amount, unit) in [
        (12, "D. Будинок 1-кімнатний", "  6676", "гривень"),
        (13, "A. Автомобіль Volvo 940", " 46029", "гривень"),
        (14, "Z. Земля", "    84", "акрів"),
        (15, "N. Нафта", "   177", "барелів"),
    ] {
        let r: Vec<char> = inside(&c, row).chars().collect();
        let field = |a: usize, b: usize| r[a..b.min(r.len())].iter().collect::<String>();
        assert_eq!(field(0, 26), format!("{name:<26}"), "row {row}: the name field, inside columns 1-26");
        assert_eq!(field(26, 32), amount, "row {row}: the amount, inside columns 27-32");
        assert_eq!(field(32, r.len()), format!(" {unit}"), "row {row}: the unit after one space");
    }
}

#[test]
fn no_car_row_after_the_sale() {
    let mut c = Canvas::default();
    let view = View::Property { house: Some((1, text("  6676 гривень"))), car: None, land: text("    84"), oil: text("   177") };
    c.show(&view, &Rows).unwrap();
    assert_eq!(inside(&c, 13), "Z. Земля                      84 акрів");
    assert_eq!(inside(&c, 16), "ESC - вихід без продажу; D, A, Z, N - продаж");
}

#[test]
fn the_sale_prompt_is_under_the_hint_and_the_amount_on_its_row() {
    for (prompt, want) in [("str_0000_4295", "Скільки акрів:"), ("str_0000_4358", "Скільки барелів:")] {
        let mut c = Canvas::default();
        let view = View::Property { house: None, car: None, land: text("    84"), oil: text("   177") };
        c.show(&view, &Rows).unwrap();
        c.show(&View::Text(Line::msg(prompt)), &Rows).unwrap();
        c.start_entry();
        let mut line = CrtLine::default();
        line.start();
        for k in [Key::Char('5'), Key::Enter] {
            edit_line(&mut line, k, 126, &mut c.screen);
        }
        let rows: Vec<String> = (15..18).map(|r| inside(&c, r)).collect();
        assert_eq!(rows, ["ESC - вихід без продажу; D, A, Z, N - продаж".to_string(), format!("{want}5"), String::new()]);
    }
}

#[test]
fn a_seven_digit_amount_widens_the_number_column_for_every_row() {
    let mut c = Canvas::default();
    let view = View::Property {
        house: Some((1, text("1234567 гривень"))),
        car: Some((5, text("  5000 гривень"))),
        land: text("    84"),
        oil: text("   177"),
    };
    c.show(&view, &Rows).unwrap();
    assert_eq!(inside(&c, 12), "D. Будинок 1-кімнатний    1234567 гривень");
    assert_eq!(inside(&c, 13), "A. Автомобіль Volvo 940      5000 гривень");
    assert_eq!(inside(&c, 14), "Z. Земля                       84 акрів");
    assert_eq!(inside(&c, 15), "N. Нафта                      177 барелів");
    let rule = inside(&c, 11);
    assert!(rule.chars().count() >= inside(&c, 12).chars().count(), "the rule line is not overtaken: {rule}");
}

fn house_and_car_rows(rooms: u8) -> [String; 2] {
    let mut c = Canvas::default();
    let view = View::Property {
        house: Some((rooms, text(" 53081 гривень"))),
        car: Some((5, text(" 46029 гривень"))),
        land: text("    84"),
        oil: text("   177"),
    };
    c.show(&view, &Rows).unwrap();
    [inside(&c, 12), inside(&c, 13)]
}

#[test]
fn a_ten_or_eleven_room_house_keeps_the_number_column() {
    for rooms in [10, 11] {
        assert_eq!(
            house_and_car_rows(rooms),
            [format!("D. Будинок {rooms}-кімнатний    53081 гривень"), "A. Автомобіль Volvo 940    46029 гривень".to_string()],
            "{rooms} rooms"
        );
    }
}

#[test]
fn a_nine_room_house_is_drawn_as_before() {
    assert_eq!(
        house_and_car_rows(9),
        ["D. Будинок 9-кімнатний     53081 гривень".to_string(), "A. Автомобіль Volvo 940    46029 гривень".to_string()]
    );
}
