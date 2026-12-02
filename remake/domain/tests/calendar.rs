//! `spec/turn-calendar.md`: `NextPlayer` (rule 18, 0DB6:148B), as UC4's rule 12 calls it, and UC6's tick rules 2 to 7 and 21.
//! Expected Real48 bytes come from the original routines run by `remake/domain/tests/gen/rtl_emu.py`'s interpreter (PR-106).
mod support;
use domain::bank::Accounts;
use domain::calendar::{
    close_year, elapsed_play_seconds, finish_month, first_of_january, start_year, year_step, holiday_greeting, hospital_bill, leave_game, month_ends, next_player, toggle_speed, Calendar,
    Date, NextTurn, Turns,
};
use domain::market::Market;
use domain::start::{PriceHistory, Rates, StartState};
use support::{random_real_of, Draw, ScriptedRolls};
use domain::real48::Real48;
use domain::start::{Player, MAX_PLAYERS};

fn players() -> [Player; MAX_PLAYERS] {
    let mut p = [Player::default(); MAX_PLAYERS];
    for (i, pl) in p.iter_mut().enumerate() {
        pl.money = Real48::from_i32(100 * (i as i32 + 1));
    }
    p
}

fn turns(count: u8, current: u8, out: &[u8]) -> Turns {
    let mut t = Turns { player_count: count, current, out: [false; MAX_PLAYERS], quit_flag: true, round_wrapped: false, money_snapshot: Real48::ZERO };
    out.iter().for_each(|&p| t.out[usize::from(p) - 1] = true);
    t
}

/// 18.2-18.5: the next player still in, skipping those out, wrapping to 1; `quit_flag` cleared; the money snapshot.
#[test]
fn skips_players_out_and_wraps() {
    let mut t = turns(3, 2, &[3]);
    assert_eq!(next_player(&mut t, &players()), NextTurn::Moved { announce: true });
    assert_eq!((t.current, t.round_wrapped, t.quit_flag), (1, true, false));
    assert_eq!(t.money_snapshot, Real48::from_i32(100));
    let mut t = turns(3, 1, &[2]);
    next_player(&mut t, &players());
    assert_eq!((t.current, t.round_wrapped), (3, false));
    assert_eq!(t.money_snapshot, Real48::from_i32(300));
}

/// 18.3, 18.4: one player left is a wrap to himself, and there is no turn box with one player.
#[test]
fn one_player_wraps_to_himself_without_a_box() {
    let mut t = turns(1, 1, &[]);
    assert_eq!(next_player(&mut t, &players()), NextTurn::Moved { announce: false });
    assert_eq!((t.current, t.round_wrapped), (1, true));
}

/// 18.1: every player out ends the game when `quit_flag` is 0, and changes nothing when it is set.
#[test]
fn all_out_ends_the_game_unless_quitting() {
    let mut t = turns(2, 2, &[1, 2]);
    t.quit_flag = false;
    assert_eq!(next_player(&mut t, &players()), NextTurn::GameOver);
    let mut t = turns(2, 2, &[1, 2]);
    let before = t;
    assert_eq!(next_player(&mut t, &players()), NextTurn::Unchanged);
    assert_eq!(t, before);
}

fn bytes(hex: &str) -> [u8; 6] {
    let v: Vec<u8> = (0..6).map(|k| u8::from_str_radix(&hex[2 * k..2 * k + 2], 16).unwrap()).collect();
    v.try_into().unwrap()
}

/// KOM-106 case 1 (rule 2): a day passes only on a second that divides by the divisor and differs from the last counted one.
#[test]
fn a_day_passes_only_on_an_even_second_unlike_the_last() {
    let mut c = Calendar::at_start();
    c.last_tick_second = 4;
    assert!(c.day_due(6, 2));
    assert!(!c.day_due(7, 2), "odd second");
    assert!(!c.day_due(4, 2), "the last counted second");
    assert!(c.day_due(7, 1), "divisor 1: every new second");
    assert!(c.day_due(0, 2), "second 0 after 4");
}

/// KOM-106 case 3 (rule 2): seconds that passed uncounted are not made up; each counted second is one day.
#[test]
fn no_catch_up() {
    let mut c = Calendar::at_start();
    c.date = Date { day_of_month: 10, month: 3, year: 2000 };
    c.next_day(10);
    assert!(c.day_due(16, 2));
    c.next_day(16);
    assert_eq!((c.date.day_of_month, c.last_tick_second), (12, 16));
}

