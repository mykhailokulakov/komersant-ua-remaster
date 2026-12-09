mod support;
use app::bankruptcy::Ports;
use app::daily_events::{daily_events, is_yes, Stop};
use core::ops::ControlFlow;
use app::main_screen::{GameError, GameState};
use app::ports::*;
use domain::bank::Accounts;
use domain::calendar::{Calendar, Date, Turns};
use domain::events::EventState;
use domain::market::Market;
use domain::money::format_money;
use domain::real48::{Real48, Real48Error};
use domain::start::{Player, PriceHistory, Rates, StartState, MAX_PLAYERS};
use support::*;

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

fn fires() -> Draw {
    Draw::Real(random_real_of(1))
}
fn never() -> Draw {
    Draw::Real(random_real_of(0xFFFF_FFFF))
}

fn nevers(n: usize) -> Vec<Draw> {
    vec![never(); n]
}

fn e20_e21() -> Vec<Draw> {
    vec![Draw::Random { n: 5, value: 0 }, never()]
}

fn game() -> GameState {
    let zero = Real48::ZERO;
    let mut players = [Player::default(); MAX_PLAYERS];
    players[0] = Player { money: int(1000), car: 5, house_rooms: 3, ..Player::default() };
    let start = StartState {
        player_count: 1,
        players,
        rates: Rates { house_fee: zero, land_fee: zero, income_tax: zero, credit_percent: 9, lent_percent: 7, car_insurance_percent: 60, house_insurance_percent: 70 },
        market: Market { car_value: int(4000), house_value: int(2000), ..Market::default() },
        history: PriceHistory { land: [zero; 12], oil: [zero; 12] },
        oil_usage: zero,
        game_speed_divisor: 2,
    };
    let mut calendar = Calendar::at_start();
    calendar.date = Date { day_of_month: 10, month: 3, year: 2000 };
    GameState { start, turns: Turns::at_start(1), calendar, accounts: [Accounts::default(); MAX_PLAYERS], names: vec!["a".into()], score: 0, sound_on: false, borrow_count: 0, events: EventState::default(), music: None, high_scores: Default::default(), exchange: Default::default() }
}

struct Run {
    views: Vec<View>,
    tones: Vec<Tone>,
}

fn run(g: &mut GameState, draws: &[Draw], boxes: usize) -> Run {
    let (r, res) = try_run(g, draws, boxes);
    let _ = res.unwrap();
    r
}

fn try_run(g: &mut GameState, draws: &[Draw], boxes: usize) -> (Run, Result<ControlFlow<Stop>, GameError>) {
    let mut input = FakeInput::new((0..boxes).map(|_| Entry::Key(Key::Enter)).collect());
    let mut presenter = FakePresenter::default();
    let mut clock = FakeClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    let mut random = ScriptedRandom::new(draws);
    let mut speaker = FakeSpeaker::default();
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog };
    let res = daily_events(g, &mut p);
    if let Ok(end) = &res {
        assert_ne!(*end, ControlFlow::Break(Stop::Game));
    }
    input.assert_done();
    random.finish();
    (Run { views: presenter.views, tones: speaker.tones() }, res)
}

fn message_box(title: Line, text: Line) -> View {
    View::MessageBox { title, text }
}

fn clicks(n: usize) -> Vec<Tone> {
    [Tone::Sound(1000), Tone::NoSound].repeat(n)
}

#[test]
fn a_quiet_day_draws_eighteen_rolls_and_counts_down() {
    let mut g = game();
    g.calendar.month_number = 15;
    g.start.players[0].rating = int(1);
    g.events.stolen_oil_timer[0] = 3;
    g.events.court_timer[0] = 4;
    let r = run(&mut g, &[nevers(8), e20_e21(), nevers(8)].concat(), 0);
    assert!(r.views.is_empty());
    assert_eq!((g.events.stolen_oil_timer[0], g.events.court_timer[0]), (2, 3));
}

#[test]
fn the_fire_roll_burns_the_house_in_the_same_call() {
    let mut g = game();
    g.start.market.house_insured = true;
    let r = run(&mut g, &[fires()], 2);
    assert_eq!(
        r.views,
        vec![
            message_box(Line::msg("str_05d0_0dce"), Line::msg("str_05d0_0de5")),
            message_box(Line::msg("str_05d0_0dfa"), Line::with("str_05d0_0e0d", vec![Param::Int(70)]).then(Line::msg("str_05d0_0e1a"))),
        ]
    );
    assert_eq!(r.tones, clicks(2));
    let pl = g.start.players[0];
    assert_eq!((pl.money, pl.house_rooms, g.start.market.house_value, pl.car), (int(2400), 0, Real48::ZERO, 5));
    assert!(!g.start.market.house_insured && !g.events.house_fire_pending[0]);
}

#[test]
fn an_arm_that_ends_the_chain_leaves_no_later_draw() {
    let mut g = game();
    g.events.house_fire_pending[0] = true;
    let r = run(&mut g, &[never()], 1);
    assert_eq!(r.views, vec![message_box(Line::msg("str_05d0_0dce"), Line::msg("str_05d0_0de5"))]);
    assert_eq!((g.start.players[0].money, g.start.players[0].house_rooms), (int(1000), 0));
}

#[test]
fn an_insured_cars_accident_shows_the_box_and_keeps_the_house_insured() {
    let mut g = game();
    g.start.market.car_insured = true;
    g.start.market.house_insured = true;
    let r = run(&mut g, &[never(), fires()], 2);
    assert_eq!(
        r.views,
        vec![
            message_box(Line::msg("str_05d0_0dce"), Line::msg("str_05d0_0e2b")),
            message_box(Line::msg("str_05d0_0dfa"), Line::with("str_05d0_0e0d", vec![Param::Int(60)]).then(Line::msg("str_05d0_0e47"))),
        ]
    );
    assert_eq!(r.tones, clicks(2));
    let m = g.start.market;
    assert_eq!((g.start.players[0].money, g.start.players[0].car, m.car_value), (int(3400), 0, Real48::ZERO));
    assert_eq!((m.car_insured, m.house_insured), (true, true));
}

#[test]
fn the_house_policy_plays_no_part_in_an_accident() {
    let mut g = game();
    g.start.market.house_insured = true;
    let r = run(&mut g, &[never(), fires()], 1);
    assert_eq!(r.views, vec![message_box(Line::msg("str_05d0_0dce"), Line::msg("str_05d0_0e2b"))]);
    assert_eq!((g.start.players[0].money, g.start.players[0].car, g.start.market.house_insured), (int(1000), 0, true));
}

#[test]
fn yes_is_one_or_latin_y_only() {
    assert!(is_yes(Key::Char('1')) && is_yes(Key::Char('Y')));
    for key in [Key::Char('Д'), Key::Char('д'), Key::Char('y'), Key::Char('2'), Key::Enter, Key::F(1), Key::Other(0xC8), Key::Other(0x01)] {
        assert!(!is_yes(key), "{key:?}");
    }
}


fn run_keys(g: &mut GameState, draws: &[Draw], keys: &[Key]) -> (ControlFlow<Stop>, Run) {
    let mut input = FakeInput::new(keys.iter().map(|k| Entry::Key(*k)).collect());
    let mut presenter = FakePresenter::default();
    let mut clock = FakeClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    let mut random = ScriptedRandom::new(draws);
    let mut speaker = FakeSpeaker::default();
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog };
    let end = daily_events(g, &mut p).unwrap();
    input.assert_done();
    random.finish();
    (end, Run { views: presenter.views, tones: speaker.tones() })
}

#[test]
fn the_birthday_sets_the_party_and_takes_the_player_to_the_restaurant() {
    let mut g = game();
    g.start.players[0].birthday = domain::start::Birthday { month: 3, day: 10 };
    let draws = [vec![never(), Draw::Random { n: 3, value: 0 }], nevers(11), e20_e21(), nevers(7)].concat();
    let (end, r) = run_keys(&mut g, &draws, &[Key::Enter; 4]);
    assert_eq!(end, ControlFlow::Continue(()));
    let ids = flat_ids(&r.views);
    assert_eq!(&ids[..4], ["str_05d0_0bd1", "str_05d0_0bdb", "str_05d0_01a9", "str_05d0_01b0"]);
    assert_eq!((g.events.restaurant_visits[0], g.calendar.party_pending), (1, false));
}

#[test]
fn the_jubilee_draws_only_in_a_jubilee_year_and_has_no_gift() {
    let mut g = game();
    g.calendar.anniversary_on = true;
    g.calendar.year_number = 5;
    let draws = [vec![fires(), Draw::Random { n: 3, value: 0 }], nevers(11), e20_e21(), nevers(7)].concat();
    let (end, r) = run_keys(&mut g, &draws, &[Key::Enter; 2]);
    assert_eq!(end, ControlFlow::Continue(()));
    assert_eq!(flat_ids(&r.views), ["str_05d0_0bf7", "str_05d0_0bfe", "str_05d0_0c16", "str_05d0_0200", "str_05d0_02ab"]);
    assert_eq!(params_of(&r.views, "str_05d0_0bfe"), [vec![Param::Text("  5".into())]]);
    assert_eq!((g.calendar.play_time_origin, g.calendar.party_pending), (1, false));
}

