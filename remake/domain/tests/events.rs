//! `spec/events.md` E1, E6, E7, E9, E10 and faults F4, F5 (KOM-162 test cases 2 to 6); E11, E13, E14, E15 (KOM-166 test cases
//! 1, 2, 4 and 5); E16, E17, E22, E23 and E24 (KOM-167 test cases 1 to 4); E18 to E21, E26, E27, fault F3 and open question 3
//! (KOM-168 test cases 1 to 4); E28 to E31 and fault F6 (KOM-169 test cases 1 and 2). Expected Real48 bytes come from the
//! original routines run by `remake/domain/tests/gen/rtl_emu.py`'s interpreter (1462:0992 add, 09A4 mul, 09AA div), with inputs
//! chosen so that the other groupings give other bytes.
#[allow(dead_code)] // the shared fake; this file scripts only `RandomReal`
mod support;
use domain::bank::Accounts;
use domain::events::{
    advert, alcoholism, amount_event, bank_failure, banknote_decree, banknote_exchange, bomber, breakdown, burn_oil,
    car_accident, car_confiscated, confiscate_car, count_down, court_answer, court_costs, court_verdict, earthquake,
    end_seizure, estate, failed_bank_refund, fire_roll, food_poisoning, homeless_illness, house_fire, house_requisitioned,
    house_trouble, lose_land, lottery, neg, oil_fire, oil_shock, open_case, parcel, parcel_bomb, parcel_gift, parking_fine,
    relative_dies, repay_failed_bank, requisition_house, shop_bill, stolen_oil_found, wounded, Damage, Estate, EventState,
    Exchange, Found, Loss, OilShock, Trouble, Verdict,
};
use domain::market::Market;
use domain::real48::{Real48, Real48Error};
use domain::start::Player;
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

/// `A = 49757 / 7` (8d 49 92 24 21 5e) and `U` of seed 18072E8Dh (7d 00 68 74 39 40).
fn a() -> Real48 {
    int(49757).div(int(7)).unwrap()
}
fn u() -> Draw {
    Draw::Real(random_real_of(0x1807_2E8D))
}
/// A draw below every chance of E6 and E10 (seed 1).
fn fires() -> Draw {
    Draw::Real(random_real_of(1))
}
/// A draw above every chance (seed FFFFFFFFh).
fn never() -> Draw {
    Draw::Real(random_real_of(0xFFFF_FFFF))
}

/// E1 with B < 0: `B := |B| * A`, then `U * B + A`; `(U * |B|) * A + A` would give 93 6e …. A charge of `-1.0 * amount`.
#[test]
fn amount_event_with_negative_b_scales_by_a() {
    let mut money = int(1_000_000);
    let amount = amount_event(a(), int(-501), int(-1), &mut money, &mut ScriptedRolls::new(&[u()])).unwrap();
    assert_eq!(amount, bytes("936d7adfad26"));
    assert_eq!(money, bytes("94ca4210cd20"));
    let mut money = int(1_000_000);
    amount_event(a(), int(-501), int(1), &mut money, &mut ScriptedRolls::new(&[u()])).unwrap();
    assert_eq!(money, bytes("959bde77bd23"), "a gain adds");
}

/// E1 with B > 0: B is used as given, `U * 501 + A`.
#[test]
fn amount_event_with_positive_b_keeps_it() {
    let mut money = Real48::ZERO;
    let amount = amount_event(a(), int(501), int(1), &mut money, &mut ScriptedRolls::new(&[u()])).unwrap();
    assert_eq!((amount, money), (bytes("8d190355995f"), bytes("8d190355995f")));
}

/// E1 with B = 0: `|0| * A` is 0, so the amount is A, and the draw is still made.
#[test]
fn amount_event_with_zero_b_is_a() {
    let mut money = Real48::ZERO;
    let amount = amount_event(a(), Real48::ZERO, int(1), &mut money, &mut ScriptedRolls::new(&[u()])).unwrap();
    assert_eq!(amount, bytes("8d499224215e"));
}

/// E1: an amount of exactly 0 becomes 1.0 (05D0:0080-0093), and that 1.0 is charged.
#[test]
fn amount_event_zero_becomes_one() {
    let mut money = int(1_000_000);
    let amount = amount_event(Real48::ZERO, int(-5), int(-1), &mut money, &mut ScriptedRolls::new(&[u()])).unwrap();
    assert_eq!(amount, int(1));
    assert_eq!(money, int(999_999));
}

/// KOM-162 case 3, E6 with 0 rooms: the roll fires (U below 0.009 / 1) and draws once, and the pending flag stays clear.
#[test]
fn fire_roll_with_no_house_draws_once_and_sets_nothing() {
    let mut pending = false;
    fire_roll(0, &mut pending, &mut ScriptedRolls::new(&[fires()])).unwrap();
    assert!(!pending);
}

/// E6 assigns the flag (05D0:1AFA): a fire left pending from an earlier day is cleared when the roll fires with no house.
#[test]
fn fire_roll_assigns_the_flag() {
    let mut pending = true;
    fire_roll(0, &mut pending, &mut ScriptedRolls::new(&[fires()])).unwrap();
    assert!(!pending);
}

/// E6 with rooms: the roll sets the pending fire; a roll that misses changes nothing. The chance is `0.009 / (r*r + 1)`: with
/// 2 rooms it is 0.0018, so U = 0.002 (seed 0083126Fh) misses, and with 1 room (0.0045) it fires.
#[test]
fn fire_roll_odds_fall_with_rooms() {
    let u_002 = Draw::Real(random_real_of(0x0083_126F));
    let mut pending = false;
    fire_roll(2, &mut pending, &mut ScriptedRolls::new(&[u_002])).unwrap();
    assert!(!pending);
    fire_roll(1, &mut pending, &mut ScriptedRolls::new(&[u_002])).unwrap();
    assert!(pending);
    fire_roll(1, &mut pending, &mut ScriptedRolls::new(&[never()])).unwrap();
    assert!(pending, "a miss leaves the flag");
}

/// E7: down by one only while above 1; 1 and 0 stay.
#[test]
fn countdown_stops_at_one() {
    for (from, to) in [(5, 4), (2, 1), (1, 1), (0, 0)] {
        let mut t = from;
        count_down(&mut t);
        assert_eq!(t, to);
    }
}

/// A player with a house and a car; the market's stored values.
fn owner() -> (Player, Market) {
    let player = Player { money: int(5296), car: 5, house_rooms: 3, ..Player::default() };
    let market = Market { car_value: int(31754).div(int(3)).unwrap(), house_value: int(31754).div(int(3)).unwrap(), ..Market::default() };
    (player, market)
}

