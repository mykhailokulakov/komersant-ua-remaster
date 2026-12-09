#[allow(dead_code)]
mod support;
use domain::mafia::{answer_ransom, bride, demand, extort, free, freedom, hire, offer, pay_ransom, ransom, report, MafiaState, Report};
use domain::real48::Real48;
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

fn fires() -> Draw {
    Draw::Real(random_real_of(1))
}
fn never() -> Draw {
    Draw::Real(random_real_of(0xFFFF_FFFF))
}

fn extorting() -> MafiaState {
    let mut s = MafiaState::default();
    s.ransom_refused[1] = true;
    s.extorting[1] = true;
    s
}

#[test]
fn the_demand_draws_its_chance_then_the_share() {
    let mut s = MafiaState::default();
    let mut percent = 0;
    assert_eq!(demand(&s, 1, int(1), &mut ScriptedRolls::new(&[])).unwrap(), None);
    s.ransom_refused[1] = true;
    assert_eq!(demand(&s, 1, int(1), &mut ScriptedRolls::new(&[never()])).unwrap(), None);
    let share = demand(&s, 1, int(1), &mut ScriptedRolls::new(&[fires(), Draw::Random { n: 8, value: 7 }])).unwrap();
    assert_eq!((share, s.extorting[1]), (Some(10), false));
    extort(&mut s, 1, 10, &mut percent);
    assert_eq!((s.extorting[1], percent), (true, 10));
    assert_eq!(demand(&s, 1, int(1), &mut ScriptedRolls::new(&[])).unwrap(), None);
}

#[test]
fn a_free_detective_draws_two_chances_and_a_pick() {
    let mut s = extorting();
    s.detective_fee_due[1] = int(5);
    let mut r = ScriptedRolls::new(&[fires(), fires(), Draw::Random { n: 4, value: 2 }]);
    assert!(offer(&mut s, 1, int(1), &mut r).unwrap());
    assert_eq!((s.hired_detective[1], s.detective_fee_due[1], s.detective_hired[1]), (3, Real48::ZERO, false));
}

#[test]
fn a_paid_detective_draws_his_fee_after_the_pick() {
    let mut s = extorting();
    let bc = int(118).div(int(3)).unwrap();
    let mut r = ScriptedRolls::new(&[fires(), never(), Draw::Random { n: 7, value: 0 }, Draw::Real(random_real_of(0xFCE4_2C82))]);
    assert!(offer(&mut s, 1, bc, &mut r).unwrap());
    assert_eq!((s.hired_detective[1], s.detective_fee_due[1]), (5, bytes("911ca15c9a64")));
}

#[test]
fn the_offer_draws_only_while_charging_with_no_detective() {
    let mut s = MafiaState::default();
    assert!(!offer(&mut s, 1, int(1), &mut ScriptedRolls::new(&[])).unwrap());
    let mut s = extorting();
    assert!(!offer(&mut s, 1, int(1), &mut ScriptedRolls::new(&[never()])).unwrap());
    hire(&mut s, 1, true);
    assert!(!offer(&mut s, 1, int(1), &mut ScriptedRolls::new(&[])).unwrap());
}

#[test]
fn a_repeated_report_counts_nothing() {
    let mut s = extorting();
    assert_eq!(report(&mut s, 1, &mut ScriptedRolls::new(&[])), None);
    s.detective_hired[1] = true;
    assert_eq!(report(&mut s, 1, &mut ScriptedRolls::new(&[never()])), None);
    let k10 = |v| [fires(), Draw::Random { n: 10, value: v }];
    assert_eq!(report(&mut s, 1, &mut ScriptedRolls::new(&k10(9))), Some(Report::New(10)));
    assert_eq!(report(&mut s, 1, &mut ScriptedRolls::new(&k10(9))), Some(Report::Repeated));
    assert_eq!((s.advice_count[1], s.advice_seen[1]), (1, 1 << 10));
}

#[test]
fn the_fee_survives_freedom() {
    let mut s = extorting();
    s.detective_hired[1] = true;
    s.detective_fee_due[1] = int(777);
    s.advice_count[1] = 7;
    s.advice_seen[1] = 0b111_1111_0;
    let mut percent = 6;
    assert!(freedom(&s, 1, int(1), &mut ScriptedRolls::new(&[never()])).unwrap());
    free(&mut s, 1, &mut percent);
    assert_eq!(percent, 0);
    assert_eq!(s.detective_fee_due[1], int(777));
    let cleared = MafiaState { detective_fee_due: s.detective_fee_due, hired_detective: s.hired_detective, ..MafiaState::default() };
    assert_eq!(s, cleared);
}

#[test]
fn freedom_draws_only_while_charging() {
    let s = MafiaState::default();
    assert!(!freedom(&s, 1, int(1), &mut ScriptedRolls::new(&[])).unwrap());
    let mut s = extorting();
    s.advice_count[1] = 6;
    assert!(!freedom(&s, 1, int(1), &mut ScriptedRolls::new(&[never()])).unwrap());
    assert!(freedom(&s, 1, int(1), &mut ScriptedRolls::new(&[fires()])).unwrap());
    assert!(s.extorting[1], "the cells are `free`'s, after the boxes");
}

#[test]
fn freedom_with_zero_bc_halts() {
    assert!(freedom(&extorting(), 1, Real48::ZERO, &mut ScriptedRolls::new(&[])).is_err());
}

