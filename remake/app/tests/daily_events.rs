//! KOM-172 (RC1): E34's racetrack branch, its field, keys and leaving. KOM-162 (EV1): the daily events chain through `daily_events` with the port fakes, test cases 4, 5, 7 and 8 (`spec/events.md`
//! E2, E3, E6, E7, E9, E10, F5); KOM-166 (EV2): E11 to E15 in the chain, their boxes and clicks; KOM-167 (EV3): E16, E17 and
//! E22 to E24 in the chain. Every run uses a strict `ScriptedRandom` that fails on any draw it was not given and on any it
//! was given and that was not made, and uses up its `FakeInput`.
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

/// A draw below every chance of E6 and E10 (seed 1).
fn fires() -> Draw {
    Draw::Real(random_real_of(1))
}
/// A draw above every chance (seed FFFFFFFFh).
fn never() -> Draw {
    Draw::Real(random_real_of(0xFFFF_FFFF))
}

fn nevers(n: usize) -> Vec<Draw> {
    vec![never(); n]
}

/// E20's `Roll(5)` (here 1, so no alcoholism with few visits, 05D0:2F1E) and E21's chance, drawn as the fixture has no oil
/// (05D0:2FB3, F3) and above 0.05.
fn e20_e21() -> Vec<Draw> {
    vec![Draw::Random { n: 5, value: 0 }, never()]
}

/// One player on 10 March 2000 with 1000 in money, a 3-room house worth 2000 and car 5 worth 4000; the car policy pays 60
/// percent and the house policy 70.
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

/// Runs the chain once with `draws` and one Enter per box.
fn run(g: &mut GameState, draws: &[Draw], boxes: usize) -> Run {
    let (r, res) = try_run(g, draws, boxes);
    let _ = res.unwrap();
    r
}

/// As `run`, returning the chain's result beside what it showed.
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

/// `MessageBox`'s click after each key, whatever `sound_on` is (0DB6:0AB2-0AC4): the only sound site of E6, E7, E9 and E10.
fn clicks(n: usize) -> Vec<Tone> {
    [Tone::Sound(1000), Tone::NoSound].repeat(n)
}

/// A day when nothing fires, in a month the game reaches (`month_number` 15, March of year 1) and at BC 1: the rolls of E6, E10,
/// E11, E12, E14 to E17, E20's `Roll(5)`, E21 (no oil, 05D0:2FB3), E22, E23, the lottery (E24), the invitation (E25), the
/// parcel (E31), the phone call (E32), the ransom (E33) and the racetrack (E34) draw (E13 draws none with nothing lent, M2 to M6 none with every mafia flag 0, E18 none with
/// a house, E19 none with no visits, E26 and E27 none with no timer at 1, E28 to E30 none with no oil and no land; the
/// fixture's weekday is 5, Friday, so no casino chance after E34), E7 counts down, and no box shows. E4 (not the birthday) and E5 (no
/// jubilee year) draw nothing.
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

/// KOM-162 case 4 (E6 then E9) and case 8: the fire roll fires, so the house burns in the same call, insured: 1000 + (70 *
/// 2000) / 100 = 2400. Two boxes, two clicks, and E9 ends the chain, so the accident roll is never drawn.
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

/// KOM-162 case 8: a fire left pending from an earlier day (the chain ended before E9) burns even when today's fire roll misses;
/// E9 ends the chain, so the only draw is the fire roll. Uninsured: one box, no payout.
#[test]
fn an_arm_that_ends_the_chain_leaves_no_later_draw() {
    let mut g = game();
    g.events.house_fire_pending[0] = true;
    let r = run(&mut g, &[never()], 1);
    assert_eq!(r.views, vec![message_box(Line::msg("str_05d0_0dce"), Line::msg("str_05d0_0de5"))]);
    assert_eq!((g.start.players[0].money, g.start.players[0].house_rooms), (int(1000), 0));
}

/// KOM-162 case 5 (F5): with only `house_insured`, the accident pays nothing but shows the insurer's box with the car policy's
/// percent, and clears `house_insured`.
#[test]
fn the_accident_shows_the_insurer_by_the_house_flag() {
    let mut g = game();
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
    assert_eq!((g.start.players[0].money, g.start.players[0].car, g.start.market.house_insured), (int(1000), 0, false));
}

/// KOM-162 case 5 (F5): with only `car_insured`, the accident pays 1000 + (60 * 4000) / 100 = 3400 with no insurer's box, and
/// `car_insured` stays set.
#[test]
fn the_accident_pays_by_the_car_flag() {
    let mut g = game();
    g.start.market.car_insured = true;
    let r = run(&mut g, &[never(), fires()], 1);
    assert_eq!(r.views, vec![message_box(Line::msg("str_05d0_0dce"), Line::msg("str_05d0_0e2b"))]);
    assert_eq!((g.start.players[0].money, g.start.market.car_value, g.start.market.car_insured), (int(3400), Real48::ZERO, true));
}

/// KOM-162 case 7 (E3, set 05D0:0CF7): only the digit one and a Latin `Y` are yes; a Cyrillic «Д», a lowercase `y` and every
/// other key are no.
#[test]
fn yes_is_one_or_latin_y_only() {
    assert!(is_yes(Key::Char('1')) && is_yes(Key::Char('Y')));
    // an arrow and a Ctrl chord are no too (KOM-237)
    for key in [Key::Char('Д'), Key::Char('д'), Key::Char('y'), Key::Char('2'), Key::Enter, Key::F(1), Key::Other(0xC8), Key::Other(0x01)] {
        assert!(!is_yes(key), "{key:?}");
    }
}

