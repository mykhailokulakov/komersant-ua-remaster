//! `spec/mafia.md` M2 to M6 and M8 to M10 (KOM-176 test cases 1, 4 and 6, and each rule's gate, draws and threshold). Expected Real48 bytes
//! come from the original routines run by `remake/domain/tests/gen/rtl_emu.py`'s interpreter (1462:0992 add, 0998 sub, 09A4 mul,
//! 09AA div), with inputs chosen so that the other groupings give other bytes.
#[allow(dead_code)] // the shared fake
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

/// A draw below every chance here (seed 1).
fn fires() -> Draw {
    Draw::Real(random_real_of(1))
}
/// A draw above every chance (seed FFFFFFFFh).
fn never() -> Draw {
    Draw::Real(random_real_of(0xFFFF_FFFF))
}

/// The second player, with the mafia charging.
fn extorting() -> MafiaState {
    let mut s = MafiaState::default();
    s.ransom_refused[1] = true;
    s.extorting[1] = true;
    s
}

/// M2: with the ransom refused, `U < BC * 0.0002`, then `Roll(8) + 2`; before the refusal, or once charging, no draw.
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

/// Case 1, a free detective: `U < 0.02`, `U < 0.1`, `Roll(4)`, fee 0.0; no fee draw.
#[test]
fn a_free_detective_draws_two_chances_and_a_pick() {
    let mut s = extorting();
    s.detective_fee_due[1] = int(5);
    let mut r = ScriptedRolls::new(&[fires(), fires(), Draw::Random { n: 4, value: 2 }]);
    assert!(offer(&mut s, 1, int(1), &mut r).unwrap());
    assert_eq!((s.hired_detective[1], s.detective_fee_due[1], s.detective_hired[1]), (3, Real48::ZERO, false));
}

/// Case 1, a paid detective: `U < 0.02`, not `U < 0.1`, `Roll(7) + 4`, then the fee's `U`. BC = 118/3 and `U` of seed FCE42C82h:
/// `(U * BC) * 2000 + BC * 1000` gives 91 1c a1 5c 9a 64; `BC * (U * 2000) + BC * 1000`, `U * (BC * 2000) + BC * 1000` and
/// `BC * (U * 2000 + 1000)` each give 91 1b a1 5c 9a 64.
#[test]
fn a_paid_detective_draws_his_fee_after_the_pick() {
    let mut s = extorting();
    let bc = int(118).div(int(3)).unwrap();
    let mut r = ScriptedRolls::new(&[fires(), never(), Draw::Random { n: 7, value: 0 }, Draw::Real(random_real_of(0xFCE4_2C82))]);
    assert!(offer(&mut s, 1, bc, &mut r).unwrap());
    assert_eq!((s.hired_detective[1], s.detective_fee_due[1]), (5, bytes("911ca15c9a64")));
}

/// M3's gates: no draw without the mafia or with a detective hired; one draw when the chance misses.
#[test]
fn the_offer_draws_only_while_charging_with_no_detective() {
    let mut s = MafiaState::default();
    assert!(!offer(&mut s, 1, int(1), &mut ScriptedRolls::new(&[])).unwrap());
    let mut s = extorting();
    assert!(!offer(&mut s, 1, int(1), &mut ScriptedRolls::new(&[never()])).unwrap());
    hire(&mut s, 1, true);
    assert!(!offer(&mut s, 1, int(1), &mut ScriptedRolls::new(&[])).unwrap());
}

/// M4: `U < 0.04`, then `Roll(10)`; a new report counts and is kept, the same one again is `Repeated` and counts nothing.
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

/// Case 4 (OQ1): freedom on the seventh report clears the share, the set, the hiring, the count and both flags, and leaves the fee.
/// The `U` is drawn first, though the count alone frees.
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

/// M5's gates: no draw unless charging; `U < 0.005 / BC` frees; six reports and a miss do not.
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

/// M5 with a BC of 0 divides by zero before the draw, the original's runtime error 200.
#[test]
fn freedom_with_zero_bc_halts() {
    assert!(freedom(&extorting(), 1, Real48::ZERO, &mut ScriptedRolls::new(&[])).is_err());
}

/// M6: with `wife_lost`, `U < 0.004` clears it; without, no draw.
#[test]
fn the_bride_draws_only_while_the_wife_is_lost() {
    let mut s = MafiaState::default();
    assert!(!bride(&mut s, 1, &mut ScriptedRolls::new(&[])));
    s.wife_lost[1] = true;
    assert!(!bride(&mut s, 1, &mut ScriptedRolls::new(&[never()])));
    assert!(bride(&mut s, 1, &mut ScriptedRolls::new(&[fires()])));
    assert!(!s.wife_lost[1]);
}

