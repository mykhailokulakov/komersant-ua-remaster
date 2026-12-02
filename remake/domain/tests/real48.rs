//! Real48 against the original: recorded constants, and vectors from running the listing's routines
//! (`tests/gen/rtl_emu.py` executes `1462:068A..09CB` and `0B66..0BEA` in an interpreter; regenerate `rtl_vectors.txt` with it).
//! Vectors are MODEL-DERIVED: executed from the listing, not recorded on the stand (KOM-95 will add stand values).
use core::cmp::Ordering;
use domain::real48::{Real48, Real48Error};

fn hex(s: &str) -> Real48 {
    let mut b = [0u8; 6];
    for (i, byte) in b.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap();
    }
    Real48::from_bytes(b)
}

fn show(r: Result<Real48, Real48Error>) -> String {
    match r {
        Ok(v) => v.to_bytes().iter().map(|b| format!("{b:02x}")).collect(),
        Err(e) => format!("E{}", e.code()),
    }
}

fn long(r: Result<i32, Real48Error>) -> String {
    r.map_or_else(|e| format!("E{}", e.code()), |v| v.to_string())
}

#[test]
fn test_strategy_6_3_rows() {
    let rows: [(u16, u16, u16, f64); 6] = [
        (0x84, 0, 0x2000, 10.0),
        (0xcd7d, 0xcccc, 0x4ccc, 0.10000000000002274),
        (0x717a, 0x0a3d, 0x23d7, 0.010000000000005116),
        (0x85, 0, 0xa000, -20.0),
        (0x37e1, 0x07d7, 0x218f, 1.0000000000003994e+29),
        (0, 0, 0, 0.0),
    ];
    for (ax, bx, dx, want) in rows {
        assert_eq!(Real48::from_regs(ax, bx, dx).to_f64(), want, "{ax:x} {bx:x} {dx:x}");
    }
}

#[test]
fn vectors_from_the_listing() {
    let mut n = 0;
    for line in include_str!("rtl_vectors.txt").lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split(' ').collect();
        let a = || hex(f[1]);
        let b = || hex(f[2]);
        let got = match f[0] {
            "add" => show(a().add(b())),
            "sub" => show(a().sub(b())),
            "mul" => show(a().mul(b())),
            "div" => show(a().div(b())),
            "sqr" => show(a().sqr()),
            "ln" => show(a().ln()),
            "cmp" => match a().cmp(b()) {
                Ordering::Less => "lt",
                Ordering::Equal => "eq",
                Ordering::Greater => "gt",
            }
            .to_string(),
            "long" => show(Ok(Real48::from_i32(f[1].parse().unwrap()))),
            "round" => long(a().round()),
            "trunc" => long(a().trunc()),
            "bc" => {
                let big = Real48::from_i32(50000);
                let x = a().mul(big).and_then(|v| v.add(big)).and_then(|v| v.ln());
                show(x.and_then(|v| v.div(hex("820000000040"))).and_then(|v| v.sqr()))
            }
            "rk" => show(Real48::from_i32(f[1].parse().unwrap()).add(Real48::from_i32(f[2].parse().unwrap()))),
            other => panic!("unknown op {other}"),
        };
        assert_eq!(got, *f.last().unwrap(), "{line}");
        n += 1;
    }
    assert!(n > 2000, "{n} vectors");
}

#[test]
fn arithmetic_by_hand() {
    let one = Real48::from_i32(1);
    let ten = hex("840000000020");
    assert_eq!(one.add(one).unwrap().to_f64(), 2.0);
    assert_eq!(ten.sub(one).unwrap().to_f64(), 9.0);
    assert_eq!(ten.mul(ten).unwrap().to_f64(), 100.0);
    assert_eq!(ten.div(Real48::from_i32(4)).unwrap().to_f64(), 2.5);
    assert_eq!(one.sub(one).unwrap(), Real48::ZERO);
    assert_eq!(Real48::ZERO.sub(one).unwrap().to_f64(), -1.0);
}

#[test]
fn errors_and_zero() {
    let one = Real48::from_i32(1);
    assert_eq!(one.div(Real48::ZERO), Err(Real48Error::DivZero));
    assert_eq!(Real48::ZERO.div(Real48::ZERO), Err(Real48Error::DivZero));
    let big = hex("ffffffffff7f");
    assert_eq!(big.mul(big), Err(Real48Error::Overflow));
    assert_eq!(big.add(big), Err(Real48Error::Overflow));
    let tiny = hex("010000000000");
    assert_eq!(tiny.mul(tiny).unwrap(), Real48::ZERO);
    assert_eq!(Real48::ZERO.ln(), Err(Real48Error::Invalid));
    assert_eq!(Real48::from_i32(-1).ln(), Err(Real48Error::Invalid));
    assert_eq!(Real48::ZERO.round(), Ok(0));
    // a zero exponent is zero whatever the mantissa bytes say
    assert_eq!(hex("001234567800").cmp(Real48::ZERO), Ordering::Equal);
    assert_eq!(Real48::from_i32(-5).cmp(Real48::from_i32(3)), Ordering::Less);
    assert_eq!(Real48::from_i32(-5).cmp(Real48::from_i32(-7)), Ordering::Greater);
}

#[test]
fn long_round_trip() {
    for n in [0, 1, -1, 2, 255, 256, 65535, 65536, 12345678, -99999, i32::MAX, i32::MIN + 1] {
        assert_eq!(Real48::from_i32(n).round(), Ok(n), "{n}");
        assert_eq!(Real48::from_i32(n).trunc(), Ok(n), "{n}");
    }
    assert_eq!(Real48::from_i32(i32::MIN).round(), Err(Real48Error::Invalid));
}

#[test]
fn round_ties_away_from_zero() {
    let half = hex("800000000000");
    assert_eq!(half.round(), Ok(1));
    assert_eq!(hex("800000000080").round(), Ok(-1));
    assert_eq!(hex("820000000040").round(), Ok(3)); // 3.0
    assert_eq!(hex("810000000040").round(), Ok(2)); // 1.5 rounds up
    assert_eq!(hex("810000000040").trunc(), Ok(1));
}

#[test]
fn ln_one_and_e() {
    assert_eq!(Real48::from_i32(1).ln().unwrap(), Real48::ZERO);
    let e = hex("82a35854f82d"); // 2.718281828459
    assert!((e.ln().unwrap().to_f64() - 1.0).abs() < 1e-10);
}

/// The listing's multiply is the authority (KOM-93 answer 1; DR-2's "u128" wording is superseded). When one mantissa has
/// zero low 24 bits the listing's result differs in the last mantissa bit from the full 40 x 40 bit product, about three
/// times in ten on such operands. Both results are written here: `listing` is what the original computes (executed by
/// `rtl_emu.py`), `full` is the exact product rounded the same way (computed by hand in the generator's check).
#[test]
fn fast_multiply_keeps_the_listings_result() {
    let cases = [
        ("88000000338b", "7645cfed923f", "7dd5c9e255d0", "7dd6c9e255d0"),
        ("740000008623", "8c665c6f2021", "7f3ec4fbd74d", "7f3fc4fbd74d"),
    ];
    for (a, b, listing, full) in cases {
        assert_eq!(show(hex(a).mul(hex(b))), listing);
        assert_ne!(listing, full);
        assert_eq!(show(hex(b).mul(hex(a))), listing, "the short operand is found on either side");
    }
}
