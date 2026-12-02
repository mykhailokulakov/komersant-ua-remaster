//! KOM-244 (EX1): the exchange's gates of `spec/exchange.md` rules 3, 4 and 21. The grouping pins' expected values come from the
//! original RealDiv, RealSub, RealRound and RealCmp (1462:09AA, 0998, 09C4, 09B4) run by `remake/domain/tests/gen/rtl_emu.py` in
//! the listing's order, with 38.0 = `86 00 00 00 00 18` (0000:3634-3639).
#[allow(dead_code)] // the shared fake; `finish` runs on drop
mod support;
use domain::exchange::{
    affordable, broker_refuses, buy, calmed_price, holds, panic_factor, panic_price, panics, random_closing, refusal_line, sale_calmed_price,
    sale_factor, sale_panic_price, sale_panics, sell, Commodity, TradeTotals,
};
use domain::start::Player;
use domain::real48::Real48;
use support::{random_real_of, Draw, ScriptedRolls};

fn bc(n: i32) -> Real48 {
    Real48::from_i32(n)
}

/// Rule 3's grouping, `bc / 38.0 - 1.0`, at bc 60 with car 1: rtl_emu.py gives `80 7a 0d e5 35 14`, `Round` 1, so served.
/// `bc / (38.0 - 1.0)` and `(bc - 1.0) / 38.0` both round to 2 and would refuse.
#[test]
fn the_wealth_test_divides_then_subtracts() {
    assert!(!broker_refuses(bc(60), 1).unwrap());
}

/// Rule 3's second test at bc 340, car 1: the listing's value `83 36 94 d7 50 7e` (7.95) rounds to 8 and is below 8.0, so the
/// player is refused; `bc / 37` (`84 45 …`) and `(bc - 1) / 38` (`84 28 …`) are not below 8.0 and would serve him.
#[test]
fn the_wealth_test_compares_the_same_value_with_eight() {
    assert!(broker_refuses(bc(340), 1).unwrap());
}

/// Rule 3's `Round` (0000:364D, review round 1 SPEC 1): at bc 60 the value is `80 7a 0d e5 35 14` (0.5789, rtl_emu.py), which
/// rounds to 1, so a player with no car is refused (`0 < 1`); a `Trunc` would give 0 and serve him.
#[test]
fn the_wealth_test_rounds_to_the_nearest() {
    assert!(broker_refuses(bc(60), 0).unwrap());
}

/// Rule 3: with no car (0) a rich player is refused (Round(100/38 - 1) = 2 > 0); at bc 342 the value is 8.0, not below it.
#[test]
fn no_car_is_refused_and_342_is_served() {
    assert!(broker_refuses(bc(100), 0).unwrap());
    assert!(!broker_refuses(bc(342), 0).unwrap());
    assert!(!broker_refuses(bc(15), 0).unwrap(), "the start rating, about 15, is served");
}

/// Rule 21: `Random(5) + 1`.
#[test]
fn the_refusal_line_is_random_5_plus_1() {
    assert_eq!(refusal_line(&mut ScriptedRolls::new(&[Draw::Random { n: 5, value: 0 }])), 1);
    assert_eq!(refusal_line(&mut ScriptedRolls::new(&[Draw::Random { n: 5, value: 4 }])), 5);
}

/// Rule 4: 0.08 (`7d 71 3d 0a d7 23`) is 343597383.68 / 2^32. Seed 343597383 is below it and closes, drawing `Random(10)`;
/// seed 343597384 is above it and leaves the exchange open with no second draw.
#[test]
fn the_closing_draw_against_0_08() {
    let below = Draw::Real(random_real_of(343_597_383));
    assert_eq!(random_closing(false, &mut ScriptedRolls::new(&[below, Draw::Random { n: 10, value: 6 }])), Some(7));
    assert_eq!(random_closing(false, &mut ScriptedRolls::new(&[Draw::Real(random_real_of(343_597_384))])), None);
}

/// Rule 4: a set flag closes the exchange with a fresh reason; the `RandomReal` is still drawn first.
#[test]
fn a_set_flag_closes_with_a_fresh_reason() {
    let high = Draw::Real(random_real_of(0xFFFF_FFFF));
    assert_eq!(random_closing(true, &mut ScriptedRolls::new(&[high, Draw::Random { n: 10, value: 9 }])), Some(10));
}

