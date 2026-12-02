//! KOM-173 (R): the casino's window and menu, and the `▓` fill after the menu key (`spec/casino.md` C1, C2), drawn into the
//! 80 × 25 buffer. KOM-178 (R): the slot machine's window, reels, lamps, prompt, balance and result (C3 to C8). KOM-180 (R): the
//! roulette's board, ball, bet row, echoes and number prompt (C10 to C12). `DrawWindow(3, 4, 77, 20)` puts the frame one row down, on rows 5 to 21, and leaves `Window(4, 6, 76, 20)`.
use adapter_terminal::draw::Canvas;
use app::ports::{Line, MessageError, MessageId, Messages, Param, View};
use domain::money::{format_money, Magnitude};
use domain::real48::Real48;

/// The Ukrainian rows of the ids the casino's window shows; R28: like `MessagesUk`, any other id is `UnknownId`.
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
    /// Only the balance and the win carry a parameter, `FormatMoney(x, 1)`. R28: the stub models only what it prints, an amount
    /// below 1.0E6 with the unit word whose Ukrainian ending is «ів» (R27: last digit 0 or 5 to 9, or 11 to 14), as `MessagesUk`
    /// prints it: `Str(x:6:0)` and « гривень». It refuses every other parameter, magnitude, unit flag and ending.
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

/// R28: the stub refuses a parameter that is not money.
#[test]
#[should_panic(expected = "only money parameters")]
fn the_stub_refuses_a_parameter_that_is_not_money() {
    let _ = Rows.param(&Param::Int(5));
}

/// R28: the stub refuses an amount without the unit word, which the casino never prints.
#[test]
#[should_panic(expected = "carry the unit word")]
fn the_stub_refuses_an_amount_without_the_unit() {
    let _ = Rows.param(&money(1000, false));
}

/// R28: the stub refuses an amount of 1.0E6 or more, whose « млн» word it does not model.
#[test]
#[should_panic(expected = "below 1.0E6")]
fn the_stub_refuses_millions() {
    let _ = Rows.param(&money(2_000_000, true));
}

/// R28: the stub refuses the «ь» and «і» endings (1, 2, 21, 104), which it does not model; 11 to 14 take «ів» and pass (R27).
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

/// Columns 3 to 77 of screen row `r`.
fn frame(c: &Canvas, r: u8) -> String {
    c.screen.row_text(r).chars().skip(2).take(75).collect()
}

/// The frame on rows 5 to 21, columns 3 to 77, the title at 3 + (74 - 8) div 2 = 36; the menu by `WriteAt(10, 1)` (`GotoXY` then
/// `Write`, 0DB6:0458) at the window's column 10, screen column 13, on the window's first row, screen row 6; the rest blank.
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

/// C2: `FillWindow($B2)` puts `▓` in every cell of `Window(4, 6, 76, 20)`, over the menu; the frame stays. The original writes the
/// character bytes only; the window has one attribute before the fill, menu included, so `fill`'s current colours give the same cells.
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

/// The slot machine over the filled casino window: `DrawWindow(8, 6, 72, 18)`, so the frame on screen rows 7 to 19, columns 8 to
/// 72, and `Window(9, 8, 71, 18)`.
fn slot_window() -> Canvas {
    let mut c = window();
    c.show(&View::CasinoFill, &Rows).unwrap();
    c.show(&View::SlotMachine, &Rows).unwrap();
    c
}

/// Screen columns `from..=to` of row `r`.
fn cols(c: &Canvas, r: u8, from: usize, to: usize) -> String {
    c.screen.row_text(r).chars().skip(from - 1).take(to - from + 1).collect()
}

/// C5: the title on the top edge at 8 + (64 - 15) div 2 = 32 (`DrawWindowBox`), the table by `WriteLn` from the window's first row (screen rows 8 to 11, column 9), the reel
/// frame by `WriteAt(47, 1..7)` at screen column 55, rows 8 to 14. `DrawReels` then puts each glyph between blanks at window
/// columns 48, 50 and 52, row 4: screen row 11, columns 56 to 62, inside the frame. Reels 1, 3, 10 are ☺, ♥ and $, each in its
/// value as colour on background 0 (`DrawReelSymbol` 0DB6:2A9A-2AF0); 8 would be drawn in 9.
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

/// `SpinAnimation`: the lit lamp in colour 12 at window column 55 - lamp, the previous one in 15 at 55 - previous, both on row 6
/// (screen row 13, inside the frame); each sparkle `☼` at column 48 + its offset of row 2 (screen row 9) in its colour.
#[test]
fn the_lamps_and_sparkles_are_drawn() {
    let mut c = slot_window();
    c.show(&View::SpinLamps { lamp: 2, previous: 1, sparkles: [(0, 2), (6, 15), (3, 9)] }, &Rows).unwrap();
    assert_eq!(cols(&c, 13, 55, 63), "│     ☼☼│");
    assert_eq!((c.screen.cell(61, 13).fg, c.screen.cell(62, 13).fg), (12, 15));
    assert_eq!(cols(&c, 9, 55, 63), "│☼  ☼  ☼│");
    assert_eq!([56, 59, 62].map(|x| c.screen.cell(x, 9).fg), [2, 9, 15]);
}

