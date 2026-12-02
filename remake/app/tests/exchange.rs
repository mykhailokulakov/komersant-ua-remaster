//! KOM-244 (EX1): the exchange visit through `exchange_visit` with the port fakes (`spec/exchange.md` rules 1 to 5, 21, 25;
//! `car.md` C3, C4). Each test scripts every key and draw the visit reads; the fakes fail on one left over or one missing.
#[allow(dead_code)] // the shared fakes; this file uses some
mod support;
use app::bankruptcy::Ports;
use app::exchange::exchange_visit;
use app::main_screen::GameState;
use app::ports::*;
use domain::bank::Accounts;
use domain::calendar::{Calendar, Date, Turns};
use domain::exchange::Exchange;
use domain::market::Market;
use domain::real48::Real48;
use domain::start::{Player, PriceHistory, Rates, StartState, MAX_PLAYERS};
use support::*;

/// BC of the bank-seed run, 15.159: Round(15.159 / 38 - 1) = -1, so the broker serves any car.
const BC: [u8; 6] = [0x84, 0x2e, 0x60, 0xa5, 0x8b, 0x72];
/// The ids `View::Exchange` shows before any box.
const WINDOW_IDS: usize = 8;

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

/// One player with car 5 on Tuesday 11 April 2000; land 227 and oil 36, the April history entries 230 and 38.
fn game() -> GameState {
    let mut players = [Player::default(); MAX_PLAYERS];
    players[0] = Player { money: int(43375), land: int(84), rating: Real48::from_bytes(BC), car: 5, house_rooms: 1, ..Player::default() };
    let z = Real48::ZERO;
    let mut history = PriceHistory { land: [int(999); 12], oil: [int(99); 12] };
    for (m, (l, o)) in [(227, 36), (250, 30), (241, 33), (230, 38)].into_iter().enumerate() {
        (history.land[m], history.oil[m]) = (int(l), int(o));
    }
    let start = StartState {
        player_count: 1,
        players,
        rates: Rates { house_fee: z, land_fee: z, income_tax: z, credit_percent: 9, lent_percent: 7, car_insurance_percent: 50, house_insurance_percent: 50 },
        market: Market { car_value: int(46029), car_price: [int(50000); 11], land_price: int(227), oil_price: int(36), ..Market::default() },
        history,
        oil_usage: z,
        game_speed_divisor: 2,
    };
    let mut calendar = Calendar::at_start();
    calendar.date = Date { day_of_month: 11, month: 4, year: 2000 };
    calendar.weekday = 2;
    GameState { start, turns: Turns::at_start(1), calendar, accounts: [Accounts::default(); MAX_PLAYERS], names: vec!["a".into()], score: 0, sound_on: false, borrow_count: 0, events: domain::events::EventState::default(), music: None, high_scores: Default::default(), exchange: Default::default() }
}

/// A closing draw above 0.08, so the exchange stays open.
fn open() -> Draw {
    Draw::Real(random_real_of(0x8000_0000))
}

/// A closing draw below 0.08 (seed 343597383, 0.0799999998).
fn closes() -> Draw {
    Draw::Real(random_real_of(343_597_383))
}

/// A `RandomReal` that is no car trouble (seed FFFFFFFFh, about 0.99999).
fn smooth_ride() -> Draw {
    Draw::Real(random_real_of(0xFFFF_FFFF))
}

fn key(c: char) -> Entry {
    Entry::Key(Key::Char(c))
}

fn noon() -> ScriptedClock {
    ScriptedClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 })
}

/// One visit; every scripted key and draw must be used.
fn visit(g: &mut GameState, keys: Vec<Entry>, draws: &[Draw]) -> Vec<View> {
    let (mut presenter, mut input, mut clock) = (FakePresenter::default(), FakeInput::new(keys), noon());
    let (mut random, mut speaker) = (ScriptedRandom::new(draws), FakeSpeaker::default());
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut NoLog };
    exchange_visit(g, &mut p).unwrap();
    input.assert_done();
    random.finish();
    presenter.views
}

