//! The casino («Казино», `U0DB6.Casino` 0DB6:34CC, `spec/casino.md`): E34's chance to go there, the visit's tries (C1), the bet
//! (C3), the slot machine's reels, spin, payout and pay (C5 to C8), and the roulette's numbers, spin and payout (C10 to C12).
use crate::events::under;
use crate::real48::{Real48, Real48Error};
use crate::rolls::{range1, Rolls};
use core::cmp::Ordering;

/// E34, second part, after the racetrack stayed shut: on Saturday or Sunday (`weekday > 5`, Monday = 1), `U < 0.05 / BC`. On
/// another day nothing is divided or drawn; on a weekend the division comes before the draw, so a BC of 0 halts with DivZero.
pub fn casino_opens<R: Rolls + ?Sized>(weekday: u8, rating: Real48, r: &mut R) -> Result<bool, Real48Error> {
    if weekday <= 5 {
        return Ok(false); // orig: 05D0:4E0A-4E0F
    }
    let odds = Real48::from_regs(0xCD7C, 0xCCCC, 0x4CCC).div(rating)?; // 0.05, orig: 05D0:4E2F-4E3B
    Ok(under(odds, r)) // orig: 05D0:4E43-4E50
}

/// One visit's state. C1 also sets `ball := 35` and `forced_exit := false`; the roulette sets `ball` again when its board opens
/// (C10) and AskBet sets `forced_exit` (C3), so they belong to those parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Visit {
    /// The bets left, 11..=20 at entry (C1); AskBet takes one per bet (C3).
    pub tries_left: u8,
}

impl Visit {
    /// C1: `tries_left := Roll(10) + 10`.
    pub fn enter<R: Rolls + ?Sized>(r: &mut R) -> Self {
        Visit { tries_left: range1(r, 10) as u8 + 10 } // orig: 0DB6:3503-3512
    }
}

impl Visit {
    /// C3, once `may_bet` let the bet pass: the stake is taken off the money and one try is used, also for a bet of 0.
    pub fn stake(&mut self, money: &mut Real48, bet: Real48) -> Result<(), Real48Error> {
        *money = money.sub(bet)?; // orig: 0DB6:2EB6-2ED8
        self.tries_left -= 1; // orig: 0DB6:2EDF
        Ok(())
    }
}

/// C3: the upper bound of `ReadRealInRange(0.0, 1.7000000000007894e+37)` (0DB6:2E04-2E0A); the lower bound is 0.0.
pub fn bet_max() -> Real48 {
    Real48::from_regs(0x86FC, 0x4B63, 0x4CA1) // orig: 0DB6:2E04-2E0A
}

/// C3: a bet passes when `player_money[p] >= bet` (`jae` at 0DB6:2E8A). A bet equal to the cash passes (CF2); with negative cash
/// no bet of 0.0 or more does (CF3).
pub fn may_bet(money: Real48, bet: Real48) -> bool {
    money.cmp(bet) != Ordering::Less // orig: 0DB6:2E85-2E8A
}

/// The three reels, left to right, each 1..=10 (`r1`, `r2`, `r3`); 10 shows `$` and 3 a heart (DS:034A, `marker_chars`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reels(pub [u8; 3]);

impl Reels {
    /// C5: `r1, r2, r3 := Roll(10)` each, in that order.
    pub fn draw<R: Rolls + ?Sized>(r: &mut R) -> Self {
        let mut roll = || range1(r, 10) as u8; // orig: 0DB6:355F, 0DB6:3569, 0DB6:3573
        let r1 = roll();
        let r2 = roll();
        Reels([r1, r2, roll()])
    }

    /// C6, step `k`: the right reel always turns, the middle one while `k < a`, the left one while `k < b`; 10 wraps to 1.
    pub fn step(&mut self, k: u16, plan: SpinPlan) {
        let turn = |r: &mut u8| *r = *r % 10 + 1;
        turn(&mut self.0[2]); // orig: 0DB6:36FD-370C
        if k < plan.a {
            turn(&mut self.0[1]); // orig: 0DB6:370F-3720
        }
        if k < plan.b {
            turn(&mut self.0[0]); // orig: 0DB6:3726-3737
        }
    }
}

/// C6: a spin of `n` steps, the middle reel stopping at step `a` and the left one at step `b`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpinPlan {
    pub n: u16,
    pub a: u16,
    pub b: u16,
}

impl SpinPlan {
    /// `n := Random(300) + 300`, `a := n - Random(n div 2)`, `b := a - Random(a div 2)`.
    pub fn draw<R: Rolls + ?Sized>(r: &mut R) -> Self {
        let n = r.random(300) + 300; // orig: 0DB6:3696-369E
        let a = n - r.random(n / 2); // orig: 0DB6:36AC-36B8
        let b = a - r.random(a / 2); // orig: 0DB6:36C6-36D2
        SpinPlan { n, a, b }
    }
}

/// C6: the seconds a spin of `n` steps adds to `play_time_origin`: `acc := (acc + 3.0) + (k div 10 + 8)` for k = 1..n, then
/// `Round(acc / 1000.0)`.
pub fn spin_seconds(n: u16) -> Result<i32, Real48Error> {
    let three = Real48::from_regs(0x82, 0, 0x4000);
    let mut acc = Real48::ZERO;
    for k in 1..=n {
        acc = acc.add(three)?.add(Real48::from_i32(i32::from(k / 10 + 8)))?; // orig: 0DB6:37AD-37DD
    }
    acc.div(Real48::from_regs(0x8A, 0, 0x7A00))?.round() // 1000.0, orig: 0DB6:37F6-380C
}

