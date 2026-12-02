//! KOM-170 (R): E32's «Телефон» window, its keypad, a dialled digit and «Вы неправильно набрали номер» drawn into the 80 × 25
//! buffer (05D0:4167-44BE). `DrawWindow` draws one row below the rows it is given, and leaves the window from two rows below.
use adapter_terminal::draw::Canvas;
use app::ports::{MessageError, MessageId, Messages, Param, View};

/// The rows the phone draws, as the catalogue holds them; R28: like `MessagesUk`, any other id is `UnknownId`.
struct Rows;
impl Messages for Rows {
    fn text(&self, id: MessageId, _: &[Param]) -> Result<String, MessageError> {
        Ok(match id.0 {
            "ds_10d4" => "Сидорук",
            "ds_117c" => "Сушко",
            "ds_1170" => "Лук'яненко",
            "ds_1134" => "Петренко",
            "str_05d0_163e" => "Телефон",
            "str_05d0_1632" => ".........",
            "str_05d0_163c" => "-",
            "str_05d0_1646" => " 1 2 3",
            "str_05d0_164d" => " 4 5 6",
            "str_05d0_1654" => " 7 8 9",
            "str_05d0_165b" => " \u{f} 0 #",
            "str_05d0_1682" => "Ви неправильно",
            "str_05d0_1691" => "   набрали    ",
            "str_05d0_16a0" => "    номер     ",
            _ => return Err(MessageError::UnknownId(id)),
        }
        .into())
    }
    fn param(&self, p: &Param) -> Result<String, MessageError> {
        panic!("Rows: the phone shows no parameter, got {p:?}")
    }
}

#[test]
fn the_stub_rejects_an_unknown_id() {
    let unknown = MessageId("test_unknown_row");
    assert_eq!(Rows.text(unknown, &[]), Err(MessageError::UnknownId(unknown)));
}

const NUMBER: [u8; 7] = [3, 1, 4, 1, 5, 9, 2];

fn phone_of(surname: &'static str) -> Canvas {
    let mut c = Canvas::default();
    c.show(&View::Phone { surname: MessageId(surname), number: NUMBER }, &Rows).unwrap();
    c
}
fn phone() -> Canvas {
    phone_of("ds_10d4")
}
/// The first `n` keys of the number typed, each as `dial` shows it: under the number, then lit and put back.
fn type_keys(c: &mut Canvas, n: usize) {
    for (place, d) in (1..).zip(NUMBER).take(n) {
        c.show(&View::PhoneTyped { place, key: char::from(b'0' + d) }, &Rows).unwrap();
        c.show(&View::PhoneKey { digit: d, lit: true }, &Rows).unwrap();
        c.show(&View::PhoneKey { digit: d, lit: false }, &Rows).unwrap();
    }
}

fn cols(c: &Canvas, row: u8, from: u8, to: u8) -> String {
    c.screen.row_text(row).chars().skip(usize::from(from) - 1).take(usize::from(to - from + 1)).collect()
}

/// The line «Сидорук.........314-15-92» is 25 long: the window is `DrawWindow(25, 12, 52, 22)`, two rows taller than the
/// original's (R66 addendum) and one row higher (R66 addendum 3), so the frame is on rows 13 to 23 and columns 25 to 52, the
/// title at 25 + (27 - 9) div 2 = 34. The keypad box is 11 wide, centred in the 26 inside columns 26 to 51: 15 spare, 7 left and
/// the odd one right, so columns 33 to 43 (R66 addendum 2); rows 15 to 22, the display on 16, an empty row, the keys from 18
/// (R66, R66 addendum). Every frame cell's column is pinned row by row; inside, the line after a blank in colour 7, the rest «░»
/// (R41).
#[test]
fn the_window_shows_the_caller_the_display_and_the_keypad() {
    let c = phone();
    let side = |inner: &str| format!("│{}{inner}{}│", "░".repeat(7), "░".repeat(8));
    let rows = [
        format!("┌{}{}{}┐", "─".repeat(8), " Телефон ", "─".repeat(9)),
        "│ Сидорук.........314-15-92│".to_string(),
        side(&format!("┌{}┐", "─".repeat(9))),
        side("│···-··-··│"),
        side("│         │"),
        side("│  1 2 3  │"),
        side("│  4 5 6  │"),
        side("│  7 8 9  │"),
        side("│  ☼ 0 #  │"),
        side(&format!("└{}┘", "─".repeat(9))),
        format!("└{}┘", "─".repeat(26)),
    ];
    for (row, want) in (13..).zip(rows) {
        assert_eq!(cols(&c, row, 25, 52), want, "row {row}");
    }
    assert_eq!(c.screen.cell(27, 14).fg, 7);
    assert_eq!((c.screen.cell(36, 18).ch, c.screen.cell(36, 18).fg), ('1', 0));
}

