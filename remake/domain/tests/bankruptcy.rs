//! `spec/bankruptcy.md` rules 3 to 9 and 14, and the tick's money check (`turn-calendar.md` 4.9, 13), with the scripted
//! `Rolls` fake (KOM-104 test cases 1 to 3). Expected values are the checklist's (S11) or worked by hand from the rules.
mod support;
use domain::bankruptcy::{check_money, sale_ratio, sell_assets, MoneyCheck, Sale, SaleLine, LENT_SLOTS};
use domain::market::Market;
use domain::real48::Real48;
use domain::start::Player;
use support::{Draw, ScriptedRolls};

const NEG_9001_29: [u8; 6] = [0x8e, 0xc3, 0xf5, 0x28, 0xa5, 0x8c];

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

fn near(x: Real48, want: f64) {
    assert!((x.to_f64() - want).abs() < 1e-6, "{} != {want}", x.to_f64());
}

struct Case {
    player: Player,
    market: Market,
    lent_total: Real48,
    lent_balance: [Real48; LENT_SLOTS],
}

/// Checklist S11 after key 19: money -9001.29, car 5 worth 46029 (checklist S11 «the car sells for about 23015»).
fn s11() -> Case {
    let player = Player { money: Real48::from_bytes(NEG_9001_29), car: 5, house_rooms: 6, ..Player::default() };
    let market = Market { car_value: int(46029), house_value: int(44711), land_price: int(230), oil_price: int(16), ..Market::default() };
    Case { player, market, lent_total: Real48::ZERO, lent_balance: [Real48::ZERO; LENT_SLOTS] }
}

/// Nothing to sell but the money lent: the sale runs through every step.
fn empty(money: i32, lent: i32) -> Case {
    let player = Player { money: int(money), ..Player::default() };
    let market = Market { land_price: int(200), oil_price: int(20), ..Market::default() };
    Case { player, market, lent_total: int(lent), lent_balance: [int(7); LENT_SLOTS] }
}

fn sell(c: &mut Case, script: &[Draw]) -> Sale {
    let mut r = ScriptedRolls::new(script);
    let ratio = sale_ratio(&mut r);
    let s = sell_assets(&mut c.player, &mut c.market, &mut c.lent_total, &mut c.lent_balance, ratio, &mut r).unwrap();
    r.finish();
    s
}

const RATIO_2: Draw = Draw::Random { n: 2, value: 0 };
const RATIO_3: Draw = Draw::Random { n: 2, value: 1 };

/// Test case 1 (rule 3): `Random(2) + 2` gives 2.0 or 3.0, and the car is sold at `Round(value / ratio)` (rule 4).
#[test]
fn ratio_is_2_or_3() {
    let mut c = s11();
    let s = sell(&mut c, &[RATIO_2]);
    assert_eq!(s.ratio, int(2));
    assert_eq!(s.lines, vec![SaleLine::Car { car: 5, value: int(23015) }]); // Round(23014.5), a tie away from zero
    let mut c = s11();
    let s = sell(&mut c, &[RATIO_3]);
    assert_eq!(s.ratio, int(3));
    assert_eq!(s.lines, vec![SaleLine::Car { car: 5, value: int(15343) }]);
}

/// Test case 3, avoided (rules 4, 9): S11's car covers the debt, the sale stops, the car value is 0, no other draw.
#[test]
fn collapse_avoided_after_the_car() {
    let mut c = s11();
    let s = sell(&mut c, &[RATIO_2]);
    assert!(s.avoided);
    near(c.player.money, 23015.0 - 9001.29);
    assert_eq!(c.market.car_value, Real48::ZERO);
    assert_eq!(c.market.house_value, int(44711)); // not reached
    assert_eq!((c.player.car, c.player.house_rooms), (5, 6)); // fault 2: the numbers stay
}

/// Rule 5: the house is sold when the car is not enough, and the sale stops there.
#[test]
fn collapse_avoided_after_the_house() {
    let mut c = s11();
    c.player.money = int(-40000);
    let s = sell(&mut c, &[RATIO_2]);
    assert!(s.avoided);
    assert_eq!(s.lines[1], SaleLine::House { rooms: 6, value: int(22356) }); // Round(22355.5)
    near(c.player.money, -40000.0 + 23015.0 + 22356.0);
    assert_eq!(c.market.house_value, Real48::ZERO);
}