#[test]
fn the_bride_draws_only_while_the_wife_is_lost() {
    let mut s = MafiaState::default();
    assert!(!bride(&mut s, 1, &mut ScriptedRolls::new(&[])));
    s.wife_lost[1] = true;
    assert!(!bride(&mut s, 1, &mut ScriptedRolls::new(&[never()])));
    assert!(bride(&mut s, 1, &mut ScriptedRolls::new(&[fires()])));
    assert!(!s.wife_lost[1]);
}

#[test]
fn the_ransom_draws_between_its_two_flag_tests() {
    let mut s = MafiaState::default();
    s.ransom_refused[1] = true;
    assert_eq!(ransom(&s, 1, int(1), int(0), int(0), &mut ScriptedRolls::new(&[fires()])).unwrap(), None);
    s.wife_lost[1] = true;
    assert_eq!(ransom(&s, 1, int(1), int(0), int(0), &mut ScriptedRolls::new(&[])).unwrap(), None);
}

#[test]
fn the_ransom_groups_as_the_original() {
    let money = int(4_484_974).div(int(7)).unwrap();
    let lent = int(6_890_640).div(int(3)).unwrap();
    let mut r = ScriptedRolls::new(&[fires(), Draw::Real(random_real_of(0x1448_5FB7))]);
    assert_eq!(ransom(&MafiaState::default(), 1, int(1), lent, money, &mut r).unwrap(), Some(bytes("8f40a217d63a")));
}

#[test]
fn a_refused_ransom_sets_both_flags() {
    let money = int(4_484_974).div(int(7)).unwrap();
    let (amount, mut cash) = (bytes("8f40a217d63a"), money);
    let mut s = MafiaState::default();
    answer_ransom(&mut s, 1, false);
    assert_eq!((s.ransom_refused[1], s.wife_lost[1], cash), (true, true, money));
    let mut s = MafiaState::default();
    answer_ransom(&mut s, 1, true);
    pay_ransom(amount, &mut cash).unwrap();
    assert_eq!((s.ransom_refused[1], s.wife_lost[1], cash), (false, false, bytes("948067b89516")));
}


fn seed(s: u32) -> Draw {
    Draw::Real(random_real_of(s))
}

fn bc() -> Real48 {
    int(37).div(int(10)).unwrap()
}

#[test]
fn the_demand_threshold_is_bc_times_0_0002() {
    let mut s = MafiaState::default();
    s.ransom_refused[1] = true;
    assert_eq!(demand(&s, 1, bc(), &mut ScriptedRolls::new(&[seed(0x0030_7F24)])).unwrap(), None);
    assert_eq!(demand(&s, 1, bc(), &mut ScriptedRolls::new(&[seed(0x0030_7F23), Draw::Random { n: 8, value: 0 }])).unwrap(), Some(3));
}

#[test]
fn the_offer_thresholds_are_0_02_and_0_1() {
    let mut s = extorting();
    assert!(!offer(&mut s, 1, bc(), &mut ScriptedRolls::new(&[seed(0x051E_B852)])).unwrap());
    let free = [seed(0x051E_B851), seed(0x1999_9999), Draw::Random { n: 4, value: 0 }];
    assert!(offer(&mut s, 1, bc(), &mut ScriptedRolls::new(&free)).unwrap());
    let paid = [seed(0x051E_B851), seed(0x1999_999A), Draw::Random { n: 7, value: 0 }, never()];
    assert!(offer(&mut s, 1, bc(), &mut ScriptedRolls::new(&paid)).unwrap());
    assert_eq!(s.hired_detective[1], 5);
}

#[test]
fn the_report_threshold_is_0_04() {
    let mut s = extorting();
    s.detective_hired[1] = true;
    assert_eq!(report(&mut s, 1, &mut ScriptedRolls::new(&[seed(0x0A3D_70A4)])), None);
    assert_eq!(report(&mut s, 1, &mut ScriptedRolls::new(&[seed(0x0A3D_70A3), Draw::Random { n: 10, value: 0 }])), Some(Report::New(1)));
}

#[test]
fn the_freedom_threshold_is_0_005_over_bc() {
    let s = extorting();
    assert!(!freedom(&s, 1, bc(), &mut ScriptedRolls::new(&[seed(0x0058_8FEA)])).unwrap());
    assert!(freedom(&s, 1, bc(), &mut ScriptedRolls::new(&[seed(0x0058_8FE9)])).unwrap());
}

#[test]
fn the_bride_threshold_is_0_004() {
    let mut s = MafiaState::default();
    s.wife_lost[1] = true;
    assert!(!bride(&mut s, 1, &mut ScriptedRolls::new(&[seed(0x0106_24DE)])));
    assert!(bride(&mut s, 1, &mut ScriptedRolls::new(&[seed(0x0106_24DD)])));
}

#[test]
fn the_ransom_threshold_is_bc_times_0_00004() {
    let s = MafiaState::default();
    assert_eq!(ransom(&s, 1, bc(), int(0), int(1000), &mut ScriptedRolls::new(&[seed(0x0009_B308)])).unwrap(), None);
    assert!(ransom(&s, 1, bc(), int(0), int(1000), &mut ScriptedRolls::new(&[seed(0x0009_B307), never()])).unwrap().is_some());
}