/// E9 insured: `money + (96 * value) / 100` with value 31754/3 and money 5296 is 8e 53 b8 1e 85 71; `96 * (value / 100)` and
/// `(96 / 100) * value` give 8e 52 …. The house is gone; the flag stays for the use case to clear after the boxes (KOM-257).
#[test]
fn house_fire_pays_the_insured_and_leaves_the_flag() {
    let (mut pl, mut m) = owner();
    let mut s = EventState::default();
    m.house_insured = true;
    s.house_fire_pending[0] = true;
    assert_eq!(house_fire(&mut s, 0, &mut pl, &mut m, 96).unwrap(), Some(Loss { insurer_box: true }));
    assert_eq!(pl.money, bytes("8e53b81e8571"));
    assert_eq!((pl.house_rooms, m.house_value, s.house_fire_pending[0], m.house_insured), (0, Real48::ZERO, false, true));
}

/// E9 with no fire pending does nothing; uninsured it pays nothing and shows no insurer's box.
#[test]
fn house_fire_needs_a_pending_fire() {
    let (mut pl, mut m) = owner();
    let mut s = EventState::default();
    assert_eq!(house_fire(&mut s, 0, &mut pl, &mut m, 96).unwrap(), None);
    assert_eq!(pl.house_rooms, 3);
    s.house_fire_pending[0] = true;
    assert_eq!(house_fire(&mut s, 0, &mut pl, &mut m, 96).unwrap(), Some(Loss { insurer_box: false }));
    assert_eq!((pl.money, pl.house_rooms), (int(5296), 0));
}

/// KOM-162 case 5, F5: E10 pays by `car_insured` (the same grouping as E9) but shows the insurer's box by `house_insured`, which
/// the use case clears after the boxes (KOM-257); `car_insured` stays set.
#[test]
fn car_accident_pays_by_the_car_flag_and_shows_by_the_house_flag() {
    let (mut pl, mut m) = owner();
    let mut s = EventState::default();
    m.car_insured = true;
    let loss = car_accident(&mut s, 0, &mut pl, &mut m, 96, &mut ScriptedRolls::new(&[fires()])).unwrap();
    assert_eq!(loss, Some(Loss { insurer_box: false }), "paid, but no box: house_insured is 0");
    assert_eq!(pl.money, bytes("8e53b81e8571"));
    assert_eq!((pl.car, m.car_value, s.car_accident[0], m.car_insured), (0, Real48::ZERO, false, true));

    let (mut pl, mut m) = owner();
    let mut s = EventState::default();
    m.house_insured = true;
    let loss = car_accident(&mut s, 0, &mut pl, &mut m, 96, &mut ScriptedRolls::new(&[fires()])).unwrap();
    assert_eq!(loss, Some(Loss { insurer_box: true }), "the box, but no payout: car_insured is 0");
    assert_eq!((pl.money, pl.car, m.house_insured), (int(5296), 0, true));
}

/// E10's chance is `0.009 / (c*c + 1)` with `c` the car, not the rooms: car 1 and 7 rooms give 0.0045 by the car and 0.00018 by
/// the rooms, so U = 0.002 (seed 0083126Fh) is an accident.
#[test]
fn car_accident_odds_follow_the_car() {
    let (mut pl, mut m) = owner();
    pl.car = 1;
    pl.house_rooms = 7;
    let mut s = EventState::default();
    let u_002 = Draw::Real(random_real_of(0x0083_126F));
    assert_eq!(car_accident(&mut s, 0, &mut pl, &mut m, 96, &mut ScriptedRolls::new(&[u_002])).unwrap(), Some(Loss { insurer_box: false }));
    let (mut pl, mut m) = owner();
    pl.car = 7;
    pl.house_rooms = 1;
    assert_eq!(car_accident(&mut s, 0, &mut pl, &mut m, 96, &mut ScriptedRolls::new(&[u_002])).unwrap(), None, "car 7: 0.00018");
}

/// E10 with no car fires the roll but sets nothing; a miss leaves the car.
#[test]
fn car_accident_needs_a_car_and_a_hit() {
    let (mut pl, mut m) = owner();
    let mut s = EventState::default();
    assert_eq!(car_accident(&mut s, 0, &mut pl, &mut m, 96, &mut ScriptedRolls::new(&[never()])).unwrap(), None);
    assert_eq!(pl.car, 5);
    pl.car = 0;
    assert_eq!(car_accident(&mut s, 0, &mut pl, &mut m, 96, &mut ScriptedRolls::new(&[fires()])).unwrap(), None);
}

/// KOM-162 case 6, F4: one `house_insured` byte for all players. Player 1's answer pays player 2's fire, and the fire clears it
/// for player 1 too.
#[test]
fn one_insurance_byte_serves_every_player() {
    let mut s = EventState::default();
    s.house_fire_pending[1] = true;
    let (mut second, mut m) = owner();
    m.house_insured = true;
    assert_eq!(house_fire(&mut s, 1, &mut second, &mut m, 96).unwrap(), Some(Loss { insurer_box: true }));
    assert_eq!(second.money, bytes("8e53b81e8571"));
    m.house_insured = false; // the use case's clearing after the boxes (05D0:21ED)
    let (mut first, fresh) = owner();
    m.house_value = fresh.house_value;
    s.house_fire_pending[0] = true;
    assert_eq!(house_fire(&mut s, 0, &mut first, &mut m, 96).unwrap(), Some(Loss { insurer_box: false }));
    assert_eq!(first.money, int(5296), "player 1 is no longer insured");
}

/// U = 0.002 (seed 0083126Fh): below 0.003 and below BC * 0.00005 and BC * 0.00004 at BC 100, above both at BC 10.
fn u_002() -> Draw {
    Draw::Real(random_real_of(0x0083_126F))
}

/// KOM-166 case 1, E11: `U < 0.003`, then `Roll(12)` (discarded), then `Roll(6)`, which picks the relative. A miss draws once.
#[test]
fn relative_dies_rolls_twelve_then_six() {
    let script = [u_002(), Draw::Random { n: 12, value: 11 }, Draw::Random { n: 6, value: 3 }];
    assert_eq!(relative_dies(&mut ScriptedRolls::new(&script)), Some(4));
    assert_eq!(relative_dies(&mut ScriptedRolls::new(&[never()])), None);
}

/// KOM-166 case 1, E11's inheritance: with BC 100, `U < 8.0 / BC` (0.08) at U of seed 01234567h, then `AmountEvent(1000, -100,
/// +1)` draws its own U: `U * (100 * 1000) + 1000` = 8b 4c c9 38 8e 34 and money 5296 + amount = 8d 53 32 8e a3 52 (rtl_emu).
#[test]
fn estate_inherits_when_the_draw_is_below_eight_over_bc() {
    let u = Draw::Real(random_real_of(0x0123_4567));
    let mut pl = Player { money: int(5296), rating: int(100), ..Player::default() };
    let got = estate(&mut pl, int(77), &mut ScriptedRolls::new(&[u, u])).unwrap();
    assert_eq!(got, Estate::Legacy(bytes("8b4cc9388e34")));
    assert_eq!(pl.money, bytes("8d53328ea352"));
}

