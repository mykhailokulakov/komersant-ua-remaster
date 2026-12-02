//! UC6: the term ends the tick pays, `spec/bank.md` rules 16 to 18. UC7: the month end's interest, rate offers and
//! `borrow_count`, rules 13 to 15. UC8: the visit's credit and money lent, rules 5 to 12. Expected Real48 bytes come from the original routines run by `rtl_emu.py`'s interpreter
//! (`step`, `long_real`, `RealRound` 1462:09C4), chained in the listing's order.
mod support;
use domain::bank::{
    add_interest, collect_lent_due, fill_credit_slot, halve_borrow_count, lend, may_borrow, may_lend, new_rate_offers, offer_sum, pay_credit_due,
    pay_out_credit, raise_credit_rate, refuses_credit, term_end_month, Accounts, Loan,
};
use domain::calendar::Date;
use domain::real48::Real48;
use domain::start::Rates;
use support::{random_real_of, Draw, ScriptedRolls};

fn bytes(hex: &str) -> [u8; 6] {
    let v: Vec<u8> = (0..6).map(|k| u8::from_str_radix(&hex[2 * k..2 * k + 2], 16).unwrap()).collect();
    v.try_into().unwrap()
}

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}
const APRIL_11: Date = Date { day_of_month: 11, month: 4, year: 2000 };

/// Rule 16: every slot starts empty.
#[test]
fn accounts_start_empty() {
    let a = Accounts::default();
    assert_eq!((a.credit_total, a.lent_total), (Real48::ZERO, Real48::ZERO));
    assert!(a.credit_due_day.iter().chain(&a.lent_due_day).all(|&d| d == 0));
    assert!(a.credit_balance.iter().chain(&a.lent_balance).all(|b| *b == Real48::ZERO));
}

fn credit_in_april(balance: i32, day: u16) -> Accounts {
    let mut a = Accounts { credit_total: int(balance + 1000), ..Accounts::default() };
    a.credit_balance[3] = int(balance);
    a.credit_due_day[3] = day;
    a.credit_rate[3] = 9;
    a
}

/// Rule 17: the April slot due on the 11th is paid from money and from the total; balance and day cleared, the rate byte kept.
#[test]
fn credit_due_today_is_paid() {
    let mut a = credit_in_april(5000, 11);
    let mut money = int(8000);
    assert!(!pay_credit_due(&mut a, &mut money, &APRIL_11).unwrap());
    assert_eq!((money, a.credit_total, a.credit_balance[3], a.credit_due_day[3], a.credit_rate[3]), (int(3000), int(1000), Real48::ZERO, 0, 9));
}

/// Rule 17: the bankruptcy test follows a payment that leaves money below 0.0; 0.0 itself is not below.
#[test]
fn credit_payment_below_zero_is_a_bankruptcy() {
    let mut money = int(4999);
    assert!(pay_credit_due(&mut credit_in_april(5000, 11), &mut money, &APRIL_11).unwrap());
    assert_eq!(money, int(-1));
    let mut money = int(5000);
    assert!(!pay_credit_due(&mut credit_in_april(5000, 11), &mut money, &APRIL_11).unwrap());
}

/// Rules 17 and 18 test only the slot of the current month and equality of the day (fault 2), and a slot not due changes nothing,
/// even with money already below 0.0.
#[test]
fn slots_not_due_change_nothing() {
    for (day, month) in [(12, 4), (10, 4), (11, 5)] {
        let date = Date { day_of_month: day, month, year: 2000 };
        let (mut a, mut money) = (credit_in_april(5000, 11), int(-7));
        a.lent_balance[3] = int(300);
        a.lent_due_day[3] = 11;
        let before = a;
        assert!(!pay_credit_due(&mut a, &mut money, &date).unwrap());
        collect_lent_due(&mut a, &mut money, &date).unwrap();
        assert_eq!((a, money), (before, int(-7)));
    }
}

/// Rule 18: money lent comes back with the stored balance; the total goes down; balance and day cleared; no bankruptcy test.
#[test]
fn lent_due_today_comes_back() {
    let mut a = Accounts { lent_total: int(700), ..Accounts::default() };
    a.lent_balance[3] = int(300);
    a.lent_due_day[3] = 11;
    a.lent_rate[3] = 7;
    let mut money = int(-1000);
    collect_lent_due(&mut a, &mut money, &APRIL_11).unwrap();
    assert_eq!((money, a.lent_total, a.lent_balance[3], a.lent_due_day[3], a.lent_rate[3]), (int(-700), int(400), Real48::ZERO, 0, 7));
}

