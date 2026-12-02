//! KOM-103: `InitRandomGameData` (`spec/turn-calendar.md` § Game start; taxes 12, bank 16 and 20, market 20 and 21, exchange 24).
//! Expected values are worked out by hand from the rules. With every market `RandomReal` at 0.0 the car price is `7000 * k`.
mod support;
use domain::real48::Real48;
use domain::start::{init_random_game_data, StartError};
use support::{Draw, ScriptedRolls};

fn rnd(n: u16, value: u16) -> Draw {
    Draw::Random { n, value }
}
const ZERO: Draw = Draw::Real(Real48::ZERO);
fn real(ax: u16, dx: u16) -> Draw {
    Draw::Real(Real48::from_regs(ax, 0, dx))
}
fn num(r: Real48) -> i32 {
    r.round().unwrap()
}
fn near(r: Real48, want: f64) {
    assert!((r.to_f64() - want).abs() < 1e-3, "{} is not near {want}", r.to_f64());
}

/// Draws 2 to 5, then the N rating draws (6), then 7 and 8 to 36. `bc` are the rating draws.
fn head(bc: &[Draw]) -> Vec<Draw> {
    let mut v = vec![rnd(15, 3), rnd(7, 2), rnd(200, 44), rnd(20, 5)];
    v.extend_from_slice(bc);
    v.push(real(0x80, 0)); // 7: 0.5
    for i in 1..=12u16 {
        v.push(rnd(200, 10 * i)); // land_price_history[i]
        v.push(rnd(20, i)); // oil_price_history[i]
    }
    v.extend([rnd(3, 1), rnd(10, 4), rnd(10, 6), rnd(50, 7), rnd(50, 9)]); // 32-36
    v
}

/// One player's draws 37 to 76: `walk` is the five draws of `UpdateMarketPrices`, or four when the land reset does not fire.
fn player(land: u16, oil: u16, extra: u16, car: u16, rooms: u16, walk: &[Draw], month: u16, day: u16) -> Vec<Draw> {
    let mut v = vec![rnd(50, land), rnd(150, oil), rnd(20000, extra), rnd(7, car), rnd(7, rooms)];
    v.extend([ZERO; 28]); // 7 catalogue rows
    v.extend_from_slice(walk);
    v.push(rnd(12, month));
    v.push(rnd(if month + 1 == 2 { 28 } else { 30 }, day));
    v
}
/// land 244 + 0 - 200 = 44 < 150, reset to 200 + 17; oil 25 - 5 + 10 = 30.
fn walk_with_reset() -> Vec<Draw> {
    vec![rnd(240, 200), rnd(200, 0), rnd(200, 17), rnd(24, 10), rnd(20, 5)]
}
fn one_player_script() -> Vec<Draw> {
    let mut v = head(&[ZERO]);
    v.extend(player(34, 27, 2879, 2, 4, &walk_with_reset(), 6, 14));
    v
}

// KOM-103 case 1: 75 scripted values give each state field.
#[test]
fn seventy_five_values_give_each_field() {
    let script = one_player_script();
    assert_eq!(script.len(), 75);
    let s = init_random_game_data(1, &mut ScriptedRolls::new(&script)).unwrap();
    assert_eq!(s.player_count, 1);
    assert_eq!((num(s.rates.house_fee.mul(Real48::from_i32(100)).unwrap()), num(s.rates.land_fee.mul(Real48::from_i32(100)).unwrap())), (10, 3));
    assert_eq!((num(s.rates.income_tax), s.rates.credit_percent, s.rates.lent_percent), (2, 12, 14));
    assert_eq!((s.rates.car_insurance_percent, s.rates.house_insurance_percent), (57, 59));
    assert_eq!(s.game_speed_divisor, 2);
    for i in 0..12 {
        assert_eq!(num(s.history.land[i]), 200 + 10 * (i as i32 + 1));
        assert_eq!(num(s.history.oil[i]), 20 + i as i32 + 1);
    }
    let p = &s.players[0];
    near(p.rating, 13.0075); // Sqr(Ln(50000.0) / 3.0)
    near(s.oil_usage, 4.8778); // 13.0075 * 0.5 / 4 + 13.0075 / 4
    assert_eq!((num(p.land), num(p.oil), num(p.money)), (84, 177, 84 * 244 + 2879 + 20000));
    assert_eq!((p.car, p.house_rooms), (3, 5));
    assert_eq!(s.market.catalogue_size, 7);
    assert_eq!(num(s.market.car_value), 21000);
    assert_eq!(num(s.market.house_value), num(s.market.house_price[4]));
    assert_eq!((num(s.market.land_price), num(s.market.oil_price)), (217, 30));
    assert_eq!((p.birthday.month, p.birthday.day, p.mafia_share_percent), (7, 15, 0));
}

// KOM-103 case 2: one value fewer fails (the 75th draw is not there), one more fails (entry unused).
#[test]
#[should_panic(expected = "extra draw")]
fn one_value_fewer_fails() {
    let mut script = one_player_script();
    script.pop();
    let _ = init_random_game_data(1, &mut ScriptedRolls::new(&script));
}
#[test]
#[should_panic(expected = "unused")]
fn one_value_more_fails() {
    let mut script = one_player_script();
    script.push(rnd(1, 0));
    init_random_game_data(1, &mut ScriptedRolls::new(&script)).unwrap();
}

