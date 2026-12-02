//! `spec/events.md` E34's casino chance and `spec/casino.md` C1's tries (KOM-173 test cases 1 and 2). Expected Real48 bytes come
//! from the original routines run by `remake/domain/tests/gen/rtl_emu.py`'s interpreter (1462:09AA div, 09B4 cmp, 0992 add,
//! 09A4 mul, 09C4 round). KOM-178 (CS2) adds the bet (C3, CF2, CF3) and the slot machine (C5 to C8), test cases 1 to 4.
//! KOM-180 (CS3) adds the roulette (C10 to C12, CF1), test cases 1 and 2 and the estimate behind case 3.
#[allow(dead_code)] // the shared fake
mod support;
use domain::casino::{
    bet_max, casino_opens, is_black, may_bet, next_ball, pay, payout, roulette_mult, roulette_seconds, roulette_steps, spin_seconds, Reels,
    RouletteBet, SpinPlan, Visit,
};
use domain::real48::{Real48, Real48Error};
use support::{random_real_of, Draw, ScriptedRolls};

/// BC 3.0 (82 00 00 00 00 40).
fn three() -> Real48 {
    Real48::from_i32(3)
}

/// E34 at BC 3.0: rtl_emu's `div` gives 0.05 / 3 = 7b 89 88 88 88 08; 04444444h / 2^32 is `lt` it and opens the casino,
/// 04444445h is `gt` it and does not (rtl_emu `cmp`). U = 0 opens and FFFFFFFFh does not. One U each time, Saturday and Sunday.
/// `0.05 / BC` is one operation; the reordering `U * BC < 0.05` gives the same answer at these seeds and at the boundary of
/// 3000 random BCs (U has 32 bits), so no grouping is left to separate.
#[test]
fn on_a_weekend_the_casino_opens_below_0_05_over_bc_with_one_u() {
    for weekday in [6, 7] {
        for (seed, opens) in [(0x0444_4444, true), (0x0444_4445, false), (0, true), (0xFFFF_FFFF, false)] {
            let mut r = ScriptedRolls::new(&[Draw::Real(random_real_of(seed))]);
            assert_eq!(casino_opens(weekday, three(), &mut r), Ok(opens), "weekday {weekday}, seed {seed:08x}");
        }
    }
}

/// KOM-173 case 2: Monday to Friday (1 to 5) draw no casino chance and divide nothing, so even a BC of 0 gives `false` with no
/// draw (`cmp [03A2], 5; jbe` at 05D0:4E0A-4E0F comes first).
#[test]
fn a_weekday_draws_no_casino_chance() {
    for weekday in 1..=5 {
        for bc in [three(), Real48::ZERO] {
            let mut r = ScriptedRolls::new(&[]);
            assert_eq!(casino_opens(weekday, bc, &mut r), Ok(false), "weekday {weekday}");
        }
    }
}

/// E34 on a weekend with BC 0: `0.05 / BC` is divided before `RandomReal` (05D0:4E3B, then 4E43), so it halts with DivZero
/// and draws nothing.
#[test]
fn a_weekend_with_zero_bc_halts_before_the_draw() {
    let mut r = ScriptedRolls::new(&[]);
    assert_eq!(casino_opens(6, Real48::ZERO, &mut r), Err(Real48Error::DivZero));
}

/// KOM-173 case 1 (C1): entry draws `Roll(10)` once, and `tries_left` is `Roll(10) + 10`, 11 to 20.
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

/// KOM-178 case 1 (CF2): `jae` at 0DB6:2E8A, so a bet equal to the cash passes, and one above it does not.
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

/// KOM-178 case 2 (CF3, R22 item 3): with cash -1.0 no bet in the read's range 0.0..1.7E37 passes, 0.0 included, so `AskBet`
/// asks for ever.
#[test]
fn with_negative_cash_no_bet_passes() {
    let cash = Real48::from_i32(-1);
    for bet in [Real48::ZERO, real("810000000000"), Real48::from_i32(5), bet_max()] {
        assert!(!may_bet(cash, bet), "{:02x?}", bet.to_bytes());
    }
}

/// C3: a bet of 0 still uses a try (0DB6:2EDF) and takes nothing.
#[test]
fn a_bet_of_zero_uses_a_try() {
    let (mut money, mut visit) = (Real48::from_i32(7), Visit { tries_left: 1 });
    visit.stake(&mut money, Real48::ZERO).unwrap();
    assert_eq!((money, visit), (Real48::from_i32(7), Visit { tries_left: 0 }));
}

/// The read's upper bound is the listing's 86FC 4B63 4CA1 (0DB6:2E04-2E0A), about 1.7E37.
#[test]
fn the_bet_bound_is_the_listings() {
    assert_eq!(bet_max().to_bytes(), [0xFC, 0x86, 0x63, 0x4B, 0xA1, 0x4C]);
    assert!((bet_max().to_f64() / 1.7e37 - 1.0).abs() < 1e-9);
}

/// C5: the three reels are `Roll(10)` each, left first.
#[test]
fn the_reels_are_three_roll_10s_left_first() {
    let mut r = ScriptedRolls::new(&[Draw::Random { n: 10, value: 0 }, Draw::Random { n: 10, value: 4 }, Draw::Random { n: 10, value: 9 }]);
    assert_eq!(Reels::draw(&mut r), Reels([1, 5, 10]));
}

