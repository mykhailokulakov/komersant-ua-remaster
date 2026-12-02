//! UC8 use case with the port fakes: KOM-108 test cases 1 to 7 through `bank_visit` (`spec/bank.md` rules 1 to 12; turn-calendar
//! rule 10; `car.md` C3, C4). Each test scripts every key, line and draw the visit reads; the fakes fail on one left over.
mod support;
use app::bank_visit::bank_visit;
use app::bankruptcy::Ports;
use app::main_screen::GameState;
use app::ports::*;
use domain::bank::Accounts;
use domain::calendar::{Calendar, Date, Turns};
use domain::market::Market;
use domain::real48::Real48;
use domain::start::{Player, PriceHistory, Rates, StartState, MAX_PLAYERS};
use support::*;

/// BC of the bank-seed run, 15.159.
const BC: [u8; 6] = [0x84, 0x2e, 0x60, 0xa5, 0x8b, 0x72];

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

/// One player with the bank-seed values (43375 money, 84 acres, car 5) on Tuesday 11 April 2000; rates 9 (credit) and 7 (lent).
fn game() -> GameState {
    let mut players = [Player::default(); MAX_PLAYERS];
    players[0] = Player { money: int(43375), land: int(84), rating: Real48::from_bytes(BC), car: 5, house_rooms: 1, ..Player::default() };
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

/// A `RandomReal` that is no car trouble (seed FFFFFFFFh, about 0.99999).
fn smooth_ride() -> Draw {
    Draw::Real(random_real_of(0xFFFF_FFFF))
}

fn key(c: char) -> Entry {
    Entry::Key(Key::Char(c))
}

fn line(s: &str) -> Entry {
    Entry::Line(s.into())
}

struct Visit {
    views: Vec<View>,
    cues: Vec<SoundCue>,
    tones: Vec<Tone>,
}
impl Visit {
    fn ids(&self) -> Vec<&'static str> {
        flat_ids(&self.views)
    }
}

/// One visit; every scripted entry and draw must be used.
fn visit(g: &mut GameState, input: Vec<Entry>, draws: &[Draw]) -> Visit {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(input);
    let mut clock = ScriptedClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    let mut random = ScriptedRandom::new(draws);
    let mut speaker = FakeSpeaker::default();
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog };
    bank_visit(g, &mut p).unwrap();
    input.assert_done();
    random.finish();
    Visit { views: presenter.views, cues: presenter.cues, tones: speaker.tones() }
}

/// Rule 2: the window, the header 1..6, two `+` rows of money lent and two `-` rows of credit (`Str(x:10:0)`), the underline.
/// Rule 1: Esc at the table leaves before any gate or draw.
#[test]
fn the_table_shows_the_slots_and_esc_leaves() {
    let mut g = game();
    g.accounts[0].lent_balance[6] = int(1234);
    g.accounts[0].credit_balance[5] = int(2500);
    let v = visit(&mut g, vec![Entry::Key(Key::Esc)], &[]);
    let w = |x: &str| format!("{x:>10}");
    let mut lent = vec![w("0"); 12];
    lent[6] = w("1234");
    let mut credit = vec![w("0"); 12];
    credit[5] = w("2500");
    assert_eq!(v.views, [View::BankTable { lent, credit }]);
}

/// Rule 3 and test case 1: on the 1st and on a Sunday the bank shows its box and the visit ends, with no draw.
#[test]
fn the_first_of_the_month_and_sunday_end_the_visit_with_no_draw() {
    let mut g = game();
    g.calendar.date.day_of_month = 1;
    g.calendar.weekday = 7;
    let v = visit(&mut g, vec![key('x'), key('x')], &[]);
    assert_eq!(&v.ids()[4..], ["str_0000_1e20", "str_0000_1e29"]);
    let mut g = game();
    g.calendar.weekday = 7;
    let v = visit(&mut g, vec![key('x'), key('x')], &[]);
    assert_eq!(&v.ids()[4..], ["str_0000_1e20", "str_0000_1e50"]);
}

/// Rule 3: a player in treatment is stopped first (`TreatmentBlocksVisit` 0000:1D0D), even on the 1st.
#[test]
fn treatment_comes_before_every_other_gate() {
    let mut g = game();
    g.calendar.date.day_of_month = 1;
    g.calendar.hospital_days_left[0] = 3;
    let v = visit(&mut g, vec![key('x'), key('x')], &[]);
    assert_eq!(&v.ids()[4..], ["str_0000_1cce", "str_0000_1cd5"]);
}