/// R66: the display row, columns 34 to 42 of row 16, on black: «···-··-··» dim (8), exempt from R33 like R58's cells, so it is
/// drawn dim. The empty row under it keeps the keypad's background.
#[test]
fn the_display_row_starts_dim_on_black() {
    let c = phone();
    for x in 34..=42 {
        let cell = c.screen.cell(x, 16);
        assert_eq!((cell.fg, cell.bg, cell.original_colour), (8, 0, true), "column {x}");
        assert_eq!(adapter_terminal::terminal::drawn_fg(cell), 8, "column {x} is drawn dim");
        assert_eq!(c.screen.cell(x, 17).bg, 1, "column {x}: the empty row");
    }
}

/// The original's shadow (0DB6:06F2-079D, as `events-phone-7f563412` screens/56 shows): the keypad's at columns 44 and 45 on
/// rows 16 to 22 and across the window's bottom frame on row 23, columns 35 to 45; the window's at columns 53 and 54 from row 14
/// to 23, and on row 24 from column 27 to 54, the main frame's bottom row; the key bar's row 25 is untouched (R66 addendum 3).
#[test]
fn the_shadows_fall_as_the_original_draws_them() {
    let mut c = Canvas::default();
    c.screen.background(1); // a blue screen under the window, so a shaded cell differs from a blank one
    c.screen.clear();
    c.show(&View::Phone { surname: MessageId("ds_10d4"), number: NUMBER }, &Rows).unwrap();
    let shaded = |x: u8, y: u8| (c.screen.cell(x, y).fg, c.screen.cell(x, y).bg) == (7, 0);
    assert!((16..=22).all(|y| shaded(44, y) && shaded(45, y) && !shaded(46, y)));
    assert!(!shaded(44, 15) && !shaded(34, 23) && (35..=45).all(|x| shaded(x, 23)) && !shaded(46, 23));
    assert_eq!(c.screen.cell(40, 23).ch, '─', "the shadow keeps the frame's character");
    assert!((14..=23).all(|y| shaded(53, y) && shaded(54, y)) && !shaded(53, 13) && !shaded(55, 20));
    assert!((27..=54).all(|x| shaded(x, 24)) && !shaded(26, 24) && !shaded(55, 24));
    assert!((1..=80).all(|x| !shaded(x, 25)), "the key bar's row is untouched");
}

/// A digit is written over its own key: 5 at keypad (4, 2), 0 at (4, 4), 1 at (2, 1), the keys' window from (35, 18); in
/// colour 4 when lit, then 0.
#[test]
fn a_dialled_digit_is_lit_then_put_back() {
    let mut c = phone();
    for (digit, x, y) in [(5, 38, 19), (0, 38, 21), (1, 36, 18)] {
        c.show(&View::PhoneKey { digit, lit: true }, &Rows).unwrap();
        assert_eq!((c.screen.cell(x, y).ch, c.screen.cell(x, y).fg), (char::from(b'0' + digit), 4), "{digit}");
        c.show(&View::PhoneKey { digit, lit: false }, &Rows).unwrap();
        assert_eq!((c.screen.cell(x, y).ch, c.screen.cell(x, y).fg), (char::from(b'0' + digit), 0), "{digit}");
    }
}

/// `Window(32, 18, 47, 20)` and colour 82h: the three rows from (32, 18) in green (2), blinking (KOM-246, G19).
#[test]
fn a_wrong_number_shows_its_three_rows() {
    let mut c = phone();
    c.show(&View::WrongNumber, &Rows).unwrap();
    assert_eq!(cols(&c, 18, 32, 45), "Ви неправильно");
    assert_eq!(cols(&c, 19, 32, 45), "   набрали    ");
    assert_eq!(cols(&c, 20, 32, 45), "    номер     ");
    assert_eq!(c.screen.cell(32, 18).fg, 0x82);
    assert!((32..=45).all(|x| adapter_terminal::terminal::blinks(c.screen.cell(x, 18))), "the text blinks");
    let mut out = Vec::new();
    adapter_terminal::terminal::render(&c.screen, &mut out).unwrap();
    assert!(String::from_utf8(out).unwrap().contains("\u{1b}[5m\u{1b}[38;5;"), "SGR 5 reaches the terminal");
}

