//! `spec/races.md` RC1 and `spec/events.md` E34's racetrack chance (KOM-172 test cases 1 and 2). Expected Real48 bytes come from
//! the original routines run by `remake/domain/tests/gen/rtl_emu.py`'s interpreter (1462:09A4 mul, 0992 add, 09B4 cmp).
#[allow(dead_code)] // the shared fake
mod support;
use domain::casino::bet_max;
use domain::races::{bet_min, check_bet, field, racetrack_opens, BetCheck, Lane, Race, Runner, Tick};
use domain::real48::Real48;
use support::{random_real_of, Draw, ScriptedRolls};

fn bytes(hex: &str) -> Real48 {
    let mut b = [0u8; 6];
    for (i, byte) in b.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap();
    }
    Real48::from_bytes(b)
}

fn roll12(value: u16) -> Draw {
    Draw::Random { n: 12, value }
}

/// E34: 0083126Eh / 2^32 is below 0.0019999999999988916 and 0083126Fh is above it (rtl_emu `cmp` against 78 8d 97 6e 12 03).
/// One U each time, whether the racetrack opens or not.
#[test]
fn the_racetrack_opens_below_0_002_and_draws_one_u_either_way() {
    for (seed, opens) in [(0x0083_126E, true), (0x0083_126F, false), (0, true), (0xFFFF_FFFF, false)] {
        let mut r = ScriptedRolls::new(&[Draw::Real(random_real_of(seed))]);
        assert_eq!(racetrack_opens(&mut r), opens, "seed {seed:08x}");
    }
}

/// RC1: per lane a U for the odds, then `Roll(12)` until the horse is new. Lane 2 meets lane 1's horse twice; lane 4 meets lane 2's
/// and lane 3's. The odds are `U * (lane + 2) + 1.0` at U = DEADBEEFh / 2^32, as rtl_emu chains 09A4 then 0992. The other groupings
/// give other bytes in every lane: `(lane + 2) * (U + 1)` 83a099278133, 838077df566f, 84b0aa4b9615, 84a099278133, and
/// `lane + 2U + 1` 828077df566f, 83c0bb6fab17, 83c0bb6fab37, 83c0bb6fab57.
#[test]
fn each_lane_draws_its_odds_then_a_new_horse() {
    let u = Draw::Real(random_real_of(0xDEAD_BEEF));
    let script = [u, roll12(2), u, roll12(2), roll12(2), roll12(6), u, roll12(0), u, roll12(6), roll12(0), roll12(11)];
    let mut r = ScriptedRolls::new(&script);
    let lanes = field(&mut r).unwrap();
    let want = [(3, "8240334f0267"), (7, "838077df560f"), (1, "836055972c2b"), (12, "8340334f0247")];
    assert_eq!(lanes, want.map(|(horse, odds)| Lane { horse, odds: bytes(odds) }));
}

/// RC1's bounds: at U = 0 every lane has odds 1.0, and a horse equal to no earlier one is kept at once, the last name included.
#[test]
fn odds_start_at_one_and_a_new_horse_is_drawn_once() {
    let z = Draw::Real(random_real_of(0));
    let mut r = ScriptedRolls::new(&[z, roll12(11), z, roll12(0), z, roll12(5), z, roll12(10)]);
    let lanes = field(&mut r).unwrap();
    assert_eq!(lanes.map(|l| (l.horse, l.odds)), [12, 1, 6, 11].map(|h| (h, Real48::from_i32(1))));
}

// ---- KOM-177 (RC2): the bet, the race and its end ----

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

/// KOM-177 case 1 (RC3, F2): a bet equal to the cash is asked again with no box; a bet above it gets the box; below it is taken.
#[test]
fn a_bet_equal_to_the_cash_is_refused_with_no_box() {
    for cash in [int(1000), int(2), bytes("8240334f0267")] {
        assert_eq!(check_bet(cash, cash), BetCheck::Again);
        assert_eq!(check_bet(cash, cash.add(int(1)).unwrap()), BetCheck::Short);
        assert_eq!(check_bet(cash.add(int(1)).unwrap(), cash), BetCheck::Taken);
    }
}

/// KOM-177 case 2 (F3, R22 item 3): with cash of 1.0 or less no bet the read lets through (1.0 up to `bet_max`) is ever taken.
#[test]
fn no_bet_is_taken_at_or_below_one() {
    let half = int(1).div(int(2)).unwrap();
    for cash in [int(1), half, Real48::ZERO, int(-3)] {
        for bet in [bet_min(), int(1).add(half).unwrap(), int(1000), bet_max()] {
            assert_ne!(check_bet(cash, bet), BetCheck::Taken, "cash {:?} bet {:?}", cash.to_f64(), bet.to_f64());
        }
    }
    assert_eq!(bet_min(), int(1));
}

fn race() -> Race {
    let lane = |horse| Lane { horse, odds: int(2) };
    Race::start(&[lane(1), lane(2), lane(3), lane(4)])
}

