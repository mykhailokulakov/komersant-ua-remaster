mod support;
use domain::bankruptcy::{check_money, sale_ratio, sell_assets, MoneyCheck, Sale, SaleLine, LENT_SLOTS};
use domain::market::{update_car_house_market, Market};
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

fn s11() -> Case {
    let player = Player { money: Real48::from_bytes(NEG_9001_29), car: 5, house_rooms: 6, ..Player::default() };
    let market = Market { car_value: int(46029), house_value: int(44711), land_price: int(230), oil_price: int(16), ..Market::default() };
    Case { player, market, lent_total: Real48::ZERO, lent_balance: [Real48::ZERO; LENT_SLOTS] }
}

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

#[test]
fn ratio_is_2_or_3() {
    let mut c = s11();
    let s = sell(&mut c, &[RATIO_2]);
    assert_eq!(s.ratio, int(2));
    assert_eq!(s.lines, vec![SaleLine::Car { car: 5, value: int(23015) }]);
    let mut c = s11();
    let s = sell(&mut c, &[RATIO_3]);
    assert_eq!(s.ratio, int(3));
    assert_eq!(s.lines, vec![SaleLine::Car { car: 5, value: int(15343) }]);
}

#[test]
fn collapse_avoided_after_the_car() {
    let mut c = s11();
    let s = sell(&mut c, &[RATIO_2]);
    assert!(s.avoided);
    near(c.player.money, 23015.0 - 9001.29);
    assert_eq!(c.market.car_value, Real48::ZERO);
    assert_eq!(c.market.house_value, int(44711));
    assert_eq!((c.player.car, c.player.house_rooms), (0, 6));
}

#[test]
fn collapse_avoided_after_the_house() {
    let mut c = s11();
    c.player.money = int(-40000);
    let s = sell(&mut c, &[RATIO_2]);
    assert!(s.avoided);
    assert_eq!(s.lines[1], SaleLine::House { rooms: 6, value: int(22356) });
    near(c.player.money, -40000.0 + 23015.0 + 22356.0);
    assert_eq!(c.market.house_value, Real48::ZERO);
    assert_eq!((c.player.car, c.player.house_rooms), (0, 0));
}

#[test]
fn the_rebuild_after_a_sale_gives_nothing_back() {
    let mut c = s11();
    c.player.money = int(-40000);
    sell(&mut c, &[RATIO_2]);
    let half = Draw::Real(Real48::from_regs(0x80, 0, 0));
    let mut r = ScriptedRolls::new(&[half; 28]);
    update_car_house_market(&mut c.market, int(15), c.player.car, c.player.house_rooms, &mut r).unwrap();
    r.finish();
    assert_eq!((c.market.car_value, c.market.house_value), (Real48::ZERO, Real48::ZERO));
}

#[test]
fn oil_is_sold_only_as_far_as_needed() {
    let mut c = empty(-1000, 0);
    c.player.oil = int(300);
    let s = sell(&mut c, &[RATIO_2]);
    assert_eq!(s.lines[2], SaleLine::Oil { barrels: int(101), unit: int(10), proceeds: int(1010) });
    assert_eq!(s.lines.len(), 3);
    assert!(s.avoided);
    assert_eq!((c.player.oil, c.player.money), (int(199), int(10)));
}

#[test]
fn land_is_sold_only_as_far_as_needed() {
    let mut c = empty(-1000, 0);
    c.player.land = int(100);
    let s = sell(&mut c, &[RATIO_2]);
    assert_eq!(s.lines[3], SaleLine::Land { acres: int(11), unit: int(100), proceeds: int(1100) });
    assert_eq!((c.player.land, c.player.money), (int(89), int(100)));
}

#[test]
fn random_30_is_drawn_once_and_the_player_is_bankrupt() {
    let mut c = empty(-500, 1000);
    c.player.oil = int(5);
    let s = sell(&mut c, &[RATIO_2, Draw::Random { n: 30, value: 10 }]);
    assert_eq!(s.lines[2], SaleLine::Oil { barrels: int(5), unit: int(10), proceeds: int(50) });
    assert_eq!(s.lines[4], SaleLine::Lent { percent: int(40), amount: int(400) });
    assert_eq!(s.lines.len(), 5);
    assert!(!s.avoided);
    assert_eq!(c.player.money, int(-50));
    assert_eq!((c.player.oil, c.lent_total, c.lent_balance), (Real48::ZERO, Real48::ZERO, [Real48::ZERO; LENT_SLOTS]));
}

#[test]
fn nothing_lent_draws_and_writes_no_line() {
    let mut c = empty(-500, 0);
    let s = sell(&mut c, &[RATIO_3, Draw::Random { n: 30, value: 0 }]);
    assert_eq!(s.lines.len(), 4);
    assert!(!s.avoided);
    assert_eq!(c.lent_balance, [int(7); LENT_SLOTS]);
}

#[test]
fn money_lent_can_avoid_the_collapse() {
    let mut c = empty(-100, 1000);
    let s = sell(&mut c, &[RATIO_2, Draw::Random { n: 30, value: 29 }]);
    assert!(s.avoided);
    assert_eq!(c.player.money, int(490));
}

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

const BELOW_TENTH: [u8; 6] = [0x7d, 0x00, 0xc8, 0xcc, 0xcc, 0x4c];
const ABOVE_TENTH: [u8; 6] = [0x7d, 0x00, 0xd0, 0xcc, 0xcc, 0x4c];

#[test]
fn poor_player_tip_draws_as_the_tick_does() {
    assert_eq!(check(int(-1), &[]), MoneyCheck::Bankrupt);
    assert_eq!(check(int(1000), &[]), MoneyCheck::Nothing);
    let tip = [Draw::Real(Real48::from_bytes(BELOW_TENTH)), Draw::Random { n: 3, value: 2 }];
    assert_eq!(check(int(999), &tip), MoneyCheck::Tip(3));
    assert_eq!(check(Real48::ZERO, &tip), MoneyCheck::Tip(3));
    assert_eq!(check(int(999), &[Draw::Real(Real48::from_bytes(ABOVE_TENTH))]), MoneyCheck::Nothing);
}

fn holding(money: i32, oil: i32, land: i32, oil_price: i32, land_price: i32) -> Case {
    let player = Player { money: int(money), oil: int(oil), land: int(land), ..Player::default() };
    let market = Market { oil_price: int(oil_price), land_price: int(land_price), ..Market::default() };
    Case { player, market, lent_total: Real48::ZERO, lent_balance: [Real48::ZERO; LENT_SLOTS] }
}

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