/// The catalogue ids shown after the window.
fn after_window(views: &[View]) -> Vec<&'static str> {
    flat_ids(views)[WINDOW_IDS..].to_vec()
}

/// Rules 1 and 25: the window holds months 1 to 4 (April), each `Round`ed, and both prices; served, the hint line comes, and
/// Esc leaves with nothing changed.
#[test]
fn the_window_shows_months_1_to_month_and_esc_leaves() {
    let mut g = game();
    g.start.history.land[3] = Real48::from_bytes([0x88, 0, 0, 0, 0, 0x66]); // 230.0 exactly
    g.start.market.land_price = Real48::from_bytes([0x88, 0, 0, 0, 0x80, 0x63]); // 227.5, rounds away from zero to 228
    let views = visit(&mut g, vec![Entry::Key(Key::Esc)], &[open(), smooth_ride()]);
    assert_eq!(views[0], View::Exchange { land: vec![227, 250, 241, 230], oil: vec![36, 30, 33, 38], land_price: 228, oil_price: 36 });
    assert_eq!(after_window(&views), ["str_0000_3287"]);
    assert_eq!((g.start.players[0].money, g.exchange), (int(43375), Exchange::default()));
}

/// Gate (a): in hospital the window, then «Лікар», and no draw, even on a Sunday.
#[test]
fn treatment_comes_first_and_draws_nothing() {
    let mut g = game();
    g.calendar.hospital_days_left[0] = 3;
    g.calendar.weekday = 7;
    let views = visit(&mut g, vec![key('x')], &[]);
    assert!(matches!(views[0], View::Exchange { .. }));
    assert_eq!(after_window(&views), ["str_0000_1cce", "str_0000_1cd5"]);
}

/// Gate (b): on a Sunday «Пробачте» / «Сьогодні неділя!», before the holiday (1 May 2000 made a Sunday here), no draw.
#[test]
fn sunday_comes_before_the_holiday_and_draws_nothing() {
    let mut g = game();
    g.calendar.date = Date { day_of_month: 1, month: 5, year: 2000 };
    g.calendar.weekday = 7;
    assert_eq!(after_window(&visit(&mut g, vec![key('x')], &[])), ["str_0000_324c", "str_0000_3255"]);
}

/// Gate (c): on 1 January (checklist S4) the greeting «Зі святом!» / «З » + «Новим роком!», with no draw, though the broker
/// would refuse this player and he has no car.
#[test]
fn a_holiday_comes_before_the_broker_and_draws_nothing() {
    let mut g = game();
    g.calendar.date = Date { day_of_month: 1, month: 1, year: 2000 };
    g.calendar.weekday = 6;
    (g.start.players[0].rating, g.start.players[0].car) = (int(100), 0);
    assert_eq!(after_window(&visit(&mut g, vec![key('x')], &[])), ["str_0000_0041", "str_0000_004f", "ds_0002"]);
}

/// Gate (d) and rule 21: BC 340 refuses car 1. `Random(5)` is drawn before any box; line 3 ends with car 1's name; then the
/// refusal of service. No closing draw follows.
#[test]
fn the_broker_refuses_with_line_3_and_the_car_name() {
    let mut g = game();
    (g.start.players[0].rating, g.start.players[0].car) = (int(340), 1);
    let views = visit(&mut g, vec![key('x'), key('x')], &[Draw::Random { n: 5, value: 2 }]);
    assert_eq!(after_window(&views), ["str_0db6_15a7", "ds_01ee", "ds_1705", "str_0db6_15ac", "str_0db6_15b2"]);
}

/// Gate (d) comes before (e) and (f): a rich player with no car is refused, not told to walk; line 1 has no name.
#[test]
fn a_rich_player_without_a_car_is_refused_not_told_to_walk() {
    let mut g = game();
    (g.start.players[0].rating, g.start.players[0].car) = (int(100), 0);
    let views = visit(&mut g, vec![key('x'), key('x')], &[Draw::Random { n: 5, value: 0 }]);
    assert_eq!(after_window(&views), ["str_0db6_15a7", "ds_018e", "str_0db6_15ac", "str_0db6_15b2"]);
    let mut g = game();
    (g.start.players[0].rating, g.start.players[0].car) = (int(100), 0);
    let views = visit(&mut g, vec![key('x'), key('x')], &[Draw::Random { n: 5, value: 2 }]);
    assert_eq!(after_window(&views), ["str_0db6_15a7", "ds_01ee", "str_0db6_15ac", "str_0db6_15b2"], "car_name[0] is empty");
}