// ---- KOM-171 (RS2): the callers of the restaurant visit, E4, E5 and E25 ----

/// Runs the chain once with `draws` and `keys`, all to be used; returns how the chain ended, and what it showed.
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

/// E4 (05D0:19DD-1A1B): on the player's birthday, `party_pending := 1`, «Секретарь» / «Поздравляю с днем рождения!», then the
/// visit with its gift (BC 0 and year 0 make a zero gift, which `AmountEvent` makes 1.0) and its festive bill; the chain then
/// falls through to E6, E10, E11, E12, E14 to E17, E20, E21, E22, E23, E25, E31, E32, E33 and E34. No draw of its own.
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

/// E5 (05D0:1A1E-1A8F): `U < 0.01` is drawn only in a jubilee year; when it fires, «Друзья» / «Поздравляем с юбилем - » +
/// `Str(year_number:3)` + « лет в Бизнесе», a one-second wait, and the visit with no gift (no party) but the festive bill's
/// second draw.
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

/// RS2 case 8, "no" (05D0:34A2): any key outside the yes set ends the chain after the invitation; there is no visit.
#[test]
fn the_invitation_declined_ends_the_chain() {
    let mut g = game();
    let (end, r) = run_keys(&mut g, &[nevers(8), e20_e21(), nevers(2), vec![fires()]].concat(), &[Key::Char('Д')]);
    assert_eq!(end, ControlFlow::Break(Stop::Day), "ended at 05D0:34A2");
    assert_eq!(flat_ids(&r.views), ["str_05d0_0bd1", "str_05d0_12b8"]);
    assert_eq!(g.events.restaurant_visits[0], 0);
}

/// KOM-285 (M3 S3.2): the music position is game state, so a second visit plays on from where the first stopped. Two days on
/// one game, each an accepted invitation with `Roll(3)` 1, so each visit plays 60 notes of a 7-record file (length byte 0, so no
/// colour pass and no draw). Day 2's notes start at record 60 mod 7 = 4; a position reset at the visit would start them at 0.
#[test]
fn the_second_visit_plays_on_from_where_the_first_stopped() {
    let records: [u8; 7] = [13, 23, 33, 43, 53, 63, 73]; // octave 3, semitones 1 to 7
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

/// RS2 case 8, "yes" (05D0:34A8): `1` takes the player to the restaurant, and the chain does not end there: the visit returns
/// to the next check, E26 (no draw with no timer at 1), and on to E31's, E32's, E33's and E34's `U`.
#[test]
fn the_invitation_accepted_runs_the_visit_and_goes_on() {
    let mut g = game();
    let draws = [nevers(8), e20_e21(), nevers(2), vec![fires(), Draw::Random { n: 3, value: 0 }, never(), never(), never(), never(), never(), never()]].concat();
    let (end, r) = run_keys(&mut g, &draws, &[Key::Char('1'), Key::Enter]);
    assert_eq!(end, ControlFlow::Continue(()), "fell through to the next check");
    assert_eq!(flat_ids(&r.views), ["str_05d0_0bd1", "str_05d0_12b8", "str_05d0_0200", "str_05d0_02ab"]);
    assert_eq!(g.events.restaurant_visits[0], 1);
}

/// E25: the `U` comes first and is always drawn; stolen oil or a pending court case then keeps the invitation away.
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

/// U = 0.002 (seed 0083126Fh): below 0.003 (E11), below 0.005 (E12), and below BC * 0.00005 (E13) and BC * 0.00004 (E14, E15)
/// at BC 100.
fn u_002() -> Draw {
    Draw::Real(random_real_of(0x0083_126F))
}

fn money(x: Real48) -> Param {
    Param::Money(format_money(x, true).unwrap())
}

/// KOM-166 case 1 in the chain: E11 fires after E6 and E10, rolls 12 then 6 (the second relative, «ла бабушка»), shows the
/// relative's box, then inherits at BC 100 (`U < 0.08`) and shows «Завещание» with `FormatMoney(amount, 1)`: amount
/// 8b 4c c9 38 8e 34 (`estate_inherits_when_the_draw_is_below_eight_over_bc`). Two clicks; it ends the chain, so E12 never draws.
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

/// KOM-166 Q1 (coordinator): with BC 0, E11 shows the relative's box, then `8.0 / BC` halts with DivZero (05D0:2404) before the
/// estate's draw, so the debts' B is never reached.
#[test]
fn a_relative_dies_with_zero_bc_halts_after_the_first_box() {
    let mut g = game();
    let script = [never(), never(), u_002(), Draw::Random { n: 12, value: 5 }, Draw::Random { n: 6, value: 5 }];
    let (r, res) = try_run(&mut g, &script, 1);
    assert_eq!(res, Err(GameError::Real48(Real48Error::DivZero)));
    assert_eq!(r.views, vec![message_box(Line::msg("str_05d0_0e5b"), Line::msg("str_05d0_0e68").then(Line::msg("ds_151e")))]);
}

/// KOM-166 case 3 in the chain: at BC 6000 in month 2, U of seed 428F5C29h makes the new rate 261, kept as 5. Against a rate of
/// 5 the chain ends with no box and no later draw.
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

/// The same draws against a rate of 3: the rate becomes 5 and `official_act[Roll(3)]` (the third, «Указ президента») titles
/// «Установить подоходный налог в размере » + `Str(5:2:0)` = " 5" + «%» (05D0:2604-2620). One click; the chain ends.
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

/// KOM-166 case 4 in the chain: with 1234577/7 lent at BC 100, E13 fires, draws U1 then U2, shows the failure and the refund
/// 91 92 8c fe 97 25 (`bank_failure_draws_u1_before_u2_and_zeroes_the_slots`), pays it in and ends the chain.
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

/// KOM-166 case 5 in the chain: at BC 100, E14 takes the car and E15 the house in the same call, each with its box and click,
/// and both fall through: with no house left E18 draws its chance (05D0:2E29), E21 draws and finds no rooms, and the invitation
/// (E25), the parcel (E31), the phone call (E32), the ransom (E33) and the racetrack (E34) still draw.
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

/// KOM-194 QUAL 1 (absorbed by KOM-243): the same day with two players and player 2 current. Player 1 has money lent and car 7;
/// player 2 has nothing lent, so E13 draws none for him, and E14 and E15 take player 2's car and house. Player 1's own cells
/// stay; `car_value` and `house_value` are single cells shared by both (`market.md` F-3), so they are 0 for both.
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

// ---- KOM-176 (MF1): the mafia at E8's place (M2 to M6) and the ransom at E33's (M8 to M10) ----


fn bytes(hex: &str) -> Real48 {
    let mut b = [0u8; 6];
    for (i, byte) in b.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap();
    }
    Real48::from_bytes(b)
}

