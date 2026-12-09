use adapter_clock::SystemClock;
use adapter_messages::MessagesUk;
use adapter_random::OriginalRandom;
use adapter_terminal::draw::Canvas;
use adapter_terminal::screen::Screen;
use adapter_terminal::terminal::edit_line;
use app::bank_visit::bank_visit;
use app::bankruptcy::Ports;
use app::main_screen::GameState;
use app::ports::{CrtLine, Key, Line, MessageId, Messages, PlayerInput, Presenter, Speaker, View, NO_LIMIT};
use domain::bank::Accounts;
use domain::calendar::{Calendar, Date, Turns};
use domain::market::Market;
use domain::real48::Real48;
use domain::start::{Player, PriceHistory, Rates, StartState, MAX_PLAYERS};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Duration;

const RIGHT: u8 = 74;

struct Drawn(Rc<RefCell<Canvas>>, MessagesUk);

impl Presenter for Drawn {
    fn show(&mut self, view: View) {
        self.0.borrow_mut().show(&view, &self.1).unwrap();
    }
}

struct Read {
    at: (u8, u8),
    start: Screen,
    end: Screen,
}

struct Typed {
    canvas: Rc<RefCell<Canvas>>,
    keys: VecDeque<Key>,
    reads: Vec<Read>,
    line: CrtLine,
}

impl Typed {
    fn key(&mut self, _wait: Option<Duration>) -> Option<Key> {
        let key = self.keys.pop_front().expect("the script ran out");
        match key {
            Key::F(n) => assert!((1..=10).contains(&n), "F{n} is not a key the terminal yields (F1 to F10)"),
            Key::Char(c) => assert!(!c.is_control(), "Char({c:?}) is a control code, which the terminal never yields as a Char"),
            Key::Other(b) => assert!(adapter_terminal::keys::is_other_byte(b), "Other({b:#04X}) is not a byte the terminal yields"),
            _ => {}
        }
        Some(key)
    }
    fn echo(&mut self, f: impl FnOnce(&mut Screen)) {
        f(&mut self.canvas.borrow_mut().screen);
    }
    fn done(&self) {
        assert!(self.keys.is_empty(), "keys left over: {:?}", self.keys);
    }
    fn screen(&self) -> Screen {
        self.canvas.borrow().screen.clone()
    }
}

impl PlayerInput for Typed {
    fn next_key(&mut self, wait_ms: u32) -> Option<Key> {
        assert_eq!(wait_ms, NO_LIMIT, "a scripted key has no time to wait for");
        let key = self.key(None);
        self.canvas.borrow_mut().close_box();
        key
    }

    fn read_line(&mut self, max: usize) -> String {
        let start = self.screen();
        let read = self.read_line_as_the_terminal(max);
        let end = self.screen();
        self.reads.push(Read { at: start.cursor(), start, end });
        read
    }

    fn flush(&mut self) {}

    fn key_pressed(&mut self) -> bool {
        panic!("the bank does not poll for a key")
    }
    fn input_line(&mut self) -> &mut CrtLine {
        &mut self.line
    }
}

impl Typed {
    fn read_line_as_the_terminal(&mut self, max: usize) -> String {
        self.canvas.borrow_mut().start_entry();
        let mut line = std::mem::take(&mut self.line);
        line.start();
        loop {
            let Some(key) = self.key(None) else { continue };
            let mut done = false;
            self.echo(|s| done = edit_line(&mut line, key, max, s));
            if done {
                let text = line.line();
                self.line = line;
                return text;
            }
        }
    }
}

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

fn game() -> GameState {
    let mut players = [Player::default(); MAX_PLAYERS];
    let rating = Real48::from_bytes([0x84, 0x2e, 0x60, 0xa5, 0x8b, 0x72]);
    players[0] = Player { money: int(43375), land: int(84), rating, car: 5, house_rooms: 1, ..Player::default() };
    let z = Real48::ZERO;
    let start = StartState {
        player_count: 1,
        players,
        rates: Rates { house_fee: z, land_fee: z, income_tax: z, credit_percent: 9, lent_percent: 7, car_insurance_percent: 50, house_insurance_percent: 50 },
        market: Market { car_value: int(46029), car_price: [int(50000); 11], ..Market::default() },
        history: PriceHistory { land: [z; 12], oil: [z; 12] },
        oil_usage: z,
        game_speed_divisor: 2,
    };
    let mut calendar = Calendar::at_start();
    calendar.date = Date { day_of_month: 11, month: 4, year: 2000 };
    calendar.weekday = 2;
    GameState { start, turns: Turns::at_start(1), calendar, accounts: [Accounts::default(); MAX_PLAYERS], names: vec!["a".into()], score: 0, sound_on: false, borrow_count: 0, events: domain::events::EventState::default(), music: None, high_scores: Default::default(), exchange: Default::default() }
}

