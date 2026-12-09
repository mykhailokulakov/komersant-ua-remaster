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

fn head(bc: &[Draw]) -> Vec<Draw> {
    let mut v = vec![rnd(15, 3), rnd(7, 2), rnd(200, 44), rnd(20, 5)];
    v.extend_from_slice(bc);
    v.push(real(0x80, 0));
    for i in 1..=12u16 {
        v.push(rnd(200, 10 * i));
        v.push(rnd(20, i));
    }
    v.extend([rnd(3, 1), rnd(10, 4), rnd(10, 6), rnd(50, 7), rnd(50, 9)]);
    v
}

fn player(land: u16, oil: u16, extra: u16, car: u16, rooms: u16, walk: &[Draw], month: u16, day: u16) -> Vec<Draw> {
    let mut v = vec![rnd(50, land), rnd(150, oil), rnd(20000, extra), rnd(7, car), rnd(7, rooms)];
    v.extend([ZERO; 28]);
    v.extend_from_slice(walk);
    v.push(rnd(12, month));
    v.push(rnd(if month + 1 == 2 { 28 } else { 30 }, day));
    v
}
fn walk_with_reset() -> Vec<Draw> {
    vec![rnd(240, 200), rnd(200, 0), rnd(200, 17), rnd(24, 10), rnd(20, 5)]
}
fn one_player_script() -> Vec<Draw> {
    let mut v = head(&[ZERO]);
    v.extend(player(34, 27, 2879, 2, 4, &walk_with_reset(), 6, 14));
    v
}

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
    near(p.rating, 13.0075);
    near(s.oil_usage, 4.8778);
    assert_eq!((num(p.land), num(p.oil), num(p.money)), (84, 177, 84 * 244 + 2879 + 20000));
    assert_eq!((p.car, p.house_rooms), (3, 5));
    assert_eq!(s.market.catalogue_size, 7);
    assert_eq!(num(s.market.car_value), 21000);
    assert_eq!(num(s.market.house_value), num(s.market.house_price[4]));
    assert_eq!((num(s.market.land_price), num(s.market.oil_price)), (217, 30));
    assert_eq!((p.birthday.month, p.birthday.day, p.mafia_share_percent), (7, 15, 0));
}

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

#[test]
#[should_panic(expected = "script has random")]
fn land_and_oil_price_draws_in_order() {
    let mut script = one_player_script();
    script.swap(2, 3);
    let _ = init_random_game_data(1, &mut ScriptedRolls::new(&script));
}
#[test]
#[should_panic(expected = "script has random")]
fn history_land_before_oil_each_month() {
    let mut script = one_player_script();
    script.swap(6, 7);
    let _ = init_random_game_data(1, &mut ScriptedRolls::new(&script));
}

#[test]
fn february_birthday_draws_28() {
    let mut script = head(&[ZERO]);
    script.extend(player(34, 27, 2879, 2, 4, &walk_with_reset(), 1, 27));
    let s = init_random_game_data(1, &mut ScriptedRolls::new(&script)).unwrap();
    assert_eq!((s.players[0].birthday.month, s.players[0].birthday.day), (2, 28));
}

#[test]
fn two_players_repeat_rows() {
    let mut script = head(&[ZERO, real(0x80, 0x4000)]);
    script.extend(player(34, 27, 2879, 2, 4, &walk_with_reset(), 6, 14));
    script.extend(player(10, 0, 100, 0, 6, &[rnd(240, 0), rnd(200, 10), rnd(24, 0), rnd(20, 0)], 1, 9));
    assert_eq!(script.len(), 115);
    let s = init_random_game_data(2, &mut ScriptedRolls::new(&script)).unwrap();
    let (p1, p2) = (&s.players[0], &s.players[1]);
    assert_eq!(num(p1.money), 84 * 244 + 2879 + 20000);
    assert_eq!(num(p2.money), 60 * 217 + 100 + 20000);
    assert_eq!((num(p2.land), num(p2.oil), p2.car, p2.house_rooms), (60, 150, 1, 7));
    assert_eq!((p2.birthday.month, p2.birthday.day), (2, 10));
    near(p2.rating, 14.3878);
    assert_eq!((num(s.market.land_price), num(s.market.oil_price)), (227, 30));
    assert_eq!(s.rates.credit_percent, 12);
    assert_eq!(num(s.market.car_value), 7000);
    assert_eq!(num(s.market.house_value), num(s.market.house_price[6]));
    assert_eq!(num(s.market.house_value), 33572);
    near(s.oil_usage, 4.8778);
    assert_eq!(s.players[2].money.to_bytes(), [0; 6]);
}

#[test]
fn player_count_outside_1_to_5_is_an_error() {
    for n in [0, 6] {
        assert_eq!(init_random_game_data(n, &mut ScriptedRolls::new(&[])).unwrap_err(), StartError::PlayerCount);
    }
}

#[test]
fn turns_start_at_the_last_player() {
    let mut script = head(&[ZERO, real(0x80, 0x4000)]);
    script.extend(player(34, 27, 2879, 2, 4, &walk_with_reset(), 6, 14));
    script.extend(player(10, 0, 100, 0, 6, &[rnd(240, 0), rnd(200, 10), rnd(24, 0), rnd(20, 0)], 1, 9));
    let s = init_random_game_data(2, &mut ScriptedRolls::new(&script)).unwrap();
    let t = domain::calendar::Turns::at_start(s.player_count);
    assert_eq!((t.current, t.round_wrapped, t.quit_flag, t.out), (2, true, false, [false; 5]));
}

#[test]
fn oil_usage_pins_the_listing_grouping() {
    let mut script = one_player_script();
    script[5] = Draw::Real(Real48::from_bytes([0x80, 0x00, 0x97, 0xd3, 0x5f, 0x6b]));
    let s = init_random_game_data(1, &mut ScriptedRolls::new(&script)).unwrap();
    assert_eq!(s.players[0].rating.to_bytes(), [0x84, 0xe3, 0x37, 0xc4, 0x1e, 0x50]);
    assert_eq!(s.oil_usage.to_bytes(), [0x83, 0x10, 0xe3, 0x74, 0xbc, 0x47]);
}