/// Rule 13: the totals are cleared and rebuilt from the slots above 0.0, each with a month of interest. 12344 at 9 percent is
/// `(9 * 12344) / 100.0 + 12344` = 8e3e0ad73b52 (0000:0BD2-0C94); the grouping `9 * (12344 / 100.0) + 12344` gives 8e3d0ad73b52.
#[test]
fn interest_rebuilds_both_totals() {
    let mut a = Accounts { credit_total: int(999), lent_total: int(888), ..Accounts::default() };
    a.credit_balance[0] = int(12344);
    a.credit_rate[0] = 9;
    a.credit_balance[1] = int(-5); // a balance not above 0.0 earns nothing and is not counted
    a.credit_rate[1] = 9;
    a.lent_balance[11] = int(22222);
    a.lent_rate[11] = 7;
    add_interest(&mut a).unwrap();
    let with_interest = bytes("8e3e0ad73b52");
    assert_eq!((a.credit_balance[0].to_bytes(), a.credit_total.to_bytes()), (with_interest, with_interest));
    let lent = bytes("8fe17a14c339"); // 22222 at 7 percent, rtl_emu.py (KOM-136 r2 QUAL 4: other values than the credit's)
    assert_eq!((a.lent_balance[11].to_bytes(), a.lent_total.to_bytes()), (lent, lent));
    assert_eq!((a.credit_balance[1], a.credit_rate[1]), (int(-5), 9));
}

/// Rule 13: with no balance both totals become 0.0.
#[test]
fn interest_with_no_balance_clears_the_totals() {
    let mut a = Accounts { credit_total: int(999), lent_total: int(888), ..Accounts::default() };
    add_interest(&mut a).unwrap();
    assert_eq!((a.credit_total, a.lent_total), (Real48::ZERO, Real48::ZERO));
}

/// BC after the first tick of the seed-12345678h run (expect.tsv, DS:44DA).
const BC: &str = "842e60a58b72";

fn rates() -> Rates {
    Rates { house_fee: Real48::ZERO, land_fee: Real48::ZERO, income_tax: int(3), credit_percent: 8, lent_percent: 16, car_insurance_percent: 50, house_insurance_percent: 50 }
}

/// Rule 14 and S3.3: in January after the first year end the seed's draws 77 to 80 (seeds 33615B7Dh, F7FB3D72h, DF26FB3Bh,
/// 27255428h) give lent 7 and credit 9, the panel of checklist S1. The credit sum is 83f0820abb46; the grouping
/// `(R1*(A/3) + R2*(A/8)) + A/10` gives 83f1820abb46.
#[test]
fn rate_offers_use_the_listing_order_and_grouping() {
    let a = Real48::from_bytes(bytes(BC));
    let draws: Vec<Draw> = [0x3361_5B7D, 0xF7FB_3D72, 0xDF26_FB3B, 0x2725_5428].iter().map(|&s| Draw::Real(random_real_of(s))).collect();
    let mut r = ScriptedRolls::new(&draws);
    let mut rates = rates();
    new_rate_offers(&mut rates, a, 1, &mut r).unwrap();
    assert_eq!((rates.lent_percent, rates.credit_percent), (7, 9));
    let (r3, r4) = (random_real_of(0xDF26_FB3B), random_real_of(0x2725_5428));
    assert_eq!(offer_sum(a, 1, r3, r4).unwrap().to_bytes(), bytes("83f0820abb46"));
}

/// Rule 14: `R1 * (A / (m + 2))`, not `(R1 * A) / (m + 2)`. In month 5 with seeds BDE5C099h and 5BC8FBBCh the sum is 821818fd4e73;
/// `(R1 * A) / (m + 2)` gives 821718fd4e73, while `(R1 / (m + 2)) * A` gives the same bytes as the listing (KOM-136 r1 SPEC 32).
#[test]
fn rate_offer_divides_before_it_multiplies() {
    let a = Real48::from_bytes(bytes(BC));
    let sum = offer_sum(a, 5, random_real_of(0xBDE5_C099), random_real_of(0x5BC8_FBBC)).unwrap();
    assert_eq!(sum.to_bytes(), bytes("821818fd4e73"));
}

