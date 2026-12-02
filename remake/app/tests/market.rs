//! KOM-243 (MK1) and KOM-250 (MK2): the market visit with the port fakes (`spec/market.md` rules 1 to 10, F-1, F-2, F-5; G15).
//! Each test scripts every
//! key and draw the visit reads; the fakes fail on one left over or one missing, so a test with no draws shows the visit makes none.
mod support;
use app::bank_visit::bank_visit;
use app::bankruptcy::Ports;
use app::main_screen::GameState;
use app::daily_events::Stop;
use app::market::market_visit;
use core::ops::ControlFlow;
use app::ports::*;
use domain::bank::Accounts;
use domain::calendar::{Calendar, Date, Turns};
use domain::events::confiscate_car;
use domain::market::Market;
use domain::money::format_money;
use domain::real48::Real48;
use domain::start::{Player, PriceHistory, Rates, StartState, MAX_PLAYERS};
use support::*;

const UP: Key = Key::Other(0xC8);
const DOWN: Key = Key::Other(0xD0);
const LEFT: Key = Key::Other(0xCB);
const RIGHT: Key = Key::Other(0xCD);
use MarketColumn::{Cars, Houses};

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

/// The checklist S5 market (`spec/checklist.md` line 44): 7 rows; player 1 with 43375 cash, car 5 at 46029 and one room at 6676,
/// on Tuesday 11 April 2000 so that the bank's date gates pass.
fn game() -> GameState {
    let cars = [7918, 19563, 27056, 39482, 46029, 57050, 65233];
    let houses = [6676, 15331, 16325, 27771, 31117, 44711, 35352];
    let mut market = Market { catalogue_size: 7, car_value: int(46029), house_value: int(6676), ..Market::default() };
    for i in 0..7 {
        market.car_price[i] = int(cars[i]);
        market.house_price[i] = int(houses[i]);
    }
    let mut players = [Player::default(); MAX_PLAYERS];
    players[0] = Player { money: int(43375), car: 5, house_rooms: 1, ..Player::default() };
    let z = Real48::ZERO;
    let start = StartState {
        player_count: 1,
        players,
        rates: Rates { house_fee: z, land_fee: z, income_tax: z, credit_percent: 9, lent_percent: 7, car_insurance_percent: 50, house_insurance_percent: 50 },
        market,
        history: PriceHistory { land: [z; 12], oil: [z; 12] },
        oil_usage: z,
        game_speed_divisor: 2,
    };
    let mut calendar = Calendar::at_start();
    calendar.date = Date { day_of_month: 11, month: 4, year: 2000 };
    calendar.weekday = 2;
    GameState { start, turns: Turns::at_start(1), calendar, accounts: [Accounts::default(); MAX_PLAYERS], names: vec!["a".into()], score: 0, sound_on: false, borrow_count: 0, events: domain::events::EventState::default(), music: None, high_scores: Default::default(), exchange: Default::default() }
}

fn ports_run<T>(g: &mut GameState, keys: &[Key], draws: &[Draw], visit: fn(&mut GameState, &mut Ports) -> Result<T, app::main_screen::GameError>) -> (Vec<View>, T, Vec<Tone>) {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(keys.iter().map(|&k| Entry::Key(k)).collect());
    let mut clock = ScriptedClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    let mut random = ScriptedRandom::new(draws);
    let mut speaker = FakeSpeaker::default();
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog };
    let end = visit(g, &mut p).unwrap();
    input.assert_done();
    random.finish();
    (presenter.views, end, speaker.tones())
}

/// One market visit with no draw.
fn market(g: &mut GameState, keys: &[Key]) -> Vec<View> {
    buy(g, keys, &[]).0
}

/// One market visit with the draws given (the premium's, and a bankruptcy's).
fn buy(g: &mut GameState, keys: &[Key], draws: &[Draw]) -> (Vec<View>, ControlFlow<Stop>, Vec<Tone>) {
    ports_run(g, keys, draws, market_visit)
}

/// Draw 88 of seed 12345678h (checklist S5, S11): seed E20DACA0h, 0.88302.
fn draw_88() -> Draw {
    Draw::Real(random_real_of(0xE20D_ACA0))
}

/// The answer that declines the offer: any key outside `{'1','Y'}`.
const NO: Key = Key::Char('x');