/// Gate (e): the closing draw, then `Random(10)`: reason 7 «У нас » + «прорвало каналізацію», under «Просимо вибачення»; the
/// flag is set and the reason kept.
#[test]
fn the_random_closing_shows_its_reason_and_sets_the_flag() {
    let mut g = game();
    let views = visit(&mut g, vec![key('x')], &[closes(), Draw::Random { n: 10, value: 6 }]);
    assert_eq!(after_window(&views), ["str_0000_3271", "str_0000_326a", "ds_1640"]);
    assert_eq!(g.exchange, Exchange { closed: true, closing_reason: 7, ..Default::default() });
}

/// Rule 4: a set flag closes the exchange with a fresh reason, after a closing draw that alone would not close it.
#[test]
fn a_set_flag_closes_with_a_fresh_reason() {
    let mut g = game();
    g.exchange = Exchange { closed: true, closing_reason: 3, ..Default::default() };
    let views = visit(&mut g, vec![key('x')], &[smooth_ride(), Draw::Random { n: 10, value: 0 }]);
    assert_eq!(after_window(&views), ["str_0000_3271", "str_0000_326a", "ds_152c"]);
    assert_eq!(g.exchange, Exchange { closed: true, closing_reason: 1, ..Default::default() });
}

/// KOM-257 class: the reason is stored before the box (0000:3706) and the flag after it (0000:3721).
#[test]
fn the_reason_is_stored_before_the_box_and_the_flag_after() {
    let mut g = game();
    let want = View::MessageBox { title: Line::msg("str_0000_3271"), text: Line::msg("str_0000_326a").then(Line::msg("ds_1640")) };
    stop_at_box(&[closes(), Draw::Random { n: 10, value: 6 }], want, |presenter, random| {
        let (mut input, mut clock, mut speaker) = (FakeInput::new(vec![]), noon(), FakeSpeaker::default());
        let _ = exchange_visit(&mut g, &mut Ports { presenter, input: &mut input, clock: &mut clock, random, speaker: &mut speaker, log: &mut NoLog });
    });
    assert_eq!(g.exchange, Exchange { closed: false, closing_reason: 7, ..Default::default() });
}

/// Gate (f): with no car, after the closing draw, «Секретар» / «У Вас немає автомобіля, пішки до » + «Біржі» + « не дійти»;
/// no car-trouble draw.
#[test]
fn no_car_walks_to_the_exchange_after_the_closing_draw() {
    let mut g = game();
    g.start.players[0].car = 0;
    let views = visit(&mut g, vec![key('x')], &[open()]);
    assert_eq!(after_window(&views), ["str_0000_1c3e", "str_0000_1c48", "str_0000_3281", "str_0000_1c69"]);
}

/// Gate (g): the car-trouble draw is made before the broken test, so a broken model still draws, then «Механік».
#[test]
fn the_car_trouble_draw_comes_before_the_broken_test() {
    let mut g = game();
    g.start.market.car_broken[4] = 1;
    let views = visit(&mut g, vec![key('x')], &[open(), smooth_ride()]);
    assert_eq!(after_window(&views), ["str_0000_1ae4", "str_0000_1aec", "ds_00df", "str_0000_1af8"]);
    let mut g = game();
    let hit = Draw::Real(random_real_of(0x0001_0000)); // about 0.0000153, below 0.01 / 26
    let views = visit(&mut g, vec![key('x'), key('x')], &[open(), hit, Draw::Real(random_real_of(0x9E37_79B9))]);
    assert_eq!(after_window(&views), ["str_0000_1ae4", "str_0000_1aec", "ds_00da", "str_0000_1af8", "str_0000_1ae4", "str_0000_1b00"]);
    assert_eq!(g.start.players[0].car, 0);
}

