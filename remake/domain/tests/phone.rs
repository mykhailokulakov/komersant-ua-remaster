#[allow(dead_code)]
mod support;
use domain::events::{briefcase, briefcase_stolen, crash, flight_back, hijack, land_deal, land_offer, phone_call, ring_count, shock, ticket, Call, Offer};
use domain::real48::Real48;
use domain::start::Player;
use support::{random_real_of, Draw, ScriptedRolls};

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

fn bytes(hex: &str) -> Real48 {
    let mut b = [0u8; 6];
    for (i, byte) in b.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap();
    }
    Real48::from_bytes(b)
}

fn real(seed: u32) -> Draw {
    Draw::Real(random_real_of(seed))
}
fn roll(n: u16, k: u16) -> Draw {
    Draw::Random { n, value: k - 1 }
}

const BELOW_0_004: u32 = 0x0106_24DD;
const BELOW_0_1: u32 = 0x1999_9999;
const BELOW_0_2: u32 = 0x3333_3333;

#[test]
fn the_call_draws_surname_digits_then_address_form() {
    let digits = [3, 1, 4, 1, 5, 9, 2].map(|d| roll(10, d + 1));
    let draws = [&[real(BELOW_0_004), roll(18, 17)][..], &digits, &[roll(5, 4)]].concat();
    let call = phone_call(&mut ScriptedRolls::new(&draws));
    assert_eq!(call, Some(Call { surname: 17, number: [3, 1, 4, 1, 5, 9, 2], form: 4 }));
}

#[test]
fn a_first_zero_becomes_nine() {
    let draws = [&[real(0), roll(18, 1)][..], &[roll(10, 1); 7], &[roll(5, 1)]].concat();
    assert_eq!(phone_call(&mut ScriptedRolls::new(&draws)).unwrap().number, [9, 0, 0, 0, 0, 0, 0]);
}

#[test]
fn no_call_at_or_above_the_chance() {
    assert_eq!(phone_call(&mut ScriptedRolls::new(&[real(BELOW_0_004 + 1)])), None);
}

#[test]
fn the_phone_rings_three_to_nine_times() {
    assert_eq!(ring_count(&mut ScriptedRolls::new(&[roll(7, 1)])), 3);
    assert_eq!(ring_count(&mut ScriptedRolls::new(&[roll(7, 7)])), 9);
}

fn offer_draws() -> Vec<Draw> {
    vec![roll(10, 4), Draw::Random { n: 2, value: 1 }, real(0x4339_3AF7)]
}
fn offer_money() -> Real48 {
    int(2_941_435).div(int(7)).unwrap()
}

#[test]
fn the_offer_draws_city_random_two_then_u_and_pins_its_groupings() {
    let offer = land_offer(7, offer_money(), int(659), &mut ScriptedRolls::new(&offer_draws())).unwrap();
    assert_eq!(offer, Some(Offer { city: 4, price: bytes("895d74d1c515"), acres: bytes("88d0b35a5f68") }));
}

#[test]
fn eight_rings_find_nobody_home_after_every_draw() {
    assert_eq!(land_offer(8, offer_money(), int(659), &mut ScriptedRolls::new(&offer_draws())).unwrap(), None);
}

#[test]
fn under_one_acre_finds_nobody_home() {
    let draws = || [roll(10, 1), Draw::Random { n: 2, value: 0 }, real(0)];
    let price = Real48::from_regs(0x9A81, 0x9999, 0x1999);
    let one = land_offer(3, int(10), price, &mut ScriptedRolls::new(&draws())).unwrap();
    assert_eq!(one.map(|o| o.acres), Some(int(1)));
    assert_eq!(land_offer(3, int(9), price, &mut ScriptedRolls::new(&draws())).unwrap(), None);
}

#[test]
fn the_deal_charges_the_return_ticket_once() {
    let mut pl = Player { money: int(10_000), land: int(60), ..Player::default() };
    let offer = Offer { city: 1, price: int(500), acres: int(10) };
    let back = land_deal(int(300), offer, &mut pl, &mut ScriptedRolls::new(&[real(0)])).unwrap();
    assert_eq!((back, pl.money, pl.land), (int(300), int(4700), int(70)));
}

#[test]
fn the_deal_subtracts_the_ticket_then_the_land() {
    let mut pl = Player { money: int(2_147_483).div(int(7)).unwrap(), ..Player::default() };
    let offer = Offer { city: 1, price: bytes("895d74d1c515"), acres: bytes("88d0b35a5f68") };
    let back = land_deal(int(8241).div(int(3)).unwrap(), offer, &mut pl, &mut ScriptedRolls::new(&[real(0x907D_6BE9)])).unwrap();
    assert_eq!((back, pl.money), (bytes("8ed34e1dd30b"), bytes("92c0ce18e15e")));
}

#[test]
fn the_ticket_costs_fifty_bc_and_more() {
    let mut money = int(1000);
    assert_eq!(ticket(int(2), &mut money, &mut ScriptedRolls::new(&[real(0)])).unwrap(), int(100));
    assert_eq!(money, int(900));
    assert_eq!(ticket(int(2), &mut money, &mut ScriptedRolls::new(&[real(0x8000_0000)])).unwrap(), int(250));
    assert_eq!(money, int(650));
}

#[test]
fn the_crash_and_the_doctor_fire_below_one_tenth() {
    assert!(crash(&mut ScriptedRolls::new(&[real(BELOW_0_1)])));
    assert!(!crash(&mut ScriptedRolls::new(&[real(BELOW_0_1 + 1)])));
    assert_eq!(shock(5, &mut ScriptedRolls::new(&[real(BELOW_0_1), roll(5, 5)])), Some(10));
    assert_eq!(shock(7, &mut ScriptedRolls::new(&[real(BELOW_0_1), roll(7, 1)])), Some(8));
    assert_eq!(shock(7, &mut ScriptedRolls::new(&[real(BELOW_0_1 + 1)])), None);
}

#[test]
fn the_hijack_fires_below_one_fifth() {
    assert_eq!(hijack(&mut ScriptedRolls::new(&[real(BELOW_0_2), roll(6, 6)])), Some(6));
    assert_eq!(hijack(&mut ScriptedRolls::new(&[real(BELOW_0_2 + 1)])), None);
}

#[test]
fn the_flight_back_costs_a_hundred_bc_and_more() {
    let mut money = int(1000);
    assert_eq!(flight_back(int(2), &mut money, &mut ScriptedRolls::new(&[real(0)])).unwrap(), int(200));
    assert_eq!(money, int(800));
    let mut money = int(5000);
    assert_eq!(flight_back(int(2), &mut money, &mut ScriptedRolls::new(&[real(0x8000_0000)])).unwrap(), int(1200));
    assert_eq!(money, int(3800));
}

#[test]
fn the_briefcase_is_stolen_below_bc_thousandths() {
    let bc = int(37).div(int(10)).unwrap();
    let mut money = int(50_000);
    assert!(!briefcase(bc, &mut ScriptedRolls::new(&[real(0xF2_7BB3)])).unwrap());
    assert!(briefcase(bc, &mut ScriptedRolls::new(&[real(0xF2_7BB2)])).unwrap());
    assert_eq!(briefcase_stolen(bc, &mut money, &mut ScriptedRolls::new(&[real(0)])).unwrap(), int(3700));
    assert_eq!(money, int(46_300));
    let mut money = int(50_000);
    assert_eq!(briefcase_stolen(bc, &mut money, &mut ScriptedRolls::new(&[real(0x8000_0000)])).unwrap(), int(6200));
    assert_eq!(money, int(43_800));
}