/// E11's debts: BC 49757/7 makes `8.0 / BC` 0.0011, which U of seed 18072E8Dh is above. Then `AmountEvent(money/1000 +
/// lent/10000, (-BC)/4, -1)` with lent 1234577/7 and money 31/7: amount 8c 08 98 e7 00 39, money 8c 51 2a 0c ba b8 (rtl_emu);
/// `(money + lent/10) / 1000` as A gives 8c 07 … and 8c 50 ….
#[test]
fn estate_charges_the_debts_otherwise() {
    let mut pl = Player { money: int(31).div(int(7)).unwrap(), rating: a(), ..Player::default() };
    let lent = int(1_234_577).div(int(7)).unwrap();
    let got = estate(&mut pl, lent, &mut ScriptedRolls::new(&[u(), u()])).unwrap();
    assert_eq!(got, Estate::Debts(bytes("8c0898e70039")));
    assert_eq!(pl.money, bytes("8c512a0cbab8"));
}

/// E11 with BC 0: `8.0 / BC` halts with DivZero (05D0:2404) before the estate's draw.
#[test]
fn estate_with_zero_bc_halts_before_its_draw() {
    let mut pl = Player { money: int(5296), ..Player::default() };
    assert_eq!(estate(&mut pl, int(77), &mut ScriptedRolls::new(&[])), Err(Real48Error::DivZero));
}

/// KOM-166 case 2 (coordinator Q1): the debts' B is `-BC` with the sign flipped only when the exponent byte is not 0
/// (05D0:24F7-24FB), so 0.0, and any byte pattern with exponent 0, stays as it is.
#[test]
fn neg_flips_the_sign_only_when_not_zero() {
    assert_eq!(neg(Real48::ZERO).to_bytes(), [0; 6]);
    assert_eq!(neg(bytes("000000000012")).to_bytes(), bytes("000000000012").to_bytes());
    assert_eq!(neg(int(5)), int(-5));
    assert_eq!(neg(int(-5)), int(5));
}

/// The lender of KOM-166 case 4: 1234577/7 lent, every month slot filled, rates and due days set.
fn lender() -> Accounts {
    let mut a = Accounts::default();
    a.lent_total = int(1_234_577).div(int(7)).unwrap();
    a.lent_balance = [int(9); 12];
    a.lent_rate = [4; 12];
    a.lent_due_day = [15; 12];
    a
}

/// KOM-166 case 4, E13: with `lent_total = 0` nothing is drawn (the strict fake has an empty script) and nothing changes.
#[test]
fn bank_failure_draws_nothing_with_nothing_lent() {
    let mut a = Accounts::default();
    assert!(!bank_failure(&a, int(100), &mut ScriptedRolls::new(&[])).unwrap());
    assert_eq!(a, Accounts::default());
}

/// E13's chance is `BC * 0.00005`: U = 0.002 fails at BC 10 (0.0005), with only that draw.
#[test]
fn bank_failure_chance_follows_bc() {
    let mut a = lender();
    assert!(!bank_failure(&a, int(10), &mut ScriptedRolls::new(&[u_002()])).unwrap());
    assert_eq!(a, lender());
}

/// KOM-166 case 4: U1 (seed 52E6B438h) then U2 (seed F2A74DE4h); `(U2 * (d/3) + U1 * (d/5)) + d/10` with d = 1234577/7 is
/// 91 92 8c fe 97 25 (rtl_emu). Swapping U1 and U2 gives 91 db …, and `U2*(d/3) + (U1*(d/5) + d/10)` or `(U2*(d/3) + d/10) +
/// U1*(d/5)` give 91 91 …. The check changes nothing: the refund is computed after the first box (05D0:26E6, KOM-186). The
/// repayment after the second box (KOM-257): money 5296 + refund is 91 92 8c fe ef 2f, then the total and the 12 slots are 0;
/// rates and days stay.
#[test]
fn bank_failure_draws_u1_before_u2_and_zeroes_the_slots() {
    let mut a = lender();
    let mut money = int(5296);
    let script = [u_002(), Draw::Real(random_real_of(0x52E6_B438)), Draw::Real(random_real_of(0xF2A7_4DE4))];
    let mut rolls = ScriptedRolls::new(&script);
    assert!(bank_failure(&a, int(100), &mut rolls).unwrap());
    assert_eq!(a, lender(), "the check leaves lent_total for the first box");
    assert_eq!(failed_bank_refund(&mut a, &mut rolls).unwrap(), bytes("91928cfe9725"));
    assert_eq!((a.lent_total, money), (bytes("91928cfe9725"), int(5296)));
    repay_failed_bank(&mut a, &mut money).unwrap();
    assert_eq!(money, bytes("91928cfeef2f"));
    assert_eq!((a.lent_total, a.lent_balance), (Real48::ZERO, [Real48::ZERO; 12]));
    assert_eq!((a.lent_rate, a.lent_due_day), ([4; 12], [15; 12]));
}

/// KOM-166 case 5, E14 and E15: `U < BC * 0.00004` (0.004 at BC 100) takes the car and its value, then the house and its value,
/// each falling through; at BC 10 (0.0004) the same U takes nothing. With no car or house they still fire.
#[test]
fn car_and_house_are_seized_by_bc() {
    let (mut pl, mut m) = owner();
    assert!(car_confiscated(int(100), &mut ScriptedRolls::new(&[u_002()])).unwrap());
    confiscate_car(&mut pl, &mut m);
    assert!(house_requisitioned(int(100), &mut ScriptedRolls::new(&[u_002()])).unwrap());
    requisition_house(&mut pl, &mut m);
    assert_eq!((pl.car, m.car_value, pl.house_rooms, m.house_value), (0, Real48::ZERO, 0, Real48::ZERO));
    assert!(car_confiscated(int(100), &mut ScriptedRolls::new(&[u_002()])).unwrap(), "no car: fires all the same");
    assert!(!car_confiscated(int(10), &mut ScriptedRolls::new(&[u_002()])).unwrap());
    assert!(!house_requisitioned(int(10), &mut ScriptedRolls::new(&[u_002()])).unwrap());
}

/// KOM-167 case 1, E16's chance: `U < BC * 0.00001`, then `Roll(10)` for the newspaper. U = 0.002 misses at BC 100 (0.001) with
/// that one draw, and fires at BC 1000 (0.01).
#[test]
fn banknote_decree_rolls_the_newspaper_after_its_chance() {
    assert_eq!(banknote_decree(int(100), &mut ScriptedRolls::new(&[u_002()])).unwrap(), None);
    let script = [u_002(), Draw::Random { n: 10, value: 6 }];
    assert_eq!(banknote_decree(int(1000), &mut ScriptedRolls::new(&script)).unwrap(), Some(7));
}