/// R66: three keys show «314» in yellow (14) on black in the display row, the rest still dim; five show «314-15», the dash
/// coming with the digit after it; seven fill it. The caller's line is unchanged, and the keypad's digits still light in place.
#[test]
fn the_typed_digits_fill_the_display_row() {
    let mut c = phone();
    let attrs = |c: &Canvas, x: u8| (c.screen.cell(x, 16).fg, c.screen.cell(x, 16).bg);
    type_keys(&mut c, 3);
    assert_eq!(cols(&c, 16, 34, 42), "314-··-··");
    assert!((34..=36).all(|x| attrs(&c, x) == (14, 0)) && (37..=42).all(|x| attrs(&c, x) == (8, 0)));
    type_keys(&mut c, 5);
    assert_eq!(cols(&c, 16, 34, 42), "314-15-··");
    assert!((34..=39).all(|x| attrs(&c, x) == (14, 0)) && (40..=42).all(|x| attrs(&c, x) == (8, 0)));
    type_keys(&mut c, 7);
    assert_eq!(cols(&c, 16, 34, 42), "314-15-92");
    assert!((34..=42).all(|x| attrs(&c, x) == (14, 0) && !c.screen.cell(x, 16).original_colour));
    assert_eq!(cols(&c, 14, 26, 51), " Сидорук.........314-15-92");
    assert_eq!(cols(&c, 15, 26, 32), "░".repeat(7), "nothing under the caller's line");
    assert_eq!(cols(&c, 15, 44, 51), "░".repeat(8));
    assert_eq!((c.screen.cell(38, 19).ch, c.screen.cell(38, 19).fg, c.screen.cell(38, 19).bg), ('5', 0, 1), "the keypad's 5 is put back");
    c.show(&View::PhoneKey { digit: 5, lit: true }, &Rows).unwrap();
    assert_eq!((c.screen.cell(38, 19).ch, c.screen.cell(38, 19).fg), ('5', 4), "after a typed key the keypad's 5 lights in place");
}

/// R41, R66: a key that is not a digit shows in its place in yellow, a letter as itself and a key that types nothing as «·».
#[test]
fn a_non_digit_key_shows_in_its_place() {
    let mut c = phone();
    for (place, key) in [(1, 'a'), (2, '·'), (3, '4'), (4, '·')] {
        c.show(&View::PhoneTyped { place, key }, &Rows).unwrap();
    }
    assert_eq!(cols(&c, 16, 34, 42), "a·4-··-··");
    assert!((34..=38).all(|x| c.screen.cell(x, 16).fg == 14));
    assert_eq!(c.screen.cell(39, 16).fg, 8);
}

/// R66 addendum 2: the keypad box is centred, the odd spare cell on the right. «Сушко» (len 23): inside 26 to 49, 24 wide,
/// 13 spare, 6 left, box 32 to 42. «Лук'яненко» (len 28): inside 26 to 54, 29 wide, 18 spare, an even split of 9, box 35 to 45.
/// «Петренко» (len 26): inside 26 to 52, 27 wide, 16 spare, an even split of 8, box 34 to 44.
#[test]
fn the_keypad_is_centred_for_odd_and_even_spare_widths() {
    for (surname, len, keypad) in [("ds_117c", 23u8, 32u8), ("ds_1170", 28, 35), ("ds_1134", 26, 34)] {
        let mut c = phone_of(surname);
        let (left, right) = (keypad - 26, len + 26 - (keypad + 10));
        assert!(right == left || right == left + 1, "{surname}: {left} left, {right} right");
        assert_eq!(cols(&c, 15, 25, len + 27), format!("│{}┌{}┐{}│", "░".repeat(left.into()), "─".repeat(9), "░".repeat(right.into())), "{surname}");
        assert_eq!(cols(&c, 22, 25, len + 27), format!("│{}└{}┘{}│", "░".repeat(left.into()), "─".repeat(9), "░".repeat(right.into())), "{surname}");
        assert_eq!(cols(&c, 23, 25, len + 27), format!("└{}┘", "─".repeat(usize::from(len) + 1)), "{surname}");
        type_keys(&mut c, 7);
        assert_eq!(cols(&c, 16, keypad, keypad + 10), "│314-15-92│", "{surname}");
        c.show(&View::PhoneKey { digit: 5, lit: true }, &Rows).unwrap();
        let five = c.screen.cell(keypad + 5, 19);
        assert_eq!((five.ch, five.fg), ('5', 4), "{surname}: the keypad's 5 lights in place");
    }
}