// KOM-251 (EX2): buying land and oil with the panic, rules 6 to 13. Expected bytes come from the original RealDiv, RealMul,
// RealAdd and RealCmp (1462:09AA, 09A4, 0992, 09B4) run by `remake/domain/tests/gen/rtl_emu.py` in the listing's order.

fn bytes(b: [u8; 6]) -> Real48 {
    Real48::from_bytes(b)
}

/// Rule 7's T at money 57989, land price 287, `RandomReal` seed 1DA1D665h: the listing's `R * (m / p / 2) + (m / p) / 2` gives
/// `87 99 de a0 70 61` (112.72); `q * (R + 1)`, `(R * m) / p / 2 + q` and `((R + 1) * (m / p)) / 2` all give `87 98 …`, one
/// unit lower. An amount equal to the listing's T is not above it: no panic, and no second draw. One unit more panics.
#[test]
fn the_panic_threshold_groups_as_the_listing() {
    let (m, p, r) = (bc(57989), bc(287), Draw::Real(random_real_of(0x1DA1_D665)));
    let t = bytes([0x87, 0x99, 0xde, 0xa0, 0x70, 0x61]);
    assert!(!panics(Commodity::Land, m, p, t, &mut ScriptedRolls::new(&[r])).unwrap());
    let above = bytes([0x87, 0x9a, 0xde, 0xa0, 0x70, 0x61]);
    let cap = Draw::Random { n: 10000, value: 0 }; // 2000 is not below 112.72: drawn, but no panic
    assert!(!panics(Commodity::Land, m, p, above, &mut ScriptedRolls::new(&[r, cap])).unwrap());
}

/// Rule 7's cap: `Random(10000) + 2000 < amount`, strict. Money 800400 at price 200 with `R` 0 gives T 2001, so 2002 is above it.
#[test]
fn the_land_cap_is_random_10000_plus_2000() {
    let (m, p, zero) = (bc(800_400), bc(200), Draw::Real(Real48::ZERO));
    let cap = |value| Draw::Random { n: 10000, value };
    assert!(panics(Commodity::Land, m, p, bc(2002), &mut ScriptedRolls::new(&[zero, cap(1)])).unwrap(), "2001 < 2002");
    assert!(!panics(Commodity::Land, m, p, bc(2002), &mut ScriptedRolls::new(&[zero, cap(2)])).unwrap(), "2002 is not below 2002");
    assert!(!panics(Commodity::Land, m, p, bc(2001), &mut ScriptedRolls::new(&[zero])).unwrap(), "2001 is not above T 2001");
}

/// Rule 11's cap: `RandomReal * 500000.0 + 100000.0 < amount`. Money 400000 at price 2 with `R` 0 gives T 100000.
#[test]
fn the_oil_cap_is_random_real_times_500000_plus_100000() {
    let (m, p, zero) = (bc(400_000), bc(2), Draw::Real(Real48::ZERO));
    assert!(panics(Commodity::Oil, m, p, bc(100_001), &mut ScriptedRolls::new(&[zero, zero])).unwrap());
    let half = Draw::Real(random_real_of(0x8000_0000)); // 0.5: 350000 is not below 100001
    assert!(!panics(Commodity::Oil, m, p, bc(100_001), &mut ScriptedRolls::new(&[zero, half])).unwrap());
    assert!(!panics(Commodity::Oil, m, p, bc(100_000), &mut ScriptedRolls::new(&[zero])).unwrap(), "not above T");
}

/// Rule 11's cap grouping (review round 1, blocking 1): at seed 8495F3EFh the listing's `R * 500000.0 + 100000.0` gives
/// `93 1a 96 91 45 2f`; `(R + 100000.0 / 500000.0) * 500000.0` gives `93 19 …`, one unit lower. An amount equal to the
/// listing's cap is not above it: no panic; under the regrouping the cap would be below the amount and panic.
#[test]
fn the_oil_cap_groups_as_the_listing() {
    let (m, p, zero) = (bc(400_000), bc(2), Draw::Real(Real48::ZERO));
    let cap = Draw::Real(random_real_of(0x8495_F3EF));
    let amount = bytes([0x93, 0x1a, 0x96, 0x91, 0x45, 0x2f]);
    assert!(!panics(Commodity::Oil, m, p, amount, &mut ScriptedRolls::new(&[zero, cap])).unwrap());
    let above = bytes([0x93, 0x1b, 0x96, 0x91, 0x45, 0x2f]);
    assert!(panics(Commodity::Oil, m, p, above, &mut ScriptedRolls::new(&[zero, cap])).unwrap());
}