/// KOM-167 case 1, E16's exchange: `Random(30)` 3 gives k = 13; with money 49822/7 (8d db b6 6d 6b 5e), `(money * 13) / 100` is
/// 8a 7d 76 01 51 67, where `money * (13/100)` and `(money/100) * 13` give 8a 7e …. Then U of seed 18072E8Dh: `lost / (U * 3.0 +
/// 1.2)` is 8a 72 bb da 20 1c, where `lost / (U * (3.0 + 1.2))` gives 8c 8e …, `lost / (U * 3.0) + 1.2` 8c 95 … and `lost / (U *
/// 3.0) / 1.2` 8c 7c …. Money ends at `(money - lost) + back` = 8d 79 df 68 05 55, where `money - (lost - back)` gives 8d 7a …
/// (PR-167 review SPEC 2; all rtl_emu).
#[test]
fn banknote_exchange_takes_a_share_and_gives_part_back() {
    let money = int(49822).div(int(7)).unwrap();
    let script = [Draw::Random { n: 30, value: 3 }, u()];
    let x = banknote_exchange(money, &mut ScriptedRolls::new(&script)).unwrap();
    assert_eq!(x, Exchange { lost: bytes("8a7d76015167"), back: bytes("8a72bbda201c") });
    assert_eq!(money.sub(x.lost).unwrap().add(x.back).unwrap(), bytes("8d79df680555"), "as the caller applies them");
}

/// E16's advert: `U < 0.2`, one draw.
#[test]
fn the_advert_shows_below_one_fifth() {
    assert!(advert(&mut ScriptedRolls::new(&[u_002()])));
    assert!(!advert(&mut ScriptedRolls::new(&[never()])));
}

/// An oil holder for E17: oil price 41.
fn oil_market() -> Market {
    Market { oil_price: int(41), ..Market::default() }
}

/// KOM-167 case 2, E17 draws its chance before it tests the oil: a miss draws once and changes nothing, and so does a hit with
/// exactly 1000.0 barrels (the test is `oil > 1000.0`, 05D0:2C5E).
#[test]
fn oil_shock_draws_its_chance_before_the_oil_test() {
    for (draw, oil) in [(never(), 5000), (fires(), 1000)] {
        let mut m = oil_market();
        assert_eq!(oil_shock(int(oil), &mut m, &mut ScriptedRolls::new(&[draw])).unwrap(), None);
        assert_eq!(m.oil_price, int(41));
    }
}

/// KOM-167 case 2: `Random(4)` 1 gives the factor 2.12 (82 e2 7a 14 ae 07); a rise makes `Round(41 * 2.12)` = `Round(86.92)` = 87
/// (truncation would give 86); news `Roll(5)` = 3 draws no city. The month's history entry is the caller's, after the boxes.
#[test]
fn oil_shock_rounds_a_rise() {
    let mut m = oil_market();
    let script = [fires(), Draw::Random { n: 4, value: 1 }, never(), Draw::Random { n: 5, value: 2 }];
    let got = oil_shock(int(1001), &mut m, &mut ScriptedRolls::new(&script)).unwrap();
    assert_eq!(got, Some(OilShock { factor: bytes("82e27a14ae07"), fell: false, news: 3, city: None }));
    assert_eq!(m.oil_price, int(87));
}

/// E17's fall: `U < 0.3` makes the price `Round(41 / 2.12)` = `Round(19.34)` = 19; news 4 draws the city's `Roll(10)` after it.
#[test]
fn oil_shock_rounds_a_fall_and_names_a_city_after_news_four() {
    let mut m = oil_market();
    let script = [fires(), Draw::Random { n: 4, value: 1 }, u_002(), Draw::Random { n: 5, value: 3 }, Draw::Random { n: 10, value: 2 }];
    let got = oil_shock(int(1001), &mut m, &mut ScriptedRolls::new(&script)).unwrap();
    assert_eq!(got, Some(OilShock { factor: bytes("82e27a14ae07"), fell: true, news: 4, city: Some(3) }));
    assert_eq!(m.oil_price, int(19));
}

/// KOM-196 r1 SPEC 3: E17's `Round` (`RealRound` 1462:09C4) at an exact .5. With factor 2.12 (82 e2 7a 14 ae 07), a rise from
/// 86 b2 cf 21 35 23 and a fall from 88 15 ae 47 61 37 both land on 87 00 00 00 00 2d = 86.5 exactly, which the original rounds
/// away from zero to 87; truncation, a tie rounded down and a tie rounded to even all give 86 (rtl_emu).
#[test]
fn oil_shock_rounds_a_tie_away_from_zero() {
    for (price, fall) in [("86b2cf213523", never()), ("8815ae476137", u_002())] {
        let mut m = Market { oil_price: bytes(price), ..Market::default() };
        let script = [fires(), Draw::Random { n: 4, value: 1 }, fall, Draw::Random { n: 5, value: 2 }];
        oil_shock(int(1001), &mut m, &mut ScriptedRolls::new(&script)).unwrap();
        assert_eq!(m.oil_price, int(87), "from {price}");
    }
}

/// The U that `AmountEvent` draws in the E22 to E24 tests (seed 52E6B438h).
fn u2() -> Draw {
    Draw::Real(random_real_of(0x52E6_B438))
}

/// KOM-167 case 3, E22: at BC 100 (0.01) U = 0.002 fires; `Roll(8)` = 7; `AmountEvent(money/4000, -(7/2), -1)` with money
/// 49757/7: amount 82 eb a8 44 a2 72, money 8d b4 49 d0 02 5e (rtl_emu). `(7/2) * A`, `(7 * A)/2` and `7 * (A/2)` give the same
/// bytes: a division by 2.0 only lowers the exponent, so no input separates those groupings. At BC 10 (0.001) it misses.
#[test]
fn shop_bill_charges_by_the_shop() {
    let mut pl = Player { money: a(), rating: int(100), ..Player::default() };
    let script = [u_002(), Draw::Random { n: 8, value: 6 }, u2()];
    assert_eq!(shop_bill(&mut pl, &mut ScriptedRolls::new(&script)).unwrap(), Some((7, bytes("82eba844a272"))));
    assert_eq!(pl.money, bytes("8db449d0025e"));
    pl.rating = int(10);
    assert_eq!(shop_bill(&mut pl, &mut ScriptedRolls::new(&[u_002()])).unwrap(), None);
}

