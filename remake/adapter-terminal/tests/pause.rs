//! KOM-246 (R): the pause screen (`spec/turn-calendar.md` rule 24, 0000:57B9-5A13) drawn into the 80 × 25 buffer. Its texts
//! use `WriteAt` in the main loop's window (2, 3, 79, 23), set again at 0000:5B4C on every pass, so window cell (x, y) is screen
//! cell (x + 1, y + 2): «К О М Е Р С А Н Т» from (29, 12), «П А У З А» from (33, 14), the seconds right after it. The
//! decoration writes cells of the whole page straight into video memory, cell `n` at column `(n - 1) mod 80 + 1`, row
//! `(n - 1) div 80 + 1`.
use adapter_terminal::draw::Canvas;
use adapter_terminal::screen::Screen;
use adapter_terminal::terminal::render;
use app::ports::{MessageError, MessageId, Messages, Param, RandomSource, View};
use domain::real48::Real48;
use domain::rolls::Rolls;
use std::cmp::Ordering;
use std::collections::VecDeque;

/// The two texts as the uk catalogue holds them; R28: like `MessagesUk`, any other id is `UnknownId`.
struct Rows;
impl Messages for Rows {
    fn text(&self, id: MessageId, params: &[Param]) -> Result<String, MessageError> {
        assert!(params.is_empty(), "Rows: the pause's texts take no parameter");
        match id.0 {
            "str_0000_5796" => Ok(" К О М Е Р С А Н Т ".into()),
            "str_0000_57ac" => Ok(" П А У З А  ".into()),
            _ => Err(MessageError::UnknownId(id)),
        }
    }
    fn param(&self, p: &Param) -> Result<String, MessageError> {
        panic!("Rows: no parameter here, got {p:?}")
    }
}

#[derive(Clone, Copy, Debug)]
enum Draw {
    Random(u16, u16),
    Real(Real48),
}

/// The decoration's generator, scripted. R28: like `OriginalRandom` it gives `Random(n)` below `n` and `RandomReal` in
/// [0, 1); a draw of the wrong kind or bound, one past the script or one left over fails.
struct Scripted(VecDeque<Draw>);
impl Rolls for Scripted {
    fn random(&mut self, n: u16) -> u16 {
        match self.0.pop_front() {
            Some(Draw::Random(want, v)) if want == n && v < n => v,
            d => panic!("Scripted: random({n}) asked, script has {d:?}"),
        }
    }
    fn random_real(&mut self) -> Real48 {
        match self.0.pop_front() {
            Some(Draw::Real(r)) if r.cmp(Real48::ZERO) != Ordering::Less && r.cmp(Real48::from_i32(1)) == Ordering::Less => r,
            d => panic!("Scripted: random_real asked, script has {d:?}"),
        }
    }
}
impl RandomSource for Scripted {}
impl Drop for Scripted {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            assert!(self.0.is_empty(), "Scripted: {} draws unused", self.0.len());
        }
    }
}

/// 0.5, above the 0.002 threshold: no change.
fn half() -> Draw {
    Draw::Real(Real48::from_regs(0x80, 0, 0))
}
/// 2^-10, about 0.00098, below the threshold (a `RandomReal` of seed 00400000h).
fn rare() -> Draw {
    Draw::Real(Real48::from_regs(0x77, 0, 0))
}

/// The start draws (attribute 1Eh, character `shade_chars[1]` = ▒), then 20 passes: cell 1, cell 2000, cell 82 after a new
/// attribute 27h, and 17 more at cell 82.
fn script() -> VecDeque<Draw> {
    let mut d = vec![Draw::Random(8, 1), Draw::Random(16, 14), Draw::Random(2, 1)];
    d.extend([Draw::Random(2000, 0), half(), half()]);
    d.extend([Draw::Random(2000, 1999), half(), half()]);
    d.extend([Draw::Random(2000, 81), rare(), Draw::Random(8, 2), Draw::Random(16, 7), half()]);
    for _ in 0..17 {
        d.extend([Draw::Random(2000, 81), half(), half()]);
    }
    d.into()
}

