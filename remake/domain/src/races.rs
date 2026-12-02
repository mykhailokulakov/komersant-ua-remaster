//! The racetrack («Ипподром», `U0DB6.Racetrack` 0DB6:225B, `spec/races.md`): E34's chance to go there, the field (RC1), the bet
//! (RC3), the race (RC4 to RC6) and the win (RC8).
use crate::events::under;
use crate::real48::{Real48, Real48Error};
use crate::rolls::{range1, Rolls};
use core::cmp::Ordering;

/// One lane of the field: its horse, 1..=12 (`horse_name`, DS:027E), and its odds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lane {
    pub horse: u8,
    pub odds: Real48,
}

/// E34, first part: `U < 0.002` sends the player to the racetrack. Drawn on every day the chain reaches E34.
pub fn racetrack_opens<R: Rolls + ?Sized>(r: &mut R) -> bool {
    under(Real48::from_regs(0x8D78, 0x6E97, 0x0312), r) // orig: 05D0:4DEE-4E01
}

/// RC1: for lane 1..4 in order, `odds := U * (lane + 2) + 1.0`, then `horse := Roll(12)` drawn again until it is not already in
/// the field.
pub fn field<R: Rolls + ?Sized>(r: &mut R) -> Result<[Lane; 4], Real48Error> {
    let mut lanes = [Lane { horse: 0, odds: Real48::ZERO }; 4];
    for (lane, i) in (1..=4).zip(0..4) {
        let odds = r.random_real().mul(Real48::from_i32(lane + 2))?.add(Real48::from_i32(1))?; // orig: 0DB6:22DC-231B
        let mut horse = range1(r, 12) as u8; // orig: 0DB6:2324-2381
        while lanes[..i].iter().any(|l| l.horse == horse) {
            horse = range1(r, 12) as u8;
        }
        lanes[i] = Lane { horse, odds };
    }
    Ok(lanes)
}

/// RC3: the lower bound of `ReadRealInRange(1.0, 1.7000000000007894e+37)` (0DB6:2513-251A); the upper is `casino::bet_max`, the
/// same constant (0DB6:251D-2523).
pub fn bet_min() -> Real48 {
    Real48::from_regs(0x81, 0, 0) // orig: 0DB6:2513-251A
}

/// RC3: what the racetrack does with a bet read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BetCheck {
    /// `player_money[p] < bet`: «Секретарь» / «У Вас нет столько денег!», then the prompt again.
    Short,
    /// `player_money[p] = bet`: the prompt again with no box (F2).
    Again,
    /// `player_money[p] > bet`: the bet is taken.
    Taken,
}

/// RC3: the box when the cash is below the bet (`jae` at 0DB6:2564), and the bet taken only when the cash is above it (`ja` at
/// 0DB6:25B2), so all-in is refused (F2) and with cash of 1.0 or less no bet passes (F3).
pub fn check_bet(money: Real48, bet: Real48) -> BetCheck {
    match money.cmp(bet) {
        Ordering::Less => BetCheck::Short, // orig: 0DB6:255F-2571
        Ordering::Equal => BetCheck::Again, // orig: 0DB6:25AD-25B4
        Ordering::Greater => BetCheck::Taken, // orig: 0DB6:25B2
    }
}

/// RC3: the stake is taken off the cash.
pub fn stake(money: Real48, bet: Real48) -> Result<Real48, Real48Error> {
    money.sub(bet) // orig: 0DB6:25DE
}

/// RC8: the win, `odds[winner] * bet`, added to the cash after the box.
pub fn winnings(odds: Real48, bet: Real48) -> Result<Real48, Real48Error> {
    odds.mul(bet) // orig: 0DB6:29DB
}

/// One lane in the race (locals of 0DB6:225B).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Runner {
    pub odds: Real48,
    pub pos: Real48,
    /// A Byte: it wraps after 255 (RC6).
    pub lap: u8,
    pub running: bool,
    pub mishap_pending: bool,
}

/// The race of RC4 to RC6: lanes 1..4 at index 0..3, `finished` and `winner` (1..4) as the last lap left them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Race {
    pub runners: [Runner; 4],
    pub finished: bool,
    pub winner: u8,
}

/// What one lane's tick did, for the screen and the tones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tick {
    /// A running lane: its marker drawn at `col` (`Round(pos) - 2` before the move), and `Some(lap)` when it lapped.
    Ran { col: i32, lap: Option<u8> },
    /// A lane that stopped: its mishap, 1..=3 (`horse_mishap`, DS:030E), once.
    Mishap(u8),
    /// A stopped lane whose mishap was told.
    Idle,
}

/// RC5: the speed factor 0.3000000000001819 and the drop-out bound 0.000300000000000189.
fn speed() -> Real48 {
    Real48::from_regs(0x9A7F, 0x9999, 0x1999) // orig: 0DB6:26CF-26D5
}
fn drop_out() -> Real48 {
    Real48::from_regs(0xAA75, 0x5182, 0x1D49) // orig: 0DB6:273E-2744
}

impl Race {
    /// RC1 and RC4: every lane at `pos := 3.0`, lap 0, running, its mishap still to tell; `finished := false`.
    pub fn start(field: &[Lane; 4]) -> Self {
        let runner = |l: &Lane| Runner { odds: l.odds, pos: Real48::from_i32(3), lap: 0, running: true, mishap_pending: true };
        Race { runners: field.each_ref().map(runner), finished: false, winner: 0 }
    }

    /// RC5 and RC6 for `lane` (1..=4). A running lane moves, `pos := (pos + Random(2)) + (U / odds) * 0.3` with its U drawn before
    /// `Random(2)`, then stays running when a second U is above 0.000300000000000189; at `Round(pos) >= 70` (tested whether it
    /// still runs) it laps: `pos := 3.0`, `lap += 1`, `finished := (lap = 4)`, `winner := lane`. A stopped lane draws `Roll(3)`
    /// for its mishap once.
    pub fn tick<R: Rolls + ?Sized>(&mut self, lane: u8, r: &mut R) -> Result<Tick, Real48Error> {
        let w = &mut self.runners[usize::from(lane - 1)];
        if !w.running {
            if !w.mishap_pending {
                return Ok(Tick::Idle);
            }
            w.mishap_pending = false; // orig: 0DB6:28F5-28FC
            return Ok(Tick::Mishap(range1(r, 3) as u8)); // orig: 0DB6:28D6-28DD
        }
        let col = w.pos.round()? - 2; // orig: 0DB6:2680-2691
        let x = r.random_real().div(w.odds)?.mul(speed())?; // orig: 0DB6:26C2-26D8
        let step = Real48::from_i32(i32::from(r.random(2))); // orig: 0DB6:26E0-26F0
        w.pos = w.pos.add(step)?.add(x)?; // orig: 0DB6:270E-2736
        w.running = r.random_real().cmp(drop_out()) == Ordering::Greater; // orig: 0DB6:2739-275D
        if w.pos.round()? < 70 {
            return Ok(Tick::Ran { col, lap: None }); // orig: 0DB6:2778-278A
        }
        w.pos = Real48::from_i32(3); // orig: 0DB6:27B4-27BE
        w.lap = w.lap.wrapping_add(1); // orig: 0DB6:27CA
        self.finished = w.lap == 4; // orig: 0DB6:287E-288A
        self.winner = lane; // orig: 0DB6:2890
        Ok(Tick::Ran { col, lap: Some(w.lap) })
    }
}