/// KOM-167 case 4, E23 draws before it tests the car: with no car a hit draws once and fines nothing; with car 5 at BC 100
/// (0.005), `AmountEvent(money/10000, -2, -1)`: amount 81 6c 1a 5d e9 15, money 8d 77 fc c5 17 5e (rtl_emu).
#[test]
fn parking_fine_draws_before_it_tests_the_car() {
    let mut pl = Player { money: a(), rating: int(100), ..Player::default() };
    assert_eq!(parking_fine(&mut pl, &mut ScriptedRolls::new(&[u_002()])).unwrap(), None);
    assert_eq!(pl.money, a());
    pl.car = 5;
    assert_eq!(parking_fine(&mut pl, &mut ScriptedRolls::new(&[u_002(), u2()])).unwrap(), Some(bytes("816c1a5de915")));
    assert_eq!(pl.money, bytes("8d77fcc5175e"));
    pl.rating = int(10);
    assert_eq!(parking_fine(&mut pl, &mut ScriptedRolls::new(&[u_002()])).unwrap(), None, "0.0005 at BC 10");
}

/// E24: no draw at `month_number` 3; at 4 and BC 1, `U < 0.01` wins `AmountEvent(1000, -1000, +1)`: amount 93 70 6d 18 9c 1e,
/// money 93 b9 ff 9c 14 22 (rtl_emu); at BC 100 (0.0001) it misses.
#[test]
fn lottery_wins_after_march() {
    let mut pl = Player { money: a(), rating: int(1), ..Player::default() };
    assert_eq!(lottery(&mut pl, 3, &mut ScriptedRolls::new(&[])).unwrap(), None);
    assert_eq!(lottery(&mut pl, 4, &mut ScriptedRolls::new(&[u_002(), u2()])).unwrap(), Some(bytes("93706d189c1e")));
    assert_eq!(pl.money, bytes("93b9ff9c1422"));
    pl.rating = int(100);
    assert_eq!(lottery(&mut pl, 4, &mut ScriptedRolls::new(&[u_002()])).unwrap(), None);
}

/// E24 with BC 0: `0.01 / BC` halts with DivZero (05D0:33D5) before the draw.
#[test]
fn lottery_with_zero_bc_halts_before_its_draw() {
    let mut pl = Player { money: a(), ..Player::default() };
    assert_eq!(lottery(&mut pl, 4, &mut ScriptedRolls::new(&[])), Err(Real48Error::DivZero));
}

// ---- KOM-168 (EV4): E18 to E21, E26, E27 ----

/// Just below 0.05 (05D0:2E2C, 2EA9, 2FCB), and just above it: `RealCmp` against 7c cd cc cc cc 4c gives lt and gt (rtl_emu).
fn below_5pc() -> Draw {
    Draw::Real(random_real_of(0x0CCC_CCCC))
}
fn above_5pc() -> Draw {
    Draw::Real(random_real_of(0x0CCC_CCCD))
}
fn roll(n: u16, k: u16) -> Draw {
    Draw::Random { n, value: k - 1 }
}

/// E18 (05D0:2E22-2E98): with a house nothing is drawn; homeless, `U < 0.05` is drawn and a draw just above it misses; just below
/// it fires, `disease := Roll(6)`, then `days := Roll(14) + 10`.
#[test]
fn homeless_illness_draws_only_without_a_house() {
    assert_eq!(homeless_illness(3, &mut ScriptedRolls::new(&[])), None);
    assert_eq!(homeless_illness(0, &mut ScriptedRolls::new(&[above_5pc()])), None);
    assert_eq!(homeless_illness(0, &mut ScriptedRolls::new(&[below_5pc(), roll(6, 4), roll(14, 14)])), Some((4, 24)));
}

/// E19 (05D0:2E9B-2F1B): only at exactly 5 visits is `U < 0.05` drawn; when it fires the visits go to 6, `dish := Roll(10)`, then
/// `days := Roll(7) + 10`.
#[test]
fn food_poisoning_only_at_five_visits() {
    for v in [4, 6] {
        let mut visits = v;
        assert_eq!(food_poisoning(&mut visits, &mut ScriptedRolls::new(&[])), None);
    }
    let mut visits = 5;
    assert_eq!(food_poisoning(&mut visits, &mut ScriptedRolls::new(&[above_5pc()])), None);
    assert_eq!(visits, 5);
    assert_eq!(food_poisoning(&mut visits, &mut ScriptedRolls::new(&[below_5pc(), roll(10, 10), roll(7, 1)])), Some((10, 11)));
    assert_eq!(visits, 6);
}

/// KOM-168 case 1, E20 (05D0:2F1E-2F9D): `Roll(5)` comes first, every time; `U < 0.005` is drawn only when the visits are above
/// `roll + 15`. 20 visits against 5 + 15 draw no U; 21 do, and just above 0.005 (seed 0147AE15h) misses, just below (0147AE14h)
/// fires: visits 0 and `days := Roll(10) + 20`.
#[test]
fn alcoholism_draws_its_roll_before_it_tests_the_visits() {
    let mut visits = 0;
    assert_eq!(alcoholism(&mut visits, &mut ScriptedRolls::new(&[roll(5, 1)])), None);
    let mut visits = 20;
    assert_eq!(alcoholism(&mut visits, &mut ScriptedRolls::new(&[roll(5, 5)])), None);
    let mut visits = 21;
    let above = Draw::Real(random_real_of(0x0147_AE15));
    assert_eq!(alcoholism(&mut visits, &mut ScriptedRolls::new(&[roll(5, 5), above])), None);
    assert_eq!(visits, 21);
    let below = Draw::Real(random_real_of(0x0147_AE14));
    assert_eq!(alcoholism(&mut visits, &mut ScriptedRolls::new(&[roll(5, 5), below, roll(10, 10)])), Some(30));
    assert_eq!(visits, 0);
}

/// KOM-168 case 2 and fault F3, E21 (05D0:2FA0-3172): any oil, even 0.01, draws nothing; with oil exactly 0.0 `U < 0.05` is drawn
/// before the rooms are tested, so no house draws once and does nothing. In months 1, 2, 10, 11 and 12 the cold illness draws
/// `Roll(6)` and `Roll(10) + 7` days; in the others it is a breakdown, with no draw yet.
#[test]
fn house_trouble_runs_only_with_no_oil() {
    let cent = int(1).div(int(100)).unwrap();
    assert_eq!(house_trouble(cent, 3, 1, &mut ScriptedRolls::new(&[])), None);
    assert_eq!(house_trouble(Real48::ZERO, 0, 1, &mut ScriptedRolls::new(&[below_5pc()])), None);
    assert_eq!(house_trouble(Real48::ZERO, 3, 1, &mut ScriptedRolls::new(&[above_5pc()])), None);
    for month in [1, 2, 10, 11, 12] {
        let script = [below_5pc(), roll(6, 2), roll(10, 1)];
        assert_eq!(house_trouble(Real48::ZERO, 3, month, &mut ScriptedRolls::new(&script)), Some(Trouble::Cold(2, 8)), "month {month}");
    }
    for month in [3, 9] {
        assert_eq!(house_trouble(Real48::ZERO, 3, month, &mut ScriptedRolls::new(&[below_5pc()])), Some(Trouble::Breakdown), "month {month}");
    }
}