#[test]
fn the_invitation_declined_ends_the_chain() {
    let mut g = game();
    let (end, r) = run_keys(&mut g, &[nevers(8), e20_e21(), nevers(2), vec![fires()]].concat(), &[Key::Char('Д')]);
    assert_eq!(end, ControlFlow::Break(Stop::Day), "ended at 05D0:34A2");
    assert_eq!(flat_ids(&r.views), ["str_05d0_0bd1", "str_05d0_12b8"]);
    assert_eq!(g.events.restaurant_visits[0], 0);
}

#[test]
fn the_second_visit_plays_on_from_where_the_first_stopped() {
    let records: [u8; 7] = [13, 23, 33, 43, 53, 63, 73];
    let mut g = game();
    g.sound_on = true;
    g.music = app::sound::Music::from_bytes(&records.iter().flat_map(|&b0| [b0, 0x00]).collect::<Vec<u8>>());
    let draws = [nevers(8), e20_e21(), nevers(2), vec![fires(), Draw::Random { n: 3, value: 0 }, never(), never(), never(), never(), never(), never()]].concat();
    let notes = |from: usize| (from..from + 60).flat_map(|k| [Tone::Sound(app::sound::note_hz(3, records[k % 7] / 10)), Tone::NoSound]).collect::<Vec<_>>();
    for from in [0, 60 % 7] {
        let (_, r) = run_keys(&mut g, &draws, &[Key::Char('1'), Key::Enter]);
        assert_eq!(r.tones, [clicks(1), notes(from), clicks(1)].concat(), "the visit's notes start at record {from}");
    }
    assert_eq!(g.events.restaurant_visits[0], 2);
}

#[test]
fn the_invitation_accepted_runs_the_visit_and_goes_on() {
    let mut g = game();
    let draws = [nevers(8), e20_e21(), nevers(2), vec![fires(), Draw::Random { n: 3, value: 0 }, never(), never(), never(), never(), never(), never()]].concat();
    let (end, r) = run_keys(&mut g, &draws, &[Key::Char('1'), Key::Enter]);
    assert_eq!(end, ControlFlow::Continue(()), "fell through to the next check");
    assert_eq!(flat_ids(&r.views), ["str_05d0_0bd1", "str_05d0_12b8", "str_05d0_0200", "str_05d0_02ab"]);
    assert_eq!(g.events.restaurant_visits[0], 1);
}

#[test]
fn no_invitation_with_stolen_oil_or_a_court_case() {
    for court in [false, true] {
        let mut g = game();
        g.events.stolen_oil_flag[0] = !court;
        g.events.court_case_pending[0] = court;
        let (_, r) = run_keys(&mut g, &[nevers(8), e20_e21(), nevers(2), vec![fires(), never(), never(), never(), never()]].concat(), &[]);
        assert!(r.views.is_empty());
    }
}

fn u_002() -> Draw {
    Draw::Real(random_real_of(0x0083_126F))
}

fn money(x: Real48) -> Param {
    Param::Money(format_money(x, true).unwrap())
}

#[test]
fn a_relative_dies_and_leaves_an_inheritance() {
    let mut g = game();
    g.start.players[0].rating = int(100);
    let u = Draw::Real(random_real_of(0x0123_4567));
    let script = [never(), never(), u_002(), Draw::Random { n: 12, value: 0 }, Draw::Random { n: 6, value: 1 }, u, u];
    let r = run(&mut g, &script, 2);
    let amount = Real48::from_bytes([0x8b, 0x4c, 0xc9, 0x38, 0x8e, 0x34]);
    assert_eq!(
        r.views,
        vec![
            message_box(Line::msg("str_05d0_0e5b"), Line::msg("str_05d0_0e68").then(Line::msg("ds_14e6"))),
            message_box(Line::msg("str_05d0_0e8f"), Line::with("str_05d0_0e99", vec![money(amount)])),
        ]
    );
    assert_eq!(r.tones, clicks(2));
}

#[test]
fn a_relative_dies_with_zero_bc_halts_after_the_first_box() {
    let mut g = game();
    let script = [never(), never(), u_002(), Draw::Random { n: 12, value: 5 }, Draw::Random { n: 6, value: 5 }];
    let (r, res) = try_run(&mut g, &script, 1);
    assert_eq!(res, Err(GameError::Real48(Real48Error::DivZero)));
    assert_eq!(r.views, vec![message_box(Line::msg("str_05d0_0e5b"), Line::msg("str_05d0_0e68").then(Line::msg("ds_151e")))]);
}

#[test]
fn an_unchanged_tax_rate_ends_the_chain_without_a_box() {
    let mut g = game();
    g.start.players[0].rating = int(6000);
    g.start.rates.income_tax = int(5);
    g.calendar.month_number = 2;
    let r = run(&mut g, &[never(), never(), never(), u_002(), Draw::Real(random_real_of(0x428F_5C29))], 0);
    assert!(r.views.is_empty());
    assert_eq!(g.start.rates.income_tax, int(5));
}

#[test]
fn a_new_tax_rate_shows_its_act() {
    let mut g = game();
    g.start.players[0].rating = int(6000);
    g.start.rates.income_tax = int(3);
    g.calendar.month_number = 2;
    let script = [never(), never(), never(), u_002(), Draw::Real(random_real_of(0x428F_5C29)), Draw::Random { n: 3, value: 2 }];
    let r = run(&mut g, &script, 1);
    let text = Line::with("str_05d0_0ed8", vec![Param::Text(" 5".into())]).then(Line::msg("str_05d0_0eff"));
    assert_eq!(r.views, vec![message_box(Line::msg("ds_1bea"), text)]);
    assert_eq!(r.tones, clicks(1));
    assert_eq!(g.start.rates.income_tax, int(5));
}

#[test]
fn the_bank_fails_and_pays_back_part() {
    let mut g = game();
    g.start.players[0].rating = int(100);
    g.accounts[0].lent_total = int(1_234_577).div(int(7)).unwrap();
    g.accounts[0].lent_balance = [int(9); 12];
    let script =
        [never(), never(), never(), never(), u_002(), Draw::Real(random_real_of(0x52E6_B438)), Draw::Real(random_real_of(0xF2A7_4DE4))];
    let r = run(&mut g, &script, 2);
    let refund = Real48::from_bytes([0x91, 0x92, 0x8c, 0xfe, 0x97, 0x25]);
    assert_eq!(
        r.views,
        vec![
            message_box(Line::msg("str_05d0_0f01"), Line::msg("str_05d0_0f12")),
            message_box(Line::msg("str_05d0_0f31"), Line::with("str_05d0_0f43", vec![money(refund)])),
        ]
    );
    assert_eq!(r.tones, clicks(2));
    assert_eq!(g.start.players[0].money, int(1000).add(refund).unwrap());
    assert_eq!((g.accounts[0].lent_total, g.accounts[0].lent_balance), (Real48::ZERO, [Real48::ZERO; 12]));
}

#[test]
fn car_and_house_are_taken_and_the_chain_goes_on() {
    let mut g = game();
    g.start.players[0].rating = int(100);
    let draws = [nevers(4), vec![u_002(), u_002(), never(), never(), never()], e20_e21(), nevers(7)].concat();
    let r = run(&mut g, &draws, 2);
    assert_eq!(
        r.views,
        vec![
            message_box(Line::msg("str_05d0_0f5b"), Line::msg("str_05d0_0f60")),
            message_box(Line::msg("str_05d0_0f93"), Line::msg("str_05d0_0f9c")),
        ]
    );
    assert_eq!(r.tones, clicks(2));
    let (pl, m) = (g.start.players[0], g.start.market);
    assert_eq!((pl.car, m.car_value, pl.house_rooms, m.house_value), (0, Real48::ZERO, 0, Real48::ZERO));
}

#[test]
fn the_events_change_only_the_current_player() {
    let mut g = game();
    g.start.player_count = 2;
    g.turns = Turns::at_start(2);
    g.turns.current = 2;
    g.names.push("b".into());
    g.start.players[1] = Player { rating: int(100), ..g.start.players[0] };
    g.start.players[0] = Player { money: int(7777), car: 7, house_rooms: 2, rating: int(100), ..Player::default() };
    g.accounts[0].lent_total = int(5000);
    g.accounts[0].lent_balance[3] = int(5000);
    let (player_1, accounts_1) = (format!("{:?}", g.start.players[0]), format!("{:?}", g.accounts[0]));
    let draws = [nevers(4), vec![u_002(), u_002(), never(), never(), never()], e20_e21(), nevers(7)].concat();
    run(&mut g, &draws, 2);
    assert_eq!((format!("{:?}", g.start.players[0]), format!("{:?}", g.accounts[0])), (player_1, accounts_1));
    let (pl, m) = (g.start.players[1], g.start.market);
    assert_eq!((pl.car, m.car_value, pl.house_rooms, m.house_value), (0, Real48::ZERO, 0, Real48::ZERO));
}



fn bytes(hex: &str) -> Real48 {
    let mut b = [0u8; 6];
    for (i, byte) in b.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap();
    }
    Real48::from_bytes(b)
}

fn after_e8() -> Vec<Draw> {
    [nevers(7), e20_e21(), nevers(5)].concat()
}

#[test]
fn after_a_refusal_the_demand_and_the_bride_draw_and_the_ransom_does_not() {
    let mut g = game();
    g.start.players[0].rating = int(1);
    g.events.mafia.ransom_refused[0] = true;
    g.events.mafia.wife_lost[0] = true;
    let r = run(&mut g, &[nevers(3), after_e8(), nevers(1)].concat(), 0);
    assert!(r.views.is_empty());
}

