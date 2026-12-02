//! KOM-102: `UpdateCarHouseMarket` and `UpdateMarketPrices` (`spec/market.md` 11-19). Expected values are exact integers worked
//! out by hand from the rule's formulas, not by the code under test.
mod support;
use domain::market::{update_car_house_market, update_market_prices, Market, MarketError};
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

// market.md 12, test case 1: catalogue_size 7 makes 28 draws (4M + max(0, M - 7)).
#[test]
fn catalogue_size_7_makes_28_draws() {
    let mut m = Market::default();
    run_market(15, 0, 0, &zero_draws(28), &mut m);
    assert_eq!(m.catalogue_size, 7);
    for k in 1..=7 {
        assert_eq!(num(m.car_price[k - 1]), 7000 * k as i32);
        assert_eq!(num(m.house_price[k - 1]), 5000 * k as i32); // 1000k * 15 / 3
    }
}

// market.md 12: cap at 11, 4*11 + 4 draws.
#[test]
fn catalogue_size_capped_at_11_makes_48_draws() {
    let mut m = Market::default();
    run_market(100, 0, 0, &zero_draws(48), &mut m);
    assert_eq!(m.catalogue_size, 11);
}

// market.md 12: a cap followed by two raises.
#[test]
fn player_items_raise_the_size() {
    let mut m = Market::default();
    run_market(15, 11, 0, &zero_draws(48), &mut m);
    assert_eq!(m.catalogue_size, 11);
    run_market(15, 0, 9, &zero_draws(38), &mut m); // 4*9 + 2
    assert_eq!(m.catalogue_size, 9);
}

// market.md 13: draw order t, Ra, Rb, Rc, Rd for k >= 8; t = RandomReal + 1.0. Every draw has its own value, so moving or swapping
// any of them changes a price (checked by mutation, PR-102).
#[test]
fn row_8_draws_t_then_ra_rb_rc_rd() {
    let mut m = Market::default();
    let mut script = zero_draws(28);
    // t = 0.25 + 1; Ra = 0.5, Rb = 0.0625, Rc = 0.125, Rd = 0.75
    script.extend([real(0x7F, 0), real(0x80, 0), real(0x7D, 0), real(0x7E, 0), real(0x80, 0x4000)]);
    run_market(15, 8, 0, &script, &mut m);
    assert_eq!(m.catalogue_size, 8);
    // car: (7000*8 + Rb*(7*3000) + Ra*3000*8/2) * 1.25 = (56000 + 1312.5 + 6000) * 1.25 = 79140.625
    assert_eq!(num(m.car_price[7]), 79141);
    // house: (((1000*8 + Rd*(7*800)) + Rc*800) * 15 / 3) * 1.25 = (8000 + 4200 + 100) * 5 * 1.25 = 76875
    assert_eq!(num(m.house_price[7]), 76875);
}

// A rating of 30 is 1.5 after the division and rounds up to 2: size 8 (a divisor of 20.125 would give 7).
#[test]
fn rating_30_gives_size_8() {
    let mut m = Market::default();
    run_market(30, 0, 0, &zero_draws(33), &mut m); // 4*8 + 1
    assert_eq!(m.catalogue_size, 8);
}

// The size is a Byte: round(rating / 20) + 6 wraps modulo 256 before the cap (0DB6:100C-0DB6:1012).
#[test]
fn size_is_a_wrapping_byte() {
    let mut m = Market::default();
    run_market(-200, 0, 0, &zero_draws(48), &mut m); // -10 + 6 = -4 = 252, capped to 11
    assert_eq!(m.catalogue_size, 11);
    run_market(-120, 0, 0, &[], &mut m); // 0 rows, no draw
    assert_eq!(m.catalogue_size, 0);
    run_market(5000, 0, 0, &[], &mut m); // 250 + 6 = 256 = 0
    assert_eq!(m.catalogue_size, 0);
}

#[test]
fn rating_out_of_the_longint_range_is_a_real48_error() {
    let mut m = Market::default();
    let huge = n(1_000_000_000).mul(n(1000)).unwrap();
    let e = update_car_house_market(&mut m, huge, 0, 0, &mut ScriptedRolls::new(&[]));
    assert_eq!(e, Err(MarketError::Real48(Real48Error::Invalid)));
}

