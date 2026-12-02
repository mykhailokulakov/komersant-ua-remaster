//! UC8 (KOM-108): the car on the way to the bank, `spec/bank.md` rule 3 and `spec/car.md` C3. Expected Real48 bytes come from the
//! original routines run by `rtl_emu.py`'s interpreter (`step`, `long_real`), chained in the listing's order.
#[allow(dead_code)] // the shared fake; this file scripts only `RandomReal`
mod support;
use domain::car::{car_breakdown, car_trouble, is_broken, sell_car};
use domain::market::{Market, MarketError};
use domain::real48::Real48;
use domain::start::Player;
use support::{random_real_of, Draw, ScriptedRolls};

fn bytes(hex: &str) -> [u8; 6] {
    let v: Vec<u8> = (0..6).map(|k| u8::from_str_radix(&hex[2 * k..2 * k + 2], 16).unwrap()).collect();
    v.try_into().unwrap()
}

fn market() -> Market {
    Market { car_value: Real48::from_i32(46029), car_price: [Real48::from_i32(50000); 11], ..Market::default() }
}

/// `RandomReal` about 0.0005 (seed 20C49Bh).
fn small() -> Draw {
    Draw::Real(random_real_of(0x0020_C49B))
}

/// Rule 3: the odds are `0.01 / (k*k + 1)`: 0.0005 is below car 1's 0.005 (rtl_emu.py: 79713d0ad723) and above car 11's
/// 0.0000826 (7351fdcfe52b), while `0.01 / (k + 1)` would give car 11 0.00083. The draw is made even when the model is broken, and first.
#[test]
fn the_odds_of_trouble_fall_with_the_car_number() {
    let m = market();
    assert!(car_trouble(1, &m, &mut ScriptedRolls::new(&[small()])).unwrap());
    assert!(!car_trouble(11, &m, &mut ScriptedRolls::new(&[small()])).unwrap());
    let mut broken = market();
    broken.car_broken[10] = 1;
    assert!(car_trouble(11, &broken, &mut ScriptedRolls::new(&[Draw::Real(random_real_of(0x8000_0000))])).unwrap());
}

/// A car number past the 11 rows is an error, as in the market (`MarketError::ItemOutOfRange`), not a panic.
#[test]
fn a_car_past_the_rows_is_an_error() {
    assert_eq!(is_broken(12, &market()), Err(MarketError::ItemOutOfRange));
    assert_eq!(car_trouble(12, &market(), &mut ScriptedRolls::new(&[Draw::Real(random_real_of(0x8000_0000))])), Err(MarketError::ItemOutOfRange));
}

/// C3 step 2 (rule 1d): `car_value / (RandomReal * 16.0 + 4.0)` with seed 9E3779B9h: the divisor is 8400b979375e and the value
/// 8c5ab7b9224f (rtl_emu.py, `RealMul`, `RealAdd`, `RealDiv` in that order). `car_value * (1.0 / divisor)` gives 8c59b7b9224f.
/// The value becomes the model's price, the model is broken, and the player has no car.
#[test]
fn a_breakdown_divides_the_car_value() {
    let mut m = market();
    let mut player = Player { car: 3, ..Player::default() };
    let mut r = ScriptedRolls::new(&[Draw::Real(random_real_of(0x9E37_79B9))]);
    assert!(car_breakdown(&mut player, &mut m, &mut r).unwrap());
    let value = bytes("8c5ab7b9224f");
    assert_eq!((m.car_value.to_bytes(), m.car_price[2].to_bytes(), m.car_broken[2], player.car), (value, value, 1, 0));
    assert_eq!(m.car_price[3], Real48::from_i32(50000));
}

/// C3 step 3: a broken model makes no draw and changes nothing; the player keeps the car number.
#[test]
fn a_broken_model_breaks_no_further() {
    let mut m = market();
    m.car_broken[2] = 1;
    let mut player = Player { car: 3, ..Player::default() };
    assert!(!car_breakdown(&mut player, &mut m, &mut ScriptedRolls::new(&[])).unwrap());
    assert_eq!((m.car_value, player.car, m.car_price[2]), (Real48::from_i32(46029), 3, Real48::from_i32(50000)));
}

/// C5 (KOM-252): A adds `car_value` to the money and clears the value and the car number; the model's broken flag stays.
#[test]
fn selling_the_car_keeps_its_broken_flag() {
    let mut m = market();
    m.car_broken[4] = 1;
    let mut p = Player { money: Real48::from_i32(43375), car: 5, ..Player::default() };
    sell_car(&mut p, &mut m).unwrap();
    assert_eq!((p.money, p.car, m.car_value, m.car_broken[4]), (Real48::from_i32(89404), 0, Real48::ZERO, 1));
}