/// Rule 8's factor at seed CDA668A7h: the listing's `R * 2.1 + 2.0`, with 2.1 stored as `82 66 66 66 66 06`, gives
/// `82 ad 57 5d f7 6b` (3.6870); `(R + 2.0 / 2.1) * 2.1` gives `82 ac …`.
#[test]
fn the_land_factor_groups_as_the_listing() {
    let f = panic_factor(Commodity::Land, &mut ScriptedRolls::new(&[Draw::Real(random_real_of(0xCDA6_68A7))])).unwrap();
    assert_eq!(f.to_bytes(), [0x82, 0xad, 0x57, 0x5d, 0xf7, 0x6b]);
}

/// Rule 12's factor at seed EFAA6989h: `R * 3.0 + 2.0` gives `83 60 93 e7 df 19` (4.8086); `(R + 2.0 / 3.0) * 3.0` gives
/// `83 61 …`.
#[test]
fn the_oil_factor_groups_as_the_listing() {
    let f = panic_factor(Commodity::Oil, &mut ScriptedRolls::new(&[Draw::Real(random_real_of(0xEFAA_6989))])).unwrap();
    assert_eq!(f.to_bytes(), [0x83, 0x60, 0x93, 0xe7, 0xdf, 0x19]);
}

/// Rules 6 and 10: the cost is `price * amount`, and the money buys it unless it is below (strict `<`, 0000:3885).
#[test]
fn the_cost_is_affordable_at_equal_money() {
    assert!(affordable(bc(861), bc(287), bc(3)).unwrap());
    assert!(!affordable(bc(860), bc(287), bc(3)).unwrap());
}

/// Rules 6 and 10: the bounds' bytes are the listing's immediates (0000:381B-3821, 0000:3CAA-3CB0).
#[test]
fn the_amount_bounds_are_the_listing_constants() {
    assert_eq!(Commodity::Land.max_amount().to_bytes(), [0xda, 0xf4, 0x27, 0x8f, 0xcb, 0x4e]);
    assert_eq!(Commodity::Oil.max_amount().to_bytes(), [0xde, 0xf9, 0x78, 0x39, 0x3f, 0x01]);
}

/// Rules 9 and 13: the money pays `amount * price`, the holding and the `bought` total grow by the amount, the `result` total
/// falls by the cost; the other commodity and the sale totals are untouched.
#[test]
fn a_purchase_pays_and_adds_the_amount() {
    let mut player = Player { money: bc(1000), land: bc(5), oil: bc(7), ..Player::default() };
    let mut t = TradeTotals { land_bought: bc(2), land_result: bc(-10), ..TradeTotals::default() };
    buy(Commodity::Land, &mut player, &mut t, bc(3), bc(287)).unwrap();
    assert_eq!((player.money, player.land, player.oil), (bc(139), bc(8), bc(7)));
    assert_eq!((t.land_bought, t.land_result, t.oil_bought, t.oil_result), (bc(5), bc(-871), Real48::ZERO, Real48::ZERO));
    buy(Commodity::Oil, &mut player, &mut t, bc(4), bc(30)).unwrap();
    assert_eq!((player.money, player.land, player.oil), (bc(19), bc(8), bc(11)));
    assert_eq!((t.land_bought, t.oil_bought, t.oil_result), (bc(5), bc(4), bc(-120)));
    assert_eq!((t.land_sold, t.oil_sold), (Real48::ZERO, Real48::ZERO));
}

/// Rules 8 and 12: the panic price is `price * f`, and a refusal halves it (F-1).
#[test]
fn the_panic_price_and_its_halving() {
    assert_eq!(panic_price(bc(30), bc(3)).unwrap(), bc(90));
    assert_eq!(calmed_price(bc(90)).unwrap(), bc(45));
}