/// KOM-106 case 4 (rule 4.2): the day and the weekday go up, and weekday 8 becomes 1; the month does not reset the weekday.
#[test]
fn weekday_8_becomes_1() {
    let mut c = Calendar::at_start();
    c.weekday = 7;
    c.next_day(2);
    assert_eq!((c.weekday, c.date.day_of_month, c.last_tick_second), (1, 32, 2));
    c.next_day(4);
    assert_eq!(c.weekday, 2);
}

/// The start values of the image (§ State): Friday 31 December 1999, `month_number` 0.
#[test]
fn calendar_starts_on_friday_31_december_1999() {
    let c = Calendar::at_start();
    assert_eq!((c.date, c.weekday, c.year_number, c.month_number), (Date { day_of_month: 31, month: 12, year: 1999 }, 5, 0, 0));
}

/// KOM-106 case 2 (rule 3): Home toggles 2 and 1.
#[test]
fn home_toggles_2_and_1() {
    assert_eq!(toggle_speed(2), 1);
    assert_eq!(toggle_speed(1), 2);
}

/// Rule 7 and fault 3: the month ends on the first day past 28/29, 30 or 31 days; the leap rule is `year mod 4` only.
#[test]
fn month_ends_past_its_length() {
    let ends = |d, m, y| month_ends(&Date { day_of_month: d, month: m, year: y });
    assert!(ends(29, 2, 2001) && !ends(30, 2, 2001));
    assert!(ends(30, 2, 2004) && !ends(29, 2, 2004));
    assert!(ends(30, 2, 2100), "fault 3: 2100 counts as a leap year");
    for m in [4, 6, 9, 11] {
        assert!(ends(31, m, 2000) && !ends(32, m, 2000) && !ends(30, m, 2000));
    }
    for m in [1, 3, 5, 7, 8, 10, 12] {
        assert!(ends(32, m, 2000) && !ends(31, m, 2000));
    }
}

/// Rule 5: `A = lent_total/100000 + money/1000`, `amount = RandomReal * (20*A) + A`, money less the amount. With these
/// values the other grouping, `(RandomReal*20)*A + A`, gives 89 38 68 63 2e 4b, so the test pins the listing's (05D0:0029-005F).
#[test]
fn hospital_bill_charges_the_listing_amount() {
    let rr = Real48::from_bytes(bytes("7f004c1d8e55")); // RandomReal of seed 6AC70EA6h
    let mut money = Real48::from_i32(43375);
    let mut r = ScriptedRolls::new(&[Draw::Real(rr)]);
    let amount = hospital_bill(Real48::from_i32(12345), &mut money, &mut r).unwrap();
    assert_eq!(amount.to_bytes(), bytes("893968632e4b"));
    assert_eq!(money.to_bytes(), bytes("903039a3d827"));
}

/// Rule 5: an amount of 0.0 becomes 1.0 (05D0:006F-0093).
#[test]
fn hospital_bill_of_nothing_costs_one() {
    let mut money = Real48::ZERO;
    let mut r = ScriptedRolls::new(&[Draw::Real(Real48::from_bytes(bytes("800080562c1d")))]);
    let amount = hospital_bill(Real48::ZERO, &mut money, &mut r).unwrap();
    assert_eq!((amount.to_bytes(), money.to_bytes()), (bytes("810000000000"), bytes("810000000080")));
}

/// Rule 21: `now - play_time_origin`, plus 86400 across midnight.
#[test]
fn elapsed_play_seconds_wraps_at_midnight() {
    assert_eq!(elapsed_play_seconds(43800, 43200), 600);
    assert_eq!(elapsed_play_seconds(100, 86300), 200);
    assert_eq!(elapsed_play_seconds(5, 5), 0);
}

/// KOM-127 F2: `NextPlayer` from player N (as setup leaves it) wraps to 1 and sets `round_wrapped`; the year step is UC7's.
#[test]
fn next_player_from_n_wraps_to_1() {
    let mut t = Turns::at_start(2);
    t.round_wrapped = false;
    assert_eq!(next_player(&mut t, &players()), NextTurn::Moved { announce: true });
    assert_eq!((t.current, t.round_wrapped), (1, true));
}

// ---- UC7: the month end (rules 15 to 17) ----