/// Rule 5 and R49 item 4: other keys are read again; Z, z, N, n and, at the same keys on a Ukrainian layout, Я, я, Т, т ask
/// for the amount of land or oil (an amount the money cannot buy here, so `NotEnoughMoney` ends the visit with no draw).
#[test]
fn the_key_loop_takes_esc_z_n_and_the_ukrainian_letters() {
    for end in ['Z', 'z', 'N', 'n', 'Я', 'я', 'Т', 'т'] {
        let mut g = game();
        let keys = vec![key('x'), key('1'), Entry::Key(Key::F(3)), key('Ф'), key(end), line("1000000"), key('x')];
        let views = visit(&mut g, keys, &[open(), smooth_ride()]);
        let prompt = if "ZzЯя".contains(end) { "str_0000_32cf" } else { "str_0000_3374" };
        assert_eq!(after_window(&views), ["str_0000_3287", prompt, "str_0000_0000", "str_0000_0009"], "{end}");
        assert_eq!(g.start.players[0].money, int(43375));
    }
}

// KOM-251 (EX2): buying land and oil, rules 6 to 13 and 20. Expected prices come from the original RealMul and RealDiv
// (1462:09A4, 09AA) run by `remake/domain/tests/gen/rtl_emu.py`.

fn line(s: &str) -> Entry {
    Entry::Line(s.into())
}

fn bytes(b: [u8; 6]) -> Real48 {
    Real48::from_bytes(b)
}

/// `RandomReal` 0.5, a threshold draw.
fn half() -> Draw {
    Draw::Real(random_real_of(0x8000_0000))
}

fn zero() -> Draw {
    Draw::Real(Real48::ZERO)
}

/// Land's factor at seed CDA668A7h, 3.6870 (`82 ad 57 5d f7 6b`).
fn land_factor() -> Draw {
    Draw::Real(random_real_of(0xCDA6_68A7))
}

/// Rules 6 and 9: 3 acres at 227 cost 681; T is about 95.5, so one threshold draw and no second; no box.
#[test]
fn land_without_a_panic_is_bought() {
    let mut g = game();
    let views = visit(&mut g, vec![key('Z'), line("3")], &[open(), smooth_ride(), half()]);
    assert_eq!(after_window(&views), ["str_0000_3287", "str_0000_32cf"]);
    let pl = &g.start.players[0];
    assert_eq!((pl.money, pl.land, pl.oil), (int(42694), int(87), Real48::ZERO));
    assert_eq!((g.start.market.land_price, g.exchange.closed), (int(227), false));
    let t = g.exchange.totals[0];
    assert_eq!((t.land_bought, t.land_result, t.oil_bought), (int(3), int(-681), Real48::ZERO));
}

/// Rules 10 and 13 on the Ukrainian Т: 10 barrels at 36 cost 360.
#[test]
fn oil_without_a_panic_is_bought() {
    let mut g = game();
    let views = visit(&mut g, vec![key('т'), line("10")], &[open(), smooth_ride(), half()]);
    assert_eq!(after_window(&views), ["str_0000_3287", "str_0000_3374"]);
    let pl = &g.start.players[0];
    assert_eq!((pl.money, pl.land, pl.oil), (int(43015), int(84), int(10)));
    let t = g.exchange.totals[0];
    assert_eq!((t.oil_bought, t.oil_result, t.land_bought), (int(10), int(-360), Real48::ZERO));
}

/// Rule 6: an amount the money cannot buy gives `NotEnoughMoney` and ends the visit before the threshold draw.
#[test]
fn not_enough_money_draws_nothing() {
    let mut g = game();
    let views = visit(&mut g, vec![key('Z'), line("200"), key('x')], &[open(), smooth_ride()]);
    assert_eq!(after_window(&views), ["str_0000_3287", "str_0000_32cf", "str_0000_0000", "str_0000_0009"]);
    assert_eq!(g.start.players[0].money, int(43375));
}

