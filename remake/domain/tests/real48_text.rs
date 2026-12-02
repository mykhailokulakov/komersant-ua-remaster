//! `Str` and `Val` of Real48 against the original (KOM-97, RL2). The vectors are executed from the listing
//! (`tests/gen/str_val_emu.py` runs `1462:13B8` and `1462:141B` in an interpreter; regenerate `str_val_vectors.txt` with it),
//! not recorded on the stand (KOM-95). Tests never run Python.
use domain::real48::Real48;
use domain::real48_text::{str_real, val_long, val_real, ValError};

fn hex(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect()
}

fn real(s: &str) -> Real48 {
    Real48::from_bytes(hex(s).try_into().unwrap())
}

fn text(x: &str, width: i16, decimals: i16) -> String {
    str_real(real(x), width, decimals, 255).unwrap()
}

// Real48 bytes (memory order) of the values the screens show, taken from the vectors.
const R_999999: &str = "940000f02374";
const R_1E6: &str = "940000002474";
const R_1E9: &str = "9e0000286b6e";
const R_1E12: &str = "a80010a5d468";
const R_1E15: &str = "b2a031a95f63";
const R_43375: &str = "900000006f29";
const R_NEG_9001_29: &str = "8ec3f528a58c";
const R_8: &str = "840000000000";
const R_4: &str = "830000000000";

/// spec/bank.md rule 24: below 1.0E6 `FormatMoney` writes `Str(|x|:6:0)`.
#[test]
fn rule_24_below_one_million_uses_width_6_no_decimals() {
    assert_eq!(text(R_999999, 6, 0), "999999");
}

/// Rule 24: from 1.0E6 below 1.0E9 the text is `|x|/1.0E6` with 3 decimals (`Str(a:6:3)`), so the threshold itself is 1.000.
fn millions(x: &str) -> String {
    str_real(real(x).div(real(R_1E6)).unwrap(), 6, 3, 255).unwrap()
}

#[test]
fn rule_24_threshold_1e6() {
    assert_eq!(millions(R_1E6), " 1.000");
}

#[test]
fn rule_24_threshold_1e9() {
    assert_eq!(millions(R_1E9), "1000.000");
}

#[test]
fn rule_24_threshold_1e12() {
    assert_eq!(millions(R_1E12), "1000000.000");
}

/// Rule 24: from 1.0E15 the text is `Str(x:17:-1)`; the first character is a space for a positive amount, so `Pos('E')`
/// is 14 (the sign takes the same cell, `1462:10A1`: 14 for a negative amount too) and the `pos < 10` branch of the rule is dead.
#[test]
fn rule_24_threshold_1e15_exponent_form() {
    let s = text(R_1E15, 17, -1);
    assert_eq!(s, " 1.0000000000E+15");
    assert_eq!(s.find('E'), Some(13)); // Pascal Pos('E') = 14
    let n = text("b2a031a95fe3", 17, -1);
    assert_eq!(n, "-1.0000000000E+15");
    assert_eq!(n.find('E'), Some(13)); // 14 for a negative amount too: the sign shares the leading cell
}

/// Checklist S1, screen 14 of the recorded run: the account 43375 in `Str(a:6:0)` (a leading space, right-aligned).
#[test]
fn screen_14_account_43375_has_width_6() {
    assert_eq!(text(R_43375, 6, 0), " 43375");
}

/// The fee lines of the panel: `Str(x:2:1)` for 8.0 and 4.0 (`spec/bank.md` rule 21).
#[test]
fn screen_14_fees_8_0_and_4_0_with_one_decimal() {
    assert_eq!(text(R_8, 2, 1), "8.0");
    assert_eq!(text(R_4, 2, 1), "4.0");
}

/// Checklist S11: «-  9001 Гробль»: the sign is kept and the 6-column width pads the digits. 9001.29 rounds down at 0 decimals,
/// and at `x:0:1` the second decimal rounds up (half up on the next digit).
#[test]
fn str_width_and_rounding_of_minus_9001_29() {
    assert_eq!(text(R_NEG_9001_29, 6, 0), " -9001");
    assert_eq!(text(R_NEG_9001_29, 0, 1), "-9001.3");
}