/// Case 5 in the domain: with `wife_lost` 0 the chance is drawn before `ransom_refused` is tested, so a refused player still draws
/// it; with `wife_lost` there is no draw.
#[test]
fn the_ransom_draws_between_its_two_flag_tests() {
    let mut s = MafiaState::default();
    s.ransom_refused[1] = true;
    assert_eq!(ransom(&s, 1, int(1), int(0), int(0), &mut ScriptedRolls::new(&[fires()])).unwrap(), None);
    s.wife_lost[1] = true;
    assert_eq!(ransom(&s, 1, int(1), int(0), int(0), &mut ScriptedRolls::new(&[])).unwrap(), None);
}

/// M8's ransom: `U * (money/10 + lent/10) + money/1000`, the `U` drawn after the chance. Money 4484974/7, lent 6890640/3, `U` of
/// seed 14485FB7h: 8f 40 a2 17 d6 3a; `U * ((money + lent)/10)` gives 8f 42 …, `U * money/10 + U * lent/10` gives 8f 41 ….
#[test]
fn the_ransom_groups_as_the_original() {
    let money = int(4_484_974).div(int(7)).unwrap();
    let lent = int(6_890_640).div(int(3)).unwrap();
    let mut r = ScriptedRolls::new(&[fires(), Draw::Real(random_real_of(0x1448_5FB7))]);
    assert_eq!(ransom(&MafiaState::default(), 1, int(1), lent, money, &mut r).unwrap(), Some(bytes("8f40a217d63a")));
}

/// Case 6: a refused ransom sets `ransom_refused` and `wife_lost` and keeps the cash; a paid one clears both and takes the ransom
/// (94 92 24 69 6c 1c - 8f 40 a2 17 d6 3a = 94 80 67 b8 95 16).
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

// ---- KOM-176 r1 QUAL 1: each chance on both sides of its threshold, at BC = 37/10 where BC enters it ----
// Each pair is the last seed whose `U` is below the threshold and the next one, found with the original `RealCmp` (1462:09B4)
// run by `rtl_emu.py` against the threshold it computes (mul 09A4, div 09AA) in the listing's operand order.

fn seed(s: u32) -> Draw {
    Draw::Real(random_real_of(s))
}

fn bc() -> Real48 {
    int(37).div(int(10)).unwrap()
}

/// M2: `U < BC * 0.0002` (76 38 32 8f fc 41 at BC 3.7): seed 00307F23h fires, 00307F24h does not.
#[test]
fn the_demand_threshold_is_bc_times_0_0002() {
    let mut s = MafiaState::default();
    s.ransom_refused[1] = true;
    assert_eq!(demand(&s, 1, bc(), &mut ScriptedRolls::new(&[seed(0x0030_7F24)])).unwrap(), None);
    assert_eq!(demand(&s, 1, bc(), &mut ScriptedRolls::new(&[seed(0x0030_7F23), Draw::Random { n: 8, value: 0 }])).unwrap(), Some(3));
}

/// M3: `U < 0.02` (seed 051EB851h fires, 051EB852h does not), then `U < 0.1` for a free detective (19999999h free, 1999999Ah paid).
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

/// M4: `U < 0.04`: seed 0A3D70A3h reports, 0A3D70A4h does not.
#[test]
fn the_report_threshold_is_0_04() {
    let mut s = extorting();
    s.detective_hired[1] = true;
    assert_eq!(report(&mut s, 1, &mut ScriptedRolls::new(&[seed(0x0A3D_70A4)])), None);
    assert_eq!(report(&mut s, 1, &mut ScriptedRolls::new(&[seed(0x0A3D_70A3), Draw::Random { n: 10, value: 0 }])), Some(Report::New(1)));
}

/// M5: `U < 0.005 / BC` (77 0b b8 d3 1f 31 at BC 3.7): seed 00588FE9h frees, 00588FEAh does not.
#[test]
fn the_freedom_threshold_is_0_005_over_bc() {
    let s = extorting();
    assert!(!freedom(&s, 1, bc(), &mut ScriptedRolls::new(&[seed(0x0058_8FEA)])).unwrap());
    assert!(freedom(&s, 1, bc(), &mut ScriptedRolls::new(&[seed(0x0058_8FE9)])).unwrap());
}

/// M6: `U < 0.004`: seed 010624DDh brings the bride, 010624DEh does not.
#[test]
fn the_bride_threshold_is_0_004() {
    let mut s = MafiaState::default();
    s.wife_lost[1] = true;
    assert!(!bride(&mut s, 1, &mut ScriptedRolls::new(&[seed(0x0106_24DE)])));
    assert!(bride(&mut s, 1, &mut ScriptedRolls::new(&[seed(0x0106_24DD)])));
}

/// M8: `U < BC * 0.00004` (74 93 8e 72 30 1b at BC 3.7): seed 0009B307h demands, 0009B308h does not.
#[test]
fn the_ransom_threshold_is_bc_times_0_00004() {
    let s = MafiaState::default();
    assert_eq!(ransom(&s, 1, bc(), int(0), int(1000), &mut ScriptedRolls::new(&[seed(0x0009_B308)])).unwrap(), None);
    assert!(ransom(&s, 1, bc(), int(0), int(1000), &mut ScriptedRolls::new(&[seed(0x0009_B307), never()])).unwrap().is_some());
}