/// The draws after E8 on a day when nothing else fires: E10, E11, E12, E14 to E17, E20's `Roll(5)`, E21, E22, E23, E25, E31 and E32
/// (E9 and E13 draw none here, E24 none at `month_number` 0, E28 to E30 none with no oil and no land).
fn after_e8() -> Vec<Draw> {
    [nevers(7), e20_e21(), nevers(5)].concat()
}

/// After a refused ransom (both flags set), M2 and M6 draw their chances, E33 draws nothing, as `wife_lost` is set, and E34 draws.
#[test]
fn after_a_refusal_the_demand_and_the_bride_draw_and_the_ransom_does_not() {
    let mut g = game();
    g.start.players[0].rating = int(1);
    g.events.mafia.ransom_refused[0] = true;
    g.events.mafia.wife_lost[0] = true;
    let r = run(&mut g, &[nevers(3), after_e8(), nevers(1)].concat(), 0);
    assert!(r.views.is_empty());
}

/// M2 (05D0:1B38-1C24): after E6's roll, `U < BC * 0.0002` fires, `Roll(8) + 2` = 4 percent, «Мафия» / «Ты помнишь как ты не
/// пожалел своей жены?», then «Мафия» / «Теперь ежемесячно ты будешь платить нам » + `Str(4:2)` + «% от дохода!». It ends the
/// chain: no later draw.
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

/// The mafia charging, the ransom refused and the wife back (after the bride, before freedom): M3 and M5 draw, M2 and M4 do not.
fn charging() -> GameState {
    let mut g = game();
    g.start.players[0].rating = int(124).div(int(10)).unwrap();
    g.events.mafia.ransom_refused[0] = true;
    g.events.mafia.extorting[0] = true;
    g.start.players[0].mafia_share_percent = 5;
    g
}

/// Case 1 in the chain, a paid detective accepted: `U < 0.02`, not `U < 0.1`, `Roll(7) + 4` = 6 («Штирлиц»), the fee's `U` (BC
/// 118/3, fee 91 1c a1 5c 9a 64 as in `domain/tests/mafia.rs`), then `Roll(6)` = 5 («Hello»). Then M4 (hired now) and M5 draw,
/// and the chain goes on to E31, E32, E33 and E34.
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

/// Case 1 in the chain, a free detective refused («Д» is no, E3): `U < 0.02`, `U < 0.1`, `Roll(4)` = 1 («Белый Ниндзя»), `Roll(6)`
/// = 1 («Привет»), and «бесплатны, у меня свои счеты с Мафией». Not hired, so M4 draws nothing; the pick and the fee stay.
/// KOM-237: an arrow closes the first box and a Ctrl chord answers no, as any key but `1` or `Y` does in the original.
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

/// Case 2 (05D0:1EE8-1F11): a report already shown ends the chain with no box and no later draw (M5's `U` is not drawn).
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

/// Case 3: the seventh new report (k = 7, `detective_report[7]` under «Коммисар Катани») is shown, then M5 draws its `U`, which
/// misses, and frees on the count in the same call: «Радио Россия» / «Разоблачена крупная мафиозная группировка!», «Полиция» /
/// «Теперь Вы свободны от выплат!». The chain goes on: E31, E32, E33 and E34 draw, E33 as `wife_lost` is 0.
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

