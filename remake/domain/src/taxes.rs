//! The charges of a player's month end, `spec/taxes.md` rules 1-10 and fault 1: `MAIN.MonthEnd` (`0000:020E`) up to `0000:0933`;
//! and the tax-rate event, rule 11 and fault 2 (`events.md` E12).
use crate::real48::{Real48, Real48Error};
use crate::rolls::Rolls;
use crate::start::{Rates, StartState};
use core::cmp::Ordering;

/// What the month end reads that the start state does not hold. The use cases decide where it is kept (KOM-105 Q2).
#[derive(Clone, Copy, Debug)]
pub struct MonthEnd {
    /// `month_number` DS:03C4; 0 skips every charge
    pub month_number: u16,
    /// `month` DS:03A6, 1..12
    pub month: u16,
    /// `detective_hired[p]` DS:04FC, non-zero when hired
    pub detective_hired: u8,
    /// `detective_fee_due[p]` DS:04AC
    pub detective_fee_due: Real48,
}

/// One message box of the month end with the amount it shows, in the order the boxes come (rule 10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bill {
    DetectiveFee(Real48),
    IncomeTax(Real48),
    MafiaShare(Real48),
    House(Real48),
    Land(Real48),
}

/// Charges the player at 0-based index `p` (the original's player `p + 1`) for the month that ends: `show` is called for each box in
/// its order where the original calls `MessageBox`, so each cell changes between the same boxes as there (KOM-257): the snapshot
/// after the fee's box, the heating oil after the tax's and the share's, and one subtraction of the total from money after the
/// last box (rule 10), so the money may go negative. Draws one `RandomReal` (rule 7), then
/// `Random(15)` in months 3, 6, 9, 12 and `Random(7)` in months 4, 8, 12 when the bill applies (rules 8, 9).
/// On `Err` (the original's runtime error) the state is partly changed, and the caller must stop the game, as the original
/// halts there.
pub fn charge_month_end<R: Rolls + ?Sized>(
    s: &mut StartState,
    p: usize,
    money_snapshot: &mut Real48,
    m: MonthEnd,
    r: &mut R,
    show: &mut dyn FnMut(Bill) -> Result<(), Real48Error>,
) -> Result<(), Real48Error> {
    if m.month_number == 0 {
        return Ok(()); // orig: 0000:021D
    }
    let money = s.players[p].money;
    let profit = money.sub(*money_snapshot)?; // orig: 0000:0236
    let mut total = Real48::ZERO; // orig: 0000:0227
    if m.detective_hired != 0 && is_positive(m.detective_fee_due) {
        total = m.detective_fee_due; // orig: 0000:02B5 (an assignment; total is 0.0 here)
        show(Bill::DetectiveFee(total))?; // orig: 0000:031A
    }
    *money_snapshot = money; // orig: 0000:0322
    if is_positive(profit) {
        total = charge_income(&s.rates, s.players[p].mafia_share_percent, profit, total, show)?;
    }
    use_heating_oil(s, p, m.month, r)?;
    if m.month % 3 == 0 && is_positive(s.market.house_value) {
        total = charge_house(s, total, r, show)?;
    }
    if m.month % 4 == 0 && is_positive(s.players[p].land) {
        total = charge_land(s, p, total, r, show)?;
    }
    s.players[p].money = s.players[p].money.sub(total)?; // orig: 0000:08E9
    Ok(())
}

fn is_positive(x: Real48) -> bool {
    x.cmp(Real48::ZERO) == Ordering::Greater
}

fn hundred() -> Real48 {
    Real48::from_regs(0x87, 0, 0x4800) // 100.0
}

fn percent(n: u16) -> Result<Real48, Real48Error> {
    Real48::from_i32(i32::from(n)).div(hundred())
}

/// Rules 5 and 6: the income tax, then the mafia's share of income, both from the profit.
fn charge_income(
    rates: &Rates,
    mafia_percent: u8,
    profit: Real48,
    total: Real48,
    show: &mut dyn FnMut(Bill) -> Result<(), Real48Error>,
) -> Result<Real48, Real48Error> {
    let tax = profit.mul(rates.income_tax)?.div(hundred())?; // orig: 0000:0363
    show(Bill::IncomeTax(tax))?; // orig: 0000:03CB
    let mut total = total.add(tax)?; // orig: 0000:03D3
    if mafia_percent > 0 {
        let share = Real48::from_i32(i32::from(mafia_percent))
            .mul(profit)?
            .div(hundred())?; // orig: 0000:0407
        show(Bill::MafiaShare(share))?; // orig: 0000:0478
        total = total.add(share)?; // orig: 0000:0480
    }
    Ok(total)
}