// An item number above the 11 rows is an error and makes no draw (the original writes past its array; unreachable in play).
#[test]
fn item_numbers_above_11_are_refused() {
    let mut m = Market::default();
    for (car, house) in [(12, 0), (0, 12), (255, 255)] {
        let e = update_car_house_market(&mut m, n(15), car, house, &mut ScriptedRolls::new(&[]));
        assert_eq!(e, Err(MarketError::ItemOutOfRange));
    }
}

// market.md 13, 14: rows above the size keep price and flag; the player's values are revalued only if they hold the item.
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

// market.md 16-17, test case 2: month = 12, the land reset fires, the oil reset does not: 5 draws.
#[test]
fn month_12_land_reset_makes_5_draws() {
    let mut m = Market { land_price: n(100), oil_price: n(40), ..Market::default() };
    let mut r = ScriptedRolls::new(&[rnd(240, 0), rnd(200, 0), rnd(200, 30), rnd(24, 0), rnd(20, 0)]);
    update_market_prices(&mut m, 12, &mut r).unwrap();
    assert_eq!((num(m.land_price), num(m.oil_price)), (230, 40));
}

// Test case 3: above 800.0 and below 15.0 reset; 6 draws.
#[test]
fn land_above_800_and_oil_below_15_reset() {
    let mut m = Market { land_price: n(790), oil_price: n(20), ..Market::default() };
    let mut r = ScriptedRolls::new(&[rnd(240, 0), rnd(200, 100), rnd(200, 7), rnd(24, 0), rnd(20, 10), rnd(20, 5)]);
    update_market_prices(&mut m, 12, &mut r).unwrap();
    assert_eq!((num(m.land_price), num(m.oil_price)), (207, 25));
}

// Test case 3: below 150.0 on land, above 60.0 on oil.
#[test]
fn land_below_150_and_oil_above_60_reset() {
    let mut m = Market { land_price: n(200), oil_price: n(59), ..Market::default() };
    let mut r = ScriptedRolls::new(&[rnd(240, 51), rnd(200, 0), rnd(200, 1), rnd(24, 3), rnd(20, 0), rnd(20, 2)]);
    update_market_prices(&mut m, 12, &mut r).unwrap();
    assert_eq!((num(m.land_price), num(m.oil_price)), (201, 22));
}

// The tests are strict: 150.0, 800.0, 15.0 and 60.0 stay; 4 draws.
#[test]
fn boundaries_do_not_reset() {
    for (land, a, b, oil, c, d, want) in [(200, 50, 0, 55, 5, 0, (150, 60)), (700, 0, 100, 16, 0, 1, (800, 15))] {
        let mut m = Market { land_price: n(land), oil_price: n(oil), ..Market::default() };
        let mut r = ScriptedRolls::new(&[rnd(240, a), rnd(200, b), rnd(24, c), rnd(20, d)]);
        update_market_prices(&mut m, 12, &mut r).unwrap();
        assert_eq!((num(m.land_price), num(m.oil_price)), want);
    }
}

// One step past each limit resets: 801.0, 61.0 and 14.0.
#[test]
fn one_past_the_limits_resets() {
    let mut m = Market { land_price: n(700), oil_price: n(60), ..Market::default() };
    let mut r = ScriptedRolls::new(&[rnd(240, 0), rnd(200, 101), rnd(200, 0), rnd(24, 1), rnd(20, 0), rnd(20, 0)]);
    update_market_prices(&mut m, 12, &mut r).unwrap(); // land 801, oil 61
    assert_eq!((num(m.land_price), num(m.oil_price)), (200, 20));
    let mut m = Market { land_price: n(200), oil_price: n(15), ..Market::default() };
    let mut r = ScriptedRolls::new(&[rnd(240, 0), rnd(200, 0), rnd(24, 0), rnd(20, 1), rnd(20, 3)]);
    update_market_prices(&mut m, 12, &mut r).unwrap(); // oil 14
    assert_eq!((num(m.land_price), num(m.oil_price)), (200, 23));
}

// Test case 4: month * 20 and month * 2 are 16-bit products: 3277 * 20 = 65540 -> 4, 3277 * 2 = 6554.
#[test]
fn month_products_are_16_bit() {
    let mut m = Market { land_price: n(200), oil_price: n(40), ..Market::default() };
    let mut r = ScriptedRolls::new(&[rnd(4, 0), rnd(200, 0), rnd(6554, 0), rnd(20, 0)]);
    update_market_prices(&mut m, 3277, &mut r).unwrap();
}