/// Rule 15: day 1 of the next month, and `month_number` from the `year_number` the month end started with; 13 is left for the
/// year end (0000:0933-0950).
#[test]
fn the_next_month_starts_on_the_1st() {
    let mut c = Calendar::at_start();
    c.date = Date { day_of_month: 31, month: 3, year: 2001 };
    c.year_number = 2;
    c.start_next_month();
    assert_eq!((c.date, c.month_number), (Date { day_of_month: 1, month: 4, year: 2001 }, 28));
    let mut c = Calendar::at_start(); // 32 December 1999, the first month end
    c.date.day_of_month = 32;
    c.start_next_month();
    assert_eq!((c.date.day_of_month, c.date.month, c.month_number), (1, 13, 13));
}

/// Rule 16.2 (`high-scores.md` rule 9): the play time since the origin is added, across midnight too (rule 21). When a host
/// clock steps back an hour (DST, KOM-130) the elapsed time is 3600 s short or wraps: an origin at 02:30 and a reading at the
/// second 02:10 give 85200 s, as rule 21 computes it.
#[test]
fn the_year_adds_its_play_time() {
    let mut c = Calendar::at_start();
    c.play_seconds = [800, 1400, 0, 0, 0];
    c.play_time_origin = 43200;
    c.add_year_play_time(1, 43800);
    assert_eq!(c.play_seconds, [800, 2000, 0, 0, 0]);
    c.play_time_origin = 86300;
    c.add_year_play_time(0, 100);
    assert_eq!(c.play_seconds[0], 1000);
    c.play_time_origin = 9000;
    c.add_year_play_time(2, 7800);
    assert_eq!(c.play_seconds[2], 85200);
}

fn one_player() -> [Player; MAX_PLAYERS] {
    players()
}

/// Rules 16.3 to 16.7 and KOM-127 F2: from setup (current player N = 2, `round_wrapped` 1) the first year end passes the turn to
/// player 1, steps 1999 to 2000, clears the wrap, and makes `year_number` 1; the origin is the time of the year end.
#[test]
fn the_first_year_end_wraps_to_player_1_and_2000() {
    let (mut c, mut t) = (Calendar::at_start(), Turns::at_start(2));
    c.date = Date { day_of_month: 1, month: 13, year: 1999 };
    assert_eq!(close_year(&mut c, &mut t, &players(), 43203), NextTurn::Moved { announce: true });
    // the turn box is read here, inside `NextPlayer` (0DB6:1577), before the year step (0000:0AF1): ST10's dump 14
    assert_eq!((t.current, t.round_wrapped, c.date.year, c.year_number), (1, true, 1999, 0));
    start_year(&mut c, &mut t);
    assert_eq!((t.current, t.round_wrapped, c.date, c.year_number, c.play_time_origin), (1, false, Date { day_of_month: 1, month: 1, year: 2000 }, 1, 43203));
}

/// Rule 16.6: no wrap, no year step; `year_number` is still recomputed from the year (16.7).
#[test]
fn a_year_end_without_a_wrap_keeps_the_year() {
    let (mut c, mut t) = (Calendar::at_start(), turns(2, 1, &[]));
    c.date = Date { day_of_month: 1, month: 13, year: 2003 };
    c.year_number = 9;
    close_year(&mut c, &mut t, &players(), 0);
    start_year(&mut c, &mut t);
    assert_eq!((t.current, c.date.year, c.year_number), (2, 2003, 4));
}

/// Rule 16.7: `year_number` is the low byte of `year - 1999` (0000:0B04-0B07).
#[test]
fn year_number_is_a_byte() {
    let (mut c, mut t) = (Calendar::at_start(), turns(1, 1, &[]));
    c.date = Date { day_of_month: 1, month: 13, year: 2254 };
    close_year(&mut c, &mut t, &one_player(), 0);
    start_year(&mut c, &mut t);
    assert_eq!((c.date.year, c.year_number), (2255, 0));
}

/// Rules 16.4 and 16.5 (KOM-171): a year end clears `party_pending` and sets `anniversary_on` from the year before its step,
/// when it is above 2000 and a multiple of 5 (0000:0AD1-0AEE); 2000 itself is not a jubilee year.
#[test]
fn a_year_end_clears_the_party_and_sets_the_jubilee_from_the_old_year() {
    for (year, wrapped, jubilee) in [(2005, true, true), (2005, false, true), (2004, true, false), (2000, false, false), (2010, false, true)] {
        let (mut c, mut t) = (Calendar::at_start(), turns(2, 1, &[]));
        t.round_wrapped = wrapped;
        c.date = Date { day_of_month: 1, month: 13, year };
        c.party_pending = true;
        c.anniversary_on = !jubilee;
        close_year(&mut c, &mut t, &players(), 0);
        start_year(&mut c, &mut t);
    start_year(&mut c, &mut t);
        assert_eq!((c.party_pending, c.anniversary_on), (false, jubilee), "{year}");
    }
}

