#[allow(dead_code)]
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

#[test]
fn the_wealth_test_divides_then_subtracts() {
    assert!(!broker_refuses(bc(60), 1).unwrap());
}

#[test]
fn the_wealth_test_compares_the_same_value_with_eight() {
    assert!(broker_refuses(bc(340), 1).unwrap());
}

#[test]
fn the_wealth_test_rounds_to_the_nearest() {
    assert!(broker_refuses(bc(60), 0).unwrap());
}

#[test]
fn no_car_is_refused_and_342_is_served() {
    assert!(broker_refuses(bc(100), 0).unwrap());
    assert!(!broker_refuses(bc(342), 0).unwrap());
    assert!(!broker_refuses(bc(15), 0).unwrap(), "the start rating, about 15, is served");
}

#[test]
fn only_the_four_cheapest_cars_are_snubbed() {
    assert!(broker_refuses(bc(340), 0).unwrap(), "no car");
    assert!(broker_refuses(bc(340), 4).unwrap(), "ВАЗ-2109");
    assert!(!broker_refuses(bc(340), 5).unwrap(), "Volvo 940");
    assert!(!broker_refuses(bc(340), 7).unwrap(), "Mercedes 600");
}

#[test]
fn the_refusal_line_is_random_5_plus_1() {
    assert_eq!(refusal_line(&mut ScriptedRolls::new(&[Draw::Random { n: 5, value: 0 }])), 1);
    assert_eq!(refusal_line(&mut ScriptedRolls::new(&[Draw::Random { n: 5, value: 4 }])), 5);
}

#[test]
fn the_closing_draw_against_0_08() {
    let below = Draw::Real(random_real_of(343_597_383));
    assert_eq!(random_closing(false, &mut ScriptedRolls::new(&[below, Draw::Random { n: 10, value: 6 }])), Some(7));
    assert_eq!(random_closing(false, &mut ScriptedRolls::new(&[Draw::Real(random_real_of(343_597_384))])), None);
}

#[test]
fn a_set_flag_closes_with_a_fresh_reason() {
    let high = Draw::Real(random_real_of(0xFFFF_FFFF));
    assert_eq!(random_closing(true, &mut ScriptedRolls::new(&[high, Draw::Random { n: 10, value: 9 }])), Some(10));
}


fn bytes(b: [u8; 6]) -> Real48 {
    Real48::from_bytes(b)
}

#[test]
fn the_panic_threshold_groups_as_the_listing() {
    let (m, p, r) = (bc(57989), bc(287), Draw::Real(random_real_of(0x1DA1_D665)));
    let t = bytes([0x87, 0x99, 0xde, 0xa0, 0x70, 0x61]);
    assert!(!panics(Commodity::Land, m, p, t, &mut ScriptedRolls::new(&[r])).unwrap());
    let above = bytes([0x87, 0x9a, 0xde, 0xa0, 0x70, 0x61]);
    let cap = Draw::Random { n: 10000, value: 0 };
    assert!(!panics(Commodity::Land, m, p, above, &mut ScriptedRolls::new(&[r, cap])).unwrap());
}

#[test]
fn the_land_cap_is_random_10000_plus_2000() {
    let (m, p, zero) = (bc(800_400), bc(200), Draw::Real(Real48::ZERO));
    let cap = |value| Draw::Random { n: 10000, value };
    assert!(panics(Commodity::Land, m, p, bc(2002), &mut ScriptedRolls::new(&[zero, cap(1)])).unwrap(), "2001 < 2002");
    assert!(!panics(Commodity::Land, m, p, bc(2002), &mut ScriptedRolls::new(&[zero, cap(2)])).unwrap(), "2002 is not below 2002");
    assert!(!panics(Commodity::Land, m, p, bc(2001), &mut ScriptedRolls::new(&[zero])).unwrap(), "2001 is not above T 2001");
}

#[test]
fn the_oil_cap_is_random_real_times_500000_plus_100000() {
    let (m, p, zero) = (bc(400_000), bc(2), Draw::Real(Real48::ZERO));
    assert!(panics(Commodity::Oil, m, p, bc(100_001), &mut ScriptedRolls::new(&[zero, zero])).unwrap());
    let half = Draw::Real(random_real_of(0x8000_0000));
    assert!(!panics(Commodity::Oil, m, p, bc(100_001), &mut ScriptedRolls::new(&[zero, half])).unwrap());
    assert!(!panics(Commodity::Oil, m, p, bc(100_000), &mut ScriptedRolls::new(&[zero])).unwrap(), "not above T");
}

#[test]
fn the_oil_cap_groups_as_the_listing() {
    let (m, p, zero) = (bc(400_000), bc(2), Draw::Real(Real48::ZERO));
    let cap = Draw::Real(random_real_of(0x8495_F3EF));
    let amount = bytes([0x93, 0x1a, 0x96, 0x91, 0x45, 0x2f]);
    assert!(!panics(Commodity::Oil, m, p, amount, &mut ScriptedRolls::new(&[zero, cap])).unwrap());
    let above = bytes([0x93, 0x1b, 0x96, 0x91, 0x45, 0x2f]);
    assert!(panics(Commodity::Oil, m, p, above, &mut ScriptedRolls::new(&[zero, cap])).unwrap());
}