/// Rules 6 and 10: the amount is read in `[1.0, max]`; 0.5 is refused with a beep, and 1.1E27 is above land's bound (1E27 reads as the bound itself) but within
/// oil's.
#[test]
fn the_amount_is_read_within_the_bounds() {
    let mut g = game();
    let views = visit(&mut g, vec![key('Z'), line("0.5"), line("1.1E27"), line("1000000"), key('x')], &[open(), smooth_ride()]);
    assert_eq!(views.iter().filter(|v| **v == View::LineAgain).count(), 2);
    let mut g = game();
    let views = visit(&mut g, vec![key('N'), line("1.1E27"), key('x')], &[open(), smooth_ride()]);
    assert_eq!(views.iter().filter(|v| **v == View::LineAgain).count(), 0);
}

/// A land panic: money 800400 at price 200 and 2002 acres, `R` 0 so T is 2001, `Random(10000)` 1 (2001 < 2002). The price rises
/// by f 3.6870 to `8a 7f ec 40 59 38`, so the money no longer buys the order: `NotEnoughMoney`, the forced `'0'` (no question),
/// `BrokerCalmPanic` and the halving to `89 7f ec 40 59 38`, the history entry the same; the flag is set, nothing bought (F-1).
fn land_panic() -> (GameState, Vec<View>) {
    let mut g = game();
    (g.start.players[0].money, g.start.market.land_price) = (int(800_400), int(200));
    let keys = vec![key('Z'), line("2002"), key('x'), key('x'), key('x'), key('x')];
    let draws = [open(), smooth_ride(), zero(), Draw::Random { n: 10000, value: 1 }, land_factor()];
    let views = visit(&mut g, keys, &draws);
    (g, views)
}

#[test]
fn a_land_panic_with_the_money_short_is_refused_and_halved() {
    let (g, views) = land_panic();
    let ids = ["str_0000_3287", "str_0000_32cf", "str_0000_32de", "str_0000_32e5", "str_0000_32de", "str_0000_3314", "str_0000_3330"];
    let tail = ["str_0000_0000", "str_0000_0009", "str_0000_3198", "str_0000_319f"];
    assert_eq!(after_window(&views), [&ids[..], &tail[..]].concat());
    assert_eq!(params_of(&views, "str_0000_3314"), [vec![Param::Text("3.69".into())]]);
    assert_eq!(money_shown(&views), "   737", "the risen price 737.39, not the old 200");
    let calmed = bytes([0x89, 0x7f, 0xec, 0x40, 0x59, 0x38]);
    assert_eq!((g.start.market.land_price, g.start.history.land[3], g.start.history.oil[3]), (calmed, calmed, int(38)));
    assert_eq!((g.start.players[0].money, g.start.players[0].land, g.exchange.closed), (int(800_400), int(84), true));
    assert_eq!(g.exchange.totals[0], Default::default(), "nothing bought");
}

/// F-1: after a refused panic the exchange stays closed for the month: the next visit closes with a fresh reason.
#[test]
fn a_refused_panic_closes_the_exchange_for_the_month() {
    let (mut g, _) = land_panic();
    let views = visit(&mut g, vec![key('x')], &[half(), Draw::Random { n: 10, value: 0 }]);
    assert_eq!(after_window(&views), ["str_0000_3271", "str_0000_326a", "ds_152c"]);
}

/// An oil panic: money 400000 at price 2 and 100001 barrels, `R` 0 so T is 100000, the cap `R` 0 (100000 < 100001); f at
/// seed EFAA6989h is 4.8086, the price `84 60 93 e7 df 19`, the money short, so it ends halved at `83 60 93 e7 df 19`.
#[test]
fn an_oil_panic_with_the_money_short_is_refused_and_halved() {
    let mut g = game();
    (g.start.players[0].money, g.start.market.oil_price) = (int(400_000), int(2));
    let keys = vec![key('N'), line("100001"), key('x'), key('x'), key('x'), key('x')];
    let draws = [open(), smooth_ride(), zero(), zero(), Draw::Real(random_real_of(0xEFAA_6989))];
    let views = visit(&mut g, keys, &draws);
    let ids = ["str_0000_3287", "str_0000_3374", "str_0000_32de", "str_0000_32e5", "str_0000_32de", "str_0000_3386", "str_0000_3330"];
    let tail = ["str_0000_0000", "str_0000_0009", "str_0000_3198", "str_0000_319f"];
    assert_eq!(after_window(&views), [&ids[..], &tail[..]].concat());
    assert_eq!(params_of(&views, "str_0000_3386"), [vec![Param::Text("4.81".into())]]);
    assert_eq!(money_shown(&views), "    10", "FormatMoney's Str(:6:0) rounds 9.617 up; the old price 2 or a truncation shows less");
    let calmed = bytes([0x83, 0x60, 0x93, 0xe7, 0xdf, 0x19]);
    assert_eq!((g.start.market.oil_price, g.start.history.oil[3], g.exchange.closed), (calmed, calmed, true));
    assert_eq!(g.start.players[0].oil, Real48::ZERO);
}