#[test]
fn str_never_truncates_to_the_width_but_to_max_len() {
    assert_eq!(text(R_43375, 1, 0), "43375");
    assert_eq!(str_real(real(R_43375), 6, 0, 3).unwrap(), "433");
}

#[test]
fn str_real_matches_every_vector() {
    let mut n = 0;
    for l in include_str!("str_val_vectors.txt").lines().filter(|l| l.starts_with("strreal")) {
        let p: Vec<&str> = l.split(' ').collect();
        let got = str_real(real(p[1]), p[2].parse().unwrap(), p[3].parse().unwrap(), p[4].parse().unwrap());
        let want = String::from_utf8(hex(p[5])).unwrap();
        assert_eq!(got.as_deref(), Ok(want.as_str()), "{l}");
        n += 1;
    }
    assert!(n > 1500, "only {n} strreal vectors");
}

#[test]
fn val_real_matches_every_vector() {
    let mut n = 0;
    for l in include_str!("str_val_vectors.txt").lines().filter(|l| l.starts_with("valreal")) {
        let p: Vec<&str> = l.split(' ').collect();
        let code: u16 = p[3].parse().unwrap();
        let got = val_real(&hex(p[1]));
        match got {
            Ok(v) => assert_eq!((v, 0), (real(p[2]), code), "{l}"),
            Err(ValError { position }) => assert_eq!((position, "000000000000"), (code, p[2]), "{l}"),
        }
        n += 1;
    }
    assert!(n > 700, "only {n} valreal vectors");
}

/// UC8 (KOM-108): `ValLong` (1462:1387), which `ReadInt` (0DB6:0061) uses for a loan term, against the vectors executed from the
/// listing; a failed `Val` leaves 0 and the code.
#[test]
fn val_long_matches_every_vector() {
    let mut n = 0;
    for l in include_str!("str_val_vectors.txt").lines().filter(|l| l.starts_with("vallong")) {
        let p: Vec<&str> = l.split(' ').collect();
        let (value, code): (i32, u16) = (p[2].parse().unwrap(), p[3].parse().unwrap());
        match val_long(&hex(p[1])) {
            Ok(v) => assert_eq!((v, 0), (value, code), "{l}"),
            Err(ValError { position }) => assert_eq!((0, position), (value, code), "{l}"),
        }
        n += 1;
    }
    assert!(n > 300, "only {n} vallong vectors");
}

/// Longer than a Pascal string: an error, never a panic.
#[test]
fn val_long_rejects_input_past_255_bytes() {
    assert_eq!(val_long(&[b'1'; 256]), Err(ValError { position: 256 }));
}

/// `ReadReal` repeats while `code != 0`; these are the amounts a player can type and what `Val` makes of them.
#[test]
fn val_accepts_amounts_and_rejects_the_rest_with_the_position() {
    let v = |s: &str| val_real(s.as_bytes());
    assert_eq!(v("100").unwrap().to_f64(), 100.0);
    assert_eq!(v("-5").unwrap().to_f64(), -5.0);
    assert_eq!(v("  12").unwrap().to_f64(), 12.0);
    assert_eq!(v("1.0E29").unwrap().to_f64(), 1.0000000000003994e29);
    assert_eq!(v("12x"), Err(ValError { position: 3 }));
    assert_eq!(v(""), Err(ValError { position: 1 }));
    assert_eq!(v("+"), Err(ValError { position: 2 }));
}

/// Fault of the original (R18), `spec/bank.md` F-6: a lone `.` is 0.0.
#[test]
fn val_reads_a_lone_point_as_zero() {
    for s in [".", "-.", ".e5"] {
        assert_eq!(val_real(s.as_bytes()), Ok(Real48::ZERO), "{s}");
    }
}

/// A Pascal string has at most 255 bytes: 255 zeros are fine, anything longer is an error, never a panic.
#[test]
fn val_handles_the_longest_string_and_rejects_longer_input() {
    assert_eq!(val_real(&[b'0'; 255]), Ok(Real48::ZERO));
    assert_eq!(val_real(&[b'0'; 256]), Err(ValError { position: 256 }));
    assert_eq!(val_real(&[b'0'; 40_000]), Err(ValError { position: 256 }));
}