#[test]
fn the_land_factor_groups_as_the_listing() {
    let f = panic_factor(Commodity::Land, &mut ScriptedRolls::new(&[Draw::Real(random_real_of(0xCDA6_68A7))])).unwrap();
    assert_eq!(f.to_bytes(), [0x82, 0xad, 0x57, 0x5d, 0xf7, 0x6b]);
}

#[test]
fn the_oil_factor_groups_as_the_listing() {
    let f = panic_factor(Commodity::Oil, &mut ScriptedRolls::new(&[Draw::Real(random_real_of(0xEFAA_6989))])).unwrap();
    assert_eq!(f.to_bytes(), [0x83, 0x60, 0x93, 0xe7, 0xdf, 0x19]);
}

#[test]
fn the_cost_is_affordable_at_equal_money() {
    assert!(affordable(bc(861), bc(287), bc(3)).unwrap());
    assert!(!affordable(bc(860), bc(287), bc(3)).unwrap());
}

#[test]
fn the_amount_bounds_are_the_listing_constants() {
    assert_eq!(Commodity::Land.max_amount().to_bytes(), [0xda, 0xf4, 0x27, 0x8f, 0xcb, 0x4e]);
    assert_eq!(Commodity::Oil.max_amount().to_bytes(), [0xde, 0xf9, 0x78, 0x39, 0x3f, 0x01]);
}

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

#[test]
fn the_panic_price_and_its_halving() {
    assert_eq!(panic_price(bc(30), bc(3)).unwrap(), bc(90));
    assert_eq!(calmed_price(bc(90)).unwrap(), bc(45));
}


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

#[test]
fn the_sale_limit_groups_as_the_listing() {
    let r = Draw::Real(random_real_of(0x403E_9A99));
    let l = bytes([0x8e, 0x8c, 0xeb, 0x2c, 0x57, 0x03]);
    assert!(!sale_panics(Commodity::Land, bc(13439), l, &mut ScriptedRolls::new(&[r])).unwrap());
    let above = bytes([0x8e, 0x8d, 0xeb, 0x2c, 0x57, 0x03]);
    let cap = Draw::Real(Real48::ZERO);
    assert!(sale_panics(Commodity::Land, bc(13439), above, &mut ScriptedRolls::new(&[r, cap])).unwrap());
}

#[test]
fn the_land_sale_cap_groups_as_the_listing() {
    let (zero, cap) = (Draw::Real(Real48::ZERO), Draw::Real(random_real_of(0x5706_BFA5)));
    let at = bytes([0x8d, 0x06, 0x3e, 0x8c, 0x8c, 0x14]);
    assert!(!sale_panics(Commodity::Land, bc(6000), at, &mut ScriptedRolls::new(&[zero, cap])).unwrap());
    let above = bytes([0x8d, 0x07, 0x3e, 0x8c, 0x8c, 0x14]);
    assert!(sale_panics(Commodity::Land, bc(6000), above, &mut ScriptedRolls::new(&[zero, cap])).unwrap());
}

#[test]
fn the_oil_sale_cap_groups_as_the_listing() {
    let (zero, cap) = (Draw::Real(Real48::ZERO), Draw::Real(random_real_of(0xBB8A_0B59)));
    let at = bytes([0x93, 0x6d, 0x3a, 0xf2, 0xad, 0x63]);
    assert!(!sale_panics(Commodity::Oil, bc(600_000), at, &mut ScriptedRolls::new(&[zero, cap])).unwrap());
    let above = bytes([0x93, 0x6e, 0x3a, 0xf2, 0xad, 0x63]);
    assert!(sale_panics(Commodity::Oil, bc(600_000), above, &mut ScriptedRolls::new(&[zero, cap])).unwrap());
}

#[test]
fn the_sale_factor_groups_as_the_listing() {
    let f = sale_factor(&mut ScriptedRolls::new(&[Draw::Real(random_real_of(0x7BEA_FE22))])).unwrap();
    assert_eq!(f.to_bytes(), [0x82, 0x80, 0x99, 0x3e, 0xf0, 0x5c]);
}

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

#[test]
fn the_holding_sells_at_equal_amount() {
    let mut player = Player { land: bc(84), oil: bc(177), ..Player::default() };
    assert!(holds(Commodity::Land, &mut player, bc(84)).unwrap());
    assert!(!holds(Commodity::Land, &mut player, bc(85)).unwrap());
    assert!(holds(Commodity::Oil, &mut player, bc(177)).unwrap());
    assert!(!holds(Commodity::Oil, &mut player, bc(178)).unwrap());
}

#[test]
fn the_sale_panic_price_and_its_doubling() {
    let fallen = sale_panic_price(bc(227), bytes([0x82, 0x40, 0x20, 0xac, 0xe3, 0x66])).unwrap();
    assert_eq!(fallen.to_bytes(), [0x86, 0x6a, 0xc4, 0x0a, 0xb0, 0x7b]);
    assert_eq!(sale_calmed_price(fallen).unwrap().to_bytes(), [0x87, 0x6a, 0xc4, 0x0a, 0xb0, 0x7b]);
}
