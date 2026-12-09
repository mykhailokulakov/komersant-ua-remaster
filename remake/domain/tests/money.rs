use domain::money::{format_money, Magnitude};
use domain::real48::Real48;

const NEG_9001_29: [u8; 6] = [0x8e, 0xc3, 0xf5, 0x28, 0xa5, 0x8c];

fn ratio(n: i32, d: i32) -> Real48 {
    Real48::from_i32(n).div(Real48::from_i32(d)).unwrap()
}

fn units(x: Real48) -> (String, u32) {
    let m = format_money(x, true).unwrap();
    match m.magnitude() {
        Magnitude::Units { printed } => (m.number().to_string(), printed),
        other => panic!("{other:?}"),
    }
}

#[test]
fn s11_amount_is_sign_then_width_6() {
    let m = format_money(Real48::from_bytes(NEG_9001_29), true).unwrap();
    assert_eq!(m.number(), "-  9001");
    assert_eq!(m.magnitude(), Magnitude::Units { printed: 9001 });
    assert!(m.unit());
}

#[test]
fn ending_integer_is_the_printed_rounded_one() {
    assert_eq!(units(ratio(106, 10)), ("    11".to_string(), 11));
    assert_eq!(units(ratio(14, 10)), ("     1".to_string(), 1));
    assert_eq!(units(ratio(23, 2)), ("    11".to_string(), 11));
    assert_eq!(units(ratio(25, 2)), ("    13".to_string(), 13));
    assert_eq!(units(Real48::ZERO), ("     0".to_string(), 0));
}

#[test]
fn unit_flag_is_carried() {
    let m = format_money(Real48::from_i32(150), false).unwrap();
    assert_eq!((m.number(), m.unit()), ("   150", false));
}

#[test]
fn thresholds_of_rule_24() {
    assert_eq!(units(Real48::from_i32(999_999)), ("999999".to_string(), 999_999));
    let k = |x: Real48| {
        let m = format_money(x, true).unwrap();
        (m.number().to_string(), m.magnitude())
    };
    let e6 = Real48::from_i32(1_000_000);
    let e9 = Real48::from_i32(1_000_000_000);
    let e12 = e9.mul(Real48::from_i32(1000)).unwrap();
    assert_eq!(k(e6), (" 1.000".to_string(), Magnitude::Million));
    assert_eq!(k(Real48::from_i32(-2_500_000)), ("- 2.500".to_string(), Magnitude::Million));
    assert_eq!(k(e9), (" 1.000".to_string(), Magnitude::Billion));
    assert_eq!(k(e12), (" 1.000".to_string(), Magnitude::Trillion));
}

#[test]
fn exponent_form_from_1e15() {
    let e15 = Real48::from_i32(1_000_000).mul(Real48::from_i32(1_000_000_000)).unwrap();
    let m = format_money(e15, true).unwrap();
    assert_eq!((m.number(), m.magnitude()), (" 1.0000E+15", Magnitude::Exponent));
    let neg = Real48::ZERO.sub(e15).unwrap();
    assert_eq!(format_money(neg, false).unwrap().number(), "-1.0000E+15");
}