#[test]
fn the_mafia_demand_sets_the_share_and_ends_the_chain() {
    let mut g = game();
    g.start.players[0].rating = int(1);
    g.events.mafia.ransom_refused[0] = true;
    g.events.mafia.wife_lost[0] = true;
    let (end, r) = run_keys(&mut g, &[never(), fires(), Draw::Random { n: 8, value: 1 }], &[Key::Enter; 2]);
    assert_eq!(end, ControlFlow::Break(Stop::Day));
    let share = Line::with("str_05d0_0c54", vec![Param::Text(" 4".into())]).then(Line::msg("str_05d0_0c7d"));
    assert_eq!(
        r.views,
        vec![message_box(Line::msg("str_05d0_0c25"), Line::msg("str_05d0_0c2b")), message_box(Line::msg("str_05d0_0c25"), share)]
    );
    assert_eq!(r.tones, clicks(2));
    assert_eq!((g.events.mafia.extorting[0], g.start.players[0].mafia_share_percent), (true, 4));
}

fn charging() -> GameState {
    let mut g = game();
    g.start.players[0].rating = int(124).div(int(10)).unwrap();
    g.events.mafia.ransom_refused[0] = true;
    g.events.mafia.extorting[0] = true;
    g.start.players[0].mafia_share_percent = 5;
    g
}

#[test]
fn a_paid_detective_is_offered_and_hired() {
    let mut g = charging();
    g.start.players[0].rating = int(118).div(int(3)).unwrap();
    let offer = [fires(), never(), Draw::Random { n: 7, value: 1 }, Draw::Real(random_real_of(0xFCE4_2C82)), Draw::Random { n: 6, value: 4 }];
    let draws = [vec![never()], offer.to_vec(), nevers(2), after_e8(), nevers(2)].concat();
    let (end, r) = run_keys(&mut g, &draws, &[Key::Enter, Key::Char('1')]);
    assert_eq!(end, ControlFlow::Continue(()));
    let fee = bytes("911ca15c9a64");
    let name = || Line::with("ds_05ed", vec![]);
    let hello = Line::msg("str_05d0_0c8a").then(name()).then(Line::msg("str_05d0_0c8d"));
    let terms = Line::msg("str_05d0_0ce1").then(Line::with("str_05d0_0cc7", vec![money(fee)])).then(Line::msg("str_05d0_0ced"));
    assert_eq!(r.views, vec![message_box(Line::with("ds_1084", vec![]), hello), message_box(name(), terms)]);
    assert_eq!(r.tones, clicks(2));
    let s = g.events.mafia;
    assert_eq!((s.detective_hired[0], s.hired_detective[0], s.detective_fee_due[0], s.advice_count[0]), (true, 6, fee, 0));
}

#[test]
fn a_free_detective_refused_keeps_his_name() {
    for keys in [[Key::Enter, Key::Char('Д')], [Key::Other(0xC8), Key::Other(0x01)]] {
        detective_refused(&keys);
    }
}

fn detective_refused(keys: &[Key]) {
    let mut g = charging();
    let offer = [fires(), fires(), Draw::Random { n: 4, value: 0 }, Draw::Random { n: 6, value: 0 }];
    let draws = [vec![never()], offer.to_vec(), nevers(1), after_e8(), nevers(2)].concat();
    let (end, r) = run_keys(&mut g, &draws, keys);
    assert_eq!(end, ControlFlow::Continue(()));
    let terms = Line::msg("str_05d0_0ce1").then(Line::msg("str_05d0_0ca1")).then(Line::msg("str_05d0_0ced"));
    assert_eq!(r.views[0], message_box(Line::with("ds_1054", vec![]), Line::msg("str_05d0_0c8a").then(Line::with("ds_0598", vec![])).then(Line::msg("str_05d0_0c8d"))));
    assert_eq!(r.views[1], message_box(Line::with("ds_0598", vec![]), terms));
    assert_eq!((r.views.len(), r.tones), (2, clicks(2)));
    let s = g.events.mafia;
    assert_eq!((s.detective_hired[0], s.hired_detective[0], s.detective_fee_due[0]), (false, 1, Real48::ZERO));
}

#[test]
fn a_repeated_report_ends_the_chain_with_no_box() {
    let mut g = charging();
    g.events.mafia.detective_hired[0] = true;
    g.events.mafia.hired_detective[0] = 2;
    g.events.mafia.advice_count[0] = 1;
    g.events.mafia.advice_seen[0] = 1 << 3;
    let (end, r) = run_keys(&mut g, &[never(), fires(), Draw::Random { n: 10, value: 2 }], &[]);
    assert_eq!(end, ControlFlow::Break(Stop::Day));
    assert!(r.views.is_empty());
    assert_eq!(g.events.mafia.advice_count[0], 1);
}

#[test]
fn the_seventh_report_frees_in_the_same_call() {
    let mut g = charging();
    g.events.mafia.detective_hired[0] = true;
    g.events.mafia.hired_detective[0] = 2;
    g.events.mafia.advice_count[0] = 6;
    g.events.mafia.advice_seen[0] = 0b111_1110;
    g.events.mafia.detective_fee_due[0] = int(300);
    let draws = [vec![never(), fires(), Draw::Random { n: 10, value: 6 }, never()], after_e8(), nevers(2)].concat();
    let (end, r) = run_keys(&mut g, &draws, &[Key::Enter; 3]);
    assert_eq!(end, ControlFlow::Continue(()));
    assert_eq!(
        r.views,
        vec![
            message_box(Line::with("ds_05a9", vec![]), Line::with("ds_1320", vec![])),
            message_box(Line::msg("str_05d0_0d17"), Line::msg("str_05d0_0d24")),
            message_box(Line::msg("str_05d0_0d4f"), Line::msg("str_05d0_0d57")),
        ]
    );
    assert_eq!(r.tones, clicks(3));
    let s = g.events.mafia;
    assert_eq!((g.start.players[0].mafia_share_percent, s.extorting[0], s.ransom_refused[0], s.detective_hired[0]), (0, false, false, false));
    assert_eq!((s.advice_count[0], s.advice_seen[0], s.detective_fee_due[0]), (0, 0, int(300)), "the fee survives (OQ1)");
}

#[test]
fn the_bride_takes_the_player_to_the_restaurant_and_ends_the_chain() {
    let mut g = game();
    g.events.mafia.wife_lost[0] = true;
    let visit = [never(), Draw::Random { n: 3, value: 0 }, never(), never(), never()];
    let draws = [vec![never(), fires()], visit.to_vec()].concat();
    let (end, r) = run_keys(&mut g, &draws, &[Key::Enter; 4]);
    assert_eq!(end, ControlFlow::Break(Stop::Day));
    assert_eq!(&flat_ids(&r.views)[..4], ["str_05d0_0d95", "str_05d0_0d9c", "str_05d0_01a9", "str_05d0_01b0"]);
    assert_eq!((g.events.mafia.wife_lost[0], g.events.restaurant_visits[0], g.calendar.party_pending), (false, 1, false));
    assert_eq!(r.tones.iter().filter(|t| **t == Tone::Sound(1000)).count(), 4);
}

#[test]
fn a_bankruptcy_at_the_brides_visit_ends_the_game() {
    let mut g = game();
    g.start.players[0] = Player { money: int(1).div(int(2)).unwrap(), rating: int(1), ..Player::default() };
    g.start.market.car_value = Real48::ZERO;
    g.start.market.house_value = Real48::ZERO;
    g.events.mafia.wife_lost[0] = true;
    let visit = [fires(), Draw::Random { n: 3, value: 0 }, never(), never(), never()];
    let bankruptcy = [Draw::Random { n: 2, value: 0 }, Draw::Random { n: 30, value: 0 }];
    let draws = [vec![never(), fires()], visit.to_vec(), bankruptcy.to_vec()].concat();
    let (end, r) = run_keys(&mut g, &draws, &[Key::Enter; 9]);
    assert_eq!(end, ControlFlow::Break(Stop::Game));
    let n = r.views.len();
    assert_eq!(flat_ids(&r.views[..n - 3]).last(), Some(&"str_0db6_4761"), "the farewell box is the last box");
    assert!(matches!(r.views[n - 3..], [View::SaveScreen, View::HighScores { .. }, View::HighScoresClose]), "then the score table");
    assert_eq!(r.views.iter().filter(|v| matches!(v, View::MessageBox { .. })).count(), 8);
}

#[test]
fn the_ransom_draws_even_when_refused_before() {
    let mut g = charging();
    let draws = [nevers(3), after_e8(), vec![fires(), never()]].concat();
    let (end, r) = run_keys(&mut g, &draws, &[]);
    assert_eq!(end, ControlFlow::Continue(()));
    assert!(r.views.is_empty());
}

fn ransom_game() -> GameState {
    let mut g = game();
    g.start.players[0].rating = int(1);
    g.start.players[0].money = int(4_484_974).div(int(7)).unwrap();
    g.accounts[0].lent_total = int(6_890_640).div(int(3)).unwrap();
    g
}

fn ransom_draws() -> Vec<Draw> {
    [nevers(2), after_e8(), vec![fires(), Draw::Real(random_real_of(0x1448_5FB7))]].concat()
}

fn ransom_boxes() -> Vec<View> {
    vec![
        message_box(Line::msg("str_05d0_18f8"), Line::msg("str_05d0_1902")),
        message_box(Line::msg("str_05d0_191d"), Line::with("str_05d0_1924", vec![money(bytes("8f40a217d63a"))])),
        message_box(Line::msg("str_05d0_1948"), Line::msg("str_05d0_1961")),
    ]
}

