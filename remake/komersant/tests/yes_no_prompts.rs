use adapter_messages::MessagesUk;
use adapter_terminal::draw::Canvas;
use adapter_terminal::screen::ROWS;
use app::ports::{Line, Param, View};
use domain::money::format_money;
use domain::real48::Real48;

const TAIL: &str = " [1 - так, інше - ні]";

fn money(x: i32) -> Param {
    Param::Money(format_money(Real48::from_i32(x), true).unwrap())
}

fn drawn(view: View) -> Vec<String> {
    let mut c = Canvas::default();
    c.show(&view, &MessagesUk::new().unwrap()).unwrap();
    (1..=ROWS).map(|r| c.screen.row_text(r)).collect()
}

fn box_rows(view: View) -> Vec<String> {
    drawn(view)
        .iter()
        .filter_map(|r| {
            let mut parts = r.split('│');
            parts.next()?;
            let inside = parts.next()?.trim();
            (!inside.is_empty()).then(|| inside.to_string())
        })
        .collect()
}

fn assert_one_row(title: Line, text: Line, want: &str) {
    assert!(want.ends_with(TAIL), "{want:?}");
    assert!(want.chars().count() <= 74, "{want:?} is {} columns", want.chars().count());
    let rows = box_rows(View::MessageBox { title, text });
    assert_eq!(rows, [want], "{want:?}");
}

#[test]
fn the_insurers_offer_fits_below_a_million() {
    let car = Line::with("str_0000_2916", vec![money(999_999)]).then(Line::msg("str_0000_293e"));
    assert_one_row(Line::msg("str_0000_2903"), car, "Чи не бажаєте застрахувати машину за 999999 гривень [1 - так, інше - ні]");
    let house = Line::with("str_0000_2967", vec![money(999_999)]).then(Line::msg("str_0000_293e"));
    assert_one_row(Line::msg("str_0000_2903"), house, "Чи не бажаєте застрахувати будинок за 999999 гривень [1 - так, інше - ні]");
}

#[test]
fn the_insurers_house_offer_fills_one_row_at_a_million() {
    let house = Line::with("str_0000_2967", vec![money(1_000_000)]).then(Line::msg("str_0000_293e"));
    let rows = box_rows(View::MessageBox { title: Line::msg("str_0000_2903"), text: house });
    assert_eq!(rows, ["Чи не бажаєте застрахувати будинок за 1.000 млн гривень [1 - так, інше - ні]"]);
}

#[test]
fn the_insurers_house_offer_wraps_at_ten_million() {
    let house = Line::with("str_0000_2967", vec![money(10_000_000)]).then(Line::msg("str_0000_293e"));
    let rows = box_rows(View::MessageBox { title: Line::msg("str_0000_2903"), text: house });
    assert_eq!(rows, ["Чи не бажаєте застрахувати будинок за 10.000 млн гривень [1 - так, інше - ні", "]"]);
}

#[test]
fn the_brokers_questions_fit() {
    assert_one_row(Line::msg("str_0000_42c5"), Line::msg("str_0000_431c"), "Будете продавати? [1 - так, інше - ні]");
    assert_one_row(Line::msg("str_0000_42c5"), Line::msg("str_0000_333a"), "Будете купувати? [1 - так, інше - ні]");
}

#[test]
fn the_restaurant_question_fits() {
    assert_one_row(
        Line::msg("str_05d0_0bd1"),
        Line::msg("str_05d0_12b8"),
        "Не хочете розслабитись, піти в ресторан [1 - так, інше - ні]",
    );
}

#[test]
fn the_strangers_offer_fits() {
    let rows = box_rows(View::MessageBox { title: Line::msg("str_05d0_0267"), text: Line::msg("str_05d0_0274") });
    assert_eq!(rows, ["Якщо згоден, натисни 1, інше - ні"]);
}

#[test]
fn the_quit_question_fits_a_ten_letter_name() {
    let text = Line::named("Олександра", "str_0000_5a66");
    assert_one_row(Line::msg("str_0000_5a5a"), text, "Олександра, Ви справді хочете вийти? [1 - так, інше - ні]");
}

#[test]
fn the_quit_question_at_the_count_fits() {
    assert_one_row(Line::msg("str_0000_5a5a"), Line::msg("rmk_quit_start"), "Ви справді хочете вийти? [1 - так, інше - ні]");
}

#[test]
fn the_croupiers_question_fits() {
    assert_one_row(Line::msg("str_0db6_348c"), Line::msg("str_0db6_3493"), "Ви вже йдете? [1 - так, інше - ні]");
}

#[test]
fn the_police_question_fits() {
    assert_one_row(
        Line::msg("str_05d0_12ef"),
        Line::msg("str_05d0_1316"),
        "Ми змушені її вилучити. Звернетеся до суду? [1 - так, інше - ні]",
    );
}

const FREE_OFFER: &str = "Мої послуги безкоштовні: у мене з Мафією свої рахунки [1 - так, інше - ні]";

#[test]
fn the_detectives_free_offer_fits() {
    assert_eq!(FREE_OFFER.chars().count(), 74);
    let free = Line::msg("str_05d0_0ce1").then(Line::msg("str_05d0_0ca1")).then(Line::msg("str_05d0_0ced"));
    assert_one_row(Line::msg("ds_10d4"), free, FREE_OFFER);
}

#[test]
fn the_detectives_paid_offer_fits_even_at_a_million() {
    for (fee, want) in [
        (999_999, "Мої послуги коштують Вам щомісяця 999999 гривень [1 - так, інше - ні]"),
        (1_000_000, "Мої послуги коштують Вам щомісяця 1.000 млн гривень [1 - так, інше - ні]"),
    ] {
        let paid = Line::msg("str_05d0_0ce1").then(Line::with("str_05d0_0cc7", vec![money(fee)])).then(Line::msg("str_05d0_0ced"));
        assert_one_row(Line::msg("ds_10d4"), paid, want);
    }
}

#[test]
fn the_phone_question_fits_every_city() {
    let ids = ["ds_196c", "ds_1978", "ds_1984", "ds_1990", "ds_199c", "ds_19a8", "ds_19b4", "ds_19c0", "ds_19cc", "ds_19d8"];
    let m = MessagesUk::new().unwrap();
    for id in ids {
        let city = app::ports::Messages::text(&m, app::ports::MessageId(id), &[]).unwrap();
        let text = Line::msg("str_05d0_16e5").then(Line::msg(id)).then(Line::msg("str_05d0_16f0"));
        let want = format!("Це місто {}. Можеш негайно вилетіти?{TAIL}", city.trim());
        assert_one_row(Line::msg("ds_10d4"), text, &want);
    }
}
