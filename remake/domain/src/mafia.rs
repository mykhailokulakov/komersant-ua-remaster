use crate::events::under;
use crate::real48::{Real48, Real48Error};
use crate::rolls::{range1, Rolls};
use crate::start::MAX_PLAYERS;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MafiaState {
    pub ransom_refused: [bool; MAX_PLAYERS],
    pub wife_lost: [bool; MAX_PLAYERS],
    pub extorting: [bool; MAX_PLAYERS],
    pub detective_hired: [bool; MAX_PLAYERS],
    pub detective_fee_due: [Real48; MAX_PLAYERS],
    pub hired_detective: [u8; MAX_PLAYERS],
    pub advice_count: [u8; MAX_PLAYERS],
    pub advice_seen: [u16; MAX_PLAYERS],
}

pub fn demand<R: Rolls + ?Sized>(s: &MafiaState, i: usize, bc: Real48, r: &mut R) -> Result<Option<u8>, Real48Error> {
    if !s.ransom_refused[i] || s.extorting[i] {
        return Ok(None);
    }
    if !under(bc.mul(Real48::from_regs(0xE274, 0x1758, 0x51B7))?, r) {
        return Ok(None);
    }
    Ok(Some(range1(r, 8) as u8 + 2))
}

pub fn extort(s: &mut MafiaState, i: usize, share: u8, percent: &mut u8) {
    s.extorting[i] = true;
    *percent = share;
}

pub fn offer<R: Rolls + ?Sized>(s: &mut MafiaState, i: usize, bc: Real48, r: &mut R) -> Result<bool, Real48Error> {
    if !s.extorting[i] || s.detective_hired[i] {
        return Ok(false);
    }
    if !under(Real48::from_regs(0x717B, 0x0A3D, 0x23D7), r) {
        return Ok(false);
    }
    if under(Real48::from_regs(0xCD7D, 0xCCCC, 0x4CCC), r) {
        s.hired_detective[i] = range1(r, 4) as u8;
        s.detective_fee_due[i] = Real48::ZERO;
    } else {
        s.hired_detective[i] = range1(r, 7) as u8 + 4;
        let paid = r.random_real().mul(bc)?.mul(Real48::from_regs(0x8B, 0, 0x7A00))?;
        s.detective_fee_due[i] = bc.mul(Real48::from_regs(0x8A, 0, 0x7A00))?.add(paid)?;
    }
    Ok(true)
}

pub fn hire(s: &mut MafiaState, i: usize, yes: bool) {
    s.detective_hired[i] = yes;
    s.advice_count[i] = 0;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Report {
    Repeated,
    New(u8),
}

pub fn report<R: Rolls + ?Sized>(s: &mut MafiaState, i: usize, r: &mut R) -> Option<Report> {
    if !s.detective_hired[i] || !under(Real48::from_regs(0x717C, 0x0A3D, 0x23D7), r) {
        return None;
    }
    let k = range1(r, 10) as u8;
    if s.advice_seen[i] & 1 << k != 0 {
        return Some(Report::Repeated);
    }
    s.advice_count[i] = s.advice_count[i].wrapping_add(1);
    s.advice_seen[i] |= 1 << k;
    Some(Report::New(k))
}

pub fn freedom<R: Rolls + ?Sized>(s: &MafiaState, i: usize, bc: Real48, r: &mut R) -> Result<bool, Real48Error> {
    if !s.extorting[i] {
        return Ok(false);
    }
    let odds = Real48::from_regs(0x7179, 0x0A3D, 0x23D7).div(bc)?;
    if !under(odds, r) && s.advice_count[i] != 7 {
        return Ok(false);
    }
    Ok(true)
}

pub fn free(s: &mut MafiaState, i: usize, percent: &mut u8) {
    *percent = 0;
    s.advice_seen[i] = 0;
    s.detective_hired[i] = false;
    s.advice_count[i] = 0;
    s.extorting[i] = false;
    s.ransom_refused[i] = false;
}

pub fn bride<R: Rolls + ?Sized>(s: &mut MafiaState, i: usize, r: &mut R) -> bool {
    if !s.wife_lost[i] || !under(Real48::from_regs(0x8D79, 0x6E97, 0x0312), r) {
        return false;
    }
    s.wife_lost[i] = false;
    true
}

pub fn ransom<R: Rolls + ?Sized>(s: &MafiaState, i: usize, bc: Real48, lent: Real48, money: Real48, r: &mut R) -> Result<Option<Real48>, Real48Error> {
    if s.wife_lost[i] {
        return Ok(None);
    }
    if !under(bc.mul(Real48::from_regs(0x1B72, 0xAC47, 0x27C5))?, r) || s.ransom_refused[i] {
        return Ok(None);
    }
    let ten = Real48::from_regs(0x84, 0, 0x2000);
    let sum = money.div(ten)?.add(lent.div(ten)?)?;
    let part = r.random_real().mul(sum)?;
    Ok(Some(money.div(Real48::from_regs(0x8A, 0, 0x7A00))?.add(part)?))
}

pub fn answer_ransom(s: &mut MafiaState, i: usize, yes: bool) {
    s.ransom_refused[i] = !yes;
    s.wife_lost[i] = s.ransom_refused[i];
}

pub fn pay_ransom(ransom: Real48, money: &mut Real48) -> Result<(), Real48Error> {
    *money = money.sub(ransom)?;
    Ok(())
}