/// M6 (05D0:2089-20D3): with `wife_lost`, `U < 0.004`: «Соседи» / «У Вас невеста? …», `party_pending := 1` and the visit with its
/// gift (BC 0: 1.0) and festive bill. It ends the chain: no draw after the visit's.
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
    // the visit's jingle sounds too (no music file); its notes are `restaurant.rs`'s, and each of the four boxes clicks once
    assert_eq!(r.tones.iter().filter(|t| **t == Tone::Sound(1000)).count(), 4);
}

/// KOM-176 r1 SPEC 34 (`restaurant.md` R7): the bride's visit can end the game. The only player has 0.5 and BC 1, the festive bill
/// leaves him below 0, `Bankruptcy` finds nothing to sell, and the chain returns `Break(Stop::Game)`, not `Stop::Day`: eight boxes,
/// from the bride's to the farewell, then the one-player score table and its key (KOM-175), and no draw after the bankruptcy's.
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

/// Case 5 in the chain: with `wife_lost` 0 and `ransom_refused` 1, E33 draws its chance, which is below it, and then shows nothing; E34 draws.
#[test]
fn the_ransom_draws_even_when_refused_before() {
    let mut g = charging();
    let draws = [nevers(3), after_e8(), vec![fires(), never()]].concat();
    let (end, r) = run_keys(&mut g, &draws, &[]);
    assert_eq!(end, ControlFlow::Continue(()));
    assert!(r.views.is_empty());
}

/// The ransom's player: money 4484974/7, lent 6890640/3, BC 1; the ransom is 8f 40 a2 17 d6 3a with `U` of seed 14485FB7h
/// (`domain/tests/mafia.rs`).
fn ransom_game() -> GameState {
    let mut g = game();
    g.start.players[0].rating = int(1);
    g.start.players[0].money = int(4_484_974).div(int(7)).unwrap();
    g.accounts[0].lent_total = int(6_890_640).div(int(3)).unwrap();
    g
}

/// E6, then E10 to E32 with E13's chance (money is lent), then E33's chance and its ransom `U`.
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

/// Case 6 in the chain (M9): any key but `1` or `Y` refuses; both flags are set, the cash stays, and the chain ends.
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

/// M10: `1` pays: «Молодец!» / «Ты себя спас от больших неприятностей!», and the ransom leaves the cash (94 80 67 b8 95 16); the
/// chain ends.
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

/// A `RandomReal` of 0.0 (seed 0): `AmountEvent`'s amount is then exactly its A.
fn zero() -> Draw {
    Draw::Real(random_real_of(0))
}

/// The six draws before E16 on a day when E6 to E15 do not fire (E13 draws none with nothing lent).
fn up_to_e15() -> Vec<Draw> {
    vec![never(); 6]
}

/// The money 1.2 of E16's exchange rate (`U * 3.0 + 1.2` with U = 0).
fn one_point_two() -> Real48 {
    Real48::from_regs(0x9A81, 0x9999, 0x1999)
}

/// KOM-167 case 1 and KOM-194 SPEC 1: at BC 100, E15 fires (U = 0.002 < 0.004) and falls through, so E16 draws its chance; E16
/// fires (seed 1 < 0.001), draws `Roll(10)` (7) before `Random(30)` (3, a share of 13 %), then the rate's U (0.0) and the advert's
/// U (0.002 < 0.2). Boxes: the decree, «У Вас было таких купюр на сумму » 130 (1000 * 13 / 100), «Мы можем обменять лишь »
/// 130 / 1.2, «Газета » + `newspaper[7]` / `speculator_remark[1]` (paper > 5), and the advert. It ends the chain: no later draw.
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

/// E16 with paper 5 (`Roll(10)` value 4) shows `speculator_remark[0]`, and with the advert's U above 0.2 no advert follows.
#[test]
fn the_decree_of_paper_five_blames_the_speculators_without_an_advert() {
    let mut g = game();
    g.start.players[0].rating = int(100);
    let script = [up_to_e15(), vec![fires(), Draw::Random { n: 10, value: 4 }, Draw::Random { n: 30, value: 0 }, zero(), never()]].concat();
    let r = run(&mut g, &script, 4);
    assert_eq!(flat_ids(&r.views)[6..], ["str_05d0_1050", "ds_1870", "ds_1794"]);
    assert_eq!(r.tones, clicks(4));
}

/// KOM-167 case 2 in the chain: 1001 barrels and an oil price of 41; E17 fires, the factor is 2.12, the price rises to
/// `Round(86.92)` = 87 and is written to March's history entry; news 4 («Паника на бирже в городе ») takes `city[3]`. Then «Super
/// Channel» / «В результате чего нефть» + « подорожала в » + «2.12» + « раза!». It ends the chain.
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

/// E17's fall in the chain: « упала в цене в » and news 2 with no city.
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