/// The number `FormatMoney` gives the one «… рази до » box (`str_0000_3330`'s parameter).
fn money_shown(views: &[View]) -> String {
    match params_of(views, "str_0000_3330").as_slice() {
        [ps] => match ps.as_slice() {
            [Param::Money(m)] => m.number().to_string(),
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

/// KOM-257 class, for `stop_at_box`: the keys before the box that waits, and the visit run on them.
fn run_to_box(g: &mut GameState, keys: Vec<Entry>, draws: &[Draw], want: View) {
    stop_at_box(draws, want, |presenter, random| {
        let (mut input, mut clock, mut speaker) = (FakeInput::new(keys), noon(), FakeSpeaker::default());
        let _ = exchange_visit(g, &mut Ports { presenter, input: &mut input, clock: &mut clock, random, speaker: &mut speaker, log: &mut NoLog });
    });
}

/// The panic box comes before f is drawn (0000:397A, then 3982): the price is unchanged while it waits.
#[test]
fn the_panic_box_comes_before_the_factor() {
    let mut g = game();
    (g.start.players[0].money, g.start.market.land_price) = (int(800_400), int(200));
    let want = View::MessageBox { title: Line::msg("str_0000_32de"), text: Line::msg("str_0000_32e5") };
    run_to_box(&mut g, vec![key('Z'), line("2002")], &[open(), smooth_ride(), zero(), Draw::Random { n: 10000, value: 1 }], want);
    assert_eq!(g.start.market.land_price, int(200));
}

/// The price and the history entry are written before the box that tells them (0000:39EA-3A14, box 3A60).
#[test]
fn the_new_price_is_written_before_its_box() {
    let mut g = game();
    (g.start.players[0].money, g.start.market.land_price) = (int(800_400), int(200));
    let views = land_panic().1;
    let want = views.iter().find(|v| matches!(v, View::MessageBox { text, .. } if text.0.len() == 2)).unwrap().clone();
    let draws = [open(), smooth_ride(), zero(), Draw::Random { n: 10000, value: 1 }, land_factor()];
    run_to_box(&mut g, vec![key('Z'), line("2002"), key('x')], &draws, want);
    let risen = bytes([0x8a, 0x7f, 0xec, 0x40, 0x59, 0x38]);
    assert_eq!((g.start.market.land_price, g.start.history.land[3]), (risen, risen));
}

/// `BrokerCalmPanic` sets the flag after its box (0000:31C9, then 31D1), and the halving comes after that.
#[test]
fn the_calm_box_comes_before_the_flag_and_the_halving() {
    let mut g = game();
    (g.start.players[0].money, g.start.market.land_price) = (int(800_400), int(200));
    let want = View::MessageBox { title: Line::msg("str_0000_3198"), text: Line::msg("str_0000_319f") };
    let draws = [open(), smooth_ride(), zero(), Draw::Random { n: 10000, value: 1 }, land_factor()];
    run_to_box(&mut g, vec![key('Z'), line("2002"), key('x'), key('x'), key('x')], &draws, want);
    let risen = bytes([0x8a, 0x7f, 0xec, 0x40, 0x59, 0x38]);
    assert_eq!((g.exchange.closed, g.start.market.land_price), (false, risen));
}

/// The one way the money still buys the order after a panic (a Real48 edge, found with rtl_emu.py): money 3405055 at price
/// 554, amount one unit above T (`8c f9 24 78 12 40`), both `RandomReal`s 0, so f is 2.0 and the cost at 1108 equals the
/// money. «Будете купувати? [1 - Так]» is asked.
fn edge_panic(answer: char) -> GameState {
    let mut g = game();
    (g.start.players[0].money, g.start.players[0].land, g.start.market.land_price) = (int(3_405_055), Real48::ZERO, int(554));
    let amount = "3073.154332134"; // Val reads it as `8c f9 24 78 12 40`
    let keys = vec![key('Z'), line(amount), key('x'), key('x'), key(answer), key('x')];
    let draws = [open(), smooth_ride(), zero(), Draw::Random { n: 10000, value: 0 }, zero()];
    let (mut presenter, mut input, mut clock) = (FakePresenter::default(), FakeInput::new(keys), noon());
    let (mut random, mut speaker) = (ScriptedRandom::new(&draws), FakeSpeaker::default());
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut NoLog };
    exchange_visit(&mut g, &mut p).unwrap();
    random.finish();
    assert!(flat_ids(&presenter.views).contains(&"str_0000_333a"));
    g
}

/// Rule 9: `1` accepts; the panic price stays in the price and the history entry, the money pays it, the flag stays clear.
#[test]
fn an_accepted_panic_price_stays() {
    let g = edge_panic('1');
    assert_eq!((g.start.market.land_price, g.start.history.land[3]), (int(1108), int(1108)));
    let pl = &g.start.players[0];
    assert_eq!((pl.money, pl.land.to_bytes(), g.exchange.closed), (Real48::ZERO, [0x8c, 0xf9, 0x24, 0x78, 0x12, 0x40], false));
    let t = g.exchange.totals[0];
    assert_eq!((t.land_bought, t.land_result), (pl.land, int(-3_405_055)), "the cost at the panic price");
}

/// Rule 8: only `1` and `Y` accept (`set_3354`); `y` refuses: calm, halved to 554, flag set, nothing bought.
#[test]
fn a_lowercase_y_refuses() {
    let g = edge_panic('y');
    assert_eq!((g.start.market.land_price, g.start.history.land[3], g.exchange.closed), (int(554), int(554), true));
    assert_eq!((g.start.players[0].money, g.exchange.totals[0]), (int(3_405_055), Default::default()));
    let g = edge_panic('Y');
    assert_eq!(g.start.players[0].money, Real48::ZERO);
}

/// KOM-340 / R69 (`spec/departures.md`): at either amount prompt, 0, an empty Enter or Esc cancels; the window and the hint are
/// shown again and the key loop reads on (Esc here leaves). Nothing is bought or charged and nothing is drawn after the gates.
#[test]
fn zero_empty_or_esc_cancels_the_purchase() {
    for (k, prompt) in [('Z', "str_0000_32cf"), ('N', "str_0000_3374")] {
        for cancel in [line("0"), line(""), Entry::Key(Key::Esc)] {
            let mut g = game();
            let before = ((g.start.players[0].money, g.start.players[0].land, g.start.players[0].oil), g.start.market.land_price, g.start.market.oil_price, g.start.history.land, g.start.history.oil);
            let views = visit(&mut g, vec![key(k), cancel, Entry::Key(Key::Esc)], &[open(), smooth_ride()]);
            assert_eq!(views.iter().filter(|v| matches!(v, View::Exchange { .. })).count(), 2, "{k}");
            assert_eq!(flat_ids(&views).iter().filter(|id| **id == "str_0000_3287").count(), 2, "{k}");
            assert_eq!(flat_ids(&views).iter().filter(|id| **id == prompt).count(), 1, "{k}");
            assert!(!views.contains(&View::LineAgain), "{k}");
            assert_eq!(((g.start.players[0].money, g.start.players[0].land, g.start.players[0].oil), g.start.market.land_price, g.start.market.oil_price, g.start.history.land, g.start.history.oil), before, "{k}");
            assert_eq!(g.exchange, Exchange::default(), "{k}");
        }
    }
}