/// KOM-168 case 2, E21's breakdown: `Roll(4)` = 1 floods, `AmountEvent(house_value/4, -2, -1)`; house 1234577/7 and U of seed
/// 52E6B438h give the amount 91 1a b0 76 e4 0d and money 1000000 - amount = 94 fd 29 71 67 62 (rtl_emu). `U*(2*(h/4))`,
/// `(U*2)*(h/4)` and `U*(h/2)` give the same bytes for every input: ×2 and ÷4 only move the exponent, so no input separates them.
/// `Roll(4)` = 2 and 4 are a burglary, `AmountEvent(money/100, -25, -1)`: money 121527/73 and U of seed 8EC43533h give
/// 88 58 55 7f bf 78 and money 8b 5c 23 2c 00 31, where `U*((m*25)/100)`, `(U*25)*(m/100)` and `U*(m/4)` give 88 55 …, 88 57 …
/// and 88 56 … (rtl_emu).
#[test]
fn a_breakdown_floods_or_lets_a_burglar_in() {
    let house = int(1_234_577).div(int(7)).unwrap();
    let mut money = int(1_000_000);
    let got = breakdown(&mut money, house, &mut ScriptedRolls::new(&[roll(4, 1), u2()])).unwrap();
    assert_eq!((got, money), (Damage::Flood(bytes("911ab076e40d")), bytes("94fd29716762")));
    for k in [2, 4] {
        let mut money = int(121_527).div(int(73)).unwrap();
        let script = [roll(4, k), Draw::Real(random_real_of(0x8EC4_3533))];
        let got = breakdown(&mut money, house, &mut ScriptedRolls::new(&script)).unwrap();
        assert_eq!((got, money), (Damage::Burglary(bytes("8858557fbf78")), bytes("8b5c232c0031")), "Roll(4) = {k}");
    }
}

/// A player's stolen lot: 10 barrels, the stolen flag, the timer at 1.
fn stolen() -> EventState {
    let mut s = EventState::default();
    s.stolen_oil_timer[0] = 1;
    s.stolen_oil_flag[0] = true;
    s.oil_offer_barrels[0] = int(10);
    s
}

/// E26 (05D0:34AB-36D5): nothing and no draw unless the timer is 1. With the stolen flag the barrels leave the oil and are zeroed.
#[test]
fn stolen_oil_is_seized_when_its_timer_is_one() {
    let mut s = stolen();
    s.stolen_oil_timer[0] = 2;
    let mut oil = int(100);
    assert_eq!(stolen_oil_found(&mut s, 0, &mut oil), Ok(None));
    let mut s = stolen();
    assert_eq!(stolen_oil_found(&mut s, 0, &mut oil), Ok(Some(Found::Seized)));
    assert_eq!((oil, s.oil_offer_barrels[0]), (int(90), Real48::ZERO));
}

/// KOM-168 case 3 (05D0:3564): only the digit 1 asks for the court: the case is pending and the timer is `Roll(5) + 5`. Any other
/// answer (the app passes 'Y' and '2' as not the digit) leaves no case, a timer of 0 and no draw. Either way the flag is cleared.
#[test]
fn only_the_digit_one_takes_the_seizure_to_court() {
    let mut s = stolen();
    let (mut oil, mut money) = (int(90), int(1000));
    assert_eq!(court_answer(&mut s, 0, true, oil, &mut money, int(41), &mut ScriptedRolls::new(&[])), Ok(None));
    end_seizure(&mut s, 0, false, &mut oil, &mut ScriptedRolls::new(&[roll(5, 3)]));
    assert_eq!((s.court_case_pending[0], s.stolen_oil_timer[0], s.stolen_oil_flag[0]), (true, 8, false));
    let mut s = stolen();
    assert_eq!(court_answer(&mut s, 0, false, oil, &mut money, int(41), &mut ScriptedRolls::new(&[])), Ok(None));
    end_seizure(&mut s, 0, false, &mut oil, &mut ScriptedRolls::new(&[]));
    assert_eq!((s.court_case_pending[0], s.stolen_oil_timer[0], s.stolen_oil_flag[0]), (false, 0, false));
    assert_eq!((oil, money), (int(90), int(1000)));
}

/// E26 (05D0:3586-364A): oil left below 0 by the seizure is fined `AmountEvent(|oil| * price, 0.0, -1.0)`: B = 0 makes the amount
/// A whatever U is (one U drawn), 7 * 41 = 287; then the oil is 0.
#[test]
fn oil_below_zero_after_a_seizure_is_fined() {
    let mut s = stolen();
    let (mut oil, mut money) = (int(3), int(1000));
    stolen_oil_found(&mut s, 0, &mut oil).unwrap();
    assert_eq!(oil, int(-7));
    assert_eq!(court_answer(&mut s, 0, false, oil, &mut money, int(41), &mut ScriptedRolls::new(&[u2()])), Ok(Some(int(287))));
    assert_eq!((oil, money), (int(-7), int(713)), "the oil stays until the fine's box is gone");
    end_seizure(&mut s, 0, true, &mut oil, &mut ScriptedRolls::new(&[]));
    assert_eq!(oil, Real48::ZERO);
}

/// E26 without stolen oil (05D0:3699-36D2): the court takes the case, `court_timer := Roll(20) + 10`, and the timer is 0.
#[test]
fn without_stolen_oil_the_court_opens_the_case() {
    let mut s = stolen();
    s.stolen_oil_flag[0] = false;
    let mut oil = int(100);
    assert_eq!(stolen_oil_found(&mut s, 0, &mut oil), Ok(Some(Found::CaseOpened)));
    assert_eq!((s.court_timer[0], s.stolen_oil_timer[0]), (0, 1));
    open_case(&mut s, 0, &mut ScriptedRolls::new(&[roll(20, 20)]));
    assert_eq!((s.court_timer[0], s.stolen_oil_timer[0], oil), (30, 0, int(100)));
}

/// A case ready for its verdict: `court_timer` 1, pending.
fn case(barrels: Real48, price: Real48) -> EventState {
    let mut s = EventState::default();
    s.court_timer[0] = 1;
    s.court_case_pending[0] = true;
    s.oil_offer_barrels[0] = barrels;
    s.oil_offer_price = price;
    s
}

/// Just below 0.1 (05D0:3749) loses the case; just above it wins (rtl_emu: lt and gt against 7d cd cc cc cc 4c).
fn loses() -> Draw {
    Draw::Real(random_real_of(0x1999_9999))
}
fn wins() -> Draw {
    Draw::Real(random_real_of(0x1999_999A))
}