#[test]
fn a_refused_ransom_sets_both_flags_and_ends_the_chain() {
    let mut g = ransom_game();
    let cash = g.start.players[0].money;
    let (end, r) = run_keys(&mut g, &ransom_draws(), &[Key::Enter, Key::Enter, Key::Char('2')]);
    assert_eq!(end, ControlFlow::Break(Stop::Day));
    assert_eq!(r.views, ransom_boxes());
    assert_eq!(r.tones, clicks(3));
    assert_eq!((g.events.mafia.ransom_refused[0], g.events.mafia.wife_lost[0], g.start.players[0].money), (true, true, cash));
}

#[test]
fn a_paid_ransom_takes_the_cash_and_ends_the_chain() {
    let mut g = ransom_game();
    let (end, r) = run_keys(&mut g, &ransom_draws(), &[Key::Enter, Key::Enter, Key::Char('1'), Key::Enter]);
    assert_eq!(end, ControlFlow::Break(Stop::Day));
    let paid = message_box(Line::msg("str_05d0_199e"), Line::msg("str_05d0_19a7"));
    assert_eq!(r.views, [ransom_boxes(), vec![paid]].concat());
    assert_eq!(r.tones, clicks(4));
    assert_eq!((g.events.mafia.ransom_refused[0], g.events.mafia.wife_lost[0]), (false, false));
    assert_eq!(g.start.players[0].money, bytes("948067b89516"));
}

fn zero() -> Draw {
    Draw::Real(random_real_of(0))
}

fn up_to_e15() -> Vec<Draw> {
    vec![never(); 6]
}

fn one_point_two() -> Real48 {
    Real48::from_regs(0x9A81, 0x9999, 0x1999)
}

#[test]
fn the_requisitioned_house_falls_through_to_the_banknote_decree() {
    let mut g = game();
    g.start.players[0].rating = int(100);
    let script = [never(), never(), never(), never(), never(), u_002(), fires(), Draw::Random { n: 10, value: 6 }, Draw::Random { n: 30, value: 3 }, zero(), u_002()];
    let (r, end) = try_run(&mut g, &script, 6);
    assert_eq!(end, Ok(ControlFlow::Break(Stop::Day)));
    let back = int(130).div(one_point_two()).unwrap();
    assert_eq!(
        r.views,
        vec![
            message_box(Line::msg("str_05d0_0f93"), Line::msg("str_05d0_0f9c")),
            message_box(Line::msg("str_05d0_0fce"), Line::msg("str_05d0_0fde")),
            message_box(Line::msg("str_05d0_100f"), Line::with("str_05d0_1017", vec![money(int(130))])),
            message_box(Line::msg("str_05d0_100f"), Line::with("str_05d0_1038", vec![money(back)])),
            message_box(Line::msg("str_05d0_1050").then(Line::msg("ds_189a")), Line::msg("ds_17d8")),
            message_box(Line::msg("str_05d0_1058"), Line::msg("str_05d0_1060")),
        ]
    );
    assert_eq!(r.tones, clicks(6));
    assert_eq!(g.start.players[0].money, int(870).add(back).unwrap());
}

#[test]
fn the_decree_of_paper_five_blames_the_speculators_without_an_advert() {
    let mut g = game();
    g.start.players[0].rating = int(100);
    let script = [up_to_e15(), vec![fires(), Draw::Random { n: 10, value: 4 }, Draw::Random { n: 30, value: 0 }, zero(), never()]].concat();
    let r = run(&mut g, &script, 4);
    assert_eq!(flat_ids(&r.views)[6..], ["str_05d0_1050", "ds_1870", "ds_1794"]);
    assert_eq!(r.tones, clicks(4));
}

#[test]
fn the_oil_shock_moves_the_price_and_reports_it() {
    let mut g = game();
    g.start.players[0].oil = int(1001);
    g.start.market.oil_price = int(41);
    let script = [up_to_e15(), vec![never(), fires(), Draw::Random { n: 4, value: 1 }, never(), Draw::Random { n: 5, value: 3 }, Draw::Random { n: 10, value: 2 }]].concat();
    let (r, end) = try_run(&mut g, &script, 2);
    assert_eq!(end, Ok(ControlFlow::Break(Stop::Day)));
    let factor = Param::Text("2.12".into());
    assert_eq!(
        r.views,
        vec![
            message_box(Line::msg("str_05d0_1084"), Line::msg("ds_1b23").then(Line::msg("ds_1984"))),
            message_box(Line::msg("str_05d0_1096"), Line::msg("str_05d0_10a4").then(Line::with("ds_1a56", vec![factor])).then(Line::msg("str_05d0_10bc"))),
        ]
    );
    assert_eq!(r.tones, clicks(2));
    assert_eq!((g.start.market.oil_price, g.start.history.oil[2]), (int(87), int(87)));
}

#[test]
fn the_oil_shock_reports_a_fall() {
    let mut g = game();
    g.start.players[0].oil = int(1001);
    g.start.market.oil_price = int(41);
    let script = [up_to_e15(), vec![never(), fires(), Draw::Random { n: 4, value: 1 }, u_002(), Draw::Random { n: 5, value: 1 }]].concat();
    let r = run(&mut g, &script, 2);
    assert_eq!(flat_ids(&r.views), ["str_05d0_1084", "ds_1ab1", "str_05d0_1096", "str_05d0_10a4", "ds_1a67", "str_05d0_10bc"]);
    assert_eq!(r.tones, clicks(2));
    assert_eq!(g.start.market.oil_price, int(19));
}

#[test]
fn the_shop_bill_titles_by_the_shop_and_names_by_wife_lost() {
    for (roll, wife_lost, shop, suffix, relation) in [(5, false, "ds_1490", true, "ds_00e8"), (4, true, "ds_1478", false, "ds_00f2")] {
        let mut g = game();
        g.start.players[0].rating = int(100);
        g.events.mafia.wife_lost[0] = wife_lost;
        let bride = if wife_lost { vec![never()] } else { vec![] };
        let script = [bride, up_to_e15(), nevers(2), e20_e21(), vec![u_002(), Draw::Random { n: 8, value: roll }, zero()]].concat();
        let (r, end) = try_run(&mut g, &script, 1);
        assert_eq!(end, Ok(ControlFlow::Break(Stop::Day)));
        let mut title = Line::msg("str_05d0_1247").then(Line::msg(shop));
        if suffix {
            title = title.then(Line::msg("str_05d0_123d"));
        }
        let quarter = int(1).div(int(4)).unwrap();
        let text = Line::msg("str_05d0_1250").then(Line::msg(relation)).then(Line::with("str_05d0_1256", vec![money(quarter)]));
        assert_eq!(r.views, vec![message_box(title, text)]);
        assert_eq!(r.tones, clicks(1));
        assert_eq!(g.start.players[0].money, int(1000).sub(quarter).unwrap());
    }
}

#[test]
fn the_parking_fine_draws_before_it_tests_the_car() {
    let mut g = game();
    g.start.players[0].rating = int(100);
    g.start.players[0].car = 0;
    let script = [up_to_e15(), nevers(2), e20_e21(), vec![never(), u_002(), never(), never(), never(), never(), never()]].concat();
    let (r, end) = try_run(&mut g, &script, 0);
    assert_eq!((end, r.views), (Ok(ControlFlow::Continue(())), vec![]));

    let mut g = game();
    g.start.players[0].rating = int(100);
    let script = [up_to_e15(), nevers(2), e20_e21(), vec![never(), u_002(), zero()]].concat();
    let (r, end) = try_run(&mut g, &script, 1);
    assert_eq!(end, Ok(ControlFlow::Break(Stop::Day)));
    let fine = int(1000).div(int(10000)).unwrap();
    assert_eq!(r.views, vec![message_box(Line::msg("str_05d0_0d4f"), Line::with("str_05d0_1263", vec![money(fine)]))]);
    assert_eq!(r.tones, clicks(1));
}

#[test]
fn the_lottery_pays_and_ends_the_chain() {
    let mut g = game();
    g.start.players[0].rating = int(1);
    g.calendar.month_number = 4;
    let script = [up_to_e15(), nevers(2), e20_e21(), vec![never(), never(), u_002(), zero()]].concat();
    let (r, end) = try_run(&mut g, &script, 1);
    assert_eq!(end, Ok(ControlFlow::Break(Stop::Day)));
    assert_eq!(r.views, vec![message_box(Line::msg("str_05d0_1290"), Line::with("str_05d0_12a2", vec![money(int(1000))]))]);
    assert_eq!(r.tones, clicks(1));
    assert_eq!(g.start.players[0].money, int(2000));
}

#[test]
fn the_lottery_with_zero_bc_halts_before_its_draw() {
    let mut g = game();
    g.calendar.month_number = 4;
    let (r, res) = try_run(&mut g, &[up_to_e15(), nevers(2), e20_e21(), nevers(2)].concat(), 0);
    assert_eq!(res, Err(GameError::Real48(Real48Error::DivZero)));
    assert!(r.views.is_empty());
}


fn below_5pc() -> Draw {
    Draw::Real(random_real_of(0x0CCC_CCCC))
}
fn roll(n: u16, k: u16) -> Draw {
    Draw::Random { n, value: k - 1 }
}