/// The main screen stand-in: a grey-on-blue page in the main loop's window, as after `DrawMainScreen`.
fn main_screen() -> Canvas {
    let mut c = Canvas::default();
    c.screen.background(1);
    c.screen.colour(14);
    for row in 1..=25 {
        c.screen.write_at(1, row, &"x".repeat(80)[..if row == 25 { 79 } else { 80 }]);
    }
    c.screen.window(2, 3, 79, 23);
    c
}

fn text_at(s: &Screen, col: u8, row: u8, len: u8) -> String {
    (col..col + len).map(|c| s.cell(c, row).ch).collect()
}

#[test]
fn the_pause_draws_its_decoration_texts_and_seconds_and_puts_the_screen_back() {
    let mut c = main_screen();
    let before = c.screen.clone();
    c.pause_random = Some(Box::new(Scripted(script())));
    c.show(&View::PauseBegin, &Rows).unwrap();
    c.show(&View::Pause { secs: 7 }, &Rows).unwrap();
    let s = &c.screen;
    let cell = |col, row| {
        let k = s.cell(col, row);
        (k.ch, k.fg, k.bg)
    };
    assert_eq!(cell(1, 1), ('▒', 14, 1), "cell 1, attribute 1Eh");
    assert_eq!(cell(80, 25), ('▒', 14, 1), "cell 2000");
    assert_eq!(cell(2, 2), ('▒', 7, 2), "cell 82, attribute 27h");
    assert_eq!(text_at(s, 29, 12, 19), " К О М Е Р С А Н Т ");
    assert!((29..48).all(|col| (s.cell(col, 12).fg, s.cell(col, 12).bg) == (15, 0)), "colour 15 on 0");
    assert_eq!(text_at(s, 33, 14, 13), " П А У З А  7");
    assert!((33..45).all(|col| (s.cell(col, 14).fg, s.cell(col, 14).bg) == (0x8F, 0)), "8Fh on 0");
    assert_eq!((s.cell(45, 14).fg, s.cell(45, 14).bg), (14, 0), "the seconds in 14 on 0");
    c.show(&View::PauseEnd, &Rows).unwrap();
    assert_eq!((1..=25).map(|r| c.screen.row_text(r)).collect::<Vec<_>>(), (1..=25).map(|r| before.row_text(r)).collect::<Vec<_>>());
    assert!((1..=25).all(|r| (1..=80).all(|col| c.screen.cell(col, r) == before.cell(col, r))), "every cell as before");
    assert_eq!((c.screen.fg, c.screen.bg), (14, 1), "colours 14 on 1 (0000:59C3-59CE)");
}

