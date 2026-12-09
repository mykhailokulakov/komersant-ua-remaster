use adapter_terminal::draw::Canvas;
use app::ports::{Line, MessageError, MessageId, Messages, Param, View};
use domain::money::{format_money, Magnitude};
use domain::real48::Real48;

struct Rows;
impl Messages for Rows {
    fn text(&self, id: MessageId, ps: &[Param]) -> Result<String, MessageError> {
        let t = match id.0 {
            "str_0db6_3204" => "Казино",
            "str_0db6_320b" => " 1 - Однорукий Джо     2 - Рулетка  Esc - Вихід",
            "str_0db6_325b" => "Однорукий Джо",
            "str_0db6_3269" => "$$$ - 1:1000    $$ - 1:50    $ - 1:2",
            "str_0db6_328e" => "Три однакові       - 1:50",
            "str_0db6_32a8" => "Дві однакові + $   - 1:10",
            "str_0db6_32c2" => "\x03\x03                 - 1:10",
            "str_0db6_32dc" => "┌───────┐",
            "str_0db6_32e6" => "│       │",
            "str_0db6_32f0" => "╞═══════╡",
            "str_0db6_32fa" => "└───────┘",
            "str_0db6_2a89" => " ",
            "str_0db6_2b51" => "\x0f",
            "str_0db6_2d74" => "Ваша Ставка:",
            "str_0db6_2ee9" => "У Вас на рахунку :",
            "str_0db6_3304" => "ВИ ПРОГРАЛИ!",
            "str_0db6_3312" => "ВАШ ВИГРАШ : ",
            "str_0db6_3321" => "Рулетка",
            "str_0db6_3329" => "1 - Колір, далі 1 Чорний/0 Червоний > 1:2",
            "str_0db6_3352" => "2 - Парність, далі 1 Непарне/0 Парне > 1:2",
            "str_0db6_337b" => "3 - Число, далі 0..35 > 1:36",
            "str_0db6_3391" => "Esc - Вихід",
            "str_0db6_339d" => "------------------------------------",
            "str_0db6_33c2" => "                                  ",
            "str_0db6_33e5" => "Ви ставите на ",
            "str_0db6_3414" => " колір - ",
            "str_0db6_343d" => "Червоний",
            "str_0db6_3445" => "Чорний",
            "str_0db6_344c" => " парність - ",
            "str_0db6_3453" => " Парне",
            "str_0db6_3458" => " Непарне",
            "str_0db6_345f" => "Число:      ",
            _ => return Err(MessageError::UnknownId(id)),
        };
        let params: Vec<String> = ps.iter().map(|p| self.param(p)).collect::<Result<_, _>>()?;
        Ok(format!("{t}{}", params.concat()))
    }
    fn param(&self, p: &Param) -> Result<String, MessageError> {
        let Param::Money(m) = p else { panic!("Rows: the casino shows only money parameters, got {p:?}") };
        assert!(m.unit(), "Rows: the casino's amounts carry the unit word (FormatMoney(x, 1)), got {m:?}");
        let Magnitude::Units { printed } = m.magnitude() else { panic!("Rows: only amounts below 1.0E6 are modelled, got {m:?}") };
        let ending_iv = matches!(printed % 10, 0 | 5..=9) || (11..=14).contains(&(printed % 100));
        assert!(ending_iv, "Rows: only the «ів» ending is modelled, got {printed}");
        Ok(format!("{:>6} гривень", m.number()))
    }
}

#[test]
fn the_stub_rejects_an_unknown_id() {
    let unknown = MessageId("str_0db6_348c");
    assert_eq!(Rows.text(unknown, &[]), Err(MessageError::UnknownId(unknown)));
}

fn money(n: i32, unit: bool) -> Param {
    Param::Money(format_money(Real48::from_i32(n), unit).unwrap())
}

#[test]
#[should_panic(expected = "only money parameters")]
fn the_stub_refuses_a_parameter_that_is_not_money() {
    let _ = Rows.param(&Param::Int(5));
}

#[test]
#[should_panic(expected = "carry the unit word")]
fn the_stub_refuses_an_amount_without_the_unit() {
    let _ = Rows.param(&money(1000, false));
}

#[test]
#[should_panic(expected = "below 1.0E6")]
fn the_stub_refuses_millions() {
    let _ = Rows.param(&money(2_000_000, true));
}

#[test]
fn the_stub_refuses_other_endings() {
    for n in [1, 2, 21, 104] {
        let refused = std::panic::catch_unwind(|| Rows.param(&money(n, true))).is_err();
        assert!(refused, "{n}");
    }
    for n in [0, 5, 11, 14, 1000] {
        assert!(Rows.param(&money(n, true)).is_ok(), "{n}");
    }
}

fn window() -> Canvas {
    let mut c = Canvas::default();
    c.show(&View::Casino, &Rows).unwrap();
    c
}

fn frame(c: &Canvas, r: u8) -> String {
    c.screen.row_text(r).chars().skip(2).take(75).collect()
}

