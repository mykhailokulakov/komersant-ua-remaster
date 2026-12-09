use crate::events::under;
use crate::real48::{Real48, Real48Error};
use crate::rolls::{range1, Rolls};
use core::cmp::Ordering;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lane {
    pub horse: u8,
    pub odds: Real48,
}

pub fn racetrack_opens<R: Rolls + ?Sized>(r: &mut R) -> bool {
    under(Real48::from_regs(0x8D78, 0x6E97, 0x0312), r)
}

pub fn field<R: Rolls + ?Sized>(r: &mut R) -> Result<[Lane; 4], Real48Error> {
    let mut lanes = [Lane { horse: 0, odds: Real48::ZERO }; 4];
    for (lane, i) in (1..=4).zip(0..4) {
        let odds = r.random_real().mul(Real48::from_i32(lane + 2))?.add(Real48::from_i32(1))?;
        let mut horse = range1(r, 12) as u8;
        while lanes[..i].iter().any(|l| l.horse == horse) {
            horse = range1(r, 12) as u8;
        }
        lanes[i] = Lane { horse, odds };
    }
    Ok(lanes)
}

pub fn bet_min() -> Real48 {
    Real48::from_regs(0x81, 0, 0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BetCheck {
    Short,
    Taken,
}

pub fn check_bet(money: Real48, bet: Real48) -> BetCheck {
    match money.cmp(bet) {
        Ordering::Less => BetCheck::Short,
        Ordering::Equal | Ordering::Greater => BetCheck::Taken,
    }
}

pub fn stake(money: Real48, bet: Real48) -> Result<Real48, Real48Error> {
    money.sub(bet)
}

pub fn winnings(odds: Real48, bet: Real48) -> Result<Real48, Real48Error> {
    odds.mul(bet)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Runner {
    pub odds: Real48,
    pub pos: Real48,
    pub lap: u8,
    pub running: bool,
    pub mishap_pending: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Race {
    pub runners: [Runner; 4],
    pub finished: bool,
    pub winner: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tick {
    Ran { col: i32, lap: Option<u8> },
    Mishap(u8),
    Idle,
}

fn speed() -> Real48 {
    Real48::from_regs(0x9A7F, 0x9999, 0x1999)
}
fn drop_out() -> Real48 {
    Real48::from_regs(0xAA75, 0x5182, 0x1D49)
}

impl Race {
    pub fn start(field: &[Lane; 4]) -> Self {
        let runner = |l: &Lane| Runner { odds: l.odds, pos: Real48::from_i32(3), lap: 0, running: true, mishap_pending: true };
        Race { runners: field.each_ref().map(runner), finished: false, winner: 0 }
    }

    pub fn tick<R: Rolls + ?Sized>(&mut self, lane: u8, r: &mut R) -> Result<Tick, Real48Error> {
        let w = &mut self.runners[usize::from(lane - 1)];
        if !w.running {
            if !w.mishap_pending {
                return Ok(Tick::Idle);
            }
            w.mishap_pending = false;
            return Ok(Tick::Mishap(range1(r, 3) as u8));
        }
        let col = w.pos.round()? - 2;
        let x = r.random_real().div(w.odds)?.mul(speed())?;
        let step = Real48::from_i32(i32::from(r.random(2)));
        w.pos = w.pos.add(step)?.add(x)?;
        w.running = r.random_real().cmp(drop_out()) == Ordering::Greater;
        if w.pos.round()? < 70 {
            return Ok(Tick::Ran { col, lap: None });
        }
        w.pos = Real48::from_i32(3);
        w.lap = w.lap.wrapping_add(1);
        if w.lap == 4 {
            self.finished = true;
            self.winner = lane;
        }
        Ok(Tick::Ran { col, lap: Some(w.lap) })
    }

    pub fn over(&self) -> bool {
        self.finished || self.runners.iter().all(|w| !w.running && !w.mishap_pending)
    }
}
