mod support;
use domain::market::{hand_over, update_car_house_market, update_market_prices, Held, Market, MarketError};
use domain::start::Player;
use domain::real48::Real48Error;
use domain::real48::Real48;
use support::{Draw, ScriptedRolls};

fn n(v: i32) -> Real48 {
    Real48::from_i32(v)
}
fn num(r: Real48) -> i32 {
    r.round().unwrap()
}
const ZERO: Draw = Draw::Real(Real48::ZERO);
fn real(ax: u16, dx: u16) -> Draw {
    Draw::Real(Real48::from_regs(ax, 0, dx))
}
fn rnd(n: u16, value: u16) -> Draw {
    Draw::Random { n, value }
}
fn zero_draws(count: usize) -> Vec<Draw> {
    vec![ZERO; count]
}
fn run_market(rating: i32, car: u8, house: u8, script: &[Draw], m: &mut Market) {
    update_car_house_market(m, n(rating), car, house, &mut ScriptedRolls::new(script)).unwrap();
}

#[test]
fn catalogue_size_7_makes_28_draws() {
    let mut m = Market::default();
    run_market(15, 0, 0, &zero_draws(28), &mut m);
    assert_eq!(m.catalogue_size, 7);
    for k in 1..=7 {
        assert_eq!(num(m.car_price[k - 1]), 7000 * k as i32);
        assert_eq!(num(m.house_price[k - 1]), 5000 * k as i32);
    }
}

#[test]
fn catalogue_size_capped_at_11_makes_48_draws() {
    let mut m = Market::default();
    run_market(100, 0, 0, &zero_draws(48), &mut m);
    assert_eq!(m.catalogue_size, 11);
}

#[test]
fn player_items_raise_the_size() {
    let mut m = Market::default();
    run_market(15, 11, 0, &zero_draws(48), &mut m);
    assert_eq!(m.catalogue_size, 11);
    run_market(15, 0, 9, &zero_draws(38), &mut m);
    assert_eq!(m.catalogue_size, 9);
}

#[test]
fn row_8_draws_t_then_ra_rb_rc_rd() {
    let mut m = Market::default();
    let mut script = zero_draws(28);
    script.extend([real(0x7F, 0), real(0x80, 0), real(0x7D, 0), real(0x7E, 0), real(0x80, 0x4000)]);
    run_market(15, 8, 0, &script, &mut m);
    assert_eq!(m.catalogue_size, 8);
    assert_eq!(num(m.car_price[7]), 79141);
    assert_eq!(num(m.house_price[7]), 76875);
}

#[test]
fn rating_30_gives_size_8() {
    let mut m = Market::default();
    run_market(30, 0, 0, &zero_draws(33), &mut m);
    assert_eq!(m.catalogue_size, 8);
}

#[test]
fn size_is_a_wrapping_byte() {
    let mut m = Market::default();
    run_market(-200, 0, 0, &zero_draws(48), &mut m);
    assert_eq!(m.catalogue_size, 11);
    run_market(-120, 0, 0, &[], &mut m);
    assert_eq!(m.catalogue_size, 0);
    run_market(5000, 0, 0, &[], &mut m);
    assert_eq!(m.catalogue_size, 0);
}

#[test]
fn rating_out_of_the_longint_range_is_a_real48_error() {
    let mut m = Market::default();
    let huge = n(1_000_000_000).mul(n(1000)).unwrap();
    let e = update_car_house_market(&mut m, huge, 0, 0, &mut ScriptedRolls::new(&[]));
    assert_eq!(e, Err(MarketError::Real48(Real48Error::Invalid)));
}

#[test]
fn item_numbers_above_11_are_refused() {
    let mut m = Market::default();
    for (car, house) in [(12, 0), (0, 12), (255, 255)] {
        let e = update_car_house_market(&mut m, n(15), car, house, &mut ScriptedRolls::new(&[]));
        assert_eq!(e, Err(MarketError::ItemOutOfRange));
    }
}

#[test]
fn rows_above_size_stay_and_values_are_revalued() {
    let mut m = Market::default();
    m.car_broken = [1; 11];
    m.car_price[9] = n(777);
    m.house_value = n(5);
    run_market(15, 3, 0, &zero_draws(28), &mut m);
    assert_eq!(&m.car_broken, &[0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1]);
    assert_eq!(num(m.car_price[9]), 777);
    assert_eq!(num(m.car_value), 21000);
    assert_eq!(num(m.house_value), 5);
}

