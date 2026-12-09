use domain::estate::sell_house;
use domain::market::Market;
use domain::real48::Real48;
use domain::start::Player;

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

#[test]
fn d_adds_the_house_value_and_clears_the_house() {
    let mut m = Market { house_value: int(6676), ..Market::default() };
    let mut p = Player { money: int(43375), house_rooms: 1, ..Player::default() };
    sell_house(&mut p, &mut m).unwrap();
    assert_eq!((p.money, p.house_rooms, m.house_value), (int(50051), 0, Real48::ZERO));
}

#[test]
fn d_with_no_house_adds_the_stale_value() {
    let mut m = Market { house_value: int(5000), ..Market::default() };
    let mut p = Player { money: int(100), house_rooms: 0, ..Player::default() };
    sell_house(&mut p, &mut m).unwrap();
    assert_eq!((p.money, p.house_rooms, m.house_value), (int(5100), 0, Real48::ZERO));
}

#[test]
fn d_with_a_zero_value_clears_the_rooms_and_pays_nothing() {
    let mut m = Market::default();
    let mut p = Player { money: int(100), house_rooms: 3, ..Player::default() };
    sell_house(&mut p, &mut m).unwrap();
    assert_eq!((p.money, p.house_rooms), (int(100), 0));
}
