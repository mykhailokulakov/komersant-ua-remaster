#[allow(dead_code)]
mod support;
use domain::casino::{
    bet_max, casino_opens, is_black, may_bet, next_ball, pay, payout, roulette_mult, roulette_seconds, roulette_steps, spin_seconds, Reels,
    RouletteBet, SpinPlan, Visit,
};
use domain::real48::{Real48, Real48Error};
use support::{random_real_of, Draw, ScriptedRolls};

fn three() -> Real48 {
    Real48::from_i32(3)
}

#[test]
fn on_a_weekend_the_casino_opens_below_0_05_over_bc_with_one_u() {
    for weekday in [6, 7] {
        for (seed, opens) in [(0x0444_4444, true), (0x0444_4445, false), (0, true), (0xFFFF_FFFF, false)] {
            let mut r = ScriptedRolls::new(&[Draw::Real(random_real_of(seed))]);
            assert_eq!(casino_opens(weekday, three(), &mut r), Ok(opens), "weekday {weekday}, seed {seed:08x}");
        }
    }
}

#[test]
fn a_weekday_draws_no_casino_chance() {
    for weekday in 1..=5 {
        for bc in [three(), Real48::ZERO] {
            let mut r = ScriptedRolls::new(&[]);
            assert_eq!(casino_opens(weekday, bc, &mut r), Ok(false), "weekday {weekday}");
        }
    }
}

#[test]
fn a_weekend_with_zero_bc_halts_before_the_draw() {
    let mut r = ScriptedRolls::new(&[]);
    assert_eq!(casino_opens(6, Real48::ZERO, &mut r), Err(Real48Error::DivZero));
}

#[test]
fn entry_draws_roll_10_once_for_11_to_20_tries() {
    for (value, tries) in [(0, 11), (4, 15), (9, 20)] {
        let mut r = ScriptedRolls::new(&[Draw::Random { n: 10, value }]);
        assert_eq!(Visit::enter(&mut r), Visit { tries_left: tries });
    }
}

fn real(hex: &str) -> Real48 {
    let b: Vec<u8> = (0..6).map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap()).collect();
    Real48::from_bytes(b.try_into().unwrap())
}

#[test]
fn a_bet_equal_to_the_cash_is_taken() {
    let cash = Real48::from_i32(500);
    assert!(may_bet(cash, Real48::from_i32(500)));
    assert!(may_bet(cash, Real48::ZERO));
    assert!(!may_bet(cash, Real48::from_i32(501)));
    let (mut money, mut visit) = (cash, Visit { tries_left: 11 });
    visit.stake(&mut money, cash).unwrap();
    assert_eq!((money, visit), (Real48::ZERO, Visit { tries_left: 10 }));
}

#[test]
fn with_negative_cash_no_bet_passes() {
    let cash = Real48::from_i32(-1);
    for bet in [Real48::ZERO, real("810000000000"), Real48::from_i32(5), bet_max()] {
        assert!(!may_bet(cash, bet), "{:02x?}", bet.to_bytes());
    }
}

#[test]
fn a_bet_of_zero_uses_a_try() {
    let (mut money, mut visit) = (Real48::from_i32(7), Visit { tries_left: 1 });
    visit.stake(&mut money, Real48::ZERO).unwrap();
    assert_eq!((money, visit), (Real48::from_i32(7), Visit { tries_left: 0 }));
}

#[test]
fn the_bet_bound_is_the_listings() {
    assert_eq!(bet_max().to_bytes(), [0xFC, 0x86, 0x63, 0x4B, 0xA1, 0x4C]);
    assert!((bet_max().to_f64() / 1.7e37 - 1.0).abs() < 1e-9);
}

#[test]
fn the_reels_are_three_roll_10s_left_first() {
    let mut r = ScriptedRolls::new(&[Draw::Random { n: 10, value: 0 }, Draw::Random { n: 10, value: 4 }, Draw::Random { n: 10, value: 9 }]);
    assert_eq!(Reels::draw(&mut r), Reels([1, 5, 10]));
}

#[test]
fn a_spin_draws_its_plan_from_n_then_a() {
    let mut r = ScriptedRolls::new(&[Draw::Random { n: 300, value: 17 }, Draw::Random { n: 158, value: 100 }, Draw::Random { n: 108, value: 107 }]);
    assert_eq!(SpinPlan::draw(&mut r), SpinPlan { n: 317, a: 217, b: 110 });
}

#[test]
fn each_reel_stops_at_its_step() {
    let plan = SpinPlan { n: 5, a: 4, b: 2 };
    let mut reels = Reels([10, 9, 8]);
    let seen: Vec<[u8; 3]> = (1..=plan.n).map(|k| { reels.step(k, plan); reels.0 }).collect();
    assert_eq!(seen, [[1, 10, 9], [1, 1, 10], [1, 2, 1], [1, 2, 2], [1, 2, 3]]);
}