#[test]
fn homeless_illness_sends_the_player_to_hospital() {
    let mut g = game();
    g.start.players[0].house_rooms = 0;
    let (r, end) = try_run(&mut g, &[nevers(8), vec![below_5pc(), roll(6, 3), roll(14, 1)]].concat(), 1);
    assert_eq!(end, Ok(ControlFlow::Break(Stop::Day)));
    assert_eq!(r.views, vec![message_box(Line::msg("str_05d0_10c3"), Line::msg("str_05d0_10cc").then(Line::msg("ds_1918")))]);
    assert_eq!(r.tones, clicks(1));
    assert_eq!(g.calendar.hospital_days_left[0], 11);
}

#[test]
fn food_poisoning_after_five_visits() {
    let mut g = game();
    g.events.restaurant_visits[0] = 5;
    let (r, end) = try_run(&mut g, &[nevers(8), vec![below_5pc(), roll(10, 2), roll(7, 7)]].concat(), 1);
    assert_eq!(end, Ok(ControlFlow::Break(Stop::Day)));
    assert_eq!(r.views, vec![message_box(Line::msg("str_05d0_10c3"), Line::msg("str_05d0_10e8").then(Line::msg("ds_0754")))]);
    assert_eq!(r.tones, clicks(1));
    assert_eq!((g.events.restaurant_visits[0], g.calendar.hospital_days_left[0]), (6, 17));
}

#[test]
fn alcoholism_after_many_visits() {
    let mut g = game();
    g.events.restaurant_visits[0] = 21;
    let script = [nevers(8), vec![roll(5, 5), Draw::Real(random_real_of(0x0147_AE14)), roll(10, 1)]].concat();
    let (r, end) = try_run(&mut g, &script, 2);
    assert_eq!(end, Ok(ControlFlow::Break(Stop::Day)));
    assert_eq!(
        r.views,
        vec![
            message_box(Line::msg("str_05d0_1112"), Line::msg("str_05d0_1119")),
            message_box(Line::msg("str_05d0_114b"), Line::msg("str_05d0_1159")),
        ]
    );
    assert_eq!(r.tones, clicks(2));
    assert_eq!((g.events.restaurant_visits[0], g.calendar.hospital_days_left[0]), (0, 21));
}

#[test]
fn a_cold_house_in_january_makes_the_player_ill() {
    let mut g = game();
    g.calendar.date.month = 1;
    let script = [nevers(8), vec![roll(5, 1), below_5pc(), roll(6, 6), roll(10, 10)]].concat();
    let (r, end) = try_run(&mut g, &script, 1);
    assert_eq!(end, Ok(ControlFlow::Break(Stop::Day)));
    assert_eq!(r.views, vec![message_box(Line::msg("str_05d0_10c3"), Line::msg("str_05d0_11a6").then(Line::msg("ds_1957")))]);
    assert_eq!(r.tones, clicks(1));
    assert_eq!(g.calendar.hospital_days_left[0], 17);
}

#[test]
fn a_breakdown_in_july_floods_or_lets_a_burglar_in() {
    for (k, title, text, amount) in [(1, "str_05d0_11f4", "str_05d0_1203", 500), (2, "str_05d0_0d4f", "str_05d0_1218", 10)] {
        let mut g = game();
        g.calendar.date.month = 7;
        let script = [nevers(8), vec![roll(5, 1), below_5pc(), roll(4, k), zero()]].concat();
        let (r, end) = try_run(&mut g, &script, 2);
        assert_eq!(end, Ok(ControlFlow::Break(Stop::Day)));
        assert_eq!(
            r.views,
            vec![
                message_box(Line::msg("str_05d0_0bd1"), Line::msg("str_05d0_11ce")),
                message_box(Line::msg(title), Line::with(text, vec![money(int(amount))])),
            ]
        );
        assert_eq!(r.tones, clicks(2));
        assert_eq!(g.start.players[0].money, int(1000 - amount));
        assert_eq!(g.calendar.hospital_days_left[0], 0);
    }
}

fn to_e26() -> Vec<Draw> {
    [nevers(8), vec![roll(5, 1)], nevers(3)].concat()
}

#[test]
fn only_the_digit_one_asks_for_the_court() {
    for key in [Key::Char('1'), Key::Char('Y'), Key::Char('2')] {
        let mut g = game();
        g.start.players[0].oil = int(3);
        g.start.market.oil_price = int(41);
        g.events.stolen_oil_timer[0] = 1;
        g.events.stolen_oil_flag[0] = true;
        g.events.oil_offer_barrels[0] = int(10);
        let court = key == Key::Char('1');
        let timer = if court { vec![roll(5, 3)] } else { vec![] };
        let script = [to_e26(), vec![zero()], timer, nevers(4)].concat();
        let (end, r) = run_keys(&mut g, &script, &[key, Key::Enter]);
        assert_eq!(end, ControlFlow::Continue(()));
        assert_eq!(
            r.views,
            vec![
                message_box(Line::msg("str_05d0_12ef"), Line::msg("str_05d0_1316")),
                message_box(Line::msg("str_05d0_0d4f"), Line::with("str_05d0_1353", vec![money(int(287))])),
            ]
        );
        assert_eq!(r.tones, clicks(2));
        let e = g.events;
        assert_eq!((e.court_case_pending[0], e.stolen_oil_timer[0], e.stolen_oil_flag[0]), (court, if court { 8 } else { 0 }, false), "{key:?}");
        assert_eq!((g.start.players[0].oil, g.start.players[0].money, e.oil_offer_barrels[0]), (Real48::ZERO, int(713), Real48::ZERO));
    }
}

#[test]
fn the_reachable_court_costs_are_one_or_ten() {
    for (verdict, text, costs, end_money) in [(Draw::Real(random_real_of(0x1999_9999)), "str_05d0_13a6", 1, 999), (Draw::Real(random_real_of(0x1999_999A)), "str_05d0_13ca", 10, 1400)] {
        let mut g = game();
        let pl = &mut g.start.players[0];
        (pl.oil, pl.rating) = (int(100), Real48::ZERO);
        g.events.stolen_oil_timer[0] = 1;
        g.events.stolen_oil_flag[0] = true;
        g.events.oil_offer_barrels[0] = int(10);
        g.events.oil_offer_price = int(41);
        g.events.oil_deal_cost = int(410);
        let day = |tail: Vec<Draw>| [to_e26(), tail, nevers(4)].concat();
        let (_, r) = run_keys(&mut g, &day(vec![roll(5, 1)]), &[Key::Char('1')]);
        assert_eq!((r.views.len(), r.tones), (1, clicks(1)));
        assert_eq!((g.events.court_case_pending[0], g.events.oil_offer_barrels[0]), (true, Real48::ZERO));
        for _ in 2..=5 {
            assert!(run(&mut g, &day(vec![]), 0).views.is_empty());
        }
        let r = run(&mut g, &day(vec![roll(20, 1)]), 1);
        assert_eq!(r.views, vec![message_box(Line::msg("str_05d0_1382"), Line::msg("str_05d0_1386"))]);
        assert_eq!(r.tones, clicks(1));
        g.events.oil_offer_price = int(99);
        for _ in 7..=15 {
            assert!(run(&mut g, &day(vec![]), 0).views.is_empty());
        }
        let r = run(&mut g, &day(vec![verdict, u_002()]), 2);
        assert_eq!(
            r.views,
            vec![
                message_box(Line::msg("str_05d0_1382"), Line::msg(text)),
                message_box(Line::msg("str_05d0_1382"), Line::with("str_05d0_13f8", vec![money(int(costs))])),
            ]
        );
        assert_eq!(r.tones, clicks(2));
        assert_eq!((g.start.players[0].money, g.events.court_timer[0], g.events.court_case_pending[0]), (int(end_money), 0, false));
    }
}

#[test]
fn the_court_costs_leave_the_money_as_one_sum() {
    let q = |a: i32, b: i32| int(a).div(int(b)).unwrap();
    let cases = [
        (0x1999_9999, (108, 272, 14, 0), 0xBD57_A945, "8175e94c9a7b", "81fe71d52284", "str_05d0_13a6"),
        (0x1999_999A, (84, 213, 62, 1901), 0xFE1C_7F16, "84e49c8b255f", "8720480ad769", "str_05d0_13ca"),
    ];
    for (verdict, (barrels, price, cash, deal), seed, costs, end, text) in cases {
        let mut g = game();
        g.events.court_timer[0] = 1;
        g.events.court_case_pending[0] = true;
        g.events.oil_offer_barrels[0] = q(barrels, 15);
        g.events.oil_offer_price = q(price, 15);
        g.events.oil_deal_cost = q(deal, 15);
        g.start.players[0].money = q(cash, 15);
        let draws = [up_to_e27(), vec![Draw::Real(random_real_of(verdict)), Draw::Real(random_real_of(seed))], nevers(4)].concat();
        let r = run(&mut g, &draws, 2);
        assert_eq!(r.views, [message_box(Line::msg("str_05d0_1382"), Line::msg(text)), message_box(Line::msg("str_05d0_1382"), Line::with("str_05d0_13f8", vec![money(bytes(costs))]))]);
        assert_eq!(g.start.players[0].money, bytes(end), "{text}");
    }
}


fn up_to_e27() -> Vec<Draw> {
    [nevers(8), e20_e21(), nevers(3)].concat()
}

fn number(x: Real48) -> Param {
    Param::Money(format_money(x, false).unwrap())
}

