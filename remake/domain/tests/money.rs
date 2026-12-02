//! `FormatMoney` (`spec/bank.md` rule 24, 0DB6:0B1E) without its words (KOM-104 test case 5). Expected digits are the
//! checklist's (S11) or `Str` by hand; the ending integer is the one the digits show (R27, Hunt 13).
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

/// Checklist S11 observed «-  9001 Гробль»: sign, `Str(|x|:6:0)`, ending of 9001.
#[test]
fn s11_amount_is_sign_then_width_6() {
    let m = format_money(Real48::from_bytes(NEG_9001_29), true).unwrap();
    assert_eq!(m.number(), "-  9001");
    assert_eq!(m.magnitude(), Magnitude::Units { printed: 9001 });
    assert!(m.unit());
}

/// Hunt 13 answer: the ending takes the printed integer. `Str` rounds half up, on digits it gets by Real48 arithmetic:
/// 11.5 is scaled to 1.15, whose nearest Real48 lies just below 1.15, so it prints «11», while 12.5 (1.25 exact) prints
/// «13». Per the listing emulator (`str_val_emu.py` `str_real`, 1462:13B8, `:6:0`): 11.5 (`84 00 00 00 00 38`) gives
/// `    11`, 12.5 (`84 00 00 00 00 48`) `    13`, 10.6 `    11`.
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

/// The thresholds: 999999 stays in units; 1.0E6, 1.0E9, 1.0E12 are `Str(a/10^k:6:3)` = " 1.000".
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

/// From 1.0E15: `Copy(s, 1, 7) + Copy(s, 14, ..)` of `Str(x:17:-1)` (KOM-121 Spec 2: `E` is always at 14), the sign
/// in the leading cell.
#[test]
fn exponent_form_from_1e15() {
    let e15 = Real48::from_i32(1_000_000).mul(Real48::from_i32(1_000_000_000)).unwrap();
    let m = format_money(e15, true).unwrap();
    assert_eq!((m.number(), m.magnitude()), (" 1.0000E+15", Magnitude::Exponent));
    let neg = Real48::ZERO.sub(e15).unwrap();
    assert_eq!(format_money(neg, false).unwrap().number(), "-1.0000E+15");
}