/// KOM-177 case 3 (RC5, Random draws): a running lane draws U for its move, then `Random(2)`, then U for the drop-out (the
/// strict fake fails on any other order or count); the marker column is `Round(pos) - 2` before the move. A lane whose U is not
/// above 0.000300000000000189 stops; on its next tick it draws `Roll(3)` once for its mishap, and after that nothing.
#[test]
fn the_sweep_draws_u_random_2_u_and_one_roll_3_per_stopped_lane() {
    let mut rc = race();
    let (lo, hi) = (Draw::Real(random_real_of(0)), Draw::Real(random_real_of(0xFFFF_FFFF)));
    let mut r = ScriptedRolls::new(&[lo, Draw::Random { n: 2, value: 1 }, hi, lo, Draw::Random { n: 2, value: 0 }, lo]);
    assert_eq!(rc.tick(1, &mut r).unwrap(), Tick::Ran { col: 1, lap: None });
    assert_eq!(rc.tick(2, &mut r).unwrap(), Tick::Ran { col: 1, lap: None });
    r.finish();
    assert_eq!((rc.runners[0].pos, rc.runners[0].running, rc.runners[1].pos, rc.runners[1].running), (int(4), true, int(3), false));
    let mut r = ScriptedRolls::new(&[Draw::Random { n: 3, value: 2 }]);
    assert_eq!(rc.tick(2, &mut r).unwrap(), Tick::Mishap(3));
    assert_eq!(rc.tick(2, &mut r).unwrap(), Tick::Idle);
    // 0.000300000000000189 itself is not above the bound: U = 0x0013A92A / 2^32 is just below it, 0x0013A92B just above (rtl_emu cmp)
    for (seed, running) in [(0x0013_A92A, false), (0x0013_A92B, true)] {
        let mut rc = race();
        let mut r = ScriptedRolls::new(&[lo, Draw::Random { n: 2, value: 0 }, Draw::Real(random_real_of(seed))]);
        rc.tick(1, &mut r).unwrap();
        assert_eq!(rc.runners[0].running, running, "seed {seed:08x}");
    }
}

/// KOM-177 case 3, the move's grouping (DR-3 § 4 preamble, rule 1d): `pos := (pos + Random(2)) + (U / odds) * 0.3`, RealDiv,
/// RealMul, RealAdd, RealAdd at 0DB6:26CA-2716. Expected bytes from rtl_emu.py (1462:09AA div, 09A4 mul, 0992 add): at pos 3,
/// U = CFEB8827h / 2^32, odds 81809f362710 and `Random(2)` = 1 the listing gives 833ca15dec06, and each other grouping,
/// `pos + (r + x)`, `(pos + x) + r`, `(U * 0.3) / odds` and `U * (0.3 / odds)`, gives 833da15dec06 (input from the PR-177
/// round 1 review).
#[test]
fn the_move_groups_as_the_listing() {
    let mut rc = race();
    rc.runners[0].odds = bytes("81809f362710");
    let mut r = ScriptedRolls::new(&[Draw::Real(random_real_of(0xCFEB_8827)), Draw::Random { n: 2, value: 1 }, Draw::Real(random_real_of(0xFFFF_FFFF))]);
    rc.tick(1, &mut r).unwrap();
    assert_eq!(rc.runners[0].pos.to_bytes(), bytes("833ca15dec06").to_bytes());
}

/// Runs one sweep in which every lane moves by exactly 1 (U = 0, `Random(2)` = 1) and stays running.
fn sweep_by_one(rc: &mut Race) {
    let (lo, hi) = (Draw::Real(random_real_of(0)), Draw::Real(random_real_of(0xFFFF_FFFF)));
    let mut r = ScriptedRolls::new(&[lo, Draw::Random { n: 2, value: 1 }, hi].repeat(4));
    for lane in 1..=4 {
        rc.tick(lane, &mut r).unwrap();
    }
}

fn at(rc: &mut Race, lane: usize, pos: i32, lap: u8) {
    rc.runners[lane - 1] = Runner { pos: int(pos), lap, ..rc.runners[lane - 1] };
}

/// KOM-177 case 4 (RC6, F1): lanes 1 and 3 both finish their 4th lap in one sweep; `winner` is overwritten, so lane 3 wins.
/// Round(69 + 1) = 70 laps; Round(68 + 1) = 69 does not.
#[test]
fn a_higher_lane_wins_a_shared_last_sweep() {
    let mut rc = race();
    at(&mut rc, 1, 69, 3);
    at(&mut rc, 2, 68, 3);
    at(&mut rc, 3, 69, 3);
    sweep_by_one(&mut rc);
    assert_eq!((rc.finished, rc.winner), (true, 3));
    assert_eq!(rc.runners.map(|w| (w.pos, w.lap)), [(int(3), 4), (int(69), 3), (int(3), 4), (int(4), 0)]);
}

/// RC6, F1: a later lap in the same sweep resets `finished`: lane 1 finishes its 4th lap, lane 2 its 5th, and lane 4's lap
/// counter at 255 wraps to 0 and is the last lap, so the race goes on with lane 4 as `winner`.
#[test]
fn a_later_fifth_lap_resets_finished() {
    let mut rc = race();
    at(&mut rc, 1, 69, 3);
    at(&mut rc, 2, 69, 4);
    at(&mut rc, 4, 69, 255);
    sweep_by_one(&mut rc);
    assert_eq!((rc.finished, rc.winner), (false, 4));
    assert_eq!(rc.runners.map(|w| w.lap), [4, 5, 0, 0]);
}