// KOM-254 (EX3): selling land and oil with the sale panic, rules 17 to 19. Expected bytes come from the original RealDiv,
// RealMul and RealAdd (1462:09AA, 09A4, 0992) run by `remake/domain/tests/gen/rtl_emu.py` in the listing's order; each
// regrouping named was run the same way and gives other bytes.

/// Checklist S8: draw 89 of seed 78563412 (LCG state DC46DF21h, R = 0.86046) at 177 barrels gives `L` = `88 e9 22 80 a6 24`
/// (164.65); 1 is not above it, so no second draw (the strict fake holds one draw). S7: the same draw at 84 acres gives
/// `87 d4 36 41 47 1c` (78.14).
#[test]
fn checklist_s7_and_s8_draw_no_second_draw() {
    let r = Draw::Real(random_real_of(0xDC46_DF21));
    let l = bytes([0x88, 0xe9, 0x22, 0x80, 0xa6, 0x24]);
    assert!(!sale_panics(Commodity::Oil, bc(177), bc(1), &mut ScriptedRolls::new(&[r])).unwrap());
    assert!(!sale_panics(Commodity::Oil, bc(177), l, &mut ScriptedRolls::new(&[r])).unwrap(), "L itself is not above L");
    let above = bytes([0x88, 0xea, 0x22, 0x80, 0xa6, 0x24]);
    assert!(!sale_panics(Commodity::Oil, bc(177), above, &mut ScriptedRolls::new(&[r, Draw::Real(Real48::ZERO)])).unwrap());
    assert!(!sale_panics(Commodity::Land, bc(84), bc(1), &mut ScriptedRolls::new(&[r])).unwrap());
    let l7 = bytes([0x87, 0xd4, 0x36, 0x41, 0x47, 0x1c]);
    assert!(!sale_panics(Commodity::Land, bc(84), l7, &mut ScriptedRolls::new(&[r])).unwrap());
}

/// Rule 18's `L` at seed 403E9A99h (R 0.25096) and 13439 acres: the listing's `h/2 + R * (h/2)` gives `8e 8c eb 2c 57 03`
/// (8405.79); `h/2 * (R + 1)` gives `8e 8b …`. An amount equal to `L` makes no second draw; one unit more draws the cap.
#[test]
fn the_sale_limit_groups_as_the_listing() {
    let r = Draw::Real(random_real_of(0x403E_9A99));
    let l = bytes([0x8e, 0x8c, 0xeb, 0x2c, 0x57, 0x03]);
    assert!(!sale_panics(Commodity::Land, bc(13439), l, &mut ScriptedRolls::new(&[r])).unwrap());
    let above = bytes([0x8e, 0x8d, 0xeb, 0x2c, 0x57, 0x03]);
    let cap = Draw::Real(Real48::ZERO); // 2000 < 8405.79: a panic
    assert!(sale_panics(Commodity::Land, bc(13439), above, &mut ScriptedRolls::new(&[r, cap])).unwrap());
}

/// Rule 18's cap at seed 5706BFA5h: the listing's `R * 8100.0 + 2000.0` gives `8d 06 3e 8c 8c 14` (4753.57); `(R + 2000/8100) *
/// 8100` gives `8d 05 …`. At 6000 acres with `L` 3000 (R 0) an amount equal to the cap does not panic; one unit more does.
#[test]
fn the_land_sale_cap_groups_as_the_listing() {
    let (zero, cap) = (Draw::Real(Real48::ZERO), Draw::Real(random_real_of(0x5706_BFA5)));
    let at = bytes([0x8d, 0x06, 0x3e, 0x8c, 0x8c, 0x14]);
    assert!(!sale_panics(Commodity::Land, bc(6000), at, &mut ScriptedRolls::new(&[zero, cap])).unwrap());
    let above = bytes([0x8d, 0x07, 0x3e, 0x8c, 0x8c, 0x14]);
    assert!(sale_panics(Commodity::Land, bc(6000), above, &mut ScriptedRolls::new(&[zero, cap])).unwrap());
}

