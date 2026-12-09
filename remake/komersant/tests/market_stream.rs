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
    g.random_real();
    g.random(15);
    g.random(7);
    m.land_price = Real48::from_i32(200 + i32::from(g.random(200)));
    m.oil_price = Real48::from_i32(20 + i32::from(g.random(20)));
    let k = Real48::from_i32(50000);
    let x = g.random_real().mul(k).unwrap().add(k).unwrap();
    let bc = x.ln().unwrap().div(c(0x82, 0x4000)).unwrap().sqr().unwrap();
    assert_eq!(bc.to_bytes(), [0x84, 0xFC, 0x72, 0xD7, 0x38, 0x69]);
    g.random_real();
    for _ in 8..=39 {
        g.random(1);
    }
    let car = g.random(7) as u8 + 1;
    let house = g.random(7) as u8 + 1;
    update_car_house_market(&mut m, bc, car, house, &mut g).unwrap();
    assert_eq!(m.catalogue_size, 7);
    let mut after_69 = g.seed();
    update_market_prices(&mut m, 12, &mut g).unwrap();
    assert_eq!((m.land_price.round().unwrap(), m.oil_price.round().unwrap()), (230, 16));
    for _ in 0..5 {
        after_69 = after_69.wrapping_mul(0x0808_8405).wrapping_add(1);
    }
    assert_eq!(g.seed(), after_69);
}