/// Rule 18.1 inside 16.4: `NextPlayer` halts, so the year, the wrap and `year_number` stay.
#[test]
fn a_halt_in_next_player_ends_the_year_end_there() {
    let (mut c, mut t) = (Calendar::at_start(), turns(1, 1, &[1]));
    t.quit_flag = false;
    t.round_wrapped = true;
    c.date = Date { day_of_month: 1, month: 13, year: 2003 };
    c.year_number = 4;
    assert_eq!(close_year(&mut c, &mut t, &one_player(), 0), NextTurn::GameOver);
    assert_eq!((c.date.year, t.round_wrapped, c.year_number), (2003, true, 4));
}

/// `spec/turn-calendar.md` rule 19 and `bankruptcy.md` rule 12: the player leaving is marked out, the turn moves, and his successor
/// starts on 1 January, one year on when the new index is below the old one.
#[test]
fn a_player_leaving_passes_the_turn_on_1_january() {
    let (mut t, mut d) = (turns(2, 2, &[]), Date { day_of_month: 9, month: 3, year: 2000 });
    assert_eq!(leave_game(&mut t, &players()), NextTurn::Moved { announce: true });
    first_of_january(&mut d);
    year_step(&mut d, &t, 2);
    assert_eq!((t.out, t.current, d), ([false, true, false, false, false], 1, Date { day_of_month: 1, month: 1, year: 2001 }));
    let (mut t, mut d) = (turns(2, 1, &[]), Date { day_of_month: 9, month: 3, year: 2000 });
    leave_game(&mut t, &players());
    first_of_january(&mut d);
    year_step(&mut d, &t, 1);
    assert_eq!((t.out, t.current, d), ([true, false, false, false, false], 2, Date { day_of_month: 1, month: 1, year: 2000 }));
}

/// Rule 19 with the last player in: `NextPlayer` sees `quit_flag` set and changes nothing (0DB6:14DE-14E5); the date was reset
/// before it (0000:5C8B-5C91), and the index did not move, so the year stays.
#[test]
fn the_last_player_quitting_leaves_the_turn_and_the_year() {
    let (mut t, mut d) = (turns(2, 2, &[1]), Date { day_of_month: 9, month: 3, year: 2000 });
    first_of_january(&mut d);
    assert_eq!(leave_game(&mut t, &players()), NextTurn::Unchanged);
    year_step(&mut d, &t, 2);
    assert_eq!((t.out, t.current, t.quit_flag, d), ([true, true, false, false, false], 2, true, Date { day_of_month: 1, month: 1, year: 2000 }));
}

/// Rule 18.1 for the last player in going bankrupt: `NextPlayer` halts (0DB6:1500), so nothing after it runs.
#[test]
fn a_halt_in_next_player_leaves_the_date() {
    let (mut t, mut d) = (turns(2, 2, &[1]), Date { day_of_month: 9, month: 3, year: 2000 });
    t.quit_flag = false;
    assert_eq!(leave_game(&mut t, &players()), NextTurn::GameOver);
    assert_eq!((t.out[1], d), (true, Date { day_of_month: 9, month: 3, year: 2000 }));
}

fn real(seed: u32) -> Draw {
    Draw::Real(random_real_of(seed))
}

/// The checklist S1 player after the first tick in January 2000, with the land and oil walk staying in range.
fn start_state() -> StartState {
    let mut players = [Player::default(); MAX_PLAYERS];
    players[0] = Player { money: Real48::from_i32(43375), rating: Real48::from_bytes(bytes("842e60a58b72")), car: 5, house_rooms: 1, ..Player::default() };
    let zero = Real48::ZERO;
    StartState {
        player_count: 1,
        players,
        rates: Rates { house_fee: zero, land_fee: zero, income_tax: zero, credit_percent: 8, lent_percent: 16, car_insurance_percent: 50, house_insurance_percent: 50 },
        market: Market { land_price: Real48::from_i32(230), oil_price: Real48::from_i32(16), ..Market::default() },
        history: PriceHistory { land: [zero; 12], oil: [zero; 12] },
        oil_usage: zero,
        game_speed_divisor: 2,
    }
}