/// Rule 19's cap at seed BB8A0B59h: `R * 500000.0 + 100000.0` gives `93 6d 3a f2 ad 63` (466287.57); `(R + 100000/500000) *
/// 500000` gives `93 6c …`. At 600000 barrels with `L` 300000 (R 0).
#[test]
fn the_oil_sale_cap_groups_as_the_listing() {
    let (zero, cap) = (Draw::Real(Real48::ZERO), Draw::Real(random_real_of(0xBB8A_0B59)));
    let at = bytes([0x93, 0x6d, 0x3a, 0xf2, 0xad, 0x63]);
    assert!(!sale_panics(Commodity::Oil, bc(600_000), at, &mut ScriptedRolls::new(&[zero, cap])).unwrap());
    let above = bytes([0x93, 0x6e, 0x3a, 0xf2, 0xad, 0x63]);
    assert!(sale_panics(Commodity::Oil, bc(600_000), above, &mut ScriptedRolls::new(&[zero, cap])).unwrap());
}

/// Rules 18 and 19's factor at seed 7BEAFE22h: `R * 3.0 + 2.0` gives `82 80 99 3e f0 5c` (3.4522); `(R + 2/3) * 3` gives `82 81 …`.
#[test]
fn the_sale_factor_groups_as_the_listing() {
    let f = sale_factor(&mut ScriptedRolls::new(&[Draw::Real(random_real_of(0x7BEA_FE22))])).unwrap();
    assert_eq!(f.to_bytes(), [0x82, 0x80, 0x99, 0x3e, 0xf0, 0x5c]);
}

/// Rule 19's proceeds: money 38066, 492 sold at `89 5e aa c5 30 35` (362.381): the listing's `money + amount * price` gives
/// `92 b6 f1 5d 49 53`; `(money / price + amount) * price` and `(money / amount + price) * amount` give `92 b7 …`. The result
/// total, from 38066 too, takes the same proceeds; the holding falls and `sold` grows by the amount.
#[test]
fn the_proceeds_group_as_the_listing() {
    for c in [Commodity::Land, Commodity::Oil] {
        let mut player = Player { money: bc(38066), land: bc(500), oil: bc(600), ..Player::default() };
        let mut totals = TradeTotals { land_result: bc(38066), oil_result: bc(38066), land_sold: bc(8), oil_sold: bc(9), ..TradeTotals::default() };
        sell(c, &mut player, &mut totals, bc(492), bytes([0x89, 0x5e, 0xaa, 0xc5, 0x30, 0x35])).unwrap();
        let got = bytes([0x92, 0xb6, 0xf1, 0x5d, 0x49, 0x53]);
        let (holding, other, sold, result) = match c {
            Commodity::Land => (player.land, player.oil, totals.land_sold, totals.land_result),
            Commodity::Oil => (player.oil, player.land, totals.oil_sold, totals.oil_result),
        };
        let (left, untouched, before) = if c == Commodity::Land { (8, 600, 8) } else { (108, 500, 9) };
        assert_eq!((player.money, result), (got, got), "{c:?}");
        assert_eq!((holding, other, sold), (bc(left), bc(untouched), bc(before + 492)), "{c:?}");
        assert_eq!(totals.land_bought, Real48::ZERO);
    }
}

/// Rules 17 and 19: the player holds the amount unless the holding is below it (strict).
#[test]
fn the_holding_sells_at_equal_amount() {
    let mut player = Player { land: bc(84), oil: bc(177), ..Player::default() };
    assert!(holds(Commodity::Land, &mut player, bc(84)).unwrap());
    assert!(!holds(Commodity::Land, &mut player, bc(85)).unwrap());
    assert!(holds(Commodity::Oil, &mut player, bc(177)).unwrap());
    assert!(!holds(Commodity::Oil, &mut player, bc(178)).unwrap());
}

/// Rules 18 and 19: the price falls to `price / f`, and a refusal doubles it, so it ends at `2 * old / f`: 227 at f 3.6076
/// (`82 40 20 ac e3 66`) falls to `86 6a c4 0a b0 7b` and ends at `87 6a c4 0a b0 7b`.
#[test]
fn the_sale_panic_price_and_its_doubling() {
    let fallen = sale_panic_price(bc(227), bytes([0x82, 0x40, 0x20, 0xac, 0xe3, 0x66])).unwrap();
    assert_eq!(fallen.to_bytes(), [0x86, 0x6a, 0xc4, 0x0a, 0xb0, 0x7b]);
    assert_eq!(sale_calmed_price(fallen).unwrap().to_bytes(), [0x87, 0x6a, 0xc4, 0x0a, 0xb0, 0x7b]);
}
