//! KOM-252: selling the house on the property screen (`spec/estate.md` E2, 0000:47C5-483B).
use domain::estate::sell_house;
use domain::market::Market;
use domain::real48::Real48;
use domain::start::Player;

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

/// E2: D adds `house_value` and clears it and the room count (checklist S6's house, 6676).
#[test]
fn d_adds_the_house_value_and_clears_the_house() {
    let mut m = Market { house_value: int(6676), ..Market::default() };
    let mut p = Player { money: int(43375), house_rooms: 1, ..Player::default() };
    sell_house(&mut p, &mut m).unwrap();
    assert_eq!((p.money, p.house_rooms, m.house_value), (int(50051), 0, Real48::ZERO));
}

/// E2 with no house: D still adds the stale `house_value` another player left (market F-3) and clears the (zero) rooms.
#[test]
fn d_with_no_house_adds_the_stale_value() {
    let mut m = Market { house_value: int(5000), ..Market::default() };
    let mut p = Player { money: int(100), house_rooms: 0, ..Player::default() };
    sell_house(&mut p, &mut m).unwrap();
    assert_eq!((p.money, p.house_rooms, m.house_value), (int(5100), 0, Real48::ZERO));
}

/// E2: a house whose value cell is 0.0 (a refused purchase, market F-1) loses its rooms and pays nothing.
#[test]
fn d_with_a_zero_value_clears_the_rooms_and_pays_nothing() {
    let mut m = Market::default();
    let mut p = Player { money: int(100), house_rooms: 3, ..Player::default() };
    sell_house(&mut p, &mut m).unwrap();
    assert_eq!((p.money, p.house_rooms), (int(100), 0));
}
