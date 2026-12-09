use crate::events::under;
use crate::real48::{Real48, Real48Error};
use crate::rolls::{range1, Rolls};
use core::cmp::Ordering;

pub fn casino_opens<R: Rolls + ?Sized>(weekday: u8, rating: Real48, r: &mut R) -> Result<bool, Real48Error> {
    if weekday <= 5 {
        return Ok(false);
    }
    let odds = Real48::from_regs(0xCD7C, 0xCCCC, 0x4CCC).div(rating)?;
    Ok(under(odds, r))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Visit {
    pub tries_left: u8,
}

impl Visit {
    pub fn enter<R: Rolls + ?Sized>(r: &mut R) -> Self {
        Visit { tries_left: range1(r, 10) as u8 + 10 }
    }
}

impl Visit {
    pub fn stake(&mut self, money: &mut Real48, bet: Real48) -> Result<(), Real48Error> {
        *money = money.sub(bet)?;
        self.tries_left -= 1;
        Ok(())
    }
}

pub fn bet_max() -> Real48 {
    Real48::from_regs(0x86FC, 0x4B63, 0x4CA1)
}

pub fn may_bet(money: Real48, bet: Real48) -> bool {
    money.cmp(bet) != Ordering::Less
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reels(pub [u8; 3]);

impl Reels {
    pub fn draw<R: Rolls + ?Sized>(r: &mut R) -> Self {
        let mut roll = || range1(r, 10) as u8;
        let r1 = roll();
        let r2 = roll();
        Reels([r1, r2, roll()])
    }

    pub fn step(&mut self, k: u16, plan: SpinPlan) {
        let turn = |r: &mut u8| *r = *r % 10 + 1;
        turn(&mut self.0[2]);
        if k < plan.a {
            turn(&mut self.0[1]);
        }
        if k < plan.b {
            turn(&mut self.0[0]);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpinPlan {
    pub n: u16,
    pub a: u16,
    pub b: u16,
}

impl SpinPlan {
    pub fn draw<R: Rolls + ?Sized>(r: &mut R) -> Self {
        let n = r.random(300) + 300;
        let a = n - r.random(n / 2);
        let b = a - r.random(a / 2);
        SpinPlan { n, a, b }
    }
}

pub fn spin_seconds(n: u16) -> Result<i32, Real48Error> {
    let three = Real48::from_regs(0x82, 0, 0x4000);
    let mut acc = Real48::ZERO;
    for k in 1..=n {
        acc = acc.add(three)?.add(Real48::from_i32(i32::from(k / 10 + 8)))?;
    }
    acc.div(Real48::from_regs(0x8A, 0, 0x7A00))?.round()
}

pub fn payout(reels: Reels) -> Real48 {
    let [r1, r2, r3] = reels.0;
    let dollar = reels.0.contains(&10);
    let pair_of = |v: u8| (r1 == v && r2 == v) || (r2 == v && r3 == v) || (r1 == v && r3 == v);
    let regs = if r1 == 10 && r2 == 10 && r3 == 10 {
        (0x8A, 0, 0x7A00)
    } else if r1 == r2 && r2 == r3 {
        (0x86, 0, 0x4800)
    } else if r1 == r2 || r2 == r3 || r1 == r3 {
        match (dollar, pair_of(3), pair_of(10)) {
            (false, true, _) => (0x84, 0, 0x2000),
            (false, false, _) => (0, 0, 0),
            (true, _, true) => (0x86, 0, 0x4800),
            (true, _, false) => (0x84, 0, 0x2000),
        }
    } else if dollar {
        (0x82, 0, 0)
    } else {
        (0, 0, 0)
    };
    Real48::from_regs(regs.0, regs.1, regs.2)
}

pub fn pay(money: Real48, bet: Real48, mult: Real48) -> Result<Real48, Real48Error> {
    money.add(bet.mul(mult)?)
}

pub fn is_black(n: u8) -> bool {
    n < 36 && n % 6 < 3
}

pub fn next_ball(ball: u8) -> u8 {
    if ball == 35 {
        0
    } else {
        ball + 1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouletteBet {
    Colour(u8),
    Parity(u8),
    Number(u8),
}

pub fn roulette_steps<R: Rolls + ?Sized>(r: &mut R) -> u16 {
    r.random(200) + 200
}

pub fn roulette_seconds(n: u16) -> Result<i32, Real48Error> {
    let two = Real48::from_regs(0x82, 0, 0);
    let mut acc = Real48::ZERO;
    for k in 1..=n {
        acc = acc.add(two)?.add(Real48::from_i32(i32::from(k / 2)))?;
    }
    acc.div(Real48::from_regs(0x8A, 0, 0x7A00))?.round()
}

pub fn roulette_mult(bet: RouletteBet, ball: u8) -> Option<Real48> {
    let wins = match bet {
        RouletteBet::Number(n) => n == ball,
        RouletteBet::Parity(c) => (c + 1) % 2 == (ball + 1) % 2,
        RouletteBet::Colour(c) => (c == 0 && !is_black(ball)) || (c == 1 && is_black(ball)),
    };
    let regs = match bet {
        RouletteBet::Number(_) => (0x86, 0, 0x1000),
        _ => (0x82, 0, 0),
    };
    wins.then(|| Real48::from_regs(regs.0, regs.1, regs.2))
}