/// KOM-178 case 3 (C6): `Random(300)`, then `Random(n div 2)`, then `Random(a div 2)`, each bound from the one before.
#[test]
fn a_spin_draws_its_plan_from_n_then_a() {
    // n = 17 + 300 = 317, a = 317 - 100 = 217, b = 217 - 107 = 110
    let mut r = ScriptedRolls::new(&[Draw::Random { n: 300, value: 17 }, Draw::Random { n: 158, value: 100 }, Draw::Random { n: 108, value: 107 }]);
    assert_eq!(SpinPlan::draw(&mut r), SpinPlan { n: 317, a: 217, b: 110 });
}

/// C6: the right reel turns at every step, the middle while `k < a`, the left while `k < b`; 10 wraps to 1.
#[test]
fn each_reel_stops_at_its_step() {
    let plan = SpinPlan { n: 5, a: 4, b: 2 };
    let mut reels = Reels([10, 9, 8]);
    let seen: Vec<[u8; 3]> = (1..=plan.n).map(|k| { reels.step(k, plan); reels.0 }).collect();
    assert_eq!(seen, [[1, 10, 9], [1, 1, 10], [1, 2, 1], [1, 2, 2], [1, 2, 3]]);
}

/// C6: `Round(acc / 1000.0)` with `acc = Σ (3.0 + k div 10 + 8)`, run through rtl_emu's add, div and round: 300 steps make acc
/// 8d 00 00 00 00 70 (7680) and 8 s, 599 steps 8f 00 00 00 c2 3d (24289) and 24 s, 1 step 11 ms and 0 s. Every partial sum is an
/// integer below 2^39, exact in Real48, so the order of the two adds cannot change it.
#[test]
fn a_spin_adds_its_estimated_seconds() {
    assert_eq!(spin_seconds(300), Ok(8));
    assert_eq!(spin_seconds(599), Ok(24));
    assert_eq!(spin_seconds(1), Ok(0));
}

/// KOM-178 case 4: each row of C7, with the glyph values 10 (`$`) and 3 (heart).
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

/// C8, grouping pinned: money 1000 / 3 (89 ab aa aa aa 26) and bet 7 / 3 (82 55 55 55 55 15). rtl_emu gives `money + bet * mult`
/// as the listing groups it (0DB6:399B-39E8: RealMul, then RealAdd); the other grouping, `(money + bet) * mult`, gives the
/// second column.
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

/// KOM-180 case 1 (C10): the black set is 0DB6:2C98 (and its copy 0DB6:346C), decoded from re/image.bin: 18 numbers, 0 among
/// them; the other 18 of 0..=35 are red.
#[test]
fn the_black_set() {
    let black = [0, 1, 2, 6, 7, 8, 12, 13, 14, 18, 19, 20, 24, 25, 26, 30, 31, 32];
    for n in 0..36 {
        assert_eq!(is_black(n), black.contains(&n), "{n}");
    }
}

/// KOM-180 case 2 (C12): `(choice + 1) mod 2 = (ball + 1) mod 2`, so ball 0 wins «Чет» (choice 0) and loses «Нечет»; 35 the
/// other way. Every win pays 2.0, a number 36.0.
#[test]
fn ball_0_wins_even() {
    let two = Some(Real48::from_i32(2));
    assert_eq!(roulette_mult(RouletteBet::Parity(0), 0), two);
    assert_eq!(roulette_mult(RouletteBet::Parity(1), 0), None);
    assert_eq!(roulette_mult(RouletteBet::Parity(1), 35), two);
    assert_eq!(roulette_mult(RouletteBet::Parity(0), 35), None);
    assert_eq!(roulette_mult(RouletteBet::Parity(0), 18), two);
}

/// C12: colour '1' (black) wins on a black number, 0 included, and '0' (red) on the others; a number wins only on itself.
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

/// C12: `Random(200) + 200` steps, and the ball after 35 is 0.
#[test]
fn a_roulette_spin_is_200_to_399_steps_and_35_wraps_to_0() {
    for (value, n) in [(0, 200), (199, 399)] {
        let mut r = ScriptedRolls::new(&[Draw::Random { n: 200, value }]);
        assert_eq!(roulette_steps(&mut r), n);
    }
    assert_eq!((next_ball(35), next_ball(0), next_ball(34)), (0, 1, 35));
}

/// KOM-180 case 3's estimate (C12, CF1): `Round(acc / 1000.0)` with `acc := (acc + 2.0) + (k div 2)`, run through rtl_emu's add,
/// div and round: 200 steps make acc 8e 00 00 00 80 22 (10400) and 10 s, 399 steps 90 00 00 00 96 1e (40598) and 41 s, 1 step
/// 82 00 00 00 00 00 (2) and 0 s. Every partial sum is an integer below 2^39, exact in Real48, so the order of the adds cannot
/// change it.
#[test]
fn a_roulette_spin_takes_its_estimated_seconds() {
    assert_eq!(roulette_seconds(200), Ok(10));
    assert_eq!(roulette_seconds(399), Ok(41));
    assert_eq!(roulette_seconds(1), Ok(0));
}

/// C12, grouping pinned for the number win: money 1000 / 3 and bet 7 / 3 as in the slot test above; rtl_emu gives
/// `money + bet * 36.0` (0DB6:3E0F-3E5F: RealMul, then RealAdd) as 89 ab aa aa aa 50, and `(money + bet) * 36.0` as
/// 8e 01 00 00 d0 3c.
#[test]
fn the_number_win_is_paid_as_money_plus_bet_times_36() {
    let (money, bet) = (real("89abaaaaaa26"), real("825555555515"));
    let paid = pay(money, bet, roulette_mult(RouletteBet::Number(5), 5).unwrap()).unwrap();
    assert_eq!(paid, real("89abaaaaaa50"));
    assert_ne!(paid, real("8e010000d03c"));
}
