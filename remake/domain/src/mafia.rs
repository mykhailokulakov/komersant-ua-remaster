//! The mafia and the ransom (`spec/mafia.md`): M2 to M6 at E8's place in `DailyEvents` and M8 to M10 at E33's. The month-end
//! charges (M7) are `taxes::charge_month_end`; the boxes and the chain are the use case's (`app::daily_events`).
use crate::events::under;
use crate::real48::{Real48, Real48Error};
use crate::rolls::{range1, Rolls};
use crate::start::MAX_PLAYERS;

/// The cells of `mafia.md` § State that these rules touch, besides `mafia_share_percent` (`Player`). Player `p` is at index `p - 1`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MafiaState {
    /// `ransom_refused` DS:04F0 (element 1)
    pub ransom_refused: [bool; MAX_PLAYERS],
    /// `wife_lost` DS:0502 (element 1); E22 reads it too
    pub wife_lost: [bool; MAX_PLAYERS],
    /// `mafia_extorting` DS:04F6 (element 1)
    pub extorting: [bool; MAX_PLAYERS],
    /// `detective_hired` DS:04FC (element 1)
    pub detective_hired: [bool; MAX_PLAYERS],
    /// `detective_fee_due` DS:04AC (element 1)
    pub detective_fee_due: [Real48; MAX_PLAYERS],
    /// `detective_pick` 1..11 behind `hired_detective_name` DS:4890 (element 1), which is always `detective_name[pick]`; 0 never offered
    pub hired_detective: [u8; MAX_PLAYERS],
    /// `detective_advice_count` DS:03B2 (element 1)
    pub advice_count: [u8; MAX_PLAYERS],
    /// `detective_advice_seen` DS:4884 (element 1), a 2-byte set: bit `k` for report `k`
    pub advice_seen: [u16; MAX_PLAYERS],
}

/// M2, the mafia demand: with `ransom_refused` and not yet `extorting`, `U < BC * 0.0002`; then the share `Roll(8) + 2` percent.
/// Returns the share when it fired (it then ends the chain); `extort` sets it after the first box.
pub fn demand<R: Rolls + ?Sized>(s: &MafiaState, i: usize, bc: Real48, r: &mut R) -> Result<Option<u8>, Real48Error> {
    if !s.ransom_refused[i] || s.extorting[i] {
        return Ok(None); // orig: 05D0:1B38-1B57
    }
    if !under(bc.mul(Real48::from_regs(0xE274, 0x1758, 0x51B7))?, r) {
        return Ok(None); // 0.0002, orig: 05D0:1B5A-1B95
    }
    Ok(Some(range1(r, 8) as u8 + 2)) // orig: 05D0:1BB6-1BC8
}

/// M2 after «Ты помнишь как ты не пожалел своей жены?» (KOM-257): `extorting`, and the share kept in `percent`.
pub fn extort(s: &mut MafiaState, i: usize, share: u8, percent: &mut u8) {
    s.extorting[i] = true; // orig: 05D0:1BB1
    *percent = share; // orig: 05D0:1BCC
}

/// M3, the detective's offer up to its question: with `extorting` and no detective hired, `U < 0.02`; then `U < 0.1` gives a
/// free one, `Roll(4)`, fee 0; else a paid one, `Roll(7) + 4`, fee `(BC * U) * 2000 + BC * 1000`. The pick and the fee are kept
/// before the question, so a refusal keeps them. Returns whether it fired.
pub fn offer<R: Rolls + ?Sized>(s: &mut MafiaState, i: usize, bc: Real48, r: &mut R) -> Result<bool, Real48Error> {
    if !s.extorting[i] || s.detective_hired[i] {
        return Ok(false); // orig: 05D0:1C27-1C46
    }
    if !under(Real48::from_regs(0x717B, 0x0A3D, 0x23D7), r) {
        return Ok(false); // 0.02, orig: 05D0:1C49-1C5E
    }
    if under(Real48::from_regs(0xCD7D, 0xCCCC, 0x4CCC), r) {
        s.hired_detective[i] = range1(r, 4) as u8; // 0.1, orig: 05D0:1C61-1C7E
        s.detective_fee_due[i] = Real48::ZERO; // orig: 05D0:1C90-1C9C
    } else {
        s.hired_detective[i] = range1(r, 7) as u8 + 4; // orig: 05D0:1CA5-1CB2
        let paid = r.random_real().mul(bc)?.mul(Real48::from_regs(0x8B, 0, 0x7A00))?; // 2000.0, orig: 05D0:1CC4-1CE8
        s.detective_fee_due[i] = bc.mul(Real48::from_regs(0x8A, 0, 0x7A00))?.add(paid)?; // 1000.0, orig: 05D0:1CFF-1D1B
    }
    Ok(true)
}

/// M3, the answer: `detective_hired := yes`, `detective_advice_count := 0`.
pub fn hire(s: &mut MafiaState, i: usize, yes: bool) {
    s.detective_hired[i] = yes; // orig: 05D0:1E85-1EA4
    s.advice_count[i] = 0; // orig: 05D0:1EAF
}