/// The four rate draws of rule 14 (seed 12345678h draws 77 to 80; lent 7, credit 9).
fn rate_draws() -> Vec<Draw> {
    [0x3361_5B7D, 0xF7FB_3D72, 0xDF26_FB3B, 0x2725_5428].map(real).to_vec()
}

/// KOM-107 case 2 and S3.3: four `RandomReal` for the rates, then the 0.7 roll and the 0.75 roll, drawn even when neither fires.
/// B3333334h is just above 0.6999999999998181 and C0000000h is 0.75 itself, so neither update runs. Interest runs first.
#[test]
fn rule_17_draws_rates_then_both_rolls() {
    let (mut s, mut a) = (start_state(), Accounts::default());
    a.credit_balance[0] = Real48::from_i32(12344);
    a.credit_rate[0] = 9;
    let mut r = ScriptedRolls::new(&[rate_draws(), vec![real(0xB333_3334), real(0xC000_0000)]].concat());
    finish_month(&mut s, &mut a, 0, 1, &mut r).unwrap();
    assert_eq!((s.rates.lent_percent, s.rates.credit_percent, s.market.catalogue_size), (7, 9, 0));
    assert_eq!(a.credit_total.to_bytes(), bytes("8e3e0ad73b52"));
    assert_eq!((s.history.land[0], s.history.oil[0]), (Real48::from_i32(230), Real48::from_i32(16)));
}

/// Rule 17 (`market.md` 11, 15): B3333333h is just below 0.6999999999998181, so `UpdateCarHouseMarket` runs (catalogue size 7:
/// 28 `RandomReal`); then below 0.75 `UpdateMarketPrices` runs (`Random(20)`, `Random(200)`, `Random(2)`, `Random(20)` in month
/// 1). The month's history entries take the new prices (`exchange.md` 23), at month 3 here.
#[test]
fn rule_17_runs_both_updates_when_the_rolls_fire() {
    let (mut s, mut a) = (start_state(), Accounts::default());
    let half = real(0x8000_0000);
    let market = vec![Draw::Random { n: 60, value: 10 }, Draw::Random { n: 200, value: 50 }, Draw::Random { n: 6, value: 5 }, Draw::Random { n: 20, value: 1 }];
    let script = [rate_draws(), vec![real(0xB333_3333)], vec![half; 28], vec![real(0xBFFF_FFFF)], market].concat();
    let mut r = ScriptedRolls::new(&script);
    s.rates.lent_percent = 0;
    finish_month(&mut s, &mut a, 0, 3, &mut r).unwrap();
    assert_eq!(s.market.catalogue_size, 7);
    assert_eq!((s.market.land_price, s.market.oil_price), (Real48::from_i32(270), Real48::from_i32(20)));
    assert_eq!((s.history.land[2], s.history.oil[2], s.history.land[0]), (Real48::from_i32(270), Real48::from_i32(20), Real48::ZERO));
}

/// Rule 17 and `bank.md` 14: a lent offer above 40 draws `RandomRange1(9)` between the rates and the 0.7 roll.
#[test]
fn rule_17_draws_the_lent_cap_before_the_rolls() {
    let (mut s, mut a) = (start_state(), Accounts::default());
    s.players[0].rating = Real48::from_i32(400);
    let half = real(0x8000_0000);
    let mut r = ScriptedRolls::new(&[half, half, half, half, Draw::Random { n: 9, value: 0 }, real(0xFFFF_FFFF), real(0xFFFF_FFFF)]);
    finish_month(&mut s, &mut a, 0, 1, &mut r).unwrap();
    assert_eq!(s.rates.lent_percent, 31);
}

/// Rule 10 (UC8): `HolidayGreeting` (0000:0052) knows 1 January, 7 January and 8 March, in any year, and nothing else.
#[test]
fn holidays_are_new_year_christmas_and_womens_day() {
    let on = |day_of_month, month| holiday_greeting(&Date { day_of_month, month, year: 2001 });
    assert_eq!([on(1, 1), on(7, 1), on(8, 3)], [Some(1), Some(2), Some(3)]);
    for (day, month) in [(2, 1), (6, 1), (8, 1), (7, 3), (9, 3), (1, 3), (8, 2), (1, 12), (25, 12)] {
        assert_eq!(on(day, month), None, "{day}.{month}");
    }
}