#[test]
fn a_spin_adds_its_estimated_seconds() {
    assert_eq!(spin_seconds(300), Ok(8));
    assert_eq!(spin_seconds(599), Ok(24));
    assert_eq!(spin_seconds(1), Ok(0));
}

#[test]
fn each_payout_row() {
    let rows: [([u8; 3], f64); 12] = [
        ([10, 10, 10], 1000.0),
        ([7, 7, 7], 50.0),
        ([3, 3, 3], 50.0),
        ([3, 3, 5], 10.0),
        ([3, 5, 3], 10.0),
        ([5, 5, 3], 0.0),
        ([10, 10, 4], 50.0),
        ([10, 4, 10], 50.0),
        ([4, 4, 10], 10.0),
        ([3, 10, 3], 10.0),
        ([1, 10, 2], 2.0),
        ([1, 2, 4], 0.0),
    ];
    for (reels, mult) in rows {
        assert_eq!(payout(Reels(reels)).to_f64(), mult, "{reels:?}");
    }
}

#[test]
fn the_win_is_paid_as_money_plus_bet_times_mult() {
    let (money, bet) = (real("89abaaaaaa26"), real("825555555515"));
    for (mult, listing, other) in [
        ("8a000000007a", "8caaaaaaaa26", "93565555e623"),
        ("860000000048", "890000000061", "8fabaaaa1e03"),
        ("840000000020", "895655555532", "8cacaaaaca51"),
        ("820000000000", "890000000029", "8a565555d527"),
    ] {
        let paid = pay(money, bet, real(mult)).unwrap();
        assert_eq!(paid, real(listing), "mult {mult}");
        assert_ne!(paid, real(other));
    }
    assert_eq!(pay(money, bet, Real48::ZERO), Ok(money));
}

#[test]
fn the_black_set() {
    let black = [0, 1, 2, 6, 7, 8, 12, 13, 14, 18, 19, 20, 24, 25, 26, 30, 31, 32];
    for n in 0..36 {
        assert_eq!(is_black(n), black.contains(&n), "{n}");
    }
}

#[test]
fn ball_0_wins_even() {
    let two = Some(Real48::from_i32(2));
    assert_eq!(roulette_mult(RouletteBet::Parity(0), 0), two);
    assert_eq!(roulette_mult(RouletteBet::Parity(1), 0), None);
    assert_eq!(roulette_mult(RouletteBet::Parity(1), 35), two);
    assert_eq!(roulette_mult(RouletteBet::Parity(0), 35), None);
    assert_eq!(roulette_mult(RouletteBet::Parity(0), 18), two);
}

#[test]
fn each_colour_and_number_case() {
    let two = Some(Real48::from_i32(2));
    assert_eq!(roulette_mult(RouletteBet::Colour(1), 0), two);
    assert_eq!(roulette_mult(RouletteBet::Colour(0), 0), None);
    assert_eq!(roulette_mult(RouletteBet::Colour(0), 3), two);
    assert_eq!(roulette_mult(RouletteBet::Colour(1), 3), None);
    assert_eq!(roulette_mult(RouletteBet::Number(17), 17), Some(Real48::from_i32(36)));
    assert_eq!(roulette_mult(RouletteBet::Number(17), 18), None);
    assert_eq!(roulette_mult(RouletteBet::Number(0), 0), Some(Real48::from_i32(36)));
}

#[test]
fn a_roulette_spin_is_200_to_399_steps_and_35_wraps_to_0() {
    for (value, n) in [(0, 200), (199, 399)] {
        let mut r = ScriptedRolls::new(&[Draw::Random { n: 200, value }]);
        assert_eq!(roulette_steps(&mut r), n);
    }
    assert_eq!((next_ball(35), next_ball(0), next_ball(34)), (0, 1, 35));
}

#[test]
fn a_roulette_spin_takes_its_estimated_seconds() {
    assert_eq!(roulette_seconds(200), Ok(10));
    assert_eq!(roulette_seconds(399), Ok(41));
    assert_eq!(roulette_seconds(1), Ok(0));
}

#[test]
fn the_number_win_is_paid_as_money_plus_bet_times_36() {
    let (money, bet) = (real("89abaaaaaa26"), real("825555555515"));
    let paid = pay(money, bet, roulette_mult(RouletteBet::Number(5), 5).unwrap()).unwrap();
    assert_eq!(paid, real("89abaaaaaa50"));
    assert_ne!(paid, real("8e010000d03c"));
}
