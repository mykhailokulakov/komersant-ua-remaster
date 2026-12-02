//! `spec/restaurant.md` R3, R5.2 to R5.7 and R6 (KOM-171 test cases 3 to 6, and the Real48 groupings of DR-3 § 4). Expected
//! bytes come from the original routines run by `remake/domain/tests/gen/rtl_emu.py`'s interpreter (1462:0992 add, 0998 sub,
//! 099E sqr, 09A4 mul, 09AA div), with inputs chosen so that the other grouping, named in each test, gives other bytes.
#[allow(dead_code)] // the shared fake
mod support;
use domain::real48::Real48;
use domain::restaurant::{bill, buy, gift, offer, shift, Offer};
use support::{random_real_of, Draw, ScriptedRolls};

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

fn bytes(hex: &str) -> Real48 {
    let mut b = [0u8; 6];
    for (i, byte) in b.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap();
    }
    Real48::from_bytes(b)
}

fn ratio(a: i32, b: i32) -> Real48 {
    int(a).div(int(b)).unwrap()
}

/// `U` of seed 18072E8Dh (7d 00 68 74 39 40), about 0.094.
fn u1() -> Draw {
    Draw::Real(random_real_of(0x1807_2E8D))
}
/// `U` of seed 9E3779B9h (80 00 b9 79 37 1e), about 0.62.
fn u2() -> Draw {
    Draw::Real(random_real_of(0x9E37_79B9))
}

/// R3: the gift is `AmountEvent((year_number * BC) * 500.0, -4.0, +1.0)`. BC = 200 / 11, year 3: A is 8f 18 5d 74 11 55, where
/// `BC * (3 * 500.0)` and `3 * (BC * 500.0)` give 8f 17 …; then `U * 4A + A` is added to the money.
#[test]
fn the_gift_is_bc_times_year_times_500_through_amount_event() {
    let mut money = int(1000);
    let amount = gift(ratio(200, 11), 3, &mut money, &mut ScriptedRolls::new(&[u1()])).unwrap();
    assert_eq!(amount, bytes("905971f48712"));
    assert_eq!(money, bytes("905971f46f16"));
}

/// Seed 1, about 2.3e-10: below every chance.
fn tiny() -> Draw {
    Draw::Real(random_real_of(1))
}

/// Case 3, the cap (R5.4). BC = 200 / 11, oil price 150 / 7, `Random(3)` = 1, so the price is (150 / 7) / 3 (83 93 24 49 92 64).
/// The barrels `(BC * 2000.0) * U + BC * 1000.0` cost more than 20000 / 7, so a second `U` (seed 0F0F0F0Fh, 7c 00 f0 f0 f0 70)
/// cuts them to `((money * U) / 3.0 + money / 50.0) / price` = 84 00 7d 7d 7d 7d. Every other grouping gives 84 ff 7c …:
/// `money * (U / 3.0)`, `U * (money / 3.0)`, each with the sum divided by the price or each term divided by it. The first `U`
/// is below BC * 0.005: stolen.
#[test]
fn barrels_that_cost_more_than_the_cash_are_cut_with_a_second_draw() {
    let draws = [tiny(), Draw::Random { n: 3, value: 1 }, u2(), Draw::Real(random_real_of(0x0F0F_0F0F))];
    let o = offer(ratio(200, 11), ratio(150, 7), ratio(20_000, 7), &mut ScriptedRolls::new(&draws)).unwrap();
    assert_eq!(o, Offer { stolen: true, price: bytes("839324499264"), barrels: bytes("84007d7d7d7d") });
}

/// Case 3: barrels within the cash keep the first formula, with no second draw: `(BC * 2000.0) * U + BC * 1000.0` = 90 26 0a c8
/// cf 1e, where `BC * (2000.0 * U)` and `(BC * U) * 2000.0` give 90 27 …. A `U` of 0.62 is not below BC * 0.005.
#[test]
fn barrels_within_the_cash_are_not_cut() {
    let draws = [u2(), Draw::Random { n: 3, value: 1 }, u2()];
    let o = offer(ratio(200, 11), ratio(150, 7), int(1_000_000), &mut ScriptedRolls::new(&draws)).unwrap();
    assert_eq!(o, Offer { stolen: false, price: bytes("839324499264"), barrels: bytes("90260ac8cf1e") });
}