/// Test case 2: on 7 January (a Friday here) the greeting box ends the visit; with no car the secretary's box does. No draw.
#[test]
fn a_holiday_and_no_car_end_the_visit_with_no_draw() {
    let mut g = game();
    g.calendar.date = Date { day_of_month: 7, month: 1, year: 2000 };
    g.calendar.weekday = 5;
    let v = visit(&mut g, vec![key('x'), key('x')], &[]);
    assert_eq!(&v.ids()[4..], ["str_0000_0041", "str_0000_004f", "ds_001e"]);
    let mut g = game();
    g.start.players[0].car = 0;
    let v = visit(&mut g, vec![key('x'), key('x')], &[]);
    assert_eq!(&v.ids()[4..], ["str_0000_1c3e", "str_0000_1c48", "str_0000_1e65", "str_0000_1c69"]);
}

/// Test case 3: the car-trouble draw comes first; a hit runs `CarBreakdown`: the «сломалась» box, the divisor draw and the second
/// box; the player loses the car.
#[test]
fn car_trouble_runs_car_breakdown() {
    let mut g = game();
    let hit = Draw::Real(random_real_of(0x0001_0000)); // about 0.0000153, below 0.01 / 26
    let v = visit(&mut g, vec![key('x'), key('x'), key('x')], &[hit, Draw::Real(random_real_of(0x9E37_79B9))]);
    assert_eq!(&v.ids()[4..], ["str_0000_1ae4", "str_0000_1aec", "ds_00da", "str_0000_1af8", "str_0000_1ae4", "str_0000_1b00"]);
    assert_eq!((g.start.players[0].car, g.start.market.car_broken[4]), (0, 1));
}

/// Test case 3: a model already broken makes the trip fail after the draw; the box says «сломана», and the car stays.
#[test]
fn a_broken_model_ends_every_trip() {
    let mut g = game();
    g.start.market.car_broken[4] = 1;
    let v = visit(&mut g, vec![key('x'), key('x')], &[smooth_ride()]);
    assert_eq!(&v.ids()[4..], ["str_0000_1ae4", "str_0000_1aec", "ds_00df", "str_0000_1af8"]);
    assert_eq!(g.start.players[0].car, 5);
}

/// Rule 4: the choice box repeats on any other key, lowercase `y` included; Esc leaves.
#[test]
fn the_choice_repeats_until_esc_0_or_1() {
    let mut g = game();
    let v = visit(&mut g, vec![key('x'), key('y'), key('2'), Entry::Key(Key::Esc)], &[smooth_ride()]);
    assert_eq!(v.ids().iter().filter(|&&id| id == "str_0000_1e75").count(), 3);
    assert_eq!(g.accounts[0], Accounts::default());
}

/// Test case 4: with land below BC and money above 50000.0 the bank refuses (rule 5, F-2).
#[test]
fn the_rich_with_little_land_are_refused() {
    let mut g = game();
    g.start.players[0].money = int(50001);
    g.start.players[0].land = int(15);
    let v = visit(&mut g, vec![key('x'), key('1'), key('x')], &[smooth_ride()]);
    assert_eq!(&v.ids()[6..], ["str_0000_1ec1", "str_0000_1eca"]);
}

/// Test cases 5 to 7 with uppercase `Y`: the amount entry refuses text, a lone `.` (F-6, 0.0 is below 1.0) and 0.5 with a beep, then
/// «Это многовато!» for twice the money; the term entry refuses 0 and 12. 1000 for 3 months on 11 April fills the July slot, due on
/// the 10th, at 9 percent. With `borrow_count` 2 the rate then rises by `(9 div 2) * 2 + Random(18)`, 8 + 5, to 22 (rule 10).
#[test]
fn a_credit_fills_its_slot_and_raises_the_rate() {
    let mut g = game();
    g.borrow_count = 2;
    let input = vec![key('x'), key('Y'), line("abc"), line("."), line("0.5"), line("86750"), line(" 1000"), line("0"), line("12"), line("3")];
    let v = visit(&mut g, input, &[smooth_ride(), Draw::Random { n: 18, value: 5 }]);
    assert_eq!(&v.ids()[6..], ["str_0000_1efe", "str_0000_1f1e", "str_0000_1efe", "str_0000_1d2d"]);
    // KOM-152: after each refused line the entry starts again at its saved point, with no second prompt
    let first = v.views.iter().position(|v| v.ids() == [MessageId("str_0000_1efe")]).unwrap();
    let kinds: Vec<&str> = v.views[first..].iter().map(|v| if *v == View::LineAgain { "again" } else { "view" }).collect();
    assert_eq!(kinds, ["view", "again", "again", "again", "view", "view", "view", "again", "again"], "1efe, 3 refused, 1f1e, 1efe, 1d2d, 2 refused");
    assert_eq!(v.cues, [SoundCue::Beep; 5], "the beeps");
    assert_eq!(v.tones, [Tone::Sound(1000), Tone::NoSound], "the choice box's click");
    let a = &g.accounts[0];
    assert_eq!((a.credit_balance[6], a.credit_due_day[6], a.credit_rate[6], a.credit_total), (int(1000), 10, 9, int(1000)));
    assert_eq!((g.start.players[0].money, g.start.rates.credit_percent, g.borrow_count), (int(44375), 22, 3));
}