#[test]
fn the_window_and_menu_are_drawn() {
    let c = window();
    assert_eq!(frame(&c, 5), format!("┌{}{}{}┐", "─".repeat(32), " Казино ", "─".repeat(33)));
    assert_eq!(frame(&c, 21), format!("└{}┘", "─".repeat(73)));
    assert_eq!(frame(&c, 6), format!("│{}{}{}│", " ".repeat(9), " 1 - Однорукий Джо     2 - Рулетка  Esc - Вихід", " ".repeat(17)));
    for r in 7..=20 {
        assert_eq!(frame(&c, r), format!("│{}│", " ".repeat(73)), "row {r}");
    }
}

#[test]
fn the_menu_key_fills_the_window_with_dark_shade() {
    let mut c = window();
    let (fg, bg) = (c.screen.cell(4, 7).fg, c.screen.cell(4, 7).bg);
    let attributes = |c: &Canvas| (6..=20).flat_map(|r| (4..=76).map(move |x| (x, r))).all(|(x, r)| (c.screen.cell(x, r).fg, c.screen.cell(x, r).bg) == (fg, bg));
    assert!(attributes(&c), "one attribute before the fill");
    c.show(&View::CasinoFill, &Rows).unwrap();
    for r in 6..=20 {
        assert_eq!(frame(&c, r), format!("│{}│", "▓".repeat(73)), "row {r}");
    }
    assert!(attributes(&c), "the same attribute after the fill");
    assert_eq!(frame(&c, 5), format!("┌{}{}{}┐", "─".repeat(32), " Казино ", "─".repeat(33)));
}

fn slot_window() -> Canvas {
    let mut c = window();
    c.show(&View::CasinoFill, &Rows).unwrap();
    c.show(&View::SlotMachine, &Rows).unwrap();
    c
}

fn cols(c: &Canvas, r: u8, from: usize, to: usize) -> String {
    c.screen.row_text(r).chars().skip(from - 1).take(to - from + 1).collect()
}

#[test]
fn the_slot_machine_and_its_reels_are_drawn() {
    let mut c = slot_window();
    assert_eq!(cols(&c, 7, 8, 72), format!("┌{}{}{}┐", "─".repeat(23), " Однорукий Джо ", "─".repeat(25)));
    assert_eq!(cols(&c, 8, 9, 34), "$$$ - 1:1000    $$ - 1:50 ");
    assert_eq!(cols(&c, 11, 9, 33), "♥♥                 - 1:10");
    let frame: Vec<String> = (8..=14).map(|r| cols(&c, r, 55, 63)).collect();
    assert_eq!(frame, ["┌───────┐", "│       │", "╞═══════╡", "│       │", "╞═══════╡", "│       │", "└───────┘"]);
    c.show(&View::Reels([1, 3, 10]), &Rows).unwrap();
    assert_eq!(cols(&c, 11, 55, 63), "│ ☺ ♥ $ │");
    for (x, fg) in [(57, 1), (59, 3), (61, 10)] {
        assert_eq!((c.screen.cell(x, 11).fg, c.screen.cell(x, 11).bg), (fg, 0), "column {x}");
    }
    c.show(&View::Reels([8, 2, 9]), &Rows).unwrap();
    assert_eq!(cols(&c, 11, 55, 63), "│ ♀ ☻ ☼ │");
    assert_eq!(c.screen.cell(57, 11).fg, 9);
    assert_eq!(c.screen.bg, 1, "background 1 after DrawReels (0DB6:2B46)");
}

#[test]
fn the_lamps_and_sparkles_are_drawn() {
    let mut c = slot_window();
    c.show(&View::SpinLamps { lamp: 2, previous: 1, sparkles: [(0, 2), (6, 15), (3, 9)] }, &Rows).unwrap();
    assert_eq!(cols(&c, 13, 55, 63), "│     ☼☼│");
    assert_eq!((c.screen.cell(61, 13).fg, c.screen.cell(62, 13).fg), (12, 15));
    assert_eq!(cols(&c, 9, 55, 63), "│☼  ☼  ☼│");
    assert_eq!([56, 59, 62].map(|x| c.screen.cell(x, 9).fg), [2, 9, 15]);
}

#[test]
fn the_prompt_balance_and_results_are_drawn() {
    let mut c = slot_window();
    let money = |n: i32| Param::Money(domain::money::format_money(domain::real48::Real48::from_i32(n), true).unwrap());
    c.screen.write_at(2, 10, &"x".repeat(60));
    c.show(&View::Balance(Line::with("str_0db6_2ee9", vec![money(1000)])), &Rows).unwrap();
    assert_eq!(cols(&c, 17, 9, 71), format!(" У Вас на рахунку :  1000 гривень{}", " ".repeat(30)));
    assert_eq!(c.screen.cell(10, 17).fg, 15);
    c.show(&View::SlotWin(Line::with("str_0db6_3312", vec![money(2000)])), &Rows).unwrap();
    assert_eq!(cols(&c, 15, 38, 64), "ВАШ ВИГРАШ :   2000 гривень");
    c.show(&View::SlotLoss, &Rows).unwrap();
    assert_eq!(cols(&c, 15, 53, 64), "ВИ ПРОГРАЛИ!");
    assert_eq!(c.screen.cell(53, 15).fg, 0x84, "TextColor($84): red, blinking");
    assert!((53..=64).all(|x| adapter_terminal::terminal::blinks(c.screen.cell(x, 15))), "the loss text blinks");
    c.show(&View::BetPrompt, &Rows).unwrap();
    assert_eq!(cols(&c, 15, 9, 71), format!(" Ваша Ставка:{}", " ".repeat(50)));
    assert_eq!(c.screen.cursor(), (22, 15));
}