/// C3, C4, C8 (and KOM-246 G19: the loss text keeps 84h's blink): «Ваша Ставка:» at window (2, 8) after its row is cleared, the balance at (2, 10) after its row is cleared, keeping
/// `FormatMoney`'s padding (coordinator, KOM-178 Q4: these are window rows, not boxes); «ВИ ПРОГРАЛИ!» at (45, 8), «ВАШ ВИГРАШ : »
/// and the amount at (30, 8). Screen rows 15 and 17, from column 10.
#[test]
fn the_prompt_balance_and_results_are_drawn() {
    let mut c = slot_window();
    let money = |n: i32| Param::Money(domain::money::format_money(domain::real48::Real48::from_i32(n), true).unwrap());
    c.screen.write_at(2, 10, &"x".repeat(60)); // left over on the row: ShowBalance's ClrEol removes it
    c.show(&View::Balance(Line::with("str_0db6_2ee9", vec![money(1000)])), &Rows).unwrap();
    assert_eq!(cols(&c, 17, 9, 71), format!(" У Вас на рахунку :  1000 гривень{}", " ".repeat(30)));
    assert_eq!(c.screen.cell(10, 17).fg, 15);
    c.show(&View::SlotWin(Line::with("str_0db6_3312", vec![money(2000)])), &Rows).unwrap();
    assert_eq!(cols(&c, 15, 38, 64), "ВАШ ВИГРАШ :   2000 гривень");
    c.show(&View::SlotLoss, &Rows).unwrap();
    assert_eq!(cols(&c, 15, 53, 64), "ВИ ПРОГРАЛИ!");
    assert_eq!(c.screen.cell(53, 15).fg, 0x84, "TextColor($84): red, blinking (KOM-246, G19)");
    assert!((53..=64).all(|x| adapter_terminal::terminal::blinks(c.screen.cell(x, 15))), "the loss text blinks");
    c.show(&View::BetPrompt, &Rows).unwrap();
    assert_eq!(cols(&c, 15, 9, 71), format!(" Ваша Ставка:{}", " ".repeat(50)));
    assert_eq!(c.screen.cursor(), (22, 15));
}

/// The roulette over the filled casino window: `DrawWindow(9, 6, 71, 18)`, so the frame on screen rows 7 to 19, columns 9 to 71,
/// and `Window(10, 8, 70, 18)`.
fn roulette_window() -> Canvas {
    let mut c = window();
    c.show(&View::CasinoFill, &Rows).unwrap();
    c.show(&View::RouletteBoard, &Rows).unwrap();
    c
}

/// Screen column and row of roulette cell `n`'s first character: window column `(n mod 6) * 3 + 44`, row `n div 6 + 1`.
fn cell_at(n: u8) -> (u8, u8) {
    (9 + n % 6 * 3 + 44, 7 + n / 6 + 1)
}

/// KOM-180 case 6 (C10): the title on the top edge at 9 + (62 - 9) div 2 = 35; the help lines and the separator by `WriteLn` from
/// the window's first row (screen rows 8 to 12, column 10) in colour 2 on background 1; the 36 cells, `n:3` from window column
/// 44 (screen 53), six a row on screen rows 8 to 13, each on background 0 if black (0, 1, 2, 6, …) else 4. After
/// `DrawRouletteCell(0..35)` every cell is in colour 15 but the ball's, 35, in colour 2.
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

/// `DrawRouletteCell(0)`: the ball's cell 0 in colour 4 (0DB6:2D03), cell 35 before it back in 15; cell 1 then in colour 2, 0 in 15.
#[test]
fn the_ball_is_drawn_and_the_cell_before_it_restored() {
    let mut c = roulette_window();
    c.show(&View::RouletteCell(0), &Rows).unwrap();
    assert_eq!((c.screen.cell(cell_at(0).0 + 2, cell_at(0).1).fg, c.screen.cell(cell_at(35).0 + 2, cell_at(35).1).fg), (4, 15));
    c.show(&View::RouletteCell(1), &Rows).unwrap();
    assert_eq!((c.screen.cell(cell_at(1).0 + 2, cell_at(1).1).fg, c.screen.cell(cell_at(0).0 + 2, cell_at(0).1).fg), (2, 15));
    assert_eq!(cols(&c, 8, 53, 70), "  0  1  2  3  4  5");
}

/// C11: the bet row, window row 7 (screen row 14), cleared over 34 columns and «Ви ставите на » at window column 2; the colour
/// echo, then «Червоний» in colour 4, and the old text past the 34 blanks (window column 36) stays; on the next round the number prompt at window column 16 and the cursor at (23, 7), screen
/// (32, 14), where the number is read; the parity echoes follow the cursor.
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