/// Q3 (coordinator, KOM-246): «П А У З А» reaches the terminal blinking (SGR 5, ended by SGR 25), and a screen with no 8Fh cell
/// has no blink at all.
#[test]
fn only_the_pause_text_blinks() {
    let mut c = main_screen();
    let mut plain = Vec::new();
    render(&c.screen, &mut plain).unwrap();
    assert!(!String::from_utf8(plain).unwrap().contains("\u{1b}[5m"), "no blink on the main screen");
    c.show(&View::PauseBegin, &Rows).unwrap();
    c.show(&View::Pause { secs: 1 }, &Rows).unwrap();
    let mut out = Vec::new();
    render(&c.screen, &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert_eq!(text.matches("\u{1b}[5m").count(), 1, "{text:?}");
    let blink = text.split("\u{1b}[5m").nth(1).unwrap().split("\u{1b}[25m").next().unwrap();
    assert!(blink.ends_with(" П А У З А  "), "{blink:?}");
}

/// Without a generator (the replay's headless screen) the pause draws its texts and no decoration.
#[test]
fn no_generator_no_decoration() {
    let mut c = main_screen();
    c.show(&View::PauseBegin, &Rows).unwrap();
    c.show(&View::Pause { secs: 0 }, &Rows).unwrap();
    assert_eq!(c.screen.cell(1, 1).ch, 'x');
    assert_eq!(text_at(&c.screen, 33, 14, 13), " П А У З А  0");
}

// R28 (review r1 B1): each check of the two fakes, shown rejecting.

#[test]
#[should_panic(expected = "Scripted: random(8) asked, script has Some(Real(")]
fn scripted_refuses_random_where_a_real_is_scripted() {
    Scripted(vec![half()].into()).random(8);
}

#[test]
#[should_panic(expected = "Scripted: random_real asked, script has Some(Random(")]
fn scripted_refuses_a_real_where_a_random_is_scripted() {
    Scripted(vec![Draw::Random(8, 1)].into()).random_real();
}

#[test]
#[should_panic(expected = "Scripted: random(16) asked, script has Some(Random(8, 1))")]
fn scripted_refuses_a_wrong_bound() {
    Scripted(vec![Draw::Random(8, 1)].into()).random(16);
}

#[test]
#[should_panic(expected = "Scripted: random(8) asked, script has Some(Random(8, 8))")]
fn scripted_refuses_a_value_not_below_the_bound() {
    Scripted(vec![Draw::Random(8, 8)].into()).random(8);
}

#[test]
#[should_panic(expected = "Scripted: random_real asked, script has Some(Real(")]
fn scripted_refuses_a_real_of_1() {
    Scripted(vec![Draw::Real(Real48::from_i32(1))].into()).random_real();
}

#[test]
#[should_panic(expected = "Scripted: random_real asked, script has Some(Real(")]
fn scripted_refuses_a_negative_real() {
    Scripted(vec![Draw::Real(Real48::from_i32(-1))].into()).random_real();
}

#[test]
#[should_panic(expected = "Scripted: random(2) asked, script has None")]
fn scripted_refuses_a_draw_past_the_script() {
    Scripted(VecDeque::new()).random(2);
}

#[test]
#[should_panic(expected = "Scripted: 1 draws unused")]
fn scripted_refuses_draws_left_over() {
    drop(Scripted(vec![half()].into()));
}

#[test]
fn rows_refuses_an_unknown_id() {
    let id = MessageId("str_0000_5a5a");
    assert_eq!(Rows.text(id, &[]), Err(MessageError::UnknownId(id)));
}

#[test]
#[should_panic(expected = "Rows: the pause's texts take no parameter")]
fn rows_refuses_a_parameter() {
    let _ = Rows.text(MessageId("str_0000_57ac"), &[Param::Int(1)]);
}

#[test]
#[should_panic(expected = "Rows: no parameter here")]
fn rows_refuses_a_param_lookup() {
    let _ = Rows.param(&Param::Int(1));
}

/// R58: the decoration keeps the original's attributes, exempt from R33. ▒ in 1 on 1 (attribute 11h), which R33 would draw grey
/// (SGR 38;5;7), reaches the terminal in dark blue on dark blue (38;5;4, 48;5;4). The texts are not exempt.
#[test]
fn the_decoration_keeps_its_original_attribute() {
    let mut c = main_screen();
    let mut d = vec![Draw::Random(8, 1), Draw::Random(16, 1), Draw::Random(2, 1)];
    for _ in 0..20 {
        d.extend([Draw::Random(2000, 0), half(), half()]);
    }
    c.pause_random = Some(Box::new(Scripted(d.into())));
    c.show(&View::PauseBegin, &Rows).unwrap();
    c.show(&View::Pause { secs: 1 }, &Rows).unwrap();
    let shade = c.screen.cell(1, 1);
    assert_eq!((shade.ch, shade.fg, shade.bg), ('▒', 1, 1));
    assert_eq!(adapter_terminal::terminal::drawn_fg(shade), 1, "drawn as the original sets it");
    let mut out = Vec::new();
    render(&c.screen, &mut out).unwrap();
    assert!(String::from_utf8(out).unwrap().starts_with("\u{1b}[1;1H\u{1b}[38;5;4m\u{1b}[48;5;4m▒"), "dark blue on dark blue");
    assert!(!c.screen.cell(34, 14).original_colour, "«П А У З А» follows R33 as before");
}
