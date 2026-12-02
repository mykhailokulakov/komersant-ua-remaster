//! KOM-102 stream test: seed 12345678h through the Game start draws 42-74 (`spec/turn-calendar.md` § Game start; one player).
//! The draws before 42 are made as the listing makes them; their values only matter where the table says they set a state field.
use adapter_random::OriginalRandom;
use domain::market::{update_car_house_market, update_market_prices, Market};
use domain::real48::Real48;
use domain::rolls::Rolls;

fn c(ax: u16, dx: u16) -> Real48 {
    Real48::from_regs(ax, 0, dx)
}

#[test]
fn draws_42_to_74_end_at_land_230_oil_16() {
    let mut g = OriginalRandom::new(0x1234_5678);
    let mut m = Market::default();
    g.random_real(); // 1: the welcome box (`intro-credits.md` rule 9)
    g.random(15); // 2
    g.random(7); // 3
    m.land_price = Real48::from_i32(200 + i32::from(g.random(200))); // 4
    m.oil_price = Real48::from_i32(20 + i32::from(g.random(20))); // 5
    // 6: oil_price_bc[1] := Sqr(Ln(RandomReal * 50000.0 + 50000.0) / 3.0)
    let k = Real48::from_i32(50000);
    let x = g.random_real().mul(k).unwrap().add(k).unwrap();
    let bc = x.ln().unwrap().div(c(0x82, 0x4000)).unwrap().sqr().unwrap();
    // 14.576377343328204 (spec: 14.576); derived with rtl_emu.py in `start_stream.rs`, and after rule 19 recorded by the stand (`score_stream.rs`)
    assert_eq!(bc.to_bytes(), [0x84, 0xFC, 0x72, 0xD7, 0x38, 0x69]);
    g.random_real(); // 7
    for _ in 8..=39 {
        g.random(1); // 8-31 histories, 32-36 rates, 37-39 land, oil, money: only the seed advances
    }
    let car = g.random(7) as u8 + 1; // 40
    let house = g.random(7) as u8 + 1; // 41
    update_car_house_market(&mut m, bc, car, house, &mut g).unwrap(); // 42-69: 28 draws, size 7
    assert_eq!(m.catalogue_size, 7);
    let mut after_69 = g.seed();
    update_market_prices(&mut m, 12, &mut g).unwrap(); // 70-74
    assert_eq!((m.land_price.round().unwrap(), m.oil_price.round().unwrap()), (230, 16));
    // draws 70-74 are exactly five generator steps
    for _ in 0..5 {
        after_69 = after_69.wrapping_mul(0x0808_8405).wrapping_add(1);
    }
    assert_eq!(g.seed(), after_69);
}