/// C7, `SlotPayout` (0DB6:2FE9): the multiplier of the stake, 0 for a loss. Read on the reel values: the ten glyphs of DS:034A
/// are distinct, so a glyph test is a value test.
pub fn payout(reels: Reels) -> Real48 {
    let [r1, r2, r3] = reels.0;
    let dollar = reels.0.contains(&10); // orig: 0DB6:306B
    let pair_of = |v: u8| (r1 == v && r2 == v) || (r2 == v && r3 == v) || (r1 == v && r3 == v);
    let regs = if r1 == 10 && r2 == 10 && r3 == 10 {
        (0x8A, 0, 0x7A00) // 1000.0, orig: 0DB6:30AF-30C5
    } else if r1 == r2 && r2 == r3 {
        (0x86, 0, 0x4800) // 50.0, orig: 0DB6:30CE-30FD
    } else if r1 == r2 || r2 == r3 || r1 == r3 {
        match (dollar, pair_of(3), pair_of(10)) {
            (false, true, _) => (0x84, 0, 0x2000), // 10.0, orig: 0DB6:3142-318A
            (false, false, _) => (0, 0, 0),        // the `$` test's 0, orig: 0DB6:3079-308E
            (true, _, true) => (0x86, 0, 0x4800),  // 50.0, orig: 0DB6:319E-31E6
            (true, _, false) => (0x84, 0, 0x2000), // 10.0, orig: 0DB6:31E9-31F8
        }
    } else if dollar {
        (0x82, 0, 0) // 2.0, orig: 0DB6:3090-309F
    } else {
        (0, 0, 0) // orig: 0DB6:3079-308E
    };
    Real48::from_regs(regs.0, regs.1, regs.2)
}

/// C8: `player_money[p] + bet * mult`, also when `mult` is 0.
pub fn pay(money: Real48, bet: Real48, mult: Real48) -> Result<Real48, Real48Error> {
    money.add(bet.mul(mult)?) // orig: 0DB6:399B-39C1
}

/// C10: the black numbers, set 0DB6:2C98 (`DrawRouletteCell`) and its copy 0DB6:346C (the colour payout): 0, 1, 2, 6, 7, 8, …,
/// 30, 31, 32, the first three of each row of six. Every other number 0..=35 is red.
pub fn is_black(n: u8) -> bool {
    n < 36 && n % 6 < 3 // orig: 0DB6:2C98, 0DB6:346C
}

/// C12: the ball moves one cell a step, and 35 is followed by 0.
pub fn next_ball(ball: u8) -> u8 {
    if ball == 35 {
        0 // orig: 0DB6:3D29-3D32
    } else {
        ball + 1
    }
}

/// C11: the roulette's bet kinds, each with the player's choice: the colour '0' red or '1' black, the parity '0' even («Чет») or
/// '1' odd («Нечет»), or a number 0 to 35.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouletteBet {
    Colour(u8),
    Parity(u8),
    Number(u8),
}

/// C12: a spin of `Random(200) + 200` steps.
pub fn roulette_steps<R: Rolls + ?Sized>(r: &mut R) -> u16 {
    r.random(200) + 200 // orig: 0DB6:3CF2-3CFB
}

/// C12, CF1: the seconds a spin of `n` steps takes off `play_time_origin`: `acc := (acc + 2.0) + (k div 2)` for k = 1..n, then
/// `Round(acc / 1000.0)`.
pub fn roulette_seconds(n: u16) -> Result<i32, Real48Error> {
    let two = Real48::from_regs(0x82, 0, 0);
    let mut acc = Real48::ZERO;
    for k in 1..=n {
        acc = acc.add(two)?.add(Real48::from_i32(i32::from(k / 2)))?; // orig: 0DB6:3D6C-3D98
    }
    acc.div(Real48::from_regs(0x8A, 0, 0x7A00))?.round() // 1000.0, orig: 0DB6:3DB1-3DCC
}

/// C12: the multiplier a bet wins with on `ball`, paid on top of the stake already taken, or `None`: a number at 36.0, a parity
/// when `(choice + 1) mod 2 = (ball + 1) mod 2` (so 0 is even) and a colour at 2.0.
pub fn roulette_mult(bet: RouletteBet, ball: u8) -> Option<Real48> {
    let wins = match bet {
        RouletteBet::Number(n) => n == ball,                          // orig: 0DB6:3DF6-3E02
        RouletteBet::Parity(c) => (c + 1) % 2 == (ball + 1) % 2,      // orig: 0DB6:3E6C-3E8A
        RouletteBet::Colour(c) => (c == 0 && !is_black(ball)) || (c == 1 && is_black(ball)), // orig: 0DB6:3EF3-3F1D
    };
    let regs = match bet {
        RouletteBet::Number(_) => (0x86, 0, 0x1000), // 36.0, orig: 0DB6:3E0F-3E14
        _ => (0x82, 0, 0),                           // 2.0, orig: 0DB6:3E97-3E9C, 0DB6:3F2A-3F2F
    };
    wins.then(|| Real48::from_regs(regs.0, regs.1, regs.2))
}