#[test]
fn the_depot_fire_burns_oil_and_ends_the_chain() {
    let mut g = game();
    g.start.players[0].oil = int(1000);
    let (r, end) = try_run(&mut g, &[to_e26(), vec![fires(), zero()]].concat(), 2);
    assert_eq!(end, Ok(ControlFlow::Break(Stop::Day)));
    let report = Line::with("str_05d0_1443", vec![number(int(10))]).then(Line::msg("str_05d0_144c"));
    assert_eq!(
        r.views,
        vec![message_box(Line::msg("str_05d0_1415"), Line::msg("str_05d0_1424")), message_box(Line::msg("str_05d0_143c"), report)]
    );
    assert_eq!(r.tones, clicks(2));
    assert_eq!(g.start.players[0].oil, int(990));
}

#[test]
fn the_earthquake_takes_land_and_ends_the_chain() {
    let mut g = game();
    g.start.players[0].land = int(300);
    g.start.players[0].rating = int(1);
    let (r, end) = try_run(&mut g, &[up_to_e27(), vec![fires(), Draw::Random { n: 150, value: 0 }]].concat(), 2);
    assert_eq!(end, Ok(ControlFlow::Break(Stop::Day)));
    let report = Line::param(number(int(3))).then(Line::msg("str_05d0_147d"));
    assert_eq!(
        r.views,
        vec![message_box(Line::msg("str_05d0_145a"), Line::msg("str_05d0_1466")), message_box(Line::msg("str_05d0_143c"), report)]
    );
    assert_eq!(r.tones, clicks(2));
    assert_eq!(g.start.players[0].land, int(297));
}

#[test]
fn the_bomber_takes_land_and_ends_the_chain() {
    let mut g = game();
    g.start.players[0].land = int(700);
    g.start.players[0].rating = int(1);
    let (r, end) = try_run(&mut g, &[up_to_e27(), vec![never(), fires(), Draw::Random { n: 350, value: 0 }]].concat(), 2);
    assert_eq!(end, Ok(ControlFlow::Break(Stop::Day)));
    let report = Line::param(number(int(70))).then(Line::msg("str_05d0_147d"));
    assert_eq!(
        r.views,
        vec![message_box(Line::msg("str_05d0_14a6"), Line::msg("str_05d0_14bb")), message_box(Line::msg("str_05d0_143c"), report)]
    );
    assert_eq!(r.tones, clicks(2));
    assert_eq!(g.start.players[0].land, int(630));
}

fn postman() -> View {
    message_box(Line::msg("str_05d0_14f8"), Line::with("str_05d0_1502", vec![money(int(10))]))
}

fn parcel_game() -> GameState {
    let mut g = game();
    g.start.players[0].rating = int(1);
    g.start.market.land_price = int(500);
    g
}

#[test]
fn the_parcel_brings_a_gift_of_land_and_ends_the_chain() {
    let mut g = parcel_game();
    g.calendar.play_time_origin = 100;
    let (r, end) = try_run(&mut g, &[up_to_e27(), vec![fires(), zero(), fires(), zero()]].concat(), 2);
    assert_eq!(end, Ok(ControlFlow::Break(Stop::Day)));
    let gift = Line::with("str_05d0_1527", vec![number(int(40))]).then(Line::msg("str_05d0_1548"));
    assert_eq!(r.views, vec![postman(), message_box(Line::msg("str_05d0_151f"), gift)]);
    assert_eq!(r.tones, clicks(2));
    assert_eq!((g.start.players[0].land, g.start.players[0].money), (int(40), int(990)));
    assert_eq!(g.calendar.play_time_origin, 100);
}

fn bomb_boxes(wounded: bool) -> Vec<View> {
    let mut v = vec![
        postman(),
        message_box(Line::msg("str_05d0_1555"), Line::msg("str_05d0_1560")),
        message_box(Line::msg("str_05d0_1588"), Line::msg("str_05d0_158f")),
        message_box(Line::msg("str_05d0_0dfa"), Line::msg("str_05d0_15b8")),
    ];
    if wounded {
        v.push(message_box(Line::msg("str_05d0_1112"), Line::msg("str_05d0_15dd")));
    }
    v
}

fn bomb_draws(wounded: bool) -> Vec<Draw> {
    let wound = if wounded { vec![fires(), Draw::Random { n: 12, value: 4 }] } else { vec![never()] };
    [up_to_e27(), vec![fires(), zero(), never()], wound].concat()
}

#[test]
fn the_bomb_takes_house_and_car_and_adds_3_to_play_time_on_both_paths() {
    for wounded in [false, true] {
        let mut g = parcel_game();
        g.start.market.car_insured = true;
        g.start.market.house_insured = true;
        g.calendar.play_time_origin = 100;
        let boxes = bomb_boxes(wounded).len();
        let (r, end) = try_run(&mut g, &bomb_draws(wounded), boxes);
        assert_eq!(end, Ok(ControlFlow::Break(Stop::Day)));
        assert_eq!(r.views, bomb_boxes(wounded));
        let after = [clicks(2), vec![Tone::NoSound], clicks(1), vec![Tone::NoSound], clicks(boxes - 3)].concat();
        assert_eq!(r.tones, after, "wounded {wounded}");
        let (pl, m) = (g.start.players[0], g.start.market);
        assert_eq!((pl.car, m.car_value, pl.house_rooms, m.house_value), (0, Real48::ZERO, 0, Real48::ZERO));
        assert_eq!((g.start.market.car_insured, g.start.market.house_insured), (true, true));
        assert_eq!(g.calendar.play_time_origin, 105, "wounded {wounded}");
        assert_eq!(g.calendar.hospital_days_left[0], if wounded { 17 } else { 0 });
    }
}

fn run_timed(g: &mut GameState, draws: &[Draw], boxes: usize) -> Vec<(u32, Tone)> {
    let mut input = FakeInput::new((0..boxes).map(|_| Entry::Key(Key::Enter)).collect());
    let mut presenter = FakePresenter::default();
    let mut clock = ScriptedClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    let mut speaker = FakeSpeaker::timed(&clock);
    let mut random = ScriptedRandom::new(draws);
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog };
    assert_eq!(daily_events(g, &mut p), Ok(ControlFlow::Break(Stop::Day)));
    input.assert_done();
    random.finish();
    speaker.calls
}

#[test]
fn the_bomb_ticks_wails_and_explodes_when_the_sound_is_on() {
    let mut g = parcel_game();
    g.sound_on = true;
    let calls = run_timed(&mut g, &bomb_draws(false), 4);
    let mut want = vec![];
    let mut t = 12 * 3_600_000;
    let mut tone = |t: &mut u32, call: Tone, ms: u32| {
        want.push((*t, call));
        *t += ms;
    };
    let click = |tone: &mut dyn FnMut(&mut u32, Tone, u32), t: &mut u32| {
        tone(t, Tone::Sound(1000), 2);
        tone(t, Tone::NoSound, 0);
    };
    click(&mut tone, &mut t);
    click(&mut tone, &mut t);
    for _ in 0..10 {
        for hz in [100, 200] {
            tone(&mut t, Tone::Sound(hz), 2);
            tone(&mut t, Tone::NoSound, 200);
        }
    }
    for i in 1..=200 {
        tone(&mut t, Tone::Sound(4040 - 20 * i), 5);
    }
    t += 1000;
    tone(&mut t, Tone::NoSound, 0);
    click(&mut tone, &mut t);
    for i in 1..=100u16 {
        tone(&mut t, Tone::Sound(40 * i), u32::from(i));
    }
    t += 1000;
    tone(&mut t, Tone::NoSound, 0);
    click(&mut tone, &mut t);
    assert_eq!(calls.len(), want.len());
    assert_eq!(calls, want);
}

#[test]
fn with_the_sound_off_the_bomb_only_clicks_and_waits() {
    let mut g = parcel_game();
    let calls = run_timed(&mut g, &bomb_draws(false), 4);
    let t = 12 * 3_600_000;
    let want = vec![
        (t, Tone::Sound(1000)),
        (t + 2, Tone::NoSound),
        (t + 2, Tone::Sound(1000)),
        (t + 4, Tone::NoSound),
        (t + 1004, Tone::NoSound),
        (t + 1004, Tone::Sound(1000)),
        (t + 1006, Tone::NoSound),
        (t + 2006, Tone::NoSound),
        (t + 2006, Tone::Sound(1000)),
        (t + 2008, Tone::NoSound),
    ];
    assert_eq!(calls, want);
}

#[test]
fn no_parcel_at_u_not_below_0_0005() {
    let mut g = parcel_game();
    let r = run(&mut g, &[up_to_e27(), vec![Draw::Real(random_real_of(0x0020_C49C)), never(), never(), never()]].concat(), 0);
    assert!(r.views.is_empty());
}


fn quiet_day() -> GameState {
    let mut g = game();
    g.calendar.month_number = 15;
    g.start.players[0].rating = int(1);
    g.calendar.play_time_origin = 100;
    g
}

fn through_e33() -> Vec<Draw> {
    [nevers(8), e20_e21(), nevers(7)].concat()
}

fn racetrack_opens() -> Draw {
    Draw::Real(random_real_of(0x0083_126E))
}

fn field_draws() -> Vec<Draw> {
    let u = Draw::Real(random_real_of(0xDEAD_BEEF));
    let r = |value| Draw::Random { n: 12, value };
    vec![u, r(2), u, r(2), r(6), u, r(0), u, r(11)]
}

fn field_view() -> View {
    let lane = |name: &'static str, odds: &str| RaceLane { horse: MessageId(name), odds: odds.into() };
    View::Racetrack { lanes: vec![lane("ds_0296", "3.6"), lane("ds_02c6", "4.5"), lane("ds_027e", "5.3"), lane("ds_0302", "6.2")] }
}