// KOM-243 (MK1): the purchases, `market.md` rules 5 to 7. They take no `Rolls`, so they cannot draw. The expected values are the
// checklist's worked values (`spec/checklist.md` line 102, S5, observed on the stand; line 188, S11, predicted), not by the
// code under test.
mod purchases {
    use super::n;
    use domain::market::{buy_car, buy_house, Market, MarketError, Purchase};
    use domain::real48::Real48;
    use domain::start::Player;

    /// The checklist S5 player: 43375 cash, car 5 at 46029, one room at 6676.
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

    /// Rule 6: `7918 < 43375 + 46029`, so cash 43375 + 46029 - 7918 = 81486 (checklist S5, line 102).
    #[test]
    fn a_car_is_traded_in_at_its_stored_value() {
        let (mut m, mut p) = s5();
        assert_eq!(buy_car(&mut m, &mut p, 1), Ok(Purchase::Bought));
        assert_eq!((p.money, p.car, m.car_value), (n(81486), 1, n(7918)));
        assert_eq!((p.house_rooms, m.house_value), (1, n(6676)));
    }

    /// Rule 6, strict `<` (0000:2CEB): a price equal to cash + `car_value` is refused and changes nothing; one less is bought.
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

    /// Rule 5: a broken model is refused before the money test, whether or not the player could pay.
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

    /// G15: after E14 (`car_value` 0, no car) a car is bought with the cash alone.
    #[test]
    fn a_player_without_a_car_buys_one() {
        let (mut m, mut p) = s5();
        m.car_value = Real48::ZERO;
        p.car = 0;
        assert_eq!(buy_car(&mut m, &mut p, 2), Ok(Purchase::Bought));
        assert_eq!((p.money, p.car, m.car_value), (n(43375 - 19563), 2, n(19563)));
    }

    /// Rule 7: `44711 < 43375 + 6676`, so cash 43375 + 6676 - 44711 = 5340 (checklist S11's prediction, line 188).
    #[test]
    fn a_house_is_traded_in_at_its_stored_value() {
        let (mut m, mut p) = s5();
        assert_eq!(buy_house(&mut m, &mut p, 6), Ok(Purchase::Bought));
        assert_eq!((p.money, p.house_rooms, m.house_value), (n(5340), 6, n(44711)));
        assert_eq!((p.car, m.car_value), (5, n(46029)));
    }

    /// F-1: the room count is stored before the money test, so a refused house leaves it at the row; cash and `house_value`
    /// stay. A price equal to cash + `house_value` is refused (strict, 0000:2E47).
    #[test]
    fn a_refused_house_keeps_the_room_count_of_the_row() {
        let (mut m, mut p) = s5();
        m.house_price[3] = n(43375 + 6676);
        assert_eq!(buy_house(&mut m, &mut p, 4), Ok(Purchase::NotEnoughMoney));
        assert_eq!((p.money, p.house_rooms, m.house_value), (n(43375), 4, n(6676)));
    }

    /// Rule 6's two steps, `(cash + car_value) - car_price`, pinned with bytes from the original routines run by `rtl_emu.py`
    /// (1462:0992 add, 0998 sub): cash 1/3 (7f ab aa aa aa 2a), value 70000, price 7918 give 90 56 55 55 82 72;
    /// `cash + (value - price)` and `cash - (price - value)` give 90 55 ...
    #[test]
    fn the_car_trade_in_groups_as_the_original() {
        let third = Real48::from_bytes([0x7f, 0xab, 0xaa, 0xaa, 0xaa, 0x2a]);
        let mut m = Market { car_value: n(70000), ..Market::default() };
        m.car_price[0] = n(7918);
        let mut p = Player { money: third, ..Player::default() };
        assert_eq!(buy_car(&mut m, &mut p, 1), Ok(Purchase::Bought));
        assert_eq!(p.money.to_bytes(), [0x90, 0x56, 0x55, 0x55, 0x82, 0x72]);
    }

    /// Rule 7's two steps, as above: cash 1/3, value 70000, price 44711 give 8f ac aa aa 92 45; the other groupings 8f ab ...
    #[test]
    fn the_house_trade_in_groups_as_the_original() {
        let third = Real48::from_bytes([0x7f, 0xab, 0xaa, 0xaa, 0xaa, 0x2a]);
        let mut m = Market { house_value: n(70000), ..Market::default() };
        m.house_price[0] = n(44711);
        let mut p = Player { money: third, ..Player::default() };
        assert_eq!(buy_house(&mut m, &mut p, 1), Ok(Purchase::Bought));
        assert_eq!(p.money.to_bytes(), [0x8f, 0xac, 0xaa, 0xaa, 0x92, 0x45]);
    }