/// Rule 6: only as many barrels as the debt needs, `|money| / unit + 1.0`; then the sale stops.
#[test]
fn oil_is_sold_only_as_far_as_needed() {
    let mut c = empty(-1000, 0);
    c.player.oil = int(300);
    let s = sell(&mut c, &[RATIO_2]);
    // unit 20 / 2 = 10; 300 * 10 = 3000 > 1000, so n = 1000 / 10 + 1 = 101 and the proceeds 1010
    assert_eq!(s.lines[2], SaleLine::Oil { barrels: int(101), unit: int(10), proceeds: int(1010) });
    assert_eq!(s.lines.len(), 3);
    assert!(s.avoided);
    assert_eq!((c.player.oil, c.player.money), (int(199), int(10)));
}

/// Rule 7: land, the same with the land price; all of it when the debt is larger.
#[test]
fn land_is_sold_only_as_far_as_needed() {
    let mut c = empty(-1000, 0);
    c.player.land = int(100);
    let s = sell(&mut c, &[RATIO_2]);
    // unit 200 / 2 = 100; 100 * 100 = 10000 > 1000, so n = 11 acres for 1100
    assert_eq!(s.lines[3], SaleLine::Land { acres: int(11), unit: int(100), proceeds: int(1100) });
    assert_eq!((c.player.land, c.player.money), (int(89), int(100)));
}

/// Test case 2 and 3, not avoided (rules 8, 10, 14): everything is sold, `Random(30)` is drawn once, the money lent
/// is cut to 30 + 10 = 40 percent and paid, the 12 slots are cleared, and the money is still below 0.0.
#[test]
fn random_30_is_drawn_once_and_the_player_is_bankrupt() {
    let mut c = empty(-500, 1000);
    c.player.oil = int(5);
    let s = sell(&mut c, &[RATIO_2, Draw::Random { n: 30, value: 10 }]);
    // oil: 5 * 10 = 50 < 500, so all 5 barrels; money -450
    assert_eq!(s.lines[2], SaleLine::Oil { barrels: int(5), unit: int(10), proceeds: int(50) });
    assert_eq!(s.lines[4], SaleLine::Lent { percent: int(40), amount: int(400) });
    assert_eq!(s.lines.len(), 5);
    assert!(!s.avoided);
    assert_eq!(c.player.money, int(-50));
    assert_eq!((c.player.oil, c.lent_total, c.lent_balance), (Real48::ZERO, Real48::ZERO, [Real48::ZERO; LENT_SLOTS]));
}

/// Rule 8: with nothing lent the draw is still made, no line is written and the slots are left alone.
#[test]
fn nothing_lent_draws_and_writes_no_line() {
    let mut c = empty(-500, 0);
    let s = sell(&mut c, &[RATIO_3, Draw::Random { n: 30, value: 0 }]);
    assert_eq!(s.lines.len(), 4);
    assert!(!s.avoided);
    assert_eq!(c.lent_balance, [int(7); LENT_SLOTS]);
}

/// Rule 8 then rule 9: the money lent can still avoid the collapse.
#[test]
fn money_lent_can_avoid_the_collapse() {
    let mut c = empty(-100, 1000);
    let s = sell(&mut c, &[RATIO_2, Draw::Random { n: 30, value: 29 }]); // 59 percent: 590
    assert!(s.avoided);
    assert_eq!(c.player.money, int(490));
}

/// Rule 14: no draw beyond `Random(2)` when the car avoids the collapse; the fake fails on an extra one.
#[test]
#[should_panic(expected = "1 entries unused")]
fn no_random_30_when_avoided_early() {
    let mut c = s11();
    sell(&mut c, &[RATIO_2, Draw::Random { n: 30, value: 0 }]);
}

fn check(money: Real48, script: &[Draw]) -> MoneyCheck {
    let mut r = ScriptedRolls::new(script);
    let m = check_money(money, &mut r);
    r.finish();
    m
}

/// The two `RandomReal` results nearest the 0.1 constant `7D CD CC CC CC 4C` (0.10000000000002274, 0000:1A32), one on each
/// side. `RandomReal` is the new seed / 2^32 (`1462:0E65`); 0.10000000000002274 * 2^32 = 429496729.6001, so the nearest
/// seeds are 19999999h (0.0999999998603) and 1999999Ah (0.1000000000931). The generator reaches them from the seeds
/// 8AB3BEB8h and 64036785h (`seed * 08088405h + 1`, worked with the modular inverse of 08088405h and checked forward).
const BELOW_TENTH: [u8; 6] = [0x7d, 0x00, 0xc8, 0xcc, 0xcc, 0x4c];
const ABOVE_TENTH: [u8; 6] = [0x7d, 0x00, 0xd0, 0xcc, 0xcc, 0x4c];

