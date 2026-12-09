#[allow(dead_code)]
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

#[test]
fn the_racetrack_opens_below_0_002_and_draws_one_u_either_way() {
    for (seed, opens) in [(0x0083_126E, true), (0x0083_126F, false), (0, true), (0xFFFF_FFFF, false)] {
        let mut r = ScriptedRolls::new(&[Draw::Real(random_real_of(seed))]);
        assert_eq!(racetrack_opens(&mut r), opens, "seed {seed:08x}");
    }
}

#[test]
fn each_lane_draws_its_odds_then_a_new_horse() {
    let u = Draw::Real(random_real_of(0xDEAD_BEEF));
    let script = [u, roll12(2), u, roll12(2), roll12(2), roll12(6), u, roll12(0), u, roll12(6), roll12(0), roll12(11)];
    let mut r = ScriptedRolls::new(&script);
    let lanes = field(&mut r).unwrap();
    let want = [(3, "8240334f0267"), (7, "838077df560f"), (1, "836055972c2b"), (12, "8340334f0247")];
    assert_eq!(lanes, want.map(|(horse, odds)| Lane { horse, odds: bytes(odds) }));
}

#[test]
fn odds_start_at_one_and_a_new_horse_is_drawn_once() {
    let z = Draw::Real(random_real_of(0));
    let mut r = ScriptedRolls::new(&[z, roll12(11), z, roll12(0), z, roll12(5), z, roll12(10)]);
    let lanes = field(&mut r).unwrap();
    assert_eq!(lanes.map(|l| (l.horse, l.odds)), [12, 1, 6, 11].map(|h| (h, Real48::from_i32(1))));
}


fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

#[test]
fn a_bet_equal_to_the_cash_is_taken() {
    for cash in [int(1000), int(2), int(1), bytes("8240334f0267")] {
        assert_eq!(check_bet(cash, cash), BetCheck::Taken);
        assert_eq!(check_bet(cash, cash.add(int(1)).unwrap()), BetCheck::Short);
        assert_eq!(check_bet(cash.add(int(1)).unwrap(), cash), BetCheck::Taken);
    }
}

#[test]
fn no_bet_is_taken_below_one() {
    let half = int(1).div(int(2)).unwrap();
    for cash in [half, Real48::ZERO, int(-3)] {
        for bet in [bet_min(), int(1).add(half).unwrap(), int(1000), bet_max()] {
            assert_eq!(check_bet(cash, bet), BetCheck::Short, "cash {:?} bet {:?}", cash.to_f64(), bet.to_f64());
        }
    }
    assert_eq!(check_bet(int(1), bet_min()), BetCheck::Taken);
    assert_eq!(bet_min(), int(1));
}

fn race() -> Race {
    let lane = |horse| Lane { horse, odds: int(2) };
    Race::start(&[lane(1), lane(2), lane(3), lane(4)])
}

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
    for (seed, running) in [(0x0013_A92A, false), (0x0013_A92B, true)] {
        let mut rc = race();
        let mut r = ScriptedRolls::new(&[lo, Draw::Random { n: 2, value: 0 }, Draw::Real(random_real_of(seed))]);
        rc.tick(1, &mut r).unwrap();
        assert_eq!(rc.runners[0].running, running, "seed {seed:08x}");
    }
}

#[test]
fn the_move_groups_as_the_listing() {
    let mut rc = race();
    rc.runners[0].odds = bytes("81809f362710");
    let mut r = ScriptedRolls::new(&[Draw::Real(random_real_of(0xCFEB_8827)), Draw::Random { n: 2, value: 1 }, Draw::Real(random_real_of(0xFFFF_FFFF))]);
    rc.tick(1, &mut r).unwrap();
    assert_eq!(rc.runners[0].pos.to_bytes(), bytes("833ca15dec06").to_bytes());
}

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

#[test]
fn a_later_lap_does_not_undo_a_fourth_lap() {
    let mut rc = race();
    at(&mut rc, 1, 69, 3);
    at(&mut rc, 2, 69, 2);
    sweep_by_one(&mut rc);
    assert_eq!((rc.finished, rc.winner), (true, 1));
    assert_eq!(rc.runners.map(|w| w.lap), [4, 3, 0, 0]);
    assert!(rc.over());
}

#[test]
fn a_race_with_no_horse_running_is_over_after_the_last_mishap() {
    let mut rc = race();
    assert!(!rc.over());
    for w in &mut rc.runners {
        w.running = false;
    }
    assert!(!rc.over(), "four mishaps still to tell");
    rc.runners[..3].iter_mut().for_each(|w| w.mishap_pending = false);
    assert!(!rc.over(), "lane 4's mishap still to tell");
    rc.runners[3].mishap_pending = false;
    assert!(rc.over());
    assert_eq!((rc.finished, rc.winner), (false, 0));
    rc.runners[2].running = true;
    assert!(!rc.over(), "lane 3 runs");
}
