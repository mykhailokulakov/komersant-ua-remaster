#[allow(dead_code)]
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

fn small() -> Draw {
    Draw::Real(random_real_of(0x0020_C49B))
}

#[test]
fn the_odds_of_trouble_fall_with_the_car_number() {
    let m = market();
    assert!(car_trouble(1, &m, &mut ScriptedRolls::new(&[small()])).unwrap());
    assert!(!car_trouble(11, &m, &mut ScriptedRolls::new(&[small()])).unwrap());
    let mut broken = market();
    broken.car_broken[10] = 1;
    assert!(car_trouble(11, &broken, &mut ScriptedRolls::new(&[Draw::Real(random_real_of(0x8000_0000))])).unwrap());
}

#[test]
fn a_car_past_the_rows_is_an_error() {
    assert_eq!(is_broken(12, &market()), Err(MarketError::ItemOutOfRange));
    assert_eq!(car_trouble(12, &market(), &mut ScriptedRolls::new(&[Draw::Real(random_real_of(0x8000_0000))])), Err(MarketError::ItemOutOfRange));
}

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

#[test]
fn a_broken_model_breaks_no_further() {
    let mut m = market();
    m.car_broken[2] = 1;
    let mut player = Player { car: 3, ..Player::default() };
    assert!(!car_breakdown(&mut player, &mut m, &mut ScriptedRolls::new(&[])).unwrap());
    assert_eq!((m.car_value, player.car, m.car_price[2]), (Real48::from_i32(46029), 3, Real48::from_i32(50000)));
}

#[test]
fn selling_the_car_keeps_its_broken_flag() {
    let mut m = market();
    m.car_broken[4] = 1;
    let mut p = Player { money: Real48::from_i32(43375), car: 5, ..Player::default() };
    sell_car(&mut p, &mut m).unwrap();
    assert_eq!((p.money, p.car, m.car_value, m.car_broken[4]), (Real48::from_i32(89404), 0, Real48::ZERO, 1));
}