#[test]
fn month_12_land_reset_makes_5_draws() {
    let mut m = Market { land_price: n(100), oil_price: n(40), ..Market::default() };
    let mut r = ScriptedRolls::new(&[rnd(240, 0), rnd(200, 0), rnd(200, 30), rnd(24, 0), rnd(20, 0)]);
    update_market_prices(&mut m, 12, &mut r).unwrap();
    assert_eq!((num(m.land_price), num(m.oil_price)), (230, 40));
}

#[test]
fn land_above_800_and_oil_below_15_reset() {
    let mut m = Market { land_price: n(790), oil_price: n(20), ..Market::default() };
    let mut r = ScriptedRolls::new(&[rnd(240, 0), rnd(200, 100), rnd(200, 7), rnd(24, 0), rnd(20, 10), rnd(20, 5)]);
    update_market_prices(&mut m, 12, &mut r).unwrap();
    assert_eq!((num(m.land_price), num(m.oil_price)), (207, 25));
}

#[test]
fn land_below_150_and_oil_above_60_reset() {
    let mut m = Market { land_price: n(200), oil_price: n(59), ..Market::default() };
    let mut r = ScriptedRolls::new(&[rnd(240, 51), rnd(200, 0), rnd(200, 1), rnd(24, 3), rnd(20, 0), rnd(20, 2)]);
    update_market_prices(&mut m, 12, &mut r).unwrap();
    assert_eq!((num(m.land_price), num(m.oil_price)), (201, 22));
}

#[test]
fn boundaries_do_not_reset() {
    for (land, a, b, oil, c, d, want) in [(200, 50, 0, 55, 5, 0, (150, 60)), (700, 0, 100, 16, 0, 1, (800, 15))] {
        let mut m = Market { land_price: n(land), oil_price: n(oil), ..Market::default() };
        let mut r = ScriptedRolls::new(&[rnd(240, a), rnd(200, b), rnd(24, c), rnd(20, d)]);
        update_market_prices(&mut m, 12, &mut r).unwrap();
        assert_eq!((num(m.land_price), num(m.oil_price)), want);
    }
}

#[test]
fn one_past_the_limits_resets() {
    let mut m = Market { land_price: n(700), oil_price: n(60), ..Market::default() };
    let mut r = ScriptedRolls::new(&[rnd(240, 0), rnd(200, 101), rnd(200, 0), rnd(24, 1), rnd(20, 0), rnd(20, 0)]);
    update_market_prices(&mut m, 12, &mut r).unwrap();
    assert_eq!((num(m.land_price), num(m.oil_price)), (200, 20));
    let mut m = Market { land_price: n(200), oil_price: n(15), ..Market::default() };
    let mut r = ScriptedRolls::new(&[rnd(240, 0), rnd(200, 0), rnd(24, 0), rnd(20, 1), rnd(20, 3)]);
    update_market_prices(&mut m, 12, &mut r).unwrap();
    assert_eq!((num(m.land_price), num(m.oil_price)), (200, 23));
}

#[test]
fn month_products_are_16_bit() {
    let mut m = Market { land_price: n(200), oil_price: n(40), ..Market::default() };
    let mut r = ScriptedRolls::new(&[rnd(4, 0), rnd(200, 0), rnd(6554, 0), rnd(20, 0)]);
    update_market_prices(&mut m, 3277, &mut r).unwrap();
}

mod purchases {
    use super::n;
    use domain::market::{buy_car, buy_house, Market, MarketError, Purchase};
    use domain::real48::Real48;
    use domain::start::Player;

    fn s5() -> (Market, Player) {
        let mut m = Market { car_value: n(46029), house_value: n(6676), catalogue_size: 7, ..Market::default() };
        let cars = [7918, 19563, 27056, 39482, 46029, 57050, 65233];
        let houses = [6676, 15331, 16325, 27771, 31117, 44711, 35352];
        for i in 0..7 {
            m.car_price[i] = n(cars[i]);
            m.house_price[i] = n(houses[i]);
        }
        (m, Player { money: n(43375), car: 5, house_rooms: 1, ..Player::default() })
    }

    fn snapshot(m: &Market, p: &Player) -> String {
        format!("{m:?} {p:?}")
    }