fn roulette_window() -> Canvas {
    let mut c = window();
    c.show(&View::CasinoFill, &Rows).unwrap();
    c.show(&View::RouletteBoard, &Rows).unwrap();
    c
}

fn cell_at(n: u8) -> (u8, u8) {
    (9 + n % 6 * 3 + 44, 7 + n / 6 + 1)
}

#[test]
fn the_roulette_board_is_drawn() {
    let c = roulette_window();
    assert_eq!(cols(&c, 7, 9, 71), format!("┌{}{}{}┐", "─".repeat(25), " Рулетка ", "─".repeat(27)));
    assert_eq!(cols(&c, 8, 10, 50), "1 - Колір, далі 1 Чорний/0 Червоний > 1:2");
    assert_eq!(cols(&c, 9, 10, 51), "2 - Парність, далі 1 Непарне/0 Парне > 1:2");
    assert_eq!(cols(&c, 10, 10, 37), "3 - Число, далі 0..35 > 1:36");
    assert_eq!(cols(&c, 11, 10, 20), "Esc - Вихід");
    assert_eq!(cols(&c, 12, 10, 45), "-".repeat(36));
    assert_eq!((c.screen.cell(10, 8).fg, c.screen.cell(10, 8).bg), (2, 1));
    let rows: Vec<String> = (8..=13).map(|r| cols(&c, r, 53, 70)).collect();
    assert_eq!(rows, ["  0  1  2  3  4  5", "  6  7  8  9 10 11", " 12 13 14 15 16 17", " 18 19 20 21 22 23", " 24 25 26 27 28 29", " 30 31 32 33 34 35"]);
    for n in 0..36u8 {
        let (x, y) = cell_at(n);
        let bg = if [0, 1, 2, 6, 7, 8, 12, 13, 14, 18, 19, 20, 24, 25, 26, 30, 31, 32].contains(&n) { 0 } else { 4 };
        let fg = if n == 35 { 2 } else { 15 };
        for dx in 0..3 {
            assert_eq!((c.screen.cell(x + dx, y).fg, c.screen.cell(x + dx, y).bg), (fg, bg), "cell {n}");
        }
    }
}

#[test]
fn the_ball_is_drawn_and_the_cell_before_it_restored() {
    let mut c = roulette_window();
    c.show(&View::RouletteCell(0), &Rows).unwrap();
    assert_eq!((c.screen.cell(cell_at(0).0 + 2, cell_at(0).1).fg, c.screen.cell(cell_at(35).0 + 2, cell_at(35).1).fg), (4, 15));
    c.show(&View::RouletteCell(1), &Rows).unwrap();
    assert_eq!((c.screen.cell(cell_at(1).0 + 2, cell_at(1).1).fg, c.screen.cell(cell_at(0).0 + 2, cell_at(0).1).fg), (2, 15));
    assert_eq!(cols(&c, 8, 53, 70), "  0  1  2  3  4  5");
}

#[test]
fn the_bet_row_echoes_and_number_prompt_are_drawn() {
    let mut c = roulette_window();
    c.screen.write_at(2, 7, &"x".repeat(40));
    c.show(&View::RouletteAsk, &Rows).unwrap();
    c.show(&View::RouletteEcho(MessageId("str_0db6_3414")), &Rows).unwrap();
    c.show(&View::RouletteColour { black: false }, &Rows).unwrap();
    assert_eq!(cols(&c, 14, 11, 50), format!("Ви ставите на  колір - Червоний{}xxxxxx", " ".repeat(3)));
    assert_eq!(c.screen.cell(34, 14).fg, 4);
    c.show(&View::RouletteColour { black: true }, &Rows).unwrap();
    assert_eq!(c.screen.cell(42, 14).fg, 0);
    c.show(&View::RouletteAsk, &Rows).unwrap();
    c.show(&View::RouletteNumberPrompt, &Rows).unwrap();
    assert_eq!(cols(&c, 14, 11, 36), "Ви ставите на Число:      ");
    assert_eq!(c.screen.cursor(), (32, 14));
    c.show(&View::RouletteAsk, &Rows).unwrap();
    c.show(&View::RouletteEcho(MessageId("str_0db6_344c")), &Rows).unwrap();
    c.show(&View::RouletteEcho(MessageId("str_0db6_3458")), &Rows).unwrap();
    assert_eq!(cols(&c, 14, 11, 44), "Ви ставите на  парність -  Непарне");
}