/// KOM-167 case 3 (coordinator Q1): the title is always «Счет из » + `shop_genitive[shop]`, and « магазина» follows only when
/// `shop > 5` (05D0:321A-3236); the text names «жена» or «любовница» by `wife_lost`. At BC 100 U = 0.002 < 0.01 fires, and with
/// the amount's U at 0.0 the bill is money / 4000 = 0.25. It ends the chain.
#[test]
fn the_shop_bill_titles_by_the_shop_and_names_by_wife_lost() {
    for (roll, wife_lost, shop, suffix, relation) in [(5, false, "ds_1490", true, "ds_00e8"), (4, true, "ds_1478", false, "ds_00f2")] {
        let mut g = game();
        g.start.players[0].rating = int(100);
        g.events.mafia.wife_lost[0] = wife_lost;
        // With `wife_lost` the bride (M6) draws its chance before E9 (05D0:2089-20AA).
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

/// KOM-167 case 4 in the chain: E23 draws before it tests the car. With no car a hit (U = 0.002 < 0.005 at BC 100) shows nothing
/// and the chain goes on to the invitation, the parcel and the ransom (E24 draws none at `month_number` 0). With a car the fine is money / 10000 (U = 0.0),
/// «Полиция» / «За стоянку … штраф », and it ends the chain.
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

/// E24 in the chain: from `month_number` 4 the lottery draws; at BC 1 U = 0.002 < 0.01 wins 1000 (U = 0.0), «Банк Petrov & Co.» (uk «Банк Франко і Син», R68) /
/// «Вы выграли в лотерею », and it ends the chain.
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

/// E24 with BC 0 from `month_number` 4: `0.01 / BC` halts with DivZero (05D0:33D5) before the lottery's draw.
#[test]
fn the_lottery_with_zero_bc_halts_before_its_draw() {
    let mut g = game();
    g.calendar.month_number = 4;
    let (r, res) = try_run(&mut g, &[up_to_e15(), nevers(2), e20_e21(), nevers(2)].concat(), 0);
    assert_eq!(res, Err(GameError::Real48(Real48Error::DivZero)));
    assert!(r.views.is_empty());
}

// ---- KOM-168 (EV4): E18 to E21 after E17, E26 and E27 after E25 ----

/// Just below 0.05 (rtl_emu `RealCmp`: lt against 7c cd cc cc cc 4c).
fn below_5pc() -> Draw {
    Draw::Real(random_real_of(0x0CCC_CCCC))
}
fn roll(n: u16, k: u16) -> Draw {
    Draw::Random { n, value: k - 1 }
}

/// E18 in the chain: without a house E18 draws after E17; just below 0.05 it fires, `disease[Roll(6)]` = 3 («воспалением
/// легких»), `Roll(14) + 10` = 11 days in hospital, «Больница» / «Ночуя на улице вы заболели » + the disease. It ends the chain.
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

/// E19 in the chain: at 5 visits, just below 0.05, «Больница» / «Будучи намедни в ресторане вы отравились » + `dish[2]`; the
/// visits go to 6 and the stay is `Roll(7) + 10` = 17 days. It ends the chain.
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

/// KOM-168 case 1 in the chain: E20's `Roll(5)` (5) comes before its U; 21 visits are above 20, U = 0.005 - ε (seed 0147AE14h)
/// fires: «Доктор» / «Частые походы в ресторан обернулись алкоголизмом!», «НаркДиспансер» / «Ничего, полежите у нас месяцок,
/// поправитесь!», visits 0, `Roll(10) + 20` = 21 days. It ends the chain.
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

/// KOM-168 case 2 in the chain, winter: with no oil and a house, in January, E21 just below 0.05 is the cold illness: «Больница» /
/// «Ночуя в доме без отопления вы заболели » + `disease[6]`, `Roll(10) + 7` = 17 days. It ends the chain.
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

/// KOM-168 case 2 in the chain, July: «Секретарь» / «Не работает энергетическая установка!», then `Roll(4)`: 1 floods the house,
/// «Cчет за ремонт» / «Дом затопило, с Вас » + house 2000 / 4 (U = 0.0); 2 lets a burglar in, «Полиция» / «Отказала
/// сигнализация, у Вас украли » + money 1000 / 100. Two clicks; it ends the chain.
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

/// The draws before E26 when E18 to E25 do not fire and the player has oil: E6, E10 to E17, E20's `Roll(5)`, E22, E23 and E25.
fn to_e26() -> Vec<Draw> {
    [nevers(8), vec![roll(5, 1)], nevers(3)].concat()
}

/// KOM-168 case 3 in the chain (05D0:3564): 3 barrels of oil, 10 of them stolen. «Полиция: Вам продали ворованную нефть!» / «Мы
/// вынуждены ее изъять. Не хотите ли обратиться в суд [1-Да]»; only `1` opens a case (`Roll(5) + 5` = 8), while `Y` (a yes
/// elsewhere, E3) and `2` do not. The oil left, -7, is fined 7 * 41 = 287 (U = 0.0): «Полиция» / «Кстати, за торговлю ворованной
/// нефтью - штраф ». The arm falls through to E27 (no draw), E31, E32, E33 and E34.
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

/// Coordinator Q1 (option b): the path the game reaches. Day 1, E26 seizes the 10 stolen barrels (the barrels are now 0) and `1`
/// asks for the court (`Roll(5) + 5` = 6). E7 counts down; on day 6 E26 finds no stolen oil and opens the case («Суд» / «Мы
/// приняли дело на рассмотрение», `Roll(20) + 10` = 11). Another player's offer then sets `oil_offer_price` to 99. On day 16 E27
/// gives its verdict with value 0 * 99 = 0, so the costs are exactly 1.0 when lost and 10.0 when won, whatever U is (here 0.002);
/// a won case pays back `oil_deal_cost` 410. Every day ends at E31's, E32's, E33's and E34's U.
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

/// KOM-197 r1 SPEC 4: E27's money is `money - (U*part + k)` (05D0:3830-3845, 05D0:3891-38DA), with `part` = value/100 and
/// k = 1.0 when lost, value/20 and 10.0 when won, after a won case added `oil_deal_cost` (05D0:37B6). The value is set here
/// directly; in play it is always 0 (`spec/events.md` E27), where every grouping agrees. Bytes from rtl_emu:
/// - lost, barrels 108/15 at 272/15, money 14/15, U of seed BD57A945h: costs 81 75 e9 4c 9a 7b, money 81 fe 71 d5 22 84, where
///   `(money - U*part) - k` and `(money - k) - U*part` both give 81 fd …;
/// - won, barrels 84/15 at 213/15, money 62/15, deal 1901/15, U of seed FE1C7F16h: costs 84 e4 9c 8b 25 5f, money
///   87 20 48 0a d7 69, where those two groupings, `money + (deal - costs)` and `(money - costs) + deal` all give 87 1f ….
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

// ---- KOM-169 (EV5): E28 to E31 after E27, before E33 ----

/// The draws before E28 on a day when nothing fires and the player has no oil: E6, E10 to E17, E20's `Roll(5)`, E21, E22, E23
/// and E25 (E24 none at `month_number` 0, E26 and E27 none with no timer at 1).
fn up_to_e27() -> Vec<Draw> {
    [nevers(8), e20_e21(), nevers(3)].concat()
}

/// `FormatMoney(x, 0)`: no money word.
fn number(x: Real48) -> Param {
    Param::Money(format_money(x, false).unwrap())
}

/// E28 in the chain: oil 1000 (above 900.0), BC 1, seed 1 below 0.001, burnt `U * 500 + 10` with U = 0.0 is 10: «Пожарная часть»
/// / «На нефтехранилище пожар», «Сводка» / «Сгорело » 10 « баррл. нефти». Two clicks; it ends the chain, so E29 to E33 never draw.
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

/// E29 in the chain: land 300 at BC 1, seed 1 below 0.00004; `Random(150)` = 0, so 3 acres (land/100) are lost: «МетеоСлужба» /
/// «Крупное землетрясение!», «Сводка» / 3 « акр. земли непригодно для использования». Two clicks; it ends the chain.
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

/// E30 in the chain: land 700 at BC 1; E29 draws first and misses, then seed 1 is below 0.00002; `Random(350)` = 0, so 70 acres
/// (land/10) are lost: «Министерство Обороны» / «На Вашу землю …», «Сводка» / 70 « акр. …». Two clicks; it ends the chain.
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

/// The parcel's first box: «Почтальон» / «Вам посылочка, за доставку -» + `FormatMoney(10, 1)` (BC 1 * 10 with U = 0.0).
fn postman() -> View {
    message_box(Line::msg("str_05d0_14f8"), Line::with("str_05d0_1502", vec![money(int(10))]))
}

/// A one-player game at BC 1 with land price 500, set for the parcel.
fn parcel_game() -> GameState {
    let mut g = game();
    g.start.players[0].rating = int(1);
    g.start.market.land_price = int(500);
    g
}

/// E31's gift in the chain: seed 1 below 0.0005, the fee 10 (U = 0.0), seed 1 below 0.8, acres `U * (1000/500 * 0.5) + 40` with
/// U = 0.0 is 40: «Дедушка» / «Внучек, шлю тебе дарственную на » 40 « акр. земли.». Two clicks; it ends the chain, so E33 never draws.
/// The gift jumps past the bomb's `play_time_origin += 3` (05D0:3ECE to 05D0:4073), so the play time stays (review r1 SPEC 27).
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

/// The bomb's boxes after the postman's: «Берегитесь», «Саперы», the insurer, and the doctor when wounded.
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

/// The bomb's draws: the parcel (seed 1), the fee (U = 0.0), U not below 0.8 (the bomb), then the wound's U, and `Roll(12)` = 5
/// when it is below 0.1.
fn bomb_draws(wounded: bool) -> Vec<Draw> {
    let wound = if wounded { vec![fires(), Draw::Random { n: 12, value: 4 }] } else { vec![never()] };
    [up_to_e27(), vec![fires(), zero(), never()], wound].concat()
}

/// KOM-169 case 2 on both paths: the bomb zeroes the car and the house (value and count) and leaves both insurance bytes;
/// `play_time_origin` gains 5, 3 of them at 05D0:4060 and 1 for each `WaitSeconds(1)` (`events.md` OQ1), wounded or not;
/// the hospital days are `Roll(12) + 12` = 17 only when wounded. Every box clicks; with sound off the two ungated `NoSound`
/// calls after the waits (05D0:3F79, 05D0:4008) are the only other speaker calls. It ends the chain.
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

/// Runs the chain with `sound_on` on a `ScriptedClock` from 12:00, one Enter per box, and returns each speaker call with its
/// millisecond.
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

/// KOM-169 case 3 and KOM-159 r2 SPEC 4: with `sound_on`, after «Берегитесь»'s click, ten ticks of 100 then 200 Hz (2 ms each,
/// 200 ms apart, 05D0:3EED-3F3D, gated at 05D0:3EE3), the siren `4040 - 20i` Hz for i = 1..200, 5 ms each, whose last 40 Hz
/// sounds through `WaitSeconds(1)` until the `NoSound` (05D0:3F3F-3F79); after «Саперы»'s click the explosion sweep `40i` Hz with
/// `Delay(i)` for i = 1..100 (05D0:3FD3-3FFE, gated at 05D0:3FCC), held through `WaitSeconds(1)` until the `NoSound`
/// (05D0:4000-4008); then the insurer's click. Every call is checked with its millisecond.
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
    click(&mut tone, &mut t); // the postman
    click(&mut tone, &mut t); // «Берегитесь»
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
    click(&mut tone, &mut t); // «Саперы»
    for i in 1..=100u16 {
        tone(&mut t, Tone::Sound(40 * i), u32::from(i));
    }
    t += 1000;
    tone(&mut t, Tone::NoSound, 0);
    click(&mut tone, &mut t); // the insurer
    assert_eq!(calls.len(), want.len());
    assert_eq!(calls, want);
}

/// KOM-169 case 3 with the sound off: no tick, siren or sweep, and the waits still pass: the clicks and the two ungated `NoSound`
/// calls, each `NoSound` 1000 ms after the click before it ends.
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

/// E31 does not fire at seed 0020C49Ch (not below 0.0005): its one draw, then E32's, E33's and E34's.
#[test]
fn no_parcel_at_u_not_below_0_0005() {
    let mut g = parcel_game();
    let r = run(&mut g, &[up_to_e27(), vec![Draw::Real(random_real_of(0x0020_C49C)), never(), never(), never()]].concat(), 0);
    assert!(r.views.is_empty());
}

// ---- KOM-172 (RC1): E34's racetrack branch, the field, the choice keys and leaving ----

/// The quiet day of `a_quiet_day_draws_eighteen_rolls_and_counts_down`, with cash 1000 and the play time at 100.
fn quiet_day() -> GameState {
    let mut g = game();
    g.calendar.month_number = 15;
    g.start.players[0].rating = int(1);
    g.calendar.play_time_origin = 100;
    g
}

/// E4 to E33 on the quiet day: no box, seventeen draws.
fn through_e33() -> Vec<Draw> {
    [nevers(8), e20_e21(), nevers(7)].concat()
}

/// E34's U: seed 0083126Eh is the last below 0.0019999999999988916, 0083126Fh the first above it (rtl_emu `cmp`, 1462:09B4).
fn racetrack_opens() -> Draw {
    Draw::Real(random_real_of(0x0083_126E))
}

/// The field at U = DEADBEEFh / 2^32 = 0.869855… for every lane: horses 3, 7 (after a redraw of 3), 1 and 12.
fn field_draws() -> Vec<Draw> {
    let u = Draw::Real(random_real_of(0xDEAD_BEEF));
    let r = |value| Draw::Random { n: 12, value };
    vec![u, r(2), u, r(2), r(6), u, r(0), u, r(11)]
}

/// The field as `Str(odds:1:1)` shows it: 3 * 0.8699 + 1 = 3.6, 4 * … + 1 = 4.5, 5.3 and 6.2.
fn field_view() -> View {
    let lane = |name: &'static str, odds: &str| RaceLane { horse: MessageId(name), odds: odds.into() };
    View::Racetrack { lanes: vec![lane("ds_0296", "3.6"), lane("ds_02c6", "4.5"), lane("ds_027e", "5.3"), lane("ds_0302", "6.2")] }
}

/// Runs the racetrack day with `keys`, with the sound on and off: the chain ends, nothing is charged, the play time stays, and no
/// tone sounds either way (no `Sound` and no box from 0DB6:225B to the bet prompt at 0DB6:2510).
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

/// KOM-172 case 1: E34's U is drawn on a day the chain reaches it; at 0083126Fh, just above 0.002, nothing opens and the day
/// ends after it with no view.
#[test]
fn just_above_0_002_the_racetrack_stays_closed() {
    let mut g = quiet_day();
    let (end, r) = run_keys(&mut g, &[through_e33(), vec![Draw::Real(random_real_of(0x0083_126F))]].concat(), &[]);
    assert_eq!(end, ControlFlow::Continue(()));
    assert!(r.views.is_empty());
}

/// KOM-172 cases 1, 4 and 5 (app side): just below 0.002 the field shows, and Esc leaves at no cost (set 0DB6:2143).
#[test]
fn esc_leaves_the_racetrack_at_no_cost() {
    assert_eq!(racetrack_day(&[Key::Esc]), vec![field_view()]);
}

/// KOM-172 case 4: `0` leaves as Esc does.
#[test]
fn zero_leaves_the_racetrack_at_no_cost() {
    assert_eq!(racetrack_day(&[Key::Char('0')]), vec![field_view()]);
}

/// KOM-172 case 3: keys outside Esc and `0` to `4` are read and ignored (set 0DB6:2123). F10 is not `0` here, and ⌫ is not Del:
/// the screen reads no F-key as a command (R36).
#[test]
fn other_keys_are_ignored_at_the_racetrack() {
    let ignored = [Key::F(1), Key::F(10), Key::Enter, Key::Char('5'), Key::Char('9'), Key::Char('Y'), Key::Char('Д'), Key::Home, Key::Del, Key::Backspace, Key::Other(0xC8), Key::Other(0x01)];
    let keys = [ignored.as_slice(), &[Key::Esc]].concat();
    assert_eq!(racetrack_day(&keys), vec![field_view()]);
}

/// KOM-177 (PR-177 round 1 QUAL 4): E34 hands the racetrack the *current* player's cash. Player 2 is current with 500, player 1
/// has 1000; player 2 bets 100 on lane 2, which stops, and loses: only player 2's cash drops, to 400. `play_time_origin` gains
/// the 2 of `WaitSeconds(2)` (this clock does not move with the race's delays).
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

// ---- KOM-173 (CS1): E34's casino branch ----

/// E34's racetrack U just above 0.002 (0083126Fh), so the casino's test follows.
fn racetrack_shut() -> Draw {
    Draw::Real(random_real_of(0x0083_126F))
}

/// The leaving box «Крупье» / «Вы уже уходите? [1 - Да]» (C13).
fn croupier() -> View {
    message_box(Line::msg("str_0db6_348c"), Line::msg("str_0db6_3493"))
}

/// KOM-173 case 2 (chain side): Monday to Friday, E34 draws the racetrack's U and nothing more, and the day ends with no view.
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

/// E34 on Saturday and Sunday with the casino's U above 0.05 / BC: one more draw, no view, and the day ends.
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

/// E34 on Saturday, U = 0: the casino opens (05D0:4E52), draws its tries, and Esc then `1` leaves; the chain ends (05D0:4E57).
/// With the sound on and off the only tone is the leaving box's click; cash and play time stay.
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

/// E34 divides 0.05 by the current player's BC (DS:44D4 + 6p, 05D0:4E11-4E3B). Player 2 is current with BC 3.0, player 1 has BC
/// 1.0: at 04444445h, above 0.05 / 3 (rtl_emu) but below 0.05, the casino stays shut; at 04444444h it opens.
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

// ---- KOM-257: a state the original changes after a box still holds its old value while that box waits for its key ----

/// Runs the chain with `keys` Enters and `draws`; it must stop at the key read of the box `want`, every draw made.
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

/// E9 and E10: `house_insured := 0` after the insurer's box (05D0:21ED, 05D0:2378).
#[test]
fn the_house_policy_is_cleared_after_the_insurers_box() {
    let mut g = game();
    g.start.market.house_insured = true;
    up_to_box(&mut g, &[fires()], 1, insurer(70, "str_05d0_0e1a"));
    assert!(g.start.market.house_insured, "E9");
    let mut g = game();
    g.start.market.house_insured = true;
    up_to_box(&mut g, &[never(), fires()], 1, insurer(60, "str_05d0_0e47"));
    assert!(g.start.market.house_insured, "E10");
}

/// E13: the refund is paid and the lending cleared after «Мы сможем вернуть лишь …» (05D0:2800-28C2).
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

/// E13: the refund is computed after «Обанкротился банк Ivanov & Co.» (05D0:26E6), so under that box `lent_total` is still
/// the amount lent, and U1 and U2 are not drawn yet (the strict fake fails on an unused draw; KOM-186, the bank-failure recording's
/// dump 119 holds 10000).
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

/// E14 and E15: the car and the house go after their boxes (05D0:291B, 05D0:2986). A missed E14 takes nothing: at E15's box the
/// car is still there (KOM-257 r1 QUAL 7).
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

/// E16: `money -= lost` after «У Вас было …» (05D0:2A85), `money += back` after «Мы можем обменять лишь …» (05D0:2B4F).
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

/// E17: the history entry is written after the second box (05D0:2DFC); the price before the first.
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

/// E18 to E21: `hospital_days_left` is set after the last box (05D0:2E94, 2F17, 2F99, 3053).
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

/// E26: the fine's box, then `oil := 0`, `stolen_oil_flag := 0` and the timer (05D0:363E-3693); with no stolen oil, «Мы приняли
/// дело на рассмотрение», then the timers (05D0:36AE-36D2), whose `Roll(20)` is drawn after the box.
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

/// E27: the costs leave the money after «Судебные издержки составили …» (05D0:3891).
#[test]
fn the_court_costs_are_paid_after_their_box() {
    let mut g = game();
    g.events.court_timer[0] = 1;
    g.events.court_case_pending[0] = true;
    let want = message_box(Line::msg("str_05d0_1382"), Line::with("str_05d0_13f8", vec![money(int(1))]));
    up_to_box(&mut g, &[up_to_e27(), vec![Draw::Real(random_real_of(0x1999_9999)), u_002()]].concat(), 1, want);
    assert_eq!(g.start.players[0].money, int(1000));
}

/// E28, E29, E30 and E31's gift: oil and land change after the report's box (05D0:39F0, 3B65, 3CDA, 3E81).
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

/// E31: the wound's days after the doctor's box (05D0:405C).
#[test]
fn the_wound_sends_to_hospital_after_the_doctors_box() {
    let mut g = parcel_game();
    up_to_box(&mut g, &bomb_draws(true), 4, message_box(Line::msg("str_05d0_1112"), Line::msg("str_05d0_15dd")));
    assert_eq!(g.calendar.hospital_days_left[0], 0);
}

/// M2: `mafia_extorting` and the share are set after the first box (05D0:1BB1-1BCC); M5 clears after its second (05D0:2028-2084).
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

/// M10: the ransom leaves the cash after «Молодец!» (05D0:4DAE).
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