fn racetrack_day(keys: &[Key]) -> Vec<View> {
    let draws = [through_e33(), vec![racetrack_opens()], field_draws()].concat();
    let mut seen = vec![];
    for sound_on in [true, false] {
        let mut g = quiet_day();
        g.sound_on = sound_on;
        let (end, r) = run_keys(&mut g, &draws, keys);
        assert_eq!(end, ControlFlow::Break(Stop::Day));
        assert_eq!((g.start.players[0].money, g.calendar.play_time_origin), (int(1000), 100));
        assert_eq!(r.tones, vec![], "sound_on {sound_on}");
        seen.push(r.views);
    }
    assert_eq!(seen[0], seen[1]);
    seen.remove(0)
}

#[test]
fn just_above_0_002_the_racetrack_stays_closed() {
    let mut g = quiet_day();
    let (end, r) = run_keys(&mut g, &[through_e33(), vec![Draw::Real(random_real_of(0x0083_126F))]].concat(), &[]);
    assert_eq!(end, ControlFlow::Continue(()));
    assert!(r.views.is_empty());
}

#[test]
fn esc_leaves_the_racetrack_at_no_cost() {
    assert_eq!(racetrack_day(&[Key::Esc]), vec![field_view()]);
}

#[test]
fn zero_leaves_the_racetrack_at_no_cost() {
    assert_eq!(racetrack_day(&[Key::Char('0')]), vec![field_view()]);
}

#[test]
fn other_keys_are_ignored_at_the_racetrack() {
    let ignored = [Key::F(1), Key::F(10), Key::Enter, Key::Char('5'), Key::Char('9'), Key::Char('Y'), Key::Char('Д'), Key::Home, Key::Del, Key::Backspace, Key::Other(0xC8), Key::Other(0x01)];
    let keys = [ignored.as_slice(), &[Key::Esc]].concat();
    assert_eq!(racetrack_day(&keys), vec![field_view()]);
}

#[test]
fn the_racetrack_bets_the_current_players_cash() {
    let mut g = quiet_day();
    g.start.player_count = 2;
    g.start.players[1] = Player { money: int(500), ..g.start.players[0] };
    g.turns.current = 2;
    g.names.push("b".into());
    let draws = [through_e33(), vec![racetrack_opens()], field_draws(), one_horse_race()].concat();
    let script = vec![Entry::Key(Key::Char('2')), Entry::Line("100".into()), Entry::Key(Key::Enter)];
    let mut input = FakeInput::new(script);
    let mut presenter = FakePresenter::default();
    let mut clock = FakeClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    let mut random = ScriptedRandom::new(&draws);
    let mut speaker = FakeSpeaker::default();
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog };
    assert_eq!(daily_events(&mut g, &mut p).unwrap(), ControlFlow::Break(Stop::Day));
    input.assert_done();
    random.finish();
    assert_eq!((g.start.players[0].money, g.start.players[1].money), (int(1000), int(400)));
    assert_eq!(g.calendar.play_time_origin, 102);
}


fn racetrack_shut() -> Draw {
    Draw::Real(random_real_of(0x0083_126F))
}

fn croupier() -> View {
    message_box(Line::msg("str_0db6_348c"), Line::msg("str_0db6_3493"))
}

#[test]
fn on_a_weekday_e34_draws_no_casino_chance() {
    for weekday in 1..=5 {
        let mut g = quiet_day();
        g.calendar.weekday = weekday;
        let (end, r) = run_keys(&mut g, &[through_e33(), vec![racetrack_shut()]].concat(), &[]);
        assert_eq!(end, ControlFlow::Continue(()), "weekday {weekday}");
        assert!(r.views.is_empty());
    }
}

#[test]
fn on_a_weekend_above_the_chance_the_casino_stays_shut() {
    for weekday in [6, 7] {
        let mut g = quiet_day();
        g.calendar.weekday = weekday;
        let (end, r) = run_keys(&mut g, &[through_e33(), vec![racetrack_shut(), never()]].concat(), &[]);
        assert_eq!(end, ControlFlow::Continue(()), "weekday {weekday}");
        assert!(r.views.is_empty());
    }
}

#[test]
fn on_a_saturday_below_the_chance_the_casino_opens_and_esc_1_leaves() {
    let draws = [through_e33(), vec![racetrack_shut(), Draw::Real(random_real_of(0)), Draw::Random { n: 10, value: 3 }]].concat();
    let mut seen = vec![];
    for sound_on in [true, false] {
        let mut g = quiet_day();
        g.calendar.weekday = 6;
        g.sound_on = sound_on;
        let (end, r) = run_keys(&mut g, &draws, &[Key::Esc, Key::Char('1')]);
        assert_eq!(end, ControlFlow::Break(Stop::Day));
        assert_eq!((g.start.players[0].money, g.calendar.play_time_origin), (int(1000), 100));
        assert_eq!(r.tones, clicks(1), "sound_on {sound_on}");
        seen.push(r.views);
    }
    assert_eq!(seen[0], seen[1]);
    assert_eq!(seen[0], vec![View::Casino, View::CasinoFill, croupier()]);
}

#[test]
fn the_casino_chance_reads_the_current_players_bc() {
    for (seed, opens) in [(0x0444_4445, false), (0x0444_4444, true)] {
        let mut g = quiet_day();
        g.calendar.weekday = 7;
        g.start.player_count = 2;
        g.start.players[1] = Player { rating: int(3), ..g.start.players[0] };
        g.turns.current = 2;
        g.names.push("b".into());
        let mut draws = [through_e33(), vec![racetrack_shut(), Draw::Real(random_real_of(seed))]].concat();
        let keys: &[Key] = if opens {
            draws.push(Draw::Random { n: 10, value: 0 });
            &[Key::Esc, Key::Char('1')]
        } else {
            &[]
        };
        let (_, r) = run_keys(&mut g, &draws, keys);
        assert_eq!(!r.views.is_empty(), opens, "seed {seed:08x}");
    }
}


fn up_to_box(g: &mut GameState, draws: &[Draw], keys: usize, want: View) {
    stop_at_box(draws, want, |presenter, random| {
        let mut input = FakeInput::new((0..keys).map(|_| Entry::Key(Key::Enter)).collect());
        let mut clock = FakeClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
        let mut speaker = FakeSpeaker::default();
        let mut p = Ports { presenter, input: &mut input, clock: &mut clock, random, speaker: &mut speaker, log: &mut app::ports::NoLog };
        let _ = daily_events(g, &mut p);
    });
}

fn insurer(percent: i64, tail: &'static str) -> View {
    message_box(Line::msg("str_05d0_0dfa"), Line::with("str_05d0_0e0d", vec![Param::Int(percent)]).then(Line::msg(tail)))
}

#[test]
fn the_house_policy_is_cleared_after_the_insurers_box() {
    let mut g = game();
    g.start.market.house_insured = true;
    up_to_box(&mut g, &[fires()], 1, insurer(70, "str_05d0_0e1a"));
    assert!(g.start.market.house_insured, "E9");
    let mut g = game();
    g.start.market.car_insured = true;
    g.start.market.house_insured = true;
    up_to_box(&mut g, &[never(), fires()], 1, insurer(60, "str_05d0_0e47"));
    assert!(g.start.market.house_insured, "E10");
}

#[test]
fn the_failed_bank_pays_after_its_second_box() {
    let mut g = game();
    g.start.players[0].rating = int(100);
    g.accounts[0].lent_total = int(1_234_577).div(int(7)).unwrap();
    g.accounts[0].lent_balance = [int(9); 12];
    let script =
        [never(), never(), never(), never(), u_002(), Draw::Real(random_real_of(0x52E6_B438)), Draw::Real(random_real_of(0xF2A7_4DE4))];
    let refund = Real48::from_bytes([0x91, 0x92, 0x8c, 0xfe, 0x97, 0x25]);
    up_to_box(&mut g, &script, 1, message_box(Line::msg("str_05d0_0f31"), Line::with("str_05d0_0f43", vec![money(refund)])));
    assert_eq!((g.start.players[0].money, g.accounts[0].lent_balance), (int(1000), [int(9); 12]));
}

#[test]
fn the_failed_bank_computes_the_refund_after_its_first_box() {
    let mut g = game();
    g.start.players[0].rating = int(100);
    let lent = int(1_234_577).div(int(7)).unwrap();
    g.accounts[0].lent_total = lent;
    up_to_box(&mut g, &[never(), never(), never(), never(), u_002()], 0, message_box(Line::msg("str_05d0_0f01"), Line::msg("str_05d0_0f12")));
    assert_eq!(g.accounts[0].lent_total, lent);
}

fn omon() -> View {
    message_box(Line::msg("str_05d0_0f5b"), Line::msg("str_05d0_0f60"))
}
fn gorsovet() -> View {
    message_box(Line::msg("str_05d0_0f93"), Line::msg("str_05d0_0f9c"))
}

#[test]
fn car_and_house_are_taken_after_their_boxes() {
    let mut g = game();
    g.start.players[0].rating = int(100);
    up_to_box(&mut g, &[nevers(4), vec![u_002()]].concat(), 0, omon());
    assert_eq!((g.start.players[0].car, g.start.market.car_value), (5, int(4000)));
    let mut g = game();
    g.start.players[0].rating = int(100);
    up_to_box(&mut g, &[nevers(4), vec![u_002(), u_002()]].concat(), 1, gorsovet());
    assert_eq!((g.start.players[0].house_rooms, g.start.market.house_value), (3, int(2000)));
    let mut g = game();
    g.start.players[0].rating = int(100);
    up_to_box(&mut g, &[nevers(4), vec![never(), u_002()]].concat(), 0, gorsovet());
    assert_eq!((g.start.players[0].car, g.start.market.car_value), (5, int(4000)), "E14 missed");
}

