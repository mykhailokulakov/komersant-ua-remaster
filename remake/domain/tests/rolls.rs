//! Contract of the scripted `Rolls` fake (KOM-96 test case 5).
mod support;
use domain::real48::Real48;
use domain::rolls::Rolls;
use support::{Draw, ScriptedRolls};

const HALF: [u8; 6] = [0x80, 0, 0, 0, 0, 0];

#[test]
fn hands_out_values_in_order() {
    let mut r = ScriptedRolls::new(&[Draw::Random { n: 15, value: 1 }, Draw::Real(Real48::from_bytes(HALF)), Draw::Random { n: 0, value: 0 }]);
    assert_eq!(r.random(15), 1);
    assert_eq!(r.random_real(), Real48::from_bytes(HALF));
    assert_eq!(r.random(0), 0);
    r.finish();
}

#[test]
#[should_panic(expected = "extra draw random(7) after 1 draws")]
fn fails_on_an_extra_draw() {
    let mut r = ScriptedRolls::new(&[Draw::Random { n: 15, value: 1 }]);
    r.random(15);
    r.random(7);
}

#[test]
#[should_panic(expected = "1 entries unused")]
fn fails_on_an_unused_entry() {
    ScriptedRolls::new(&[Draw::Random { n: 15, value: 1 }]).finish();
}

#[test]
#[should_panic(expected = "1 entries unused")]
fn drop_checks_unused_entries() {
    let _ = ScriptedRolls::new(&[Draw::Random { n: 15, value: 1 }]);
}

#[test]
#[should_panic(expected = "asked random(7), script has random(15)")]
fn fails_on_a_wrong_n() {
    ScriptedRolls::new(&[Draw::Random { n: 15, value: 1 }]).random(7);
}

#[test]
#[should_panic(expected = "asked random_real, script has random(15)")]
fn fails_on_random_real_for_random() {
    ScriptedRolls::new(&[Draw::Random { n: 15, value: 1 }]).random_real();
}

#[test]
#[should_panic(expected = "asked random(15), script has random_real")]
fn fails_on_random_for_random_real() {
    ScriptedRolls::new(&[Draw::Real(Real48::ZERO)]).random(15);
}

#[test]
#[should_panic(expected = "value 15 is not below n = 15")]
fn fails_on_a_value_not_below_n() {
    ScriptedRolls::new(&[Draw::Random { n: 15, value: 15 }]).random(15);
}

#[test]
#[should_panic(expected = "value 1 is not below n = 0")]
fn n_zero_allows_only_zero() {
    ScriptedRolls::new(&[Draw::Random { n: 0, value: 1 }]).random(0);
}

// R28 (KOM-118 F4, PR-105 QUAL 1 and 2): `RandomReal` (`1462:0E65`) returns `seed / 2^32` for a 32-bit seed, encoded as
// `adapter-random` does, so the fake hands out only such encodings. The first four values are the hunter's plants; the last
// three are the review's probes: exponent 0 with a mantissa, an exponent below 61h, and a low mantissa bit no seed can set.
fn hand_out(bytes: [u8; 6]) {
    ScriptedRolls::new(&[Draw::Real(Real48::from_bytes(bytes))]).random_real();
}

#[test]
#[should_panic(expected = "which RandomReal never returns")]
fn refuses_one() {
    hand_out(Real48::from_i32(1).to_bytes());
}

#[test]
#[should_panic(expected = "which RandomReal never returns")]
fn refuses_a_negative_value() {
    hand_out(Real48::from_i32(-3).to_bytes());
}

#[test]
#[should_panic(expected = "which RandomReal never returns")]
fn refuses_a_non_zero_low_mantissa_byte() {
    hand_out([0x80, 0x12, 0, 0, 0, 0]);
}

#[test]
#[should_panic(expected = "which RandomReal never returns")]
fn refuses_a_negative_zero() {
    hand_out([0, 0, 0, 0, 0, 0x80]);
}

#[test]
#[should_panic(expected = "which RandomReal never returns")]
fn refuses_a_mantissa_under_exponent_zero() {
    hand_out([0, 0, 0x12, 0x34, 0x56, 0]);
}

#[test]
#[should_panic(expected = "which RandomReal never returns")]
fn refuses_an_exponent_below_61h() {
    hand_out([0x60, 0, 0, 0, 0, 0]);
}

#[test]
#[should_panic(expected = "which RandomReal never returns")]
fn refuses_a_low_bit_no_seed_sets() {
    hand_out([0x7F, 0, 0x01, 0, 0, 0]);
}

#[test]
fn hands_out_the_extreme_seeds() {
    // Seed 1 (exponent 61h, k = 31) and seed FFFFFFFFh (exponent 80h, every mantissa bit) are RandomReal values.
    let ends = [[0x61, 0, 0, 0, 0, 0], [0x80, 0, 0xFF, 0xFF, 0xFF, 0x7F]].map(Real48::from_bytes);
    let mut r = ScriptedRolls::new(&ends.map(Draw::Real));
    assert_eq!([r.random_real(), r.random_real()], ends);
    r.finish();
}