/// Rule 14: a lent rate above 40 is redrawn as `RandomRange1(9) + 30`, after both offers; credit has no cap.
#[test]
fn a_lent_rate_above_40_is_redrawn() {
    let half = Draw::Real(random_real_of(0x8000_0000));
    let mut r = ScriptedRolls::new(&[half, half, half, half, Draw::Random { n: 9, value: 4 }]);
    let mut rates = rates();
    new_rate_offers(&mut rates, int(400), 1, &mut r).unwrap(); // Round(0.5 * 400/3 + (0.5 * 50 + 40)) + 3 = 135
    assert_eq!((rates.lent_percent, rates.credit_percent), (35, 135));
}

/// Rule 14: a lent rate of exactly 40 stays, with no fifth draw.
#[test]
fn a_lent_rate_of_40_stays() {
    let zero = Draw::Real(Real48::ZERO);
    let mut r = ScriptedRolls::new(&[zero, zero, zero, zero]);
    let mut rates = rates();
    new_rate_offers(&mut rates, int(370), 1, &mut r).unwrap(); // Round(370 / 10) + 3
    assert_eq!((rates.lent_percent, rates.credit_percent), (40, 40));
}

/// Rule 15: `borrow_count` is halved (signed `div 2` of a Byte), so 1 becomes 0 and 0 stays.
#[test]
fn borrow_count_is_halved() {
    assert_eq!([0, 1, 9, 255].map(halve_borrow_count), [0, 0, 4, 127]);
}

/// Rule 13 (rule 1d, review QUAL 3): the totals add the slots in order 1 to 12, `total + balance` (0000:0C98-0D04, 0000:0E07-0E73).
/// 12344, 4321 and 2 at 9 percent become 8e3e0ad73b52, 8d52b81e2f13 and 8252b81e850b, and their sum in slot order is 8f2a5c0fee0d;
/// in the reverse order it is 8f295c0fee0d. The lent slots hold 8765, 4321 and 3 (KOM-136 r2 QUAL 4): 8e6666664715, 8d52b81e2f13 and
/// 827b14ae4751, summed in slot order 8e703d0aec5e, in the reverse order 8e713d0aec5e.
#[test]
fn interest_totals_add_the_slots_in_order() {
    let mut a = Accounts::default();
    for (m, (credit, lent)) in [(12344, 8765), (4321, 4321), (2, 3)].into_iter().enumerate() {
        a.credit_balance[m] = int(credit);
        a.credit_rate[m] = 9;
        a.lent_balance[m + 9] = int(lent);
        a.lent_rate[m + 9] = 9;
    }
    add_interest(&mut a).unwrap();
    assert_eq!((a.credit_total.to_bytes(), a.lent_total.to_bytes()), (bytes("8f2a5c0fee0d"), bytes("8e703d0aec5e")));
}

// ---- UC8 (KOM-108): the visit's credit and money lent, rules 5 to 12 ----

/// Rule 5 (F-2): refused only when land is below BC and money is above 50000.0; land equal to BC, or 50000.0 itself, passes.
#[test]
fn credit_is_refused_only_to_the_rich_with_little_land() {
    let bc = Real48::from_bytes(bytes("842e60a58b72")); // 15.159, the bank-seed BC
    assert!(refuses_credit(bc, int(15), int(50001)));
    assert!(!refuses_credit(bc, int(15), int(50000)));
    assert!(!refuses_credit(int(15), int(15), int(90000)));
    assert!(!refuses_credit(bc, int(16), int(90000)));
}

/// Rule 6: `money * 2.0 > amount`, strict. Rule 11: `money > amount`, strict.
#[test]
fn amounts_are_checked_against_money() {
    assert!(may_borrow(int(1000), int(1999)).unwrap());
    assert!(!may_borrow(int(1000), int(2000)).unwrap());
    assert!(may_lend(int(1000), int(999)));
    assert!(!may_lend(int(1000), int(1000)));
}

/// Rule 8: the term ends `months` after `month`, wrapping past December.
#[test]
fn the_term_ends_in_a_later_month() {
    assert_eq!([term_end_month(1, 1), term_end_month(1, 11), term_end_month(12, 11), term_end_month(5, 8), term_end_month(4, 8)], [2, 12, 11, 1, 12]);
}

fn loan(amount: i32, term_end: u16, day_of_month: u16) -> Loan {
    Loan { amount: int(amount), term_end, day_of_month }
}

