//! The adapter against the original's Random and RandomReal (KOM-96, S2.2). `vectors.txt` is executed from the listing by
//! `tests/gen/rand_emu.py` (model-derived, not recorded on the stand); the tests do not run Python.
use adapter_random::OriginalRandom;
use domain::real48::Real48;
use domain::rolls::Rolls;

const START: u32 = 0x1234_5678;
const VECTORS: &str = include_str!("vectors.txt");

fn hex32(s: &str) -> u32 {
    u32::from_str_radix(s, 16).unwrap()
}
fn real_hex(r: Real48) -> String {
    r.to_bytes().iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn game_start_seeds_and_results() {
    let mut r = OriginalRandom::new(START);
    let real = r.random_real();
    assert_eq!(r.seed(), 0xCB5B_9059);
    assert!((real.to_f64() - 0.794).abs() < 0.001);
    assert_eq!(r.random(15), 1);
    assert_eq!(r.seed(), 0x79FF_B5BE);
    assert_eq!(r.random(7), 3);
    assert_eq!(r.seed(), 0xD9A4_84B7);
}

#[test]
fn random_real_is_the_exact_real48() {
    assert_eq!(real_hex(OriginalRandom::new(START).random_real()), "800059905b4b");
}

#[test]
fn random_zero_is_zero_and_still_advances() {
    let mut r = OriginalRandom::new(START);
    assert_eq!(r.random(0), 0);
    assert_eq!(r.seed(), 0xCB5B_9059);
}

#[test]
fn vectors_from_the_original_routines() {
    let (mut rnd, mut real, mut stream) = (0, 0, 0);
    for line in VECTORS.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split(' ').collect();
        match f[0] {
            "rnd" => {
                let mut r = OriginalRandom::new(hex32(f[1]));
                assert_eq!(r.random(f[2].parse().unwrap()), f[4].parse::<u16>().unwrap(), "{line}");
                assert_eq!(r.seed(), hex32(f[3]), "{line}");
                rnd += 1;
            }
            "real" => {
                let mut r = OriginalRandom::new(hex32(f[1]));
                assert_eq!(real_hex(r.random_real()), f[3], "{line}");
                assert_eq!(r.seed(), hex32(f[2]), "{line}");
                real += 1;
            }
            _ => {
                // the raw stream: seeds of steps 1..76 from 12345678h, whatever n or method drew them
                assert_eq!(f.len(), 78);
                let mut r = OriginalRandom::new(hex32(f[1]));
                for (i, want) in f[2..].iter().enumerate() {
                    r.random(1);
                    assert_eq!(r.seed(), hex32(want), "step {}", i + 1);
                }
                stream += 1;
            }
        }
    }
    assert_eq!((rnd, real, stream), (948, 158, 1));
}