/// KOM-168 case 4 and open question 3 (05D0:36D6-38DD), from a set-up state: no draw unless `court_timer` is 1; the verdict clears
/// the case and reads `oil_offer_price` as it stands. Barrels 3463/76 at 824674/76: lost, costs `U*(value/100) + 1.0` with U of
/// seed 2BFF90AEh are 8a 07 ea 8c b1 54, where `(U*value)/100 + 1` and `U*(b*(p/100)) + 1` give 8a 06 … and 8a 05 …; money 1000
/// becomes 88 e4 57 cc 39 15. The same case after a later offer overwrote the price with 41 costs 83 14 17 34 bf 06 (rtl_emu).
#[test]
fn the_verdict_reads_the_offer_price_as_it_stands() {
    let (b, p) = (int(3463).div(int(76)).unwrap(), int(824_674).div(int(76)).unwrap());
    let mut s = case(b, p);
    s.court_timer[0] = 2;
    assert_eq!(court_verdict(&mut s, 0, &mut ScriptedRolls::new(&[])), Ok(None));
    let u = Draw::Real(random_real_of(0x2BFF_90AE));
    let mut s = case(b, p);
    let v = court_verdict(&mut s, 0, &mut ScriptedRolls::new(&[loses()])).unwrap().unwrap();
    assert_eq!(v, Verdict { won: false, value: bytes("93dfd6256c71") });
    assert_eq!((s.court_timer[0], s.court_case_pending[0]), (0, false));
    let (mut deal, mut money) = (int(5), int(1000));
    assert_eq!(court_costs(v, &mut deal, &mut money, &mut ScriptedRolls::new(&[u])), Ok(bytes("8a07ea8cb154")));
    assert_eq!((money, deal), (int(1000), int(5)), "a lost case pays nothing back");
    assert_eq!(money.sub(bytes("8a07ea8cb154")).unwrap(), bytes("88e457cc3915"), "the costs, as the caller takes them");
    let mut s = case(b, int(41));
    let v = court_verdict(&mut s, 0, &mut ScriptedRolls::new(&[loses()])).unwrap().unwrap();
    let mut money = int(1000);
    assert_eq!(court_costs(v, &mut deal, &mut money, &mut ScriptedRolls::new(&[u])), Ok(bytes("83141734bf06")));
}

/// E27 won (05D0:37A4-3851): `oil_deal_cost` is paid back and zeroed, then costs `U*(value/20) + 10.0` are taken. Barrels
/// 15430/42 at 871095/42 and U of seed 4B0629A8h: costs 91 17 7f 9e 16 5a (`(U*value)/20` and `U*(b*(p/20))` give 91 16 … and
/// 91 18 …). Money 940587/21 and deal 47505/21: `(money + deal) - costs` = 90 2e fe 3c 61 fc, where `money + (deal - costs)` and
/// `(money - costs) + deal` give 90 2d … and 90 2f … (rtl_emu).
#[test]
fn a_won_case_pays_the_deal_back_then_the_costs() {
    let mut s = case(int(15430).div(int(42)).unwrap(), int(871_095).div(int(42)).unwrap());
    let v = court_verdict(&mut s, 0, &mut ScriptedRolls::new(&[wins()])).unwrap().unwrap();
    assert!(v.won);
    let (mut deal, mut money) = (int(47505).div(int(21)).unwrap(), int(940_587).div(int(21)).unwrap());
    let u = Draw::Real(random_real_of(0x4B06_29A8));
    assert_eq!(court_costs(v, &mut deal, &mut money, &mut ScriptedRolls::new(&[u])), Ok(bytes("91177f9e165a")));
    assert_eq!((money.sub(bytes("91177f9e165a")).unwrap(), deal), (bytes("902efe3c61fc"), Real48::ZERO));
}

// ---- KOM-169 (EV5): E28 to E31 ----

fn seed(s: u32) -> Draw {
    Draw::Real(random_real_of(s))
}
fn bc() -> Real48 {
    int(37).div(int(10)).unwrap()
}

/// E28's chance: no draw at oil 900.0 (`> 900.0`, 05D0:38F9-3906); above it, `U < 0.001`: seed 00418937h is the last below
/// and 00418938h the first not below (rtl_emu `RealCmp`).
#[test]
fn the_depot_fire_needs_more_than_900_barrels_and_u_below_0_001() {
    assert!(!oil_fire(int(900), &mut ScriptedRolls::new(&[])));
    assert!(oil_fire(int(901), &mut ScriptedRolls::new(&[seed(0x0041_8937)])));
    assert!(!oil_fire(int(901), &mut ScriptedRolls::new(&[seed(0x0041_8938)])));
}

/// E28's burnt oil, `U * (oil/2) + oil/100`, with oil 1234577/7 and U of seed 795B929Fh: 90 99 0f a7 2f 2a, and the oil left
/// 92 ac 60 1f b0 01 (rtl_emu). `U * (oil/2 + oil/100)` gives 90 91 …, and `(oil - U*(oil/2)) - oil/100` leaves 92 ab ….
/// `U * (oil/2)` and `(U * oil)/2` give the same bytes: a division by 2.0 only lowers the exponent.
#[test]
fn the_fire_burns_half_the_oil_times_u_plus_a_hundredth() {
    let oil = int(1_234_577).div(int(7)).unwrap();
    let burnt = burn_oil(oil, &mut ScriptedRolls::new(&[seed(0x795B_929F)])).unwrap();
    assert_eq!((burnt, oil.sub(burnt).unwrap()), (bytes("90990fa72f2a"), bytes("92ac601fb001")));
}

/// E29's chance: no draw at land 200.0; above it, `U < BC * 0.00004`, at BC 37/10 seed 0009B307h is the last below and
/// 0009B308h the first not below (rtl_emu `RealCmp` on `BC * 0.00004`).
#[test]
fn the_earthquake_needs_more_than_200_acres_and_u_below_bc_times_0_00004() {
    let mut pl = Player { land: int(200), rating: bc(), ..Player::default() };
    assert!(!earthquake(&pl, &mut ScriptedRolls::new(&[])).unwrap());
    pl.land = int(201);
    assert!(earthquake(&pl, &mut ScriptedRolls::new(&[seed(0x0009_B307)])).unwrap());
    assert!(!earthquake(&pl, &mut ScriptedRolls::new(&[seed(0x0009_B308)])).unwrap());
}

/// E30's chance: no draw at land 600.0; above it, `U < BC * 0.00002`, at BC 37/10 seeds 0004D983h and 0004D984h.
#[test]
fn the_bomber_needs_more_than_600_acres_and_u_below_bc_times_0_00002() {
    let mut pl = Player { land: int(600), rating: bc(), ..Player::default() };
    assert!(!bomber(&pl, &mut ScriptedRolls::new(&[])).unwrap());
    pl.land = int(601);
    assert!(bomber(&pl, &mut ScriptedRolls::new(&[seed(0x0004_D983)])).unwrap());
    assert!(!bomber(&pl, &mut ScriptedRolls::new(&[seed(0x0004_D984)])).unwrap());
}