/// What M4 found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Report {
    /// A report already shown: the chain ends with no box.
    Repeated,
    /// Report `k` (1..10), now counted and kept in the set.
    New(u8),
}

/// M4, the detective's report: with a detective hired, `U < 0.04`, then `k := Roll(10)`.
pub fn report<R: Rolls + ?Sized>(s: &mut MafiaState, i: usize, r: &mut R) -> Option<Report> {
    if !s.detective_hired[i] || !under(Real48::from_regs(0x717C, 0x0A3D, 0x23D7), r) {
        return None; // 0.04, orig: 05D0:1EB4-1EDA
    }
    let k = range1(r, 10) as u8; // orig: 05D0:1EDD-1EE5
    if s.advice_seen[i] & 1 << k != 0 {
        return Some(Report::Repeated); // orig: 05D0:1F0A-1F11
    }
    s.advice_count[i] = s.advice_count[i].wrapping_add(1); // orig: 05D0:1F1B
    s.advice_seen[i] |= 1 << k; // orig: 05D0:1F1F-1F69
    Some(Report::New(k))
}

/// M5, freedom: with `extorting`, `U < 0.005 / BC` (a BC of 0 halts with DivZero before the draw) or seven reports. `free`
/// clears the cells after the two boxes. Returns whether it fired.
pub fn freedom<R: Rolls + ?Sized>(s: &MafiaState, i: usize, bc: Real48, r: &mut R) -> Result<bool, Real48Error> {
    if !s.extorting[i] {
        return Ok(false); // orig: 05D0:1F9A-1FA8
    }
    let odds = Real48::from_regs(0x7179, 0x0A3D, 0x23D7).div(bc)?; // 0.005, orig: 05D0:1FAB-1FD5
    if !under(odds, r) && s.advice_count[i] != 7 {
        return Ok(false); // orig: 05D0:1FDD-1FFA
    }
    Ok(true)
}

/// M5 after «Теперь Вы свободны от выплат!» (KOM-257): clears the share, the set, the hiring, the count, `extorting` and
/// `ransom_refused`, but not `detective_fee_due` (OQ1).
pub fn free(s: &mut MafiaState, i: usize, percent: &mut u8) {
    *percent = 0; // orig: 05D0:2028
    s.advice_seen[i] = 0; // orig: 05D0:202D-2054
    s.detective_hired[i] = false; // orig: 05D0:2060
    s.advice_count[i] = 0; // orig: 05D0:206C
    s.extorting[i] = false; // orig: 05D0:2078
    s.ransom_refused[i] = false; // orig: 05D0:2084
}

/// M6, the new bride: with `wife_lost`, `U < 0.004`; then `wife_lost := false`. Returns whether it fired.
pub fn bride<R: Rolls + ?Sized>(s: &mut MafiaState, i: usize, r: &mut R) -> bool {
    if !s.wife_lost[i] || !under(Real48::from_regs(0x8D79, 0x6E97, 0x0312), r) {
        return false; // 0.004, orig: 05D0:2089-20AA
    }
    s.wife_lost[i] = false; // orig: 05D0:20B3
    true
}

/// M8, the ransom demand: with `wife_lost` 0, `U < BC * 0.00004`, then `ransom_refused` 0 (the draw comes between the two
/// tests); the ransom is `U * (money/10 + lent/10) + money/1000`. Returns the ransom when it fired.
pub fn ransom<R: Rolls + ?Sized>(s: &MafiaState, i: usize, bc: Real48, lent: Real48, money: Real48, r: &mut R) -> Result<Option<Real48>, Real48Error> {
    if s.wife_lost[i] {
        return Ok(None); // orig: 05D0:4BDA-4BE8
    }
    if !under(bc.mul(Real48::from_regs(0x1B72, 0xAC47, 0x27C5))?, r) || s.ransom_refused[i] {
        return Ok(None); // 0.00004, orig: 05D0:4BEB-4C37
    }
    let ten = Real48::from_regs(0x84, 0, 0x2000);
    let sum = money.div(ten)?.add(lent.div(ten)?)?; // orig: 05D0:4C4C-4CA2
    let part = r.random_real().mul(sum)?; // orig: 05D0:4CAA-4CB2
    Ok(Some(money.div(Real48::from_regs(0x8A, 0, 0x7A00))?.add(part)?)) // 1000.0, orig: 05D0:4CBA-4CE5
}

/// M9, the answer: `ransom_refused := not yes`, `wife_lost := ransom_refused`.
pub fn answer_ransom(s: &mut MafiaState, i: usize, yes: bool) {
    s.ransom_refused[i] = !yes; // orig: 05D0:4D43-4D62
    s.wife_lost[i] = s.ransom_refused[i]; // orig: 05D0:4D66-4D78
}

/// M10, after «Молодец!» (KOM-257): the ransom leaves the cash, with no check that it covers it.
pub fn pay_ransom(ransom: Real48, money: &mut Real48) -> Result<(), Real48Error> {
    *money = money.sub(ransom)?; // orig: 05D0:4DAE-4DE8
    Ok(())
}