#[test]
fn the_banknote_exchange_moves_money_after_each_box() {
    let script = [never(), never(), never(), never(), never(), u_002(), fires(), Draw::Random { n: 10, value: 6 }, Draw::Random { n: 30, value: 3 }, zero()];
    let had = message_box(Line::msg("str_05d0_100f"), Line::with("str_05d0_1017", vec![money(int(130))]));
    let back = message_box(Line::msg("str_05d0_100f"), Line::with("str_05d0_1038", vec![money(int(130).div(one_point_two()).unwrap())]));
    for (keys, want, cash) in [(2, had, int(1000)), (3, back, int(870))] {
        let mut g = game();
        g.start.players[0].rating = int(100);
        up_to_box(&mut g, &script, keys, want);
        assert_eq!(g.start.players[0].money, cash, "box {keys}");
    }
}

#[test]
fn the_oil_shock_writes_the_history_after_its_second_box() {
    let mut g = game();
    g.start.players[0].oil = int(1001);
    g.start.market.oil_price = int(41);
    let script = [up_to_e15(), vec![never(), fires(), Draw::Random { n: 4, value: 1 }, never(), Draw::Random { n: 5, value: 3 }, Draw::Random { n: 10, value: 2 }]].concat();
    let factor = Param::Text("2.12".into());
    let want = message_box(Line::msg("str_05d0_1096"), Line::msg("str_05d0_10a4").then(Line::with("ds_1a56", vec![factor])).then(Line::msg("str_05d0_10bc")));
    up_to_box(&mut g, &script, 1, want);
    assert_eq!((g.start.market.oil_price, g.start.history.oil[2]), (int(87), Real48::ZERO));
}

#[test]
fn the_hospital_days_are_set_after_the_box() {
    let hospital = |text: &'static str, what: &'static str| message_box(Line::msg("str_05d0_10c3"), Line::msg(text).then(Line::msg(what)));
    let mut g = game();
    g.start.players[0].house_rooms = 0;
    up_to_box(&mut g, &[nevers(8), vec![below_5pc(), roll(6, 3), roll(14, 1)]].concat(), 0, hospital("str_05d0_10cc", "ds_1918"));
    assert_eq!(g.calendar.hospital_days_left[0], 0, "E18");
    let mut g = game();
    g.events.restaurant_visits[0] = 5;
    up_to_box(&mut g, &[nevers(8), vec![below_5pc(), roll(10, 2), roll(7, 7)]].concat(), 0, hospital("str_05d0_10e8", "ds_0754"));
    assert_eq!((g.events.restaurant_visits[0], g.calendar.hospital_days_left[0]), (6, 0), "E19");
    let mut g = game();
    g.events.restaurant_visits[0] = 21;
    let script = [nevers(8), vec![roll(5, 5), Draw::Real(random_real_of(0x0147_AE14)), roll(10, 1)]].concat();
    up_to_box(&mut g, &script, 1, message_box(Line::msg("str_05d0_114b"), Line::msg("str_05d0_1159")));
    assert_eq!((g.events.restaurant_visits[0], g.calendar.hospital_days_left[0]), (0, 0), "E20");
    let mut g = game();
    g.calendar.date.month = 1;
    up_to_box(&mut g, &[nevers(8), vec![roll(5, 1), below_5pc(), roll(6, 6), roll(10, 10)]].concat(), 0, hospital("str_05d0_11a6", "ds_1957"));
    assert_eq!(g.calendar.hospital_days_left[0], 0, "E21");
}

#[test]
fn the_seizure_and_the_case_set_their_cells_after_the_box() {
    let mut g = game();
    g.start.players[0].oil = int(3);
    g.start.market.oil_price = int(41);
    g.events.stolen_oil_timer[0] = 1;
    g.events.stolen_oil_flag[0] = true;
    g.events.oil_offer_barrels[0] = int(10);
    let fine = message_box(Line::msg("str_05d0_0d4f"), Line::with("str_05d0_1353", vec![money(int(287))]));
    up_to_box(&mut g, &[to_e26(), vec![zero()]].concat(), 1, fine);
    assert_eq!((g.start.players[0].oil, g.events.stolen_oil_flag[0], g.events.stolen_oil_timer[0]), (int(-7), true, 1));
    let mut g = game();
    g.events.stolen_oil_timer[0] = 1;
    up_to_box(&mut g, &up_to_e27(), 0, message_box(Line::msg("str_05d0_1382"), Line::msg("str_05d0_1386")));
    assert_eq!((g.events.court_timer[0], g.events.stolen_oil_timer[0]), (0, 1));
}

#[test]
fn the_court_costs_are_paid_after_their_box() {
    let mut g = game();
    g.events.court_timer[0] = 1;
    g.events.court_case_pending[0] = true;
    let want = message_box(Line::msg("str_05d0_1382"), Line::with("str_05d0_13f8", vec![money(int(1))]));
    up_to_box(&mut g, &[up_to_e27(), vec![Draw::Real(random_real_of(0x1999_9999)), u_002()]].concat(), 1, want);
    assert_eq!(g.start.players[0].money, int(1000));
}

#[test]
fn oil_and_land_change_after_the_report() {
    let report = |p: Line| message_box(Line::msg("str_05d0_143c"), p);
    let mut g = game();
    g.start.players[0].oil = int(1000);
    up_to_box(&mut g, &[to_e26(), vec![fires(), zero()]].concat(), 1, report(Line::with("str_05d0_1443", vec![number(int(10))]).then(Line::msg("str_05d0_144c"))));
    assert_eq!(g.start.players[0].oil, int(1000), "E28");
    let mut g = game();
    g.start.players[0].land = int(300);
    g.start.players[0].rating = int(1);
    up_to_box(&mut g, &[up_to_e27(), vec![fires(), Draw::Random { n: 150, value: 0 }]].concat(), 1, report(Line::param(number(int(3))).then(Line::msg("str_05d0_147d"))));
    assert_eq!(g.start.players[0].land, int(300), "E29");
    let mut g = game();
    g.start.players[0].land = int(700);
    g.start.players[0].rating = int(1);
    up_to_box(&mut g, &[up_to_e27(), vec![never(), fires(), Draw::Random { n: 350, value: 0 }]].concat(), 1, report(Line::param(number(int(70))).then(Line::msg("str_05d0_147d"))));
    assert_eq!(g.start.players[0].land, int(700), "E30");
    let mut g = parcel_game();
    let gift = message_box(Line::msg("str_05d0_151f"), Line::with("str_05d0_1527", vec![number(int(40))]).then(Line::msg("str_05d0_1548")));
    up_to_box(&mut g, &[up_to_e27(), vec![fires(), zero(), fires(), zero()]].concat(), 1, gift);
    assert_eq!(g.start.players[0].land, Real48::ZERO, "E31");
}

#[test]
fn the_wound_sends_to_hospital_after_the_doctors_box() {
    let mut g = parcel_game();
    up_to_box(&mut g, &bomb_draws(true), 4, message_box(Line::msg("str_05d0_1112"), Line::msg("str_05d0_15dd")));
    assert_eq!(g.calendar.hospital_days_left[0], 0);
}

#[test]
fn the_mafia_cells_change_after_the_box() {
    let mut g = game();
    g.start.players[0].rating = int(1);
    g.events.mafia.ransom_refused[0] = true;
    g.events.mafia.wife_lost[0] = true;
    up_to_box(&mut g, &[never(), fires(), Draw::Random { n: 8, value: 1 }], 0, message_box(Line::msg("str_05d0_0c25"), Line::msg("str_05d0_0c2b")));
    assert_eq!((g.events.mafia.extorting[0], g.start.players[0].mafia_share_percent), (false, 0), "M2");
    let mut g = charging();
    g.start.players[0].mafia_share_percent = 5;
    g.events.mafia.detective_hired[0] = true;
    g.events.mafia.hired_detective[0] = 2;
    g.events.mafia.advice_count[0] = 6;
    g.events.mafia.advice_seen[0] = 0b111_1110;
    up_to_box(&mut g, &[never(), fires(), Draw::Random { n: 10, value: 6 }, never()], 2, message_box(Line::msg("str_05d0_0d4f"), Line::msg("str_05d0_0d57")));
    assert_eq!((g.start.players[0].mafia_share_percent, g.events.mafia.extorting[0]), (5, true), "M5");
}

#[test]
fn the_ransom_is_paid_after_molodets() {
    let mut g = ransom_game();
    let cash = g.start.players[0].money;
    stop_at_box(&ransom_draws(), message_box(Line::msg("str_05d0_199e"), Line::msg("str_05d0_19a7")), |presenter, random| {
        let mut input = FakeInput::new([Key::Enter, Key::Enter, Key::Char('1')].map(Entry::Key).to_vec());
        let mut clock = FakeClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
        let mut speaker = FakeSpeaker::default();
        let mut p = Ports { presenter, input: &mut input, clock: &mut clock, random, speaker: &mut speaker, log: &mut app::ports::NoLog };
        let _ = daily_events(&mut g, &mut p);
    });
    assert_eq!(g.start.players[0].money, cash);
}