fn typed(s: &str) -> impl Iterator<Item = Key> + '_ {
    s.chars().map(Key::Char).chain([Key::Enter])
}

fn rig(keys: Vec<Key>) -> (Drawn, Typed) {
    let canvas = Rc::new(RefCell::new(Canvas::default()));
    (Drawn(canvas.clone(), MessagesUk::new().unwrap()), Typed { canvas, keys: keys.into(), reads: vec![], line: CrtLine::default() })
}

fn lend(amount: &[&str], term: &[&str]) -> (Screen, Typed) {
    let lines = amount.iter().chain(term).flat_map(|s| typed(s));
    let (mut presenter, mut input) = rig([Key::Char('x'), Key::Char('0')].into_iter().chain(lines).collect());
    presenter.show(View::MainScreen);
    let mut g = game();
    let (mut clock, mut random) = (SystemClock, OriginalRandom::new(0x7856_3412));
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut Quiet, log: &mut app::ports::NoLog };
    bank_visit(&mut g, &mut p).unwrap();
    input.done();
    assert_eq!(g.accounts[0].lent_total, int(1), "the visit lent 1");
    assert_eq!(input.reads.len(), amount.len() + term.len());
    (input.screen(), input)
}

fn retries_re_enter_at_the_saved_point(reads: &[Read]) {
    let (x, y) = reads[0].at;
    for (k, pair) in reads.windows(2).enumerate() {
        let (before, now) = (&pair[0], &pair[1]);
        assert_eq!(now.at, (x, y), "attempt {} starts at the saved point", k + 2);
        for row in 1..=25 {
            let mut want: Vec<char> = before.end.row_text(row).chars().collect();
            if row == y {
                want[usize::from(x) - 1..usize::from(RIGHT)].fill(' ');
            }
            assert_eq!(now.start.row_text(row), want.into_iter().collect::<String>(), "attempt {}, row {row}", k + 2);
        }
    }
}

fn rest(s: &Screen, x: u8, y: u8) -> String {
    (x..=RIGHT).map(|c| s.cell(c, y).ch).collect()
}

#[test]
fn every_attempt_starts_at_the_saved_point_and_the_table_stays() {
    let entry = ["xxxxxxxx", "x", "x", "x", "1"];
    let (end, input) = lend(&entry, &entry);
    let (amount, term) = input.reads.split_at(5);
    retries_re_enter_at_the_saved_point(amount);
    retries_re_enter_at_the_saved_point(term);
    let before = &amount[0].start;
    let ((ax, ay), (tx, ty)) = (amount[0].at, term[0].at);
    assert!(before.row_text(12).contains("         1         2         3         4         5         6"), "the header on row 12");
    for row in (1..=25).filter(|&r| r != ay && r != ty) {
        assert_eq!(end.row_text(row), before.row_text(row), "row {row}");
    }
    for ((x, y), first) in [((ax, ay), before), ((tx, ty), &term[0].start)] {
        let prompt = |s: &Screen| s.row_text(y).chars().take(usize::from(x) - 1).collect::<String>();
        assert_eq!(prompt(&end), prompt(first), "the prompt on row {y}");
        assert_eq!(rest(&end, x, y), format!("1{}", " ".repeat(usize::from(RIGHT - x))), "row {y}: the last echo, then the row cleared");
    }
    assert_eq!((ay, ty), (12 + 6, 12 + 7), "rows 7 and 8 of the bank window, whose row 1 (the header) is row 12");
}

#[test]
fn a_scrolled_retry_re_enters_without_a_second_prompt() {
    let (long_amount, long_term) = ("x".repeat(120), "x".repeat(45));
    let (end, input) = lend(&[&long_amount, "1"], &[&long_term, "x", "1"]);
    let (amount, term) = input.reads.split_at(2);
    let table = |s: &Screen| (12..=17).map(|r| s.row_text(r)).collect::<Vec<_>>();
    assert_ne!(table(&amount[0].end), table(&amount[0].start), "the long amount scrolled the window");
    assert_ne!(table(&term[0].end), table(&term[0].start), "the long term scrolled the window");
    retries_re_enter_at_the_saved_point(amount);
    retries_re_enter_at_the_saved_point(term);
    let prompt = MessagesUk::new().unwrap().text(MessageId("str_0000_1d2d"), &[]).unwrap();
    let rows = (1..=25).filter(|&r| end.row_text(r).contains(prompt.as_str())).count();
    assert_eq!(rows, 1, "the term prompt is on screen once");
}

