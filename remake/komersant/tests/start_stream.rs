use adapter_random::OriginalRandom;
use domain::real48::Real48;
use domain::rolls::Rolls;
use domain::start::init_random_game_data;

#[test]
fn draws_2_to_76_give_the_checklist_start_state() {
    let mut g = OriginalRandom::new(0x1234_5678);
    g.random_real();
    let s = init_random_game_data(1, &mut g).unwrap();
    let pct = |r: Real48| r.mul(Real48::from_i32(100)).unwrap().round().unwrap();
    let p = &s.players[0];
    assert_eq!(p.money.round().unwrap(), 43375);
    assert_eq!((p.land.round().unwrap(), p.oil.round().unwrap()), (84, 177));
    assert_eq!((pct(s.rates.house_fee), pct(s.rates.land_fee)), (8, 4));
    assert_eq!((s.rates.credit_percent, s.rates.lent_percent), (8, 16));
    assert_eq!(s.rates.income_tax.round().unwrap(), 3);
    assert_eq!((s.market.land_price.round().unwrap(), s.market.oil_price.round().unwrap()), (230, 16));
    assert_eq!(p.rating.to_bytes(), [0x84, 0xFC, 0x72, 0xD7, 0x38, 0x69]);
    assert_eq!((p.birthday.month, p.birthday.day), (12, 14));
    assert!((s.oil_usage.to_f64() - 5.8798).abs() < 1e-3);
    let mut seed = 0x1234_5678u32;
    for _ in 0..76 {
        seed = seed.wrapping_mul(0x0808_8405).wrapping_add(1);
    }
    assert_eq!(g.seed(), seed);
}
