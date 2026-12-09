use adapter_messages::MessagesUk;
use adapter_terminal::draw::Canvas;
use adapter_terminal::screen::ROWS;
use app::ports::{Line, Messages, Panel, Param, View, MONEY_ENDING};
use domain::money::format_money;
use domain::real48::Real48;

fn money(x: i32) -> Param {
    Param::Money(format_money(Real48::from_i32(x), true).unwrap())
}

fn drawn(view: View) -> Vec<String> {
    let mut c = Canvas::default();
    c.show(&view, &MessagesUk::new().unwrap()).unwrap();
    (1..=ROWS).map(|r| c.screen.row_text(r)).collect()
}

fn assert_box_text(view: View, want: &str) {
    let rows = drawn(view);
    let row = rows.iter().find(|r| r.contains(want)).unwrap_or_else(|| panic!("{want:?} in {rows:#?}"));
    let inside = row.trim_matches(|c: char| c == ' ' || c == '│');
    assert!(!inside.contains("  "), "a doubled blank in {inside:?}");
}

#[test]
fn the_waiters_bill_has_one_blank_before_the_number() {
    let text = Line::with("str_05d0_02ab", vec![money(170)]);
    assert_box_text(View::MessageBox { title: Line::msg("str_05d0_0200"), text }, "З Вас за рахунком - 170 гривень");
}

#[test]
fn the_house_bill_has_one_blank_before_the_number() {
    let text = Line::with("str_0000_01e9", vec![money(4160)]);
    assert_box_text(View::MessageBox { title: Line::msg("str_0000_01dd"), text }, "Ви винні 4160 гривень");
}

#[test]
fn the_shop_bill_has_one_blank_before_the_number() {
    let title = Line::msg("str_05d0_1247").then(Line::msg("ds_1490")).then(Line::msg("str_05d0_123d"));
    let text = Line::msg("str_05d0_1250").then(Line::msg("ds_00e8")).then(Line::with("str_05d0_1256", vec![money(6)]));
    assert_box_text(View::MessageBox { title, text }, "Ваша дружина винна нам 6 гривень");
}

#[test]
fn a_negative_amount_keeps_its_sign_next_to_the_digits() {
    let text = Line::with("str_0db6_45db", vec![money(-500)]);
    assert_box_text(View::MessageBox { title: Line::msg("str_0db6_45d2"), text }, "Ви винні -500 гривень");
}

#[test]
fn a_row_without_its_own_blank_gets_one() {
    let text = Line::with("str_05d0_1502", vec![money(25)]);
    assert_box_text(View::MessageBox { title: Line::msg("str_05d0_14f8"), text }, "за доставку - 25 гривень");
}

#[test]
fn a_row_with_two_blanks_of_its_own_keeps_one() {
    let text = Line::with("str_05d0_0eb1", vec![money(170)]);
    assert_box_text(View::MessageBox { title: Line::msg("str_05d0_0e8f"), text }, "кредиторам 170 гривень");
}

#[test]
fn an_unpadded_amount_after_a_row_without_its_own_blank_gets_one() {
    let text = Line::with("str_05d0_1502", vec![money(123456)]);
    assert_box_text(View::MessageBox { title: Line::msg("str_05d0_14f8"), text }, "за доставку - 123456 гривень");
}

#[test]
fn the_money_ending_row_prints_the_same_in_a_box() {
    let m = MessagesUk::new().unwrap();
    let line = Line::with(MONEY_ENDING.0, vec![Param::Int(5)]);
    assert_eq!(line.box_text(&m), line.text(&m));
}

#[test]
fn a_number_that_starts_the_text_starts_at_the_text_column() {
    let lost = Param::Money(format_money(Real48::from_i32(3), false).unwrap());
    let text = Line::param(lost).then(Line::msg("str_05d0_147d"));
    assert_box_text(View::MessageBox { title: Line::msg("str_05d0_143c"), text }, "│ 3 акр.");
}

#[test]
fn a_panel_amount_keeps_its_width() {
    let end = |x: i32| {
        let stats = vec![Line::with("str_0000_1106", vec![money(x)])];
        let panel = Panel { day: 10, month: 3, year: 2000, weekday: 5, weekday_colour: 5, blank_rows: false, stats };
        let rows = drawn(View::Panel(panel));
        let row = rows.iter().find(|r| r.contains("Ваш рахунок:")).unwrap();
        row.split("гривень").next().unwrap().chars().count()
    };
    assert_eq!(end(170), end(100000));
}

#[test]
fn the_bankruptcy_act_keeps_its_widths() {
    let line = Line::with("str_0db6_46be", vec![Param::Money(format_money(Real48::from_i32(3), false).unwrap())])
        .then(Line::with("str_0db6_46ca", vec![money(20)]))
        .then(Line::with("str_0db6_46d6", vec![money(60)]));
    let rows = drawn(View::Text(line));
    assert!(rows.iter().any(|r| r.contains("Нафта -      3 Барел. по     20 гривень. Разом :    60 гривень")), "{rows:#?}");
}

#[test]
fn the_detectives_offer_has_one_blank_before_the_prompt() {
    for (fee, want) in [(-1, "Мої послуги коштують Вам щомісяця -1 гривня [1 - так, інше - ні]"), (-2, "Мої послуги коштують Вам щомісяця -2 гривні [1 - так, інше - ні]")] {
        let text = Line::msg("str_05d0_0ce1").then(Line::with("str_05d0_0cc7", vec![money(fee)])).then(Line::msg("str_05d0_0ced"));
        assert_box_text(View::MessageBox { title: Line::msg("ds_10d4"), text }, want);
    }
}

#[test]
fn the_phone_question_has_one_blank_before_the_prompt() {
    let text = Line::msg("str_05d0_16e5").then(Line::msg("ds_196c")).then(Line::msg("str_05d0_16f0"));
    assert_box_text(View::MessageBox { title: Line::msg("ds_10d4"), text }, "Це місто Москва. Можеш негайно вилетіти? [1 - так, інше - ні]");
}

#[test]
fn the_brokers_question_has_one_blank_before_the_prompt() {
    let text = Line::msg("str_0000_431c");
    assert_box_text(View::MessageBox { title: Line::msg("str_0000_42c5"), text }, "Будете продавати? [1 - так, інше - ні]");
}

#[test]
fn the_copyright_box_keeps_its_inner_blanks() {
    let m = MessagesUk::new().unwrap();
    let text = Line::msg("str_0000_5a28");
    assert_eq!(text.box_text(&m).unwrap(), " *** Commersant V1.0  ***   Kyiv, tel. 443-01-54 ");
    let rows = drawn(View::MessageBox { title: Line::msg("str_0000_5a14"), text });
    assert!(rows.iter().any(|r| r.contains(" *** Commersant V1.0  ***   Kyiv, tel. 443-01-54 ")), "{rows:#?}");
    assert!(rows.iter().any(|r| r.contains("(c) 1991, Rada Ltd.")), "{rows:#?}");
}
