//! KOM-170 (EV6): `spec/events.md` E32, the phone call and the land deal, and fault F1. Expected Real48 bytes come from the
//! original routines run by `remake/domain/tests/gen/rtl_emu.py`'s interpreter (1462:0992 add, 0998 sub, 09A4 mul, 09AA div),
//! with inputs searched until every other grouping named on a test gives other bytes. Chance edges are the last seed whose
//! `RandomReal` is below the stored constant and the next one (rtl_emu `RealCmp`, 1462:09B4).
#[allow(dead_code)] // the shared fake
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

/// The last seed below 0.004 (8D79 6E97 0312) and the first at or above it.
const BELOW_0_004: u32 = 0x0106_24DD;
const BELOW_0_1: u32 = 0x1999_9999;
const BELOW_0_2: u32 = 0x3333_3333;

/// KOM-170 case 1, step 1: the chance, then the surname, the seven digits and the address form, in that order.
#[test]
fn the_call_draws_surname_digits_then_address_form() {
    let digits = [3, 1, 4, 1, 5, 9, 2].map(|d| roll(10, d + 1));
    let draws = [&[real(BELOW_0_004), roll(18, 17)][..], &digits, &[roll(5, 4)]].concat();
    let call = phone_call(&mut ScriptedRolls::new(&draws));
    assert_eq!(call, Some(Call { surname: 17, number: [3, 1, 4, 1, 5, 9, 2], form: 4 }));
}

/// Step 1: a first digit 0 becomes 9 (05D0:410E-4115); a later 0 stays.
#[test]
fn a_first_zero_becomes_nine() {
    let draws = [&[real(0), roll(18, 1)][..], &[roll(10, 1); 7], &[roll(5, 1)]].concat();
    assert_eq!(phone_call(&mut ScriptedRolls::new(&draws)).unwrap().number, [9, 0, 0, 0, 0, 0, 0]);
}

/// The chance edge: the next seed draws nothing more.
#[test]
fn no_call_at_or_above_the_chance() {
    assert_eq!(phone_call(&mut ScriptedRolls::new(&[real(BELOW_0_004 + 1)])), None);
}

/// Step 3: `Roll(7) + 2`, so 3 to 9.
#[test]
fn the_phone_rings_three_to_nine_times() {
    assert_eq!(ring_count(&mut ScriptedRolls::new(&[roll(7, 1)])), 3);
    assert_eq!(ring_count(&mut ScriptedRolls::new(&[roll(7, 7)])), 9);
}

/// The money, the `U` and the land price of the grouping pin: money 2941435/7, U of seed 43393AF7h, land price 659,
/// `Random(2)` = 1.
fn offer_draws() -> Vec<Draw> {
    vec![roll(10, 4), Draw::Random { n: 2, value: 1 }, real(0x4339_3AF7)]
}
fn offer_money() -> Real48 {
    int(2_941_435).div(int(7)).unwrap()
}

/// KOM-170 case 1, step 3, and the Real48 pins: `price := 659 / (1 + 1.2)` = 89 5d 74 d1 c5 15 (`659/1 + 1.2` is 660.2), and
/// `acres := (money/10 + U*(money/4)) / price` = 88 d0 b3 5a 5f 68. `U*q/price + (money/10)/price` gives 88 d1 …, `money*(U/4
/// + 1/10)/price` 88 d2 …, and `(…) * (1/price)` 88 cf …. `/4` is exact, so `(U*money)/4` gives the same bytes and no input
/// separates it.
#[test]
fn the_offer_draws_city_random_two_then_u_and_pins_its_groupings() {
    let offer = land_offer(7, offer_money(), int(659), &mut ScriptedRolls::new(&offer_draws())).unwrap();
    assert_eq!(offer, Some(Offer { city: 4, price: bytes("895d74d1c515"), acres: bytes("88d0b35a5f68") }));
}

/// KOM-170 case 4: more than 7 rings is «Никого нет дома», after the same three draws.
#[test]
fn eight_rings_find_nobody_home_after_every_draw() {
    assert_eq!(land_offer(8, offer_money(), int(659), &mut ScriptedRolls::new(&offer_draws())).unwrap(), None);
}

/// KOM-170 case 4: under 1 acre is nobody home; exactly 1.0 is an offer. Money 10 at U = 0 and price 1 (`Random(2)` = 0, land
/// price 1.2): 10/10 = 1.0 acre; money 9 gives 0.9.
#[test]
fn under_one_acre_finds_nobody_home() {
    let draws = || [roll(10, 1), Draw::Random { n: 2, value: 0 }, real(0)];
    let price = Real48::from_regs(0x9A81, 0x9999, 0x1999);
    let one = land_offer(3, int(10), price, &mut ScriptedRolls::new(&draws())).unwrap();
    assert_eq!(one.map(|o| o.acres), Some(int(1)));
    assert_eq!(land_offer(3, int(9), price, &mut ScriptedRolls::new(&draws())).unwrap(), None);
}

/// KOM-170 case 5, F1: cash 10000, `price*acres` 5000, a ticket of 300 and U = 0, so the return ticket is 300: the AmountEvent
/// takes it, the next statement takes it again, and cash ends at 10000 - 300 - 5000 - 300 = 4400. The land grows by the acres.
#[test]
fn the_deal_charges_the_return_ticket_twice() {
    let mut pl = Player { money: int(10_000), land: int(60), ..Player::default() };
    let offer = Offer { city: 1, price: int(500), acres: int(10) };
    let back = land_deal(int(300), offer, &mut pl, &mut ScriptedRolls::new(&[real(0)])).unwrap();
    assert_eq!((back, pl.money, pl.land), (int(300), int(4400), int(70)));
}