// Order guards: a swapped pair with different n is refused by the fake; same-n pairs (33/34, 35/36, 40/41) differ by value above.
#[test]
#[should_panic(expected = "script has random")]
fn land_and_oil_price_draws_in_order() {
    let mut script = one_player_script();
    script.swap(2, 3); // draws 4 and 5
    let _ = init_random_game_data(1, &mut ScriptedRolls::new(&script));
}
#[test]
#[should_panic(expected = "script has random")]
fn history_land_before_oil_each_month() {
    let mut script = one_player_script();
    script.swap(6, 7); // draws 8 and 9
    let _ = init_random_game_data(1, &mut ScriptedRolls::new(&script));
}

// turn-calendar § Game start, draw 76: 28 in February (birthday month 2), else 30.
#[test]
fn february_birthday_draws_28() {
    let mut script = head(&[ZERO]);
    script.extend(player(34, 27, 2879, 2, 4, &walk_with_reset(), 1, 27));
    let s = init_random_game_data(1, &mut ScriptedRolls::new(&script)).unwrap();
    assert_eq!((s.players[0].birthday.month, s.players[0].birthday.day), (2, 28));
}

// KOM-103 case 3: with two players the per-player, market and birthday rows repeat; row 6 is two draws; rows to 36 do not repeat.
#[test]
fn two_players_repeat_rows() {
    let mut script = head(&[ZERO, real(0x80, 0x4000)]); // ratings 13.0075 and 14.3878
    script.extend(player(34, 27, 2879, 2, 4, &walk_with_reset(), 6, 14)); // land price 217 after it, oil 30
    // player 2: money uses land price 217; the walk keeps 217 + 10 - 0 = 227 and oil 30
    script.extend(player(10, 0, 100, 0, 6, &[rnd(240, 0), rnd(200, 10), rnd(24, 0), rnd(20, 0)], 1, 9));
    assert_eq!(script.len(), 115); // 34 + N + sum(7 + market draws) = 36 + 40 + 39
    let s = init_random_game_data(2, &mut ScriptedRolls::new(&script)).unwrap();
    let (p1, p2) = (&s.players[0], &s.players[1]);
    assert_eq!(num(p1.money), 84 * 244 + 2879 + 20000);
    assert_eq!(num(p2.money), 60 * 217 + 100 + 20000);
    assert_eq!((num(p2.land), num(p2.oil), p2.car, p2.house_rooms), (60, 150, 1, 7));
    assert_eq!((p2.birthday.month, p2.birthday.day), (2, 10));
    near(p2.rating, 14.3878);
    assert_eq!((num(s.market.land_price), num(s.market.oil_price)), (227, 30));
    assert_eq!(s.rates.credit_percent, 12); // not drawn again
    assert_eq!(num(s.market.car_value), 7000); // player 2's car 1, from the second update
    assert_eq!(num(s.market.house_value), num(s.market.house_price[6]));
    assert_eq!(num(s.market.house_value), 33572); // 7000 * 14.3878 / 3: the second update uses player 2's rating, not player 1's
    near(s.oil_usage, 4.8778); // from bc[1] = player 1's rating (13.0075), not player 2's (would be 5.3954)
    assert_eq!(s.players[2].money.to_bytes(), [0; 6]); // players 3 to 5 untouched
}

#[test]
fn player_count_outside_1_to_5_is_an_error() {
    for n in [0, 6] {
        assert_eq!(init_random_game_data(n, &mut ScriptedRolls::new(&[])).unwrap_err(), StartError::PlayerCount);
    }
}

/// KOM-127 F2 through the start flow: the setup loops leave `current_player` at N, so the turn state starts at player 2 of 2.
#[test]
fn turns_start_at_the_last_player() {
    let mut script = head(&[ZERO, real(0x80, 0x4000)]);
    script.extend(player(34, 27, 2879, 2, 4, &walk_with_reset(), 6, 14));
    script.extend(player(10, 0, 100, 0, 6, &[rnd(240, 0), rnd(200, 10), rnd(24, 0), rnd(20, 0)], 1, 9));
    let s = init_random_game_data(2, &mut ScriptedRolls::new(&script)).unwrap();
    let t = domain::calendar::Turns::at_start(s.player_count);
    assert_eq!((t.current, t.round_wrapped, t.quit_flag, t.out), (2, true, false, [false; 5]));
}

/// KOM-127 F1, 0AB6:0E65-0EA9: `oil_usage = (bc1 * RR) / 4 + bc1 / 4`. Rating draw 0.0 gives bc1 84 e3 37 c4 1e 50; with RR
/// 80 00 97 d3 5f 6b (seed EB5FD397h) the usage is 83 10 e3 74 bc 47 (rtl_emu.py: 1462:099E, 0B66, 09A4, 09AA, 0992 in that
/// order). The grouping `bc1 * (RR + 1) / 4` gives 83 0f ..; `(bc1 / 4) * RR` gives the same bytes, since dividing by 4.0 only moves the exponent.
#[test]
fn oil_usage_pins_the_listing_grouping() {
    let mut script = one_player_script();
    script[5] = Draw::Real(Real48::from_bytes([0x80, 0x00, 0x97, 0xd3, 0x5f, 0x6b])); // draw 7
    let s = init_random_game_data(1, &mut ScriptedRolls::new(&script)).unwrap();
    assert_eq!(s.players[0].rating.to_bytes(), [0x84, 0xe3, 0x37, 0xc4, 0x1e, 0x50]);
    assert_eq!(s.oil_usage.to_bytes(), [0x83, 0x10, 0xe3, 0x74, 0xbc, 0x47]);
}