fn cell(column: MarketColumn, item: u8, lit: bool) -> View {
    View::MarketCell { column, item, lit }
}

fn rows_of(views: &[View]) -> Vec<MarketRow> {
    match &views[0] {
        View::Market { rows } => rows.clone(),
        v => panic!("the window comes first, not {v:?}"),
    }
}

fn state(g: &GameState) -> String {
    format!("{:?} {:?}", g.start.players[0], g.start.market)
}

/// Rule 2: the window's rows are `Str(car_price:6:0)` and `Str(house_price:7:0)`, `catalogue_size` of them.
#[test]
fn the_window_shows_catalogue_size_rows() {
    let mut g = game();
    let views = market(&mut g, &[Key::Esc]);
    let rows = rows_of(&views);
    assert_eq!(rows.len(), 7);
    assert_eq!(rows[0], MarketRow { car_price: "  7918".into(), house_price: "   6676".into() });
    assert_eq!(rows[6], MarketRow { car_price: " 65233".into(), house_price: "  35352".into() });
}

/// Rule 3, Q5: in hospital the window is drawn, then «Лікар»'s box; no cursor, no draw, nothing bought.
#[test]
fn in_hospital_the_window_then_the_treatment_box() {
    let mut g = game();
    g.calendar.hospital_days_left[0] = 3;
    let before = state(&g);
    let views = market(&mut g, &[Key::Enter]);
    assert_eq!(views.len(), 2);
    assert!(matches!(views[0], View::Market { .. }));
    assert_eq!(boxes(&views), vec![(Line::msg("str_0000_1cce"), Line::msg("str_0000_1cd5"))]);
    assert_eq!(state(&g), before);
}

/// Rule 4: the cursor stops at item 1, at item `catalogue_size`, and at either column; a key that does not move it repaints the
/// lit cell only, and a move unlights the cell it left. Esc then leaves and buys nothing.
#[test]
fn the_cursor_stops_at_its_bounds_and_esc_buys_nothing() {
    let mut g = game();
    let before = state(&g);
    let mut keys = vec![UP, LEFT, RIGHT, RIGHT];
    keys.extend([DOWN; 7]);
    keys.push(Key::Esc);
    let views = market(&mut g, &keys);
    let mut want = vec![cell(Cars, 1, true), cell(Cars, 1, true), cell(Cars, 1, true), cell(Cars, 1, false), cell(Houses, 1, true)];
    want.push(cell(Houses, 1, true)); // the second Right
    for k in 1..=6 {
        want.extend([cell(Houses, k, false), cell(Houses, k + 1, true)]);
    }
    want.push(cell(Houses, 7, true)); // the 7th Down, at the bound
    assert_eq!(views[1..], want[..]);
    assert_eq!(state(&g), before);
}

/// Rules 4 and 6: Enter on item 1 of the cars buys it (checklist S5: 81486); then the offer, declined, charges nothing.
#[test]
fn enter_buys_the_car_under_the_cursor() {
    let mut g = game();
    let views = buy(&mut g, &[Key::Enter, NO], &[draw_88()]).0;
    assert_eq!(views[1], cell(Cars, 1, true));
    assert_eq!(boxes(&views).len(), 1, "the insurance offer only");
    let pl = &g.start.players[0];
    assert_eq!((pl.money, pl.car, g.start.market.car_value), (int(81486), 1, int(7918)));
}

/// Rule 5: a broken model gives «Механік» / «Ця машина зламана!» and leaves; nothing changes.
#[test]
fn a_broken_model_gives_the_mechanics_box() {
    let mut g = game();
    g.start.market.car_broken[1] = 1;
    let before = state(&g);
    let views = market(&mut g, &[DOWN, Key::Enter, Key::Char(' ')]);
    assert_eq!(boxes(&views), vec![(Line::msg("str_0000_28e7"), Line::msg("str_0000_28ef"))]);
    assert_eq!(state(&g), before);
}

/// Rule 7 and F-1 through the screen: the 6-room house costs 44711, too much for 0 cash + 6676, so `NotEnoughMoney`; the room
/// count is left at 6 and the cash and `house_value` stay.
#[test]
fn a_refused_house_shows_not_enough_money_and_keeps_the_rooms() {
    let mut g = game();
    g.start.players[0].money = Real48::ZERO;
    let views = market(&mut g, &[RIGHT, DOWN, DOWN, DOWN, DOWN, DOWN, Key::Enter, Key::Char(' ')]);
    assert_eq!(boxes(&views), vec![(Line::msg("str_0000_0000"), Line::msg("str_0000_0009"))]);
    let pl = &g.start.players[0];
    assert_eq!((pl.money, pl.house_rooms, g.start.market.house_value), (Real48::ZERO, 6, int(6676)));
}

