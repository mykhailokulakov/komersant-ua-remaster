#[allow(dead_code)]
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

fn u1() -> Draw {
    Draw::Real(random_real_of(0x1807_2E8D))
}
fn u2() -> Draw {
    Draw::Real(random_real_of(0x9E37_79B9))
}

#[test]
fn the_gift_is_bc_times_year_times_500_through_amount_event() {
    let mut money = int(1000);
    let amount = gift(ratio(200, 11), 3, &mut money, &mut ScriptedRolls::new(&[u1()])).unwrap();
    assert_eq!(amount, bytes("905971f48712"));
    assert_eq!(money, bytes("905971f46f16"));
}

fn tiny() -> Draw {
    Draw::Real(random_real_of(1))
}

#[test]
fn barrels_that_cost_more_than_the_cash_are_cut_with_a_second_draw() {
    let draws = [tiny(), Draw::Random { n: 3, value: 1 }, u2(), Draw::Real(random_real_of(0x0F0F_0F0F))];
    let o = offer(ratio(200, 11), ratio(150, 7), ratio(20_000, 7), &mut ScriptedRolls::new(&draws)).unwrap();
    assert_eq!(o, Offer { stolen: true, price: bytes("839324499264"), barrels: bytes("84007d7d7d7d") });
}

#[test]
fn barrels_within_the_cash_are_not_cut() {
    let draws = [u2(), Draw::Random { n: 3, value: 1 }, u2()];
    let o = offer(ratio(200, 11), ratio(150, 7), int(1_000_000), &mut ScriptedRolls::new(&draws)).unwrap();
    assert_eq!(o, Offer { stolen: false, price: bytes("839324499264"), barrels: bytes("90260ac8cf1e") });
}

#[test]
fn a_zero_count_becomes_one_barrel() {
    let draws = [u2(), Draw::Random { n: 3, value: 0 }, u2(), u1()];
    let o = offer(ratio(200, 7), ratio(150, 7), Real48::ZERO, &mut ScriptedRolls::new(&draws)).unwrap();
    assert_eq!(o.barrels, int(1));
}

#[test]
fn the_purchase_has_no_cash_check() {
    let o = Offer { stolen: false, price: int(30), barrels: int(100) };
    let (mut timer, mut oil, mut money) = (4, int(5), int(1000));
    let cost = buy(&o, &mut timer, &mut oil, &mut money, &mut ScriptedRolls::new(&[])).unwrap();
    assert_eq!((cost, oil, money, timer), (int(3000), int(105), int(-2000), 4));
}

#[test]
fn a_stolen_lot_sets_the_timer_to_7_to_16() {
    let o = Offer { stolen: true, price: int(1), barrels: int(1) };
    for (value, want) in [(0, 7), (9, 16)] {
        let (mut timer, mut oil, mut money) = (0, int(0), int(0));
        buy(&o, &mut timer, &mut oil, &mut money, &mut ScriptedRolls::new(&[Draw::Random { n: 10, value }])).unwrap();
        assert_eq!(timer, want);
    }
}

#[test]
fn the_shift_is_sum_div_4_times_34() {
    assert_eq!([3, 4, 7, 8, 11, 12].map(shift), [0, 34, 34, 68, 68, 102]);
}

fn u3() -> Draw {
    Draw::Real(random_real_of(0xADF8_E643))
}

#[test]
fn a_plain_bill_is_taken_from_the_money() {
    let mut money = int(1000);
    let amount = bill(ratio(115, 30), false, &mut money, &mut ScriptedRolls::new(&[u3()])).unwrap();
    assert_eq!(amount, bytes("857a1e121c65"));
    assert_eq!(money, bytes("8a0c6f1fd772"));
}

#[test]
fn a_festive_bill_scales_the_money_before_the_draw() {
    let mut money = ratio(6_773_714, 3);
    let amount = bill(ratio(115, 30), true, &mut money, &mut ScriptedRolls::new(&[u3(), Draw::Real(random_real_of(0xC78C_281D))])).unwrap();
    assert_eq!(amount, bytes("8b024e49cc7f"));
    assert_eq!(money, bytes("968121c9af09"));
}

#[test]
fn a_festive_bill_goes_through_amount_event() {
    let mut money = int(1000);
    let amount = bill(ratio(200, 3), true, &mut money, &mut ScriptedRolls::new(&[u2(), u1()])).unwrap();
    assert_eq!(amount, bytes("91a7f6d2d21b"));
    assert_eq!(money, bytes("91a7f6d2de99"));
}
