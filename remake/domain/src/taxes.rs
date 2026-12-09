use crate::real48::{Real48, Real48Error};
use crate::rolls::Rolls;
use crate::start::{Rates, StartState};
use core::cmp::Ordering;

#[derive(Clone, Copy, Debug)]
pub struct MonthEnd {
    pub month_number: u16,
    pub month: u16,
    pub detective_hired: u8,
    pub detective_fee_due: Real48,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bill {
    DetectiveFee(Real48),
    IncomeTax(Real48),
    MafiaShare(Real48),
    House(Real48),
    Land(Real48),
}

pub fn charge_month_end<R: Rolls + ?Sized>(
    s: &mut StartState,
    p: usize,
    money_snapshot: &mut Real48,
    m: MonthEnd,
    r: &mut R,
    show: &mut dyn FnMut(Bill) -> Result<(), Real48Error>,
) -> Result<(), Real48Error> {
    if m.month_number == 0 {
        return Ok(());
    }
    let money = s.players[p].money;
    let profit = money.sub(*money_snapshot)?;
    let mut total = Real48::ZERO;
    if m.detective_hired != 0 && is_positive(m.detective_fee_due) {
        total = m.detective_fee_due;
        show(Bill::DetectiveFee(total))?;
    }
    *money_snapshot = money;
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
    s.players[p].money = s.players[p].money.sub(total)?;
    Ok(())
}

fn is_positive(x: Real48) -> bool {
    x.cmp(Real48::ZERO) == Ordering::Greater
}

fn hundred() -> Real48 {
    Real48::from_regs(0x87, 0, 0x4800)
}

fn percent(n: u16) -> Result<Real48, Real48Error> {
    Real48::from_i32(i32::from(n)).div(hundred())
}

fn charge_income(
    rates: &Rates,
    mafia_percent: u8,
    profit: Real48,
    total: Real48,
    show: &mut dyn FnMut(Bill) -> Result<(), Real48Error>,
) -> Result<Real48, Real48Error> {
    let tax = profit.mul(rates.income_tax)?.div(hundred())?;
    show(Bill::IncomeTax(tax))?;
    let mut total = total.add(tax)?;
    if mafia_percent > 0 {
        let share = Real48::from_i32(i32::from(mafia_percent))
            .mul(profit)?
            .div(hundred())?;
        show(Bill::MafiaShare(share))?;
        total = total.add(share)?;
    }
    Ok(total)
}

fn use_heating_oil<R: Rolls + ?Sized>(
    s: &mut StartState,
    p: usize,
    month: u16,
    r: &mut R,
) -> Result<(), Real48Error> {
    let player = &mut s.players[p];
    player.oil = player.oil.sub(s.oil_usage)?;
    if player.oil.cmp(Real48::ZERO) == Ordering::Less {
        player.oil = Real48::ZERO;
    }
    let divisor = match month {
        1 | 2 | 11 | 12 => Real48::from_regs(0x82, 0, 0),
        3 | 10 => Real48::from_regs(0x82, 0, 0x4000),
        _ => Real48::from_regs(0x83, 0, 0),
    };
    let x = player.rating.div(divisor)?;
    s.oil_usage = x.add(r.random_real().mul(x)?)?;
    Ok(())
}

fn charge_house<R: Rolls + ?Sized>(
    s: &mut StartState,
    total: Real48,
    r: &mut R,
    show: &mut dyn FnMut(Bill) -> Result<(), Real48Error>,
) -> Result<Real48, Real48Error> {
    let value = s.market.house_value;
    let charge = value.mul(s.rates.house_fee)?;
    let total = charge.add(total)?;
    s.rates.house_fee = percent(r.random(15) + 7)?;
    show(Bill::House(charge))?;
    Ok(total)
}

fn charge_land<R: Rolls + ?Sized>(
    s: &mut StartState,
    p: usize,
    total: Real48,
    r: &mut R,
    show: &mut dyn FnMut(Bill) -> Result<(), Real48Error>,
) -> Result<Real48, Real48Error> {
    let (land, price) = (s.players[p].land, s.market.land_price);
    let charge = land.mul(price)?.mul(s.rates.land_fee)?;
    let total = charge.add(total)?;
    s.rates.land_fee = percent(r.random(7) + 1)?;
    show(Bill::Land(charge))?;
    Ok(total)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaxRate {
    Unchanged,
    New,
}

pub fn tax_rate_event<R: Rolls + ?Sized>(rating: Real48, month_number: u16, rate: &mut Real48, r: &mut R) -> Result<Option<TaxRate>, Real48Error> {
    let odds = Real48::from_regs(0x7179, 0x0A3D, 0x23D7);
    if r.random_real().cmp(odds) != Ordering::Less || month_number <= 1 {
        return Ok(None);
    }
    let share = rating.div(Real48::from_regs(0x83, 0, 0x4000))?;
    let new = r.random_real().mul(share)?.add(Real48::from_regs(0x81, 0, 0))?.round()? as u8;
    let new = Real48::from_i32(i32::from(new));
    if new.cmp(*rate) == Ordering::Equal {
        return Ok(Some(TaxRate::Unchanged));
    }
    *rate = new;
    Ok(Some(TaxRate::New))
}