    /// Items are 1..11; the cursor never gives another.
    #[test]
    fn an_item_outside_the_rows_is_an_error() {
        let (mut m, mut p) = s5();
        assert_eq!(buy_car(&mut m, &mut p, 0), Err(MarketError::ItemOutOfRange));
        assert_eq!(buy_house(&mut m, &mut p, 12), Err(MarketError::ItemOutOfRange));
    }
}

// KOM-243 review round 1, SPEC 1: rule 1d pins of the affordability compare `price < cash + value`. Operands from the tech lead's
// rtl_emu.py run, re-run here (1462:0992 add, 09B4 cmp): cash 8661 plus one ulp (8e 01 00 00 54 07) + value 61381 rounds to
// 91 00 00 00 cd 08, which is the price 70042 itself, so the original's compare gives "equal" and refuses; `price - value < cash`
// gives "less" (8e 00 00 00 54 07 against 8e 01 ...) and would buy.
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
        assert_eq!((p.house_rooms, m.house_value), (1, n(61381)));
    }
}

/// KOM-250 (MK2): rules 8 and 10, F-2. The expected bytes are the original's RealAdd/Mul/Div/Round (1462:0992, 09A4, 09AA,
/// 09C4) run by `remake/domain/tests/gen/rtl_emu.py` on the same operands, in the listing's order (0000:2F34-2FC0).
mod insurance {
    use super::n;
    use super::support::{random_real_of, Draw, ScriptedRolls};
    use domain::market::{charge_premium, insurance_offer, insurance_percent, Market};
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

    /// Checklist S5 (`spec/checklist.md` line 103): car 7918 and draw 88 of seed 12345678h, seed E20DACA0h = 0.88302, give the
    /// premium 2539.74 (8c c0 91 d8 bb 1e) and the percent 102; the box rounds it to «2540» (observed). One draw.
    #[test]
    fn checklist_s5_premium_and_percent() {
        let (premium, percent) = offer(7918, 0xE20D_ACA0);
        assert_eq!(premium, bytes("8cc091d8bb1e"));
        assert_eq!(premium.round(), Ok(2540));
        assert_eq!(percent, 102);
    }

    /// Checklist S11 (line 190): the 6-room house at 44711 with the same draw gives 14341.29 (8e c3 a6 28 15 60).
    #[test]
    fn checklist_s11_premium() {
        assert_eq!(offer(44711, 0xE20D_ACA0).0, bytes("8ec3a6281560"));
    }

    /// The premium's grouping: V 60294, seed 570A3D83h gives 8e 0d 6d 8f 49 2e; `V * (r / 4 + 1 / 10)` gives 8e 0e …. (`(r * V) / 4`
    /// is the same bytes as `r * (V / 4)`: a division by 4 only moves the exponent.)
    #[test]
    fn the_premium_groups_as_the_original() {
        assert_eq!(offer(60294, 0x570A_3D83).0, bytes("8e0d6d8f492e"));
    }

    /// The percent's grouping: V 4632, seed BFE98F8Dh gives the premium 8b 61 51 b6 69 26 and `(100 * premium) / V + 70` =
    /// 87 8b 09 9e 7b 45 (Round 99). `100 * (premium / V)`, `(100 / V) * premium` and `premium / (V / 100)`, each + 70, all give
    /// 87 8a …, so the pin is on the value before `Round` (rtl_emu.py, the review round 1 lens's input).
    #[test]
    fn the_percent_groups_as_the_original() {
        let (premium, percent) = offer(4632, 0xBFE9_8F8D);
        assert_eq!(premium, bytes("8b6151b66926"));
        assert_eq!(insurance_percent(premium, n(4632)), Ok(bytes("878b099e7b45")));
        assert_eq!(percent, 99);
    }

    /// Rule 10 and F-2: either flag charges the premium, whichever kind was bought; neither leaves the cash.
    #[test]
    fn either_flag_charges_the_premium() {
        let premium = bytes("8cc091d8bb1e");
        for (car, house, want) in [(false, false, n(81486)), (true, false, n(81486).sub(premium).unwrap()), (false, true, n(81486).sub(premium).unwrap()), (true, true, n(81486).sub(premium).unwrap())] {
            let m = Market { car_insured: car, house_insured: house, ..Market::default() };
            let mut cash = n(81486);
            charge_premium(&m, &mut cash, premium).unwrap();
            assert_eq!(cash, want, "car_insured {car}, house_insured {house}");
        }
    }
}