/// Case 3, the zero count (05D0:0704-0747): with no money any lot costs more than the cash, the cut is 0 / price = 0, and a zero
/// count becomes 1.0.
#[test]
fn a_zero_count_becomes_one_barrel() {
    let draws = [u2(), Draw::Random { n: 3, value: 0 }, u2(), u1()];
    let o = offer(ratio(200, 7), ratio(150, 7), Real48::ZERO, &mut ScriptedRolls::new(&draws)).unwrap();
    assert_eq!(o.barrels, int(1));
}

/// Case 4 (R5.6): the purchase has no cash check. 100 barrels at 30 with 1000 in cash leave -2000; the oil goes up by 100. A lot
/// that is not stolen draws nothing and leaves the timer.
#[test]
fn the_purchase_has_no_cash_check() {
    let o = Offer { stolen: false, price: int(30), barrels: int(100) };
    let (mut timer, mut oil, mut money) = (4, int(5), int(1000));
    let cost = buy(&o, &mut timer, &mut oil, &mut money, &mut ScriptedRolls::new(&[])).unwrap();
    assert_eq!((cost, oil, money, timer), (int(3000), int(105), int(-2000), 4));
}

/// R5.6: a stolen lot first sets the stolen-oil timer to `Roll(10) + 6`, 7 to 16.
#[test]
fn a_stolen_lot_sets_the_timer_to_7_to_16() {
    let o = Offer { stolen: true, price: int(1), barrels: int(1) };
    for (value, want) in [(0, 7), (9, 16)] {
        let (mut timer, mut oil, mut money) = (0, int(0), int(0));
        buy(&o, &mut timer, &mut oil, &mut money, &mut ScriptedRolls::new(&[Draw::Random { n: 10, value }])).unwrap();
        assert_eq!(timer, want);
    }
}

/// Case 5 (R5.7): the shift is `(sum div 4) * 34` seconds; the four rolls sum to 4 to 12.
#[test]
fn the_shift_is_sum_div_4_times_34() {
    assert_eq!([3, 4, 7, 8, 11, 12].map(shift), [0, 34, 34, 68, 68, 102]);
}

/// `U` of seed ADF8E643h (80 00 43 e6 f8 2d), about 0.68.
fn u3() -> Draw {
    Draw::Real(random_real_of(0xADF8_E643))
}

/// R6: BC = 115 / 30, `half² = (BC / 2.0)²`; the bill is `(half² * 10.0) * U + half²` = 85 7a 1e 12 1c 65, where
/// `half² * (10.0 * U)` gives 85 79 … and `(half² * U) * 10.0` gives 85 78 …. Without a party or a jubilee it is taken from the
/// money, with one draw.
#[test]
fn a_plain_bill_is_taken_from_the_money() {
    let mut money = int(1000);
    let amount = bill(ratio(115, 30), false, &mut money, &mut ScriptedRolls::new(&[u3()])).unwrap();
    assert_eq!(amount, bytes("857a1e121c65"));
    assert_eq!(money, bytes("8a0c6f1fd772"));
}

/// R6 and E1: the festive bill's `B = money / 1000.0` is above 0, so the charge is `U * (money / 1000.0) + amount * 10.0`.
/// BC = 115 / 30 and U as above, money 6773714 / 3, second `U` of seed C78C281Dh: 8b 02 4e 49 cc 7f, where
/// `(U * money) / 1000.0` gives 8b 00 … and `(U / 1000.0) * money` gives 8b 01 ….
#[test]
fn a_festive_bill_scales_the_money_before_the_draw() {
    let mut money = ratio(6_773_714, 3);
    let amount = bill(ratio(115, 30), true, &mut money, &mut ScriptedRolls::new(&[u3(), Draw::Real(random_real_of(0xC78C_281D))])).unwrap();
    assert_eq!(amount, bytes("8b024e49cc7f"));
    assert_eq!(money, bytes("968121c9af09"));
}

/// Case 6 (R6): a party or jubilee bill is `AmountEvent(amount * 10.0, money / 1000.0, -1.0)`, a second draw: B = 1000 / 1000 =
/// 1 is above 0, so the charge is `U * 1 + 10 * amount` = 91 a7 f6 d2 d2 1b (B taken as `|B| * A` would give 91 fd …).
#[test]
fn a_festive_bill_goes_through_amount_event() {
    let mut money = int(1000);
    let amount = bill(ratio(200, 3), true, &mut money, &mut ScriptedRolls::new(&[u2(), u1()])).unwrap();
    assert_eq!(amount, bytes("91a7f6d2d21b"));
    assert_eq!(money, bytes("91a7f6d2de99"));
}