/// F1's grouping: ticket 8241/3, money 29942197/7, U of seed 907D6BE9h, the offer of the pin above. The return ticket is
/// 8e d3 4e 1d d3 0b and `(money - price*acres) - amount` 96 79 26 04 bc 7f; `money - (price*acres + amount)` gives 96 7a …
/// and `(money - amount) - price*acres` 96 7b ….
#[test]
fn the_deal_subtracts_the_land_then_the_ticket() {
    let mut pl = Player { money: int(29_942_197).div(int(7)).unwrap(), ..Player::default() };
    let offer = Offer { city: 1, price: bytes("895d74d1c515"), acres: bytes("88d0b35a5f68") };
    let back = land_deal(int(8241).div(int(3)).unwrap(), offer, &mut pl, &mut ScriptedRolls::new(&[real(0x907D_6BE9)])).unwrap();
    assert_eq!((back, pl.money), (bytes("8ed34e1dd30b"), bytes("96792604bc7f")));
}

/// Step 5: the ticket is `AmountEvent(BC*50, -3, -1)`: at BC 2 it is 100 at U = 0, and 0.5 * 300 + 100 = 250 at U = 0.5 (seed
/// 80000000h; rtl_emu 88 00 00 00 00 7a), taken from the cash.
#[test]
fn the_ticket_costs_fifty_bc_and_more() {
    let mut money = int(1000);
    assert_eq!(ticket(int(2), &mut money, &mut ScriptedRolls::new(&[real(0)])).unwrap(), int(100));
    assert_eq!(money, int(900));
    assert_eq!(ticket(int(2), &mut money, &mut ScriptedRolls::new(&[real(0x8000_0000)])).unwrap(), int(250));
    assert_eq!(money, int(650));
}

/// The 0.1 edges of the crash and the doctor, and the doctor's `Roll(k) + k`.
#[test]
fn the_crash_and_the_doctor_fire_below_one_tenth() {
    assert!(crash(&mut ScriptedRolls::new(&[real(BELOW_0_1)])));
    assert!(!crash(&mut ScriptedRolls::new(&[real(BELOW_0_1 + 1)])));
    assert_eq!(shock(5, &mut ScriptedRolls::new(&[real(BELOW_0_1), roll(5, 5)])), Some(10));
    assert_eq!(shock(7, &mut ScriptedRolls::new(&[real(BELOW_0_1), roll(7, 1)])), Some(8));
    assert_eq!(shock(7, &mut ScriptedRolls::new(&[real(BELOW_0_1 + 1)])), None);
}

/// Step 6: the hijack below 0.2 draws its country; at the edge it draws nothing more.
#[test]
fn the_hijack_fires_below_one_fifth() {
    assert_eq!(hijack(&mut ScriptedRolls::new(&[real(BELOW_0_2), roll(6, 6)])), Some(6));
    assert_eq!(hijack(&mut ScriptedRolls::new(&[real(BELOW_0_2 + 1)])), None);
}

/// Step 6: the flight back is `AmountEvent(BC*100, -10, -1)`: at BC 2, 200 at U = 0, and 0.5 * 2000 + 200 = 1200 at U = 0.5
/// (rtl_emu 8b 00 00 00 00 16).
#[test]
fn the_flight_back_costs_a_hundred_bc_and_more() {
    let mut money = int(1000);
    assert_eq!(flight_back(int(2), &mut money, &mut ScriptedRolls::new(&[real(0)])).unwrap(), int(200));
    assert_eq!(money, int(800));
    let mut money = int(5000);
    assert_eq!(flight_back(int(2), &mut money, &mut ScriptedRolls::new(&[real(0x8000_0000)])).unwrap(), int(1200));
    assert_eq!(money, int(3800));
}

/// Step 6: the briefcase at BC 37/10, whose chance `BC * 0.001` is 78 c5 fe b2 7b 72; F27BB2h is the last seed below it. The
/// theft is `AmountEvent(BC*1000, money/10, -1)`: at U = 0, 3700.
#[test]
fn the_briefcase_is_stolen_below_bc_thousandths() {
    let bc = int(37).div(int(10)).unwrap();
    let mut money = int(50_000);
    assert!(!briefcase(bc, &mut ScriptedRolls::new(&[real(0xF2_7BB3)])).unwrap());
    assert!(briefcase(bc, &mut ScriptedRolls::new(&[real(0xF2_7BB2)])).unwrap());
    assert_eq!(briefcase_stolen(bc, &mut money, &mut ScriptedRolls::new(&[real(0)])).unwrap(), int(3700));
    assert_eq!(money, int(46_300));
    // at U = 0.5: 0.5 * (50000/10) + 3700 = 6200 (rtl_emu 8d 00 00 00 c0 41)
    let mut money = int(50_000);
    assert_eq!(briefcase_stolen(bc, &mut money, &mut ScriptedRolls::new(&[real(0x8000_0000)])).unwrap(), int(6200));
    assert_eq!(money, int(43_800));
}