/// F-5 (KOM-122 F5): a list of 0 rows is drawn, the cursor stays on item 1 for every arrow, and Enter buys the hidden car 1.
#[test]
fn a_zero_row_list_is_drawn_and_enter_buys_the_hidden_row_1() {
    let mut g = game();
    g.start.market.catalogue_size = 0;
    let views = buy(&mut g, &[DOWN, UP, Key::Enter, NO], &[draw_88()]).0;
    assert!(rows_of(&views).is_empty());
    assert_eq!(views[1..4], [cell(Cars, 1, true), cell(Cars, 1, true), cell(Cars, 1, true)]);
    let pl = &g.start.players[0];
    assert_eq!((pl.money, pl.car), (int(81486), 1));
}

/// G15 (`car.md` C4): after E14 the bank stops at its no-car box with no draw; after a car is bought at the market, the bank
/// visit passes that gate and reaches its car-trouble `RandomReal` (here no trouble, then Esc at the choice box).
#[test]
fn a_car_bought_after_confiscation_takes_the_player_to_the_bank_again() {
    let mut g = game();
    let (players, market_cells) = (&mut g.start.players, &mut g.start.market);
    confiscate_car(&mut players[0], market_cells);
    let no_car = ports_run(&mut g, &[Key::Char('x'), Key::Char(' ')], &[], bank_visit).0;
    assert_eq!(boxes(&no_car)[0].0, Line::msg("str_0000_1c3e"));
    buy(&mut g, &[DOWN, Key::Enter, NO], &[draw_88()]);
    assert_eq!((g.start.players[0].car, g.start.players[0].money), (2, int(43375 - 19563)));
    let smooth_ride = Draw::Real(random_real_of(0xFFFF_FFFF));
    let served = ports_run(&mut g, &[Key::Char('x'), Key::Esc], &[smooth_ride], bank_visit).0;
    assert_eq!(boxes(&served), vec![(Line::msg("str_0000_1e6b"), Line::msg("str_0000_1e75"))]);
}

/// The visit acts on the current player only (KOM-194's two-player shape): player 2 buys, trading in the shared `car_value` that
/// player 1's car left (F-3); player 1 is unchanged.
#[test]
fn player_2_buys_and_player_1_is_unchanged() {
    let mut g = game();
    g.start.player_count = 2;
    g.turns = Turns::at_start(2);
    g.turns.current = 2;
    g.names.push("b".into());
    g.start.players[1] = Player { money: int(50000), car: 0, ..Player::default() };
    let player_1 = format!("{:?}", g.start.players[0]);
    buy(&mut g, &[Key::Enter, NO], &[draw_88()]);
    assert_eq!(format!("{:?}", g.start.players[0]), player_1);
    assert_eq!((g.start.players[1].money, g.start.players[1].car), (int(50000 + 46029 - 7918), 1));
}

/// Rules 8 to 10, checklist S5: car 1 (7918) and draw 0.88302 give the box «Страхове агентство» / «Ви не хотіли б застрахувати
/// машину за » + 2539.74 as money («2540», `Str(x:6:0)`) + « [1- так]»; `1` accepts, so `car_insured`, the car percent 102, and
/// cash 81486 - 2539.74. One draw, one box, and its click.
#[test]
fn checklist_s5_the_offer_accepted_is_charged() {
    let mut g = game();
    let (views, end, tones) = buy(&mut g, &[Key::Enter, Key::Char('1')], &[draw_88()]);
    let premium = Real48::from_bytes([0x8c, 0xc0, 0x91, 0xd8, 0xbb, 0x1e]);
    let money = format_money(premium, true).unwrap();
    assert_eq!(money.number(), "  2540");
    let text = Line::with("str_0000_2916", vec![Param::Money(money)]).then(Line::msg("str_0000_293e"));
    assert_eq!(boxes(&views), vec![(Line::msg("str_0000_2903"), text)]);
    assert_eq!(end, ControlFlow::Continue(()));
    assert_eq!(tones, [Tone::Sound(1000), Tone::NoSound], "MessageBox's click, sound_on or not");
    let m = &g.start.market;
    assert_eq!((m.car_insured, m.house_insured, g.start.rates.car_insurance_percent, g.start.rates.house_insurance_percent), (true, false, 102, 50));
    assert_eq!(g.start.players[0].money, int(81486).sub(premium).unwrap());
}