/// Tick step 4.9 and rule 13.
#[test]
fn poor_player_tip_draws_as_the_tick_does() {
    assert_eq!(check(int(-1), &[]), MoneyCheck::Bankrupt);
    assert_eq!(check(int(1000), &[]), MoneyCheck::Nothing);
    let tip = [Draw::Real(Real48::from_bytes(BELOW_TENTH)), Draw::Random { n: 3, value: 2 }];
    assert_eq!(check(int(999), &tip), MoneyCheck::Tip(3));
    assert_eq!(check(Real48::ZERO, &tip), MoneyCheck::Tip(3));
    assert_eq!(check(int(999), &[Draw::Real(Real48::from_bytes(ABOVE_TENTH))]), MoneyCheck::Nothing);
}

/// Only `money` and the named holdings; car and house worth 0.0, so their lines sell nothing.
fn holding(money: i32, oil: i32, land: i32, oil_price: i32, land_price: i32) -> Case {
    let player = Player { money: int(money), oil: int(oil), land: int(land), ..Player::default() };
    let market = Market { oil_price: int(oil_price), land_price: int(land_price), ..Market::default() };
    Case { player, market, lent_total: Real48::ZERO, lent_balance: [Real48::ZERO; LENT_SLOTS] }
}

/// KOM-131 F1, rule 6 (0DB6:4AE3-4CCD): ratio 3, oil price 20, debt 1000. rtl_emu.py (1462:09AA div, 0992 add, 09A4 mul):
/// unit 20/3, n = 1000/unit + 1, proceeds n*unit = 8a aa aa aa aa 7b, money 83 00 55 55 55 55; `|money| + unit` gives 8a ab ...
#[test]
fn oil_sale_pins_n_times_unit() {
    let mut c = holding(-1000, 500, 0, 20, 200);
    let s = sell(&mut c, &[RATIO_3]);
    match s.lines[..] {
        [_, _, SaleLine::Oil { barrels, unit, proceeds }] => {
            assert_eq!(unit.to_bytes(), [0x83, 0x55, 0x55, 0x55, 0x55, 0x55]);
            assert_eq!(barrels.to_bytes(), [0x88, 0x00, 0x00, 0x00, 0x00, 0x17]);
            assert_eq!(proceeds.to_bytes(), [0x8a, 0xaa, 0xaa, 0xaa, 0xaa, 0x7b]);
        }
        _ => panic!("{:?}", s.lines),
    }
    assert_eq!(c.player.money.to_bytes(), [0x83, 0x00, 0x55, 0x55, 0x55, 0x55]);
}

/// KOM-131 F1, rule 7 (0DB6:4D9C-4F86): ratio 3, land price 230, debt 5000, no oil. rtl_emu.py as above: proceeds
/// 8d 56 55 55 a5 1e, money 87 80 55 55 55 19; `|money| + unit` gives 8d 55 ...
#[test]
fn land_sale_pins_n_times_unit() {
    let mut c = holding(-5000, 0, 100, 20, 230);
    let s = sell(&mut c, &[RATIO_3]);
    match s.lines[..] {
        [_, _, _, SaleLine::Land { acres, unit, proceeds }] => {
            assert_eq!(unit.to_bytes(), [0x87, 0x55, 0x55, 0x55, 0x55, 0x19]);
            assert_eq!(acres.to_bytes(), [0x87, 0xbe, 0xe9, 0x4d, 0x6f, 0x04]);
            assert_eq!(proceeds.to_bytes(), [0x8d, 0x56, 0x55, 0x55, 0xa5, 0x1e]);
        }
        _ => panic!("{:?}", s.lines),
    }
    assert_eq!(c.player.money.to_bytes(), [0x87, 0x80, 0x55, 0x55, 0x55, 0x19]);
}

/// KOM-131 F1, rule 8 (0DB6:5071-50A5): lent 22222 at 31 percent. rtl_emu.py (1462:09A4 mul, 09AA div, 0992 add): (22222*31)/100
/// = 8d 29 5c 8f 46 57, money -100000 + that = 91 3d 0a 97 db b5; `22222 * (31/100)` gives 8d 28 ...
#[test]
fn lent_share_pins_lent_times_pct_over_100() {
    let mut c = empty(-100000, 22222);
    let s = sell(&mut c, &[RATIO_2, Draw::Random { n: 30, value: 1 }]);
    match s.lines.last() {
        Some(&SaleLine::Lent { percent, amount }) => {
            assert_eq!(percent, int(31));
            assert_eq!(amount.to_bytes(), [0x8d, 0x29, 0x5c, 0x8f, 0x46, 0x57]);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(c.player.money.to_bytes(), [0x91, 0x3d, 0x0a, 0x97, 0xdb, 0xb5]);
}
