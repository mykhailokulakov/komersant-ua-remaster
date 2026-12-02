//! KOM-103 stream test: seed 12345678h, the welcome draw 1, then `init_random_game_data` for one player (draws 2 to 76)
//! gives the start values of `spec/checklist.md` S1 and `spec/turn-calendar.md` § Game start.
use adapter_random::OriginalRandom;
use domain::real48::Real48;
use domain::rolls::Rolls;
use domain::start::init_random_game_data;

#[test]
fn draws_2_to_76_give_the_checklist_start_state() {
    let mut g = OriginalRandom::new(0x1234_5678);
    g.random_real(); // 1: the welcome box (`intro-credits.md` rule 9, 0AB6:1DD2)
    let s = init_random_game_data(1, &mut g).unwrap();
    let pct = |r: Real48| r.mul(Real48::from_i32(100)).unwrap().round().unwrap();
    let p = &s.players[0];
    assert_eq!(p.money.round().unwrap(), 43375); // 84 * 244 + 2879 + 20000
    assert_eq!((p.land.round().unwrap(), p.oil.round().unwrap()), (84, 177));
    assert_eq!((pct(s.rates.house_fee), pct(s.rates.land_fee)), (8, 4)); // 8.0%, 4.0%
    // Random(10) + 8 gives 8 and 16 at draws 33, 34. The panel's 9 and 7 (checklist S1) are the rates after the first month end,
    // whose rule 17 draws four RandomReal and rewrites both (draws 77 to 80, UC7).
    assert_eq!((s.rates.credit_percent, s.rates.lent_percent), (8, 16));
    assert_eq!(s.rates.income_tax.round().unwrap(), 3);
    assert_eq!((s.market.land_price.round().unwrap(), s.market.oil_price.round().unwrap()), (230, 16));
    // Draw 6 (seed E28F6D7Ah, RandomReal 80007a6d8f62) through the original routines in rtl_emu.py (`step`, `long_real`: RealMul,
    // RealAdd, Ln, RealDiv by 3.0, Sqr) gives 84fc72d73869, 14.576 (KOM-127 F3). The stand never shows this value: the first tick's
    // rule 19 rewrites it to 842e60a58b72, which `score_stream.rs` asserts.
    assert_eq!(p.rating.to_bytes(), [0x84, 0xFC, 0x72, 0xD7, 0x38, 0x69]);
    assert_eq!((p.birthday.month, p.birthday.day), (12, 14)); // 14 December
    assert!((s.oil_usage.to_f64() - 5.8798).abs() < 1e-3); // 14.576 * r7 / 4 + 14.576 / 4, draw 7 = 0.61353
    // 76 generator steps in all; draw 77 is the first RandomReal of the first month end
    let mut seed = 0x1234_5678u32;
    for _ in 0..76 {
        seed = seed.wrapping_mul(0x0808_8405).wrapping_add(1);
    }
    assert_eq!(g.seed(), seed);
}