/// Rule 7 before rule 8 (KOM-255): the amount is in money and `credit_total` while the term prompt waits (0000:245A-24F0, then
/// `AskLoanTerm` at 0000:24F5); the slot is still empty. A key scripted where the term line is read stops the visit there.
#[test]
fn the_credit_reaches_money_before_the_term_is_asked() {
    let mut g = game();
    let input = vec![key('x'), key('1'), line("1000"), key('x')];
    let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| visit(&mut g, input, &[smooth_ride()])));
    let message = stopped.err().and_then(|p| p.downcast_ref::<&str>().map(|m| m.to_string())).unwrap_or_default();
    assert_eq!(message, "FakeInput: a key was scripted, read_line was called", "the visit stops at the term prompt");
    let a = &g.accounts[0];
    assert_eq!((g.start.players[0].money, a.credit_total), (int(44375), int(1000)));
    assert_eq!((a.credit_balance[6], a.credit_due_day[6], a.credit_rate[6]), (Real48::ZERO, 0, 0));
}

/// Rule 6, both ends of `ReadRealInRange(1.0, 1.0E29)`, which are inclusive (0DB6:0315 `ja`, 0DB6:032E `jbe`): with money 1.0E29,
/// 1.00000000001E29 is refused with a beep and 1.0E29 itself (Real48 37E1 07D7 218F) is taken.
#[test]
fn the_largest_amount_is_1e29() {
    let mut g = game();
    let max = Real48::from_regs(0x37E1, 0x07D7, 0x218F);
    g.start.players[0].money = max;
    let input = vec![key('x'), key('1'), line("1.00000000001E29"), line("1.0E29"), line("1")];
    let v = visit(&mut g, input, &[smooth_ride(), Draw::Random { n: 0, value: 0 }]);
    assert_eq!(v.cues, [SoundCue::Beep]);
    assert_eq!(g.accounts[0].credit_total, max);
}

/// Rule 11 at the lower end: 1.0 is taken; 0.99 is refused with a beep. The term ends 1 and 11 are taken here and in
/// `money_lent_fills_its_slot`; 0 and 12 are refused in `a_credit_fills_its_slot_and_raises_the_rate`.
#[test]
fn the_smallest_amount_is_1() {
    let mut g = game();
    let v = visit(&mut g, vec![key('x'), key('0'), line("0.99"), line("1"), line("1")], &[smooth_ride()]);
    assert_eq!(v.cues, [SoundCue::Beep]);
    assert_eq!((g.accounts[0].lent_balance[4], g.accounts[0].lent_total), (int(1), int(1)));
}

/// Rule 8 (R18): `ReadInt` keeps the low word, so `65537` is a term of 1 month; the second credit with `borrow_count` 1 draws
/// `Random(9)`.
#[test]
fn a_term_of_65537_is_one_month() {
    let mut g = game();
    g.borrow_count = 1;
    let v = visit(&mut g, vec![key('x'), key('1'), line("100"), line("65537")], &[smooth_ride(), Draw::Random { n: 9, value: 4 }]);
    assert_eq!((v.cues, v.tones), (vec![], vec![Tone::Sound(1000), Tone::NoSound]), "the choice box's click and no beep");
    assert_eq!((g.accounts[0].credit_balance[4], g.start.rates.credit_percent, g.borrow_count), (int(100), 9 + 4 + 4, 2));
}

/// Test cases 5 and 6 for money lent, with uppercase `N`: an amount not below money gets `NotEnoughMoney`; 3375 for 11 months
/// fills the March slot at 7 percent; the rates and `borrow_count` stay.
#[test]
fn money_lent_fills_its_slot() {
    let mut g = game();
    let v = visit(&mut g, vec![key('x'), key('N'), line("43375"), key('x'), line("3375"), line("11")], &[smooth_ride()]);
    assert_eq!(&v.ids()[6..], ["str_0000_1f2d", "str_0000_0000", "str_0000_0009", "str_0000_1f2d", "str_0000_1d2d"]);
    let a = &g.accounts[0];
    assert_eq!((a.lent_balance[2], a.lent_due_day[2], a.lent_rate[2], a.lent_total), (int(3375), 10, 7, int(3375)));
    assert_eq!((g.start.players[0].money, g.start.rates.credit_percent, g.borrow_count), (int(40000), 9, 0));
}