/// KOM-169 case 1 (F6): `Random` gets the low word of `Round(land/2)`. Land 131082: `Round(65541)`, so `Random(5)`; with 3 drawn,
/// E29 loses `3 + land/100` = 8b a4 70 3d 3a 24 and leaves 91 3d 0a 17 74 7d (rtl_emu).
#[test]
fn the_land_bound_is_the_low_word_of_half_the_land() {
    let land = int(131_082);
    let lost = lose_land(land, int(100), &mut ScriptedRolls::new(&[Draw::Random { n: 5, value: 3 }])).unwrap();
    assert_eq!((lost, land.sub(lost).unwrap()), (bytes("8ba4703d3a24"), bytes("913d0a17747d")));
}

/// KOM-169 case 1 (F6): land 262144 halves to 131072, a multiple of 65536, so the bound is `Random(0)`, which draws and gives 0:
/// E29 loses exactly land/100 (8c 71 3d 0a d7 23) and E30 land/10 (8f cd cc cc cc 4c).
#[test]
fn at_a_multiple_of_65536_the_land_bound_is_random_0() {
    for (divisor, lost, left) in [(100, "8c713d0ad723", "920ad7a3707d"), (10, "8fcdcccccc4c", "926666666666")] {
        let land = int(262_144);
        let got = lose_land(land, int(divisor), &mut ScriptedRolls::new(&[Draw::Random { n: 0, value: 0 }])).unwrap();
        assert_eq!((got, land.sub(got).unwrap()), (bytes(lost), bytes(left)), "divisor {divisor}");
    }
}

/// An ordinary bound: land 1001 halves to 500.5, which `Round` takes to 501 (rtl_emu `RealRound`); E30 loses `400 + land/10`
/// = 89 cd cc cc 0c 7a and leaves 89 33 33 33 73 7a.
#[test]
fn the_bomber_loses_random_half_the_land_plus_a_tenth() {
    let land = int(1001);
    let lost = lose_land(land, int(10), &mut ScriptedRolls::new(&[Draw::Random { n: 501, value: 400 }])).unwrap();
    assert_eq!((lost, land.sub(lost).unwrap()), (bytes("89cdcccc0c7a"), bytes("89333333737a")));
}

/// E31's chance `U < 0.0005` (seeds 0020C49Bh below, 0020C49Ch not), then the fee `AmountEvent(BC * 10, -5, -1)`. At BC 342/22
/// and U of seed 6513270Fh the fee is 89 f5 bf 87 2b 67 and money 43375 becomes 90 80 f0 a8 a0 27 (rtl_emu). `U * (50 * BC)`
/// and `(U * 5) * A` give 89 f4 …. `5 * (BC * 10)` and `(5 * BC) * 10` give the same bytes for every input: 10 is 5 times 2,
/// and a product by 2 only raises the exponent, so both round `BC * 1.25` and then that times 1.25.
#[test]
fn the_parcel_charges_a_delivery_fee_of_bc_times_10_up_to_six_times() {
    let mut pl = Player { money: int(43375), rating: int(342).div(int(22)).unwrap(), ..Player::default() };
    assert_eq!(parcel(&mut pl, &mut ScriptedRolls::new(&[seed(0x0020_C49C)])).unwrap(), None);
    let fee = parcel(&mut pl, &mut ScriptedRolls::new(&[seed(0x0020_C49B), seed(0x6513_270F)])).unwrap();
    assert_eq!((fee, pl.money), (Some(bytes("89f5bf872b67")), bytes("9080f0a8a027")));
}

/// E31's gift: `U < 0.8` (seed CCCCCCCCh below, CCCCCCCDh not: the bomb), then `U * ((money / land_price) * 0.5) + 40.0`. With
/// money 751904, land price 914 and U of seed B0C11FDFh: 89 1b 95 d7 ff 21 acres, land 84 becomes 89 1b 95 d7 ff 4b (rtl_emu).
/// Each other grouping gives 89 1a 95 d7 ff 21: `((U * money) / land_price) * 0.5 + 40`, `(money / (land_price / U)) * 0.5 + 40`
/// and `(money * (U / land_price)) * 0.5 + 40` (review r1 SPEC 1). Where the 0.5 goes does not change the bytes: a product by
/// 0.5 only lowers the exponent.
#[test]
fn the_gift_is_half_the_land_the_money_buys_times_u_plus_40() {
    let money = int(751_904);
    assert_eq!(parcel_gift(money, int(914), &mut ScriptedRolls::new(&[seed(0xCCCC_CCCD)])).unwrap(), None);
    let acres = parcel_gift(money, int(914), &mut ScriptedRolls::new(&[seed(0xCCCC_CCCC), seed(0xB0C1_1FDF)])).unwrap().unwrap();
    assert_eq!((acres, int(84).add(acres).unwrap()), (bytes("891b95d7ff21"), bytes("891b95d7ff4b")));
}

/// The land left is `land - (R + land/k)`, the loss subtracted whole (RealAdd 05D0:3C99, then RealSub 05D0:3D01). At land
/// 107019 (91 00 00 80 05 51), `Round(53509.5)` = 53510, and R = 44140: E30 loses 90 67 66 e6 39 56 and leaves 90 99 99 19 d1 4b,
/// where `(land - R) - land/10` would leave 90 9a … (review r1 SPEC 2, rtl_emu).
#[test]
fn the_land_left_is_the_land_less_the_whole_loss() {
    let land = int(107_019);
    let lost = lose_land(land, int(10), &mut ScriptedRolls::new(&[Draw::Random { n: 53510, value: 44140 }])).unwrap();
    assert_eq!((lost, land.sub(lost).unwrap()), (bytes("906766e63956"), bytes("90999919d14b")));
}

/// KOM-169 case 2: the bomb takes car and house, value and count, and makes no draw.
#[test]
fn the_bomb_zeroes_car_and_house() {
    let mut pl = Player { car: 5, house_rooms: 3, money: int(1000), ..Player::default() };
    let mut m = Market { car_value: int(4000), house_value: int(2000), land_price: int(300), ..Market::default() };
    parcel_bomb(&mut pl, &mut m);
    assert_eq!((pl.car, pl.house_rooms, m.car_value, m.house_value), (0, 0, Real48::ZERO, Real48::ZERO));
    assert_eq!((pl.money, m.land_price), (int(1000), int(300)));
}

/// E31's wound: `U < 0.1` (seed 19999999h below, 1999999Ah not), then `Roll(12) + 12` hospital days.
#[test]
fn the_bomb_wounds_below_one_tenth_for_12_to_24_days() {
    assert_eq!(wounded(&mut ScriptedRolls::new(&[seed(0x1999_999A)])), None);
    assert_eq!(wounded(&mut ScriptedRolls::new(&[seed(0x1999_9999), Draw::Random { n: 12, value: 11 }])), Some(24));
}