#[test]
fn a_retry_re_enters_at_the_point_its_own_read_saved() {
    let (mut presenter, mut input) = rig(["1", "x", "1"].iter().flat_map(|s| typed(s)).collect());
    presenter.show(View::Text(Line::msg("str_0000_1efe")));
    input.read_line(126);
    input.canvas.borrow_mut().screen.goto(10, 3);
    input.canvas.borrow_mut().screen.write("bet: ");
    input.read_line(126);
    presenter.show(View::LineAgain);
    input.read_line(126);
    input.done();
    assert_eq!(input.reads[2].at, (15, 3), "the retry starts after the second prompt");
    assert_eq!(input.screen().row_text(3).trim_end(), "         bet: 1", "the second prompt's row: the last echo only");
    assert!(input.screen().row_text(7).trim_end().ends_with('1'), "row 7 keeps the first line's echo");
}

#[test]
fn the_first_pass_clears_the_rest_of_the_row() {
    let (_, mut input) = rig(typed("1").collect());
    {
        let s = &mut input.canvas.borrow_mut().screen;
        s.goto(1, 5);
        s.write("old text on row 5, far past the prompt");
        s.goto(1, 6);
        s.write("row 6 stays");
        s.goto(1, 5);
        s.write("bet: ");
    }
    input.read_line(126);
    input.done();
    let end = input.screen();
    assert_eq!(end.row_text(5), format!("bet: 1{}", " ".repeat(74)), "the prompt, the echo, then blanks to column 80");
    assert_eq!(end.row_text(6).trim_end(), "row 6 stays", "only the read's own row is cleared");
}

#[test]
fn line_again_before_any_line_read_changes_nothing() {
    let mut canvas = Canvas::default();
    canvas.screen.write("abc");
    canvas.screen.goto(2, 1);
    let before = canvas.screen.row_text(1);
    canvas.show(&View::LineAgain, &MessagesUk::new().unwrap()).unwrap();
    assert_eq!(canvas.screen.row_text(1), before, "the row is not cleared");
    assert_eq!(canvas.screen.cursor(), (2, 1), "the cursor does not move");
}

#[test]
#[should_panic(expected = "the script ran out")]
fn the_typed_input_refuses_a_read_past_its_script() {
    rig(vec![]).1.read_line(126);
}

#[test]
#[should_panic(expected = "keys left over")]
fn the_typed_input_refuses_a_key_left_over() {
    rig(vec![Key::Enter]).1.done();
}

#[test]
#[should_panic(expected = "a scripted key has no time to wait for")]
fn the_typed_input_refuses_a_timed_read() {
    rig(vec![Key::Enter]).1.next_key(100);
}

#[test]
#[should_panic(expected = "F0 is not a key the terminal yields")]
fn the_typed_input_refuses_f0() {
    rig(vec![Key::F(0)]).1.next_key(NO_LIMIT);
}

#[test]
fn the_typed_input_re_types_the_previous_line_with_ctrl_f() {
    let keys = [Key::Char('1'), Key::Char('2'), Key::Char('3'), Key::Enter, Key::Char('9'), Key::Other(0x06), Key::Enter];
    let mut input = rig(keys.to_vec()).1;
    assert_eq!((input.read_line(126), input.read_line(126)), ("123".to_string(), "923".to_string()));
}

#[test]
#[should_panic(expected = "Other(0x41) is not a byte the terminal yields")]
fn the_typed_input_refuses_an_other_byte_the_terminal_never_gives() {
    rig(vec![Key::Other(0x41)]).1.next_key(NO_LIMIT);
}

#[test]
fn the_typed_input_takes_ctrl_a_in_a_line() {
    let mut input = rig(vec![Key::Char('9'), Key::Other(0x01), Key::Char('5'), Key::Enter]).1;
    assert_eq!(input.read_line(126), "5");
}

#[test]
#[should_panic(expected = "F11 is not a key the terminal yields")]
fn the_typed_input_refuses_f11() {
    rig(vec![Key::F(11)]).1.next_key(NO_LIMIT);
}

#[test]
#[should_panic(expected = "is a control code")]
fn the_typed_input_refuses_a_control_character() {
    rig(vec![Key::Char('\u{7}'), Key::Enter]).1.read_line(126);
}

struct Quiet;
impl Speaker for Quiet {
    fn sound(&mut self, _: u16) {}
    fn no_sound(&mut self) {}
    fn beep(&mut self) {}
    fn set_on(&mut self, _: bool) {}
}