/// Rule 7: this month's usage is burnt (floored at 0.0), then next month's is drawn from the player's BC.
fn use_heating_oil<R: Rolls + ?Sized>(
    s: &mut StartState,
    p: usize,
    month: u16,
    r: &mut R,
) -> Result<(), Real48Error> {
    let player = &mut s.players[p];
    player.oil = player.oil.sub(s.oil_usage)?; // orig: 0000:04A3
    if player.oil.cmp(Real48::ZERO) == Ordering::Less {
        player.oil = Real48::ZERO; // orig: 0000:0518
    }
    let divisor = match month {
        1 | 2 | 11 | 12 => Real48::from_regs(0x82, 0, 0), // 2.0, orig: 0000:0550
        3 | 10 => Real48::from_regs(0x82, 0, 0x4000),     // 3.0, orig: 0000:05D1
        _ => Real48::from_regs(0x83, 0, 0),               // 4.0, orig: 0000:0649
    };
    let x = player.rating.div(divisor)?;
    s.oil_usage = x.add(r.random_real().mul(x)?)?;
    Ok(())
}

/// Rule 8 and fault 1: charged at the current rate, shown at the rate drawn next.
fn charge_house<R: Rolls + ?Sized>(
    s: &mut StartState,
    total: Real48,
    r: &mut R,
    show: &mut dyn FnMut(Bill) -> Result<(), Real48Error>,
) -> Result<Real48, Real48Error> {
    let value = s.market.house_value;
    let total = value.mul(s.rates.house_fee)?.add(total)?; // orig: 0000:06EA
    s.rates.house_fee = percent(r.random(15) + 7)?; // orig: 0000:071D
    show(Bill::House(s.rates.house_fee.mul(value)?))?; // orig: 0000:0748-07A3
    Ok(total)
}

/// Rule 9 and fault 1: charged at the current rate, shown at the rate drawn next.
fn charge_land<R: Rolls + ?Sized>(
    s: &mut StartState,
    p: usize,
    total: Real48,
    r: &mut R,
    show: &mut dyn FnMut(Bill) -> Result<(), Real48Error>,
) -> Result<Real48, Real48Error> {
    let (land, price) = (s.players[p].land, s.market.land_price);
    let total = land.mul(price)?.mul(s.rates.land_fee)?.add(total)?; // orig: 0000:07E8
    s.rates.land_fee = percent(r.random(7) + 1)?; // orig: 0000:083C
    show(Bill::Land(land.mul(s.rates.land_fee)?.mul(price)?))?; // orig: 0000:0865-08E1
    Ok(total)
}

/// What the tax-rate event did when it fired. Either way it ends the chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaxRate {
    /// The new rate equals the old one: no box.
    Unchanged,
    /// `income_tax` holds the new rate.
    New,
}

/// Rule 11 (`events.md` E12): `U < 0.005` and `month_number > 1`, then `new := Round(U * (BC / 6.0) + 1.0)` kept in a byte, so
/// it wraps above 255 (fault 2). Equal to the rate: unchanged; else the rate becomes `new`. `None` when it does not fire.
pub fn tax_rate_event<R: Rolls + ?Sized>(rating: Real48, month_number: u16, rate: &mut Real48, r: &mut R) -> Result<Option<TaxRate>, Real48Error> {
    let odds = Real48::from_regs(0x7179, 0x0A3D, 0x23D7); // 0.005
    if r.random_real().cmp(odds) != Ordering::Less || month_number <= 1 {
        return Ok(None); // orig: 05D0:255B-257A
    }
    let share = rating.div(Real48::from_regs(0x83, 0, 0x4000))?; // 6.0, orig: 05D0:257D-25A0
    let new = r.random_real().mul(share)?.add(Real48::from_regs(0x81, 0, 0))?.round()? as u8; // orig: 05D0:25A8-25C6
    let new = Real48::from_i32(i32::from(new));
    if new.cmp(*rate) == Ordering::Equal {
        return Ok(Some(TaxRate::Unchanged)); // orig: 05D0:25C9-25E8
    }
    *rate = new; // orig: 05D0:25ED-2600
    Ok(Some(TaxRate::New))
}