    #[test]
    fn a_car_is_traded_in_at_its_stored_value() {
        let (mut m, mut p) = s5();
        assert_eq!(buy_car(&mut m, &mut p, 1), Ok(Purchase::Bought));
        assert_eq!((p.money, p.car, m.car_value), (n(81486), 1, n(7918)));
        assert_eq!((p.house_rooms, m.house_value), (1, n(6676)));
    }

    #[test]
    fn a_car_priced_at_cash_plus_value_is_refused() {
        let (mut m, mut p) = s5();
        m.car_price[2] = n(43375 + 46029);
        let before = snapshot(&m, &p);
        assert_eq!(buy_car(&mut m, &mut p, 3), Ok(Purchase::NotEnoughMoney));
        assert_eq!(snapshot(&m, &p), before);
        m.car_price[2] = n(43375 + 46029 - 1);
        assert_eq!(buy_car(&mut m, &mut p, 3), Ok(Purchase::Bought));
        assert_eq!((p.money, p.car), (n(1), 3));
    }

    #[test]
    fn a_broken_model_is_refused_first() {
        let (mut m, mut p) = s5();
        m.car_broken[0] = 1;
        m.car_broken[6] = 1;
        m.car_price[6] = n(1_000_000);
        let before = snapshot(&m, &p);
        assert_eq!(buy_car(&mut m, &mut p, 1), Ok(Purchase::Broken));
        assert_eq!(buy_car(&mut m, &mut p, 7), Ok(Purchase::Broken));
        assert_eq!(snapshot(&m, &p), before);
    }

    #[test]
    fn a_player_without_a_car_buys_one() {
        let (mut m, mut p) = s5();
        m.car_value = Real48::ZERO;
        p.car = 0;
        assert_eq!(buy_car(&mut m, &mut p, 2), Ok(Purchase::Bought));
        assert_eq!((p.money, p.car, m.car_value), (n(43375 - 19563), 2, n(19563)));
    }

    #[test]
    fn a_house_is_traded_in_at_its_stored_value() {
        let (mut m, mut p) = s5();
        assert_eq!(buy_house(&mut m, &mut p, 6), Ok(Purchase::Bought));
        assert_eq!((p.money, p.house_rooms, m.house_value), (n(5340), 6, n(44711)));
        assert_eq!((p.car, m.car_value), (5, n(46029)));
    }

    #[test]
    fn a_refused_house_leaves_the_house_unchanged() {
        let (mut m, mut p) = s5();
        m.house_price[3] = n(43375 + 6676);
        assert_eq!(buy_house(&mut m, &mut p, 4), Ok(Purchase::NotEnoughMoney));
        assert_eq!((p.money, p.house_rooms, m.house_value), (n(43375), 1, n(6676)));
    }

    #[test]
    fn the_rebuild_after_a_refused_house_prices_the_old_house() {
        let rebuild = |m: &mut Market, p: &Player| {
            domain::market::update_car_house_market(m, n(30), p.car, p.house_rooms, &mut super::support::ScriptedRolls::new(&super::zero_draws(33))).unwrap()
        };
        let (mut m, mut p) = s5();
        m.house_price[3] = n(43375 + 6676);
        let (mut untouched, q) = (m, p);
        buy_house(&mut m, &mut p, 4).unwrap();
        rebuild(&mut m, &p);
        rebuild(&mut untouched, &q);
        assert_eq!(snapshot(&m, &p), snapshot(&untouched, &q));
    }

    #[test]
    fn the_car_trade_in_groups_as_the_original() {
        let third = Real48::from_bytes([0x7f, 0xab, 0xaa, 0xaa, 0xaa, 0x2a]);
        let mut m = Market { car_value: n(70000), ..Market::default() };
        m.car_price[0] = n(7918);
        let mut p = Player { money: third, ..Player::default() };
        assert_eq!(buy_car(&mut m, &mut p, 1), Ok(Purchase::Bought));
        assert_eq!(p.money.to_bytes(), [0x90, 0x56, 0x55, 0x55, 0x82, 0x72]);
    }

    #[test]
    fn the_house_trade_in_groups_as_the_original() {
        let third = Real48::from_bytes([0x7f, 0xab, 0xaa, 0xaa, 0xaa, 0x2a]);
        let mut m = Market { house_value: n(70000), ..Market::default() };
        m.house_price[0] = n(44711);
        let mut p = Player { money: third, ..Player::default() };
        assert_eq!(buy_house(&mut m, &mut p, 1), Ok(Purchase::Bought));
        assert_eq!(p.money.to_bytes(), [0x8f, 0xac, 0xaa, 0xaa, 0x92, 0x45]);
    }