/// Rule 9: uppercase `Y` accepts as `1` does; a house offer writes `house_insured` and the house percent, and leaves the car's.
#[test]
fn a_house_offer_accepted_with_y() {
    let mut g = game();
    g.start.market.car_insured = true;
    buy(&mut g, &[RIGHT, DOWN, Key::Enter, Key::Char('Y')], &[draw_88()]);
    let m = &g.start.market;
    assert_eq!((m.car_insured, m.house_insured, g.start.rates.car_insurance_percent, g.start.rates.house_insurance_percent), (true, true, 50, 102));
    assert_eq!(g.start.players[0].house_rooms, 2);
}

/// F-2: a declined car offer writes `car_insured := 0` but is still charged, because `house_insured` is set from an earlier house.
/// A lowercase `y` declines.
#[test]
fn a_declined_car_offer_is_charged_when_the_house_is_insured() {
    let mut g = game();
    g.start.market.house_insured = true;
    g.start.market.car_insured = true;
    buy(&mut g, &[Key::Enter, Key::Char('y')], &[draw_88()]);
    let premium = Real48::from_bytes([0x8c, 0xc0, 0x91, 0xd8, 0xbb, 0x1e]);
    assert_eq!((g.start.market.car_insured, g.start.market.house_insured), (false, true));
    assert_eq!(g.start.players[0].money, int(81486).sub(premium).unwrap());
}

/// A refused or broken purchase, and Esc, make no offer: no draw, no box of the insurer (the other tests run with no draw).
#[test]
fn no_offer_without_a_purchase() {
    let mut g = game();
    g.start.players[0].money = Real48::ZERO;
    let views = market(&mut g, &[RIGHT, DOWN, DOWN, DOWN, DOWN, DOWN, Key::Enter, Key::Char('1')]);
    assert!(boxes(&views).iter().all(|(title, _)| *title != Line::msg("str_0000_2903")));
    assert!(!g.start.market.house_insured);
}

/// Rule 10 and checklist S11: the 6-room house (44711) leaves 5340; the premium 14341.29, accepted, takes the cash below 0, so
/// `Bankruptcy` runs: «Банкрут!», then the bailiff at ratio 2 sells the car (46029 / 2) and the collapse is avoided; play goes on.
#[test]
fn a_charge_below_zero_calls_bankruptcy() {
    let mut g = game();
    let keys = [RIGHT, DOWN, DOWN, DOWN, DOWN, DOWN, Key::Enter, Key::Char('1'), NO, NO, NO];
    let (views, end, _) = buy(&mut g, &keys, &[draw_88(), Draw::Random { n: 2, value: 0 }]);
    assert_eq!(boxes(&views)[1].0, Line::msg("str_0db6_45d2"));
    assert_eq!(end, ControlFlow::Continue(()));
    assert!(g.start.players[0].money.cmp(Real48::ZERO) == core::cmp::Ordering::Greater);
}

/// Rule 10 and `bankruptcy.md` rule 11: with one player and no car, the premium (r near 1: 0.35 * 44711) is more than the house
/// sells for at ratio 3 and the cash left (1), so the player is bankrupt and the game ends: `Break(Stop::Game)`.
#[test]
fn in_a_one_player_game_the_premium_s_bankruptcy_ends_it() {
    let mut g = game();
    g.start.players[0] = Player { money: int(44711 - 6676 + 1), car: 0, house_rooms: 1, ..Player::default() };
    g.start.market.car_value = Real48::ZERO;
    let keys = [RIGHT, DOWN, DOWN, DOWN, DOWN, DOWN, Key::Enter, Key::Char('1'), NO, NO, NO, NO];
    let draws = [Draw::Real(random_real_of(0xFFFF_FFFF)), Draw::Random { n: 2, value: 1 }, Draw::Random { n: 30, value: 0 }];
    let (_, end, _) = buy(&mut g, &keys, &draws);
    assert_eq!(end, ControlFlow::Break(Stop::Game));
}