/// Rule 7: money and `credit_total` grow by the amount, and no slot changes (the term is not asked yet, KOM-255).
#[test]
fn a_credit_pays_out_before_its_slot() {
    let mut a = Accounts { credit_total: int(500), ..Accounts::default() };
    let mut money = int(43375);
    pay_out_credit(&mut a, &mut money, int(1000)).unwrap();
    assert_eq!((money, a.credit_total), (int(44375), int(1500)));
    assert_eq!(a, Accounts { credit_total: int(1500), ..Accounts::default() });
}

/// Rule 9: the slot of the term gets the day before today, the amount and the low byte of the offered rate (F-1: 300 is stored
/// as 44); `credit_total` is rule 7's and does not change here.
#[test]
fn a_credit_fills_its_slot() {
    let mut a = Accounts { credit_total: int(500), ..Accounts::default() };
    fill_credit_slot(&mut a, loan(1000, 4, 10), 300).unwrap();
    assert_eq!((a.credit_total, a.credit_balance[3], a.credit_due_day[3], a.credit_rate[3]), (int(500), int(1000), 9, 44));
    assert!(a.lent_balance.iter().all(|b| *b == Real48::ZERO) && a.lent_total == Real48::ZERO);
}

/// Rule 9: a February term taken after the 28th ends on the 28th; a second credit in a slot keeps its day and replaces its rate
/// for the whole balance (F-3).
#[test]
fn the_due_day_is_set_once_per_slot() {
    let mut a = Accounts::default();
    fill_credit_slot(&mut a, loan(100, 2, 30), 9).unwrap();
    assert_eq!(a.credit_due_day[1], 28);
    fill_credit_slot(&mut a, loan(50, 2, 15), 12).unwrap();
    assert_eq!((a.credit_due_day[1], a.credit_balance[1], a.credit_rate[1]), (28, int(150), 12));
    fill_credit_slot(&mut a, loan(1, 3, 30), 9).unwrap();
    assert_eq!(a.credit_due_day[2], 29); // the 28th rule is for February only
}

/// Rule 10: with `borrow_count = 0` the drawn range is `Random(0)`, still one draw; the rise is then `(9 div 2) * 0 + 0`.
#[test]
fn the_first_credit_draws_random_of_zero() {
    let mut r = ScriptedRolls::new(&[Draw::Random { n: 0, value: 0 }]);
    let (mut rate, mut count) = (9, 0);
    raise_credit_rate(&mut rate, &mut count, &mut r);
    assert_eq!((rate, count), (9, 1));
}

/// Rule 10: `9 + (9 div 2) * 2 + Random(2 * 9)` with 17 drawn is 34, and `borrow_count` becomes 3.
#[test]
fn the_credit_rate_rises_with_borrow_count() {
    let mut r = ScriptedRolls::new(&[Draw::Random { n: 18, value: 17 }]);
    let (mut rate, mut count) = (9, 2);
    raise_credit_rate(&mut rate, &mut count, &mut r);
    assert_eq!((rate, count), (34, 3));
}

/// Rule 10: the product and the sums are 16-bit. 300 * 255 = 76500 draws `Random(10964)`; 300 + 150 * 255 + 10000 = 48550.
/// With 40000 the sum 40000 + 20000 * 3 + 5 wraps to 34469.
#[test]
fn the_credit_rate_rise_is_16_bit() {
    let mut r = ScriptedRolls::new(&[Draw::Random { n: 10964, value: 10000 }, Draw::Random { n: 54464, value: 5 }]);
    let (mut rate, mut count) = (300, 255);
    raise_credit_rate(&mut rate, &mut count, &mut r);
    assert_eq!((rate, count), (48550, 0));
    let (mut rate, mut count) = (40000, 3);
    raise_credit_rate(&mut rate, &mut count, &mut r);
    assert_eq!((rate, count), (34469, 4));
}

/// Rule 12: the slot gets the day, the amount and `Lo(lent_percent)`; money falls and `lent_total` grows; credit is untouched.
#[test]
fn money_lent_fills_its_slot() {
    let mut a = Accounts { lent_total: int(70), ..Accounts::default() };
    let mut money = int(43375);
    lend(&mut a, &mut money, loan(3375, 1, 2), 263).unwrap();
    assert_eq!((money, a.lent_total, a.lent_balance[0], a.lent_due_day[0], a.lent_rate[0]), (int(40000), int(3445), int(3375), 1, 7));
    assert!(a.credit_balance.iter().all(|b| *b == Real48::ZERO) && a.credit_total == Real48::ZERO);
}