    #[test]
    fn an_item_outside_the_rows_is_an_error() {
        let (mut m, mut p) = s5();
        assert_eq!(buy_car(&mut m, &mut p, 0), Err(MarketError::ItemOutOfRange));
        assert_eq!(buy_house(&mut m, &mut p, 12), Err(MarketError::ItemOutOfRange));
    }
}

mod affordability {
    use super::n;
    use domain::market::{buy_car, buy_house, Market, Purchase};
    use domain::real48::Real48;
    use domain::start::Player;

    fn case() -> (Market, Player) {
        let mut m = Market { car_value: n(61381), house_value: n(61381), ..Market::default() };
        m.car_price[0] = n(70042);
        m.house_price[0] = n(70042);
        (m, Player { money: Real48::from_bytes([0x8e, 0x01, 0x00, 0x00, 0x54, 0x07]), ..Player::default() })
    }

    #[test]
    fn the_car_compare_adds_before_it_compares() {
        let (mut m, mut p) = case();
        assert_eq!(buy_car(&mut m, &mut p, 1), Ok(Purchase::NotEnoughMoney));
        assert_eq!((p.car, m.car_value), (0, n(61381)));
    }

    #[test]
    fn the_house_compare_adds_before_it_compares() {
        let (mut m, mut p) = case();
        assert_eq!(buy_house(&mut m, &mut p, 1), Ok(Purchase::NotEnoughMoney));
        assert_eq!((p.house_rooms, m.house_value), (0, n(61381)));
    }
}

mod insurance {
    use super::n;
    use super::support::{random_real_of, Draw, ScriptedRolls};
    use domain::market::{insurance_offer, insurance_percent};
    use domain::real48::Real48;

    fn bytes(hex: &str) -> Real48 {
        let mut b = [0u8; 6];
        for (i, v) in b.iter_mut().enumerate() {
            *v = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap();
        }
        Real48::from_bytes(b)
    }

    fn offer(value: i32, seed: u32) -> (Real48, u8) {
        let mut r = ScriptedRolls::new(&[Draw::Real(random_real_of(seed))]);
        let o = insurance_offer(n(value), &mut r).unwrap();
        r.finish();
        o
    }

    #[test]
    fn checklist_s5_premium_and_percent() {
        let (premium, percent) = offer(7918, 0xE20D_ACA0);
        assert_eq!(premium, bytes("8cc091d8bb1e"));
        assert_eq!(premium.round(), Ok(2540));
        assert_eq!(percent, 102);
    }

    #[test]
    fn checklist_s11_premium() {
        assert_eq!(offer(44711, 0xE20D_ACA0).0, bytes("8ec3a6281560"));
    }

    #[test]
    fn the_premium_groups_as_the_original() {
        assert_eq!(offer(60294, 0x570A_3D83).0, bytes("8e0d6d8f492e"));
    }

    #[test]
    fn the_percent_groups_as_the_original() {
        let (premium, percent) = offer(4632, 0xBFE9_8F8D);
        assert_eq!(premium, bytes("8b6151b66926"));
        assert_eq!(insurance_percent(premium, n(4632)), Ok(bytes("878b099e7b45")));
        assert_eq!(percent, 99);
    }
}

#[test]
fn a_hand_over_keeps_each_players_values_and_flags() {
    let mut m = Market { car_value: n(22099), house_value: n(30524), car_insured: true, house_insured: false, ..Market::default() };
    m.held[1] = Held { car_value: n(8193), house_value: n(999), car_insured: false, house_insured: true };
    let b = Player { rating: n(15), car: 2, house_rooms: 0, ..Player::default() };
    hand_over(&mut m, 0, 1, &b, &mut ScriptedRolls::new(&zero_draws(28))).unwrap();
    assert_eq!(num(m.car_value), 14000, "b's car 2 at b's rebuilt price");
    assert_eq!(num(m.house_value), 999, "b has no house: his own value comes back, not a's 30524");
    assert_eq!((m.car_insured, m.house_insured), (false, true), "b's own flags, not a's");
    assert_eq!((m.catalogue_size, num(m.house_price[6])), (7, 35000), "the lists are b's");
    assert_eq!(m.held[0], Held { car_value: n(22099), house_value: n(30524), car_insured: true, house_insured: false }, "a's kept");
}
