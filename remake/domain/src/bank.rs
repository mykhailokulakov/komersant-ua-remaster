use crate::calendar::Date;
use crate::rolls::{range1, Rolls};
use crate::start::Rates;
use crate::real48::{Real48, Real48Error};
use core::cmp::Ordering;

pub const SLOTS: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Accounts {
    pub credit_balance: [Real48; SLOTS],
    pub credit_rate: [u16; SLOTS],
    pub credit_due_day: [u16; SLOTS],
    pub lent_balance: [Real48; SLOTS],
    pub lent_rate: [u8; SLOTS],
    pub lent_due_day: [u16; SLOTS],
    pub credit_total: Real48,
    pub lent_total: Real48,
}

impl Default for Accounts {
    fn default() -> Self {
        Accounts {
            credit_balance: [Real48::ZERO; SLOTS],
            credit_rate: [0; SLOTS],
            credit_due_day: [0; SLOTS],
            lent_balance: [Real48::ZERO; SLOTS],
            lent_rate: [0; SLOTS],
            lent_due_day: [0; SLOTS],
            credit_total: Real48::ZERO,
            lent_total: Real48::ZERO,
        }
    }
}

fn slot(date: &Date) -> usize {
    usize::from(date.month) - 1
}

pub fn pay_credit_due(a: &mut Accounts, money: &mut Real48, date: &Date) -> Result<bool, Real48Error> {
    let m = slot(date);
    if a.credit_due_day[m] != date.day_of_month {
        return Ok(false);
    }
    let balance = a.credit_balance[m];
    *money = money.sub(balance)?;
    a.credit_total = a.credit_total.sub(balance)?;
    a.credit_balance[m] = Real48::ZERO;
    a.credit_due_day[m] = 0;
    Ok(money.cmp(Real48::ZERO) == Ordering::Less)
}

pub fn collect_lent_due(a: &mut Accounts, money: &mut Real48, date: &Date) -> Result<(), Real48Error> {
    let m = slot(date);
    if a.lent_due_day[m] != date.day_of_month {
        return Ok(());
    }
    let balance = a.lent_balance[m];
    *money = money.add(balance)?;
    a.lent_total = a.lent_total.sub(balance)?;
    a.lent_balance[m] = Real48::ZERO;
    a.lent_due_day[m] = 0;
    Ok(())
}

fn hundred() -> Real48 {
    Real48::from_regs(0x87, 0, 0x4800)
}

pub fn add_interest(a: &mut Accounts) -> Result<(), Real48Error> {
    a.credit_total = Real48::ZERO;
    a.lent_total = Real48::ZERO;
    for m in 0..SLOTS {
        if is_positive(a.credit_balance[m]) {
            a.credit_balance[m] = with_interest(a.credit_balance[m], a.credit_rate[m])?;
            a.credit_total = a.credit_total.add(a.credit_balance[m])?;
        }
        if is_positive(a.lent_balance[m]) {
            a.lent_balance[m] = with_interest(a.lent_balance[m], u16::from(a.lent_rate[m]))?;
            a.lent_total = a.lent_total.add(a.lent_balance[m])?;
        }
    }
    Ok(())
}

fn is_positive(x: Real48) -> bool {
    x.cmp(Real48::ZERO) == Ordering::Greater
}

fn with_interest(balance: Real48, rate: u16) -> Result<Real48, Real48Error> {
    Real48::from_i32(i32::from(rate)).mul(balance)?.div(hundred())?.add(balance)
}

pub fn new_rate_offers<R: Rolls + ?Sized>(rates: &mut Rates, a: Real48, month: u16, r: &mut R) -> Result<(), Real48Error> {
    rates.lent_percent = rate_offer(a, month, r)?;
    rates.credit_percent = rate_offer(a, month, r)?;
    if rates.lent_percent > 40 {
        rates.lent_percent = range1(r, 9) + 30;
    }
    Ok(())
}

fn rate_offer<R: Rolls + ?Sized>(a: Real48, month: u16, r: &mut R) -> Result<u16, Real48Error> {
    let (r1, r2) = (r.random_real(), r.random_real());
    Ok(offer_sum(a, month, r1, r2)?.round()?.wrapping_add(3) as u16)
}

pub fn offer_sum(a: Real48, month: u16, r1: Real48, r2: Real48) -> Result<Real48, Real48Error> {
    let by_month = r1.mul(a.div(Real48::from_i32(i32::from(month.wrapping_add(2))))?)?;
    let by_eighth = r2.mul(a.div(Real48::from_regs(0x84, 0, 0))?)?;
    let tenth = a.div(Real48::from_regs(0x84, 0, 0x2000))?;
    by_month.add(by_eighth.add(tenth)?)
}

pub fn halve_borrow_count(borrow_count: u8) -> u8 {
    borrow_count / 2
}

pub fn refuses_credit(rating: Real48, land: Real48, money: Real48) -> bool {
    let fifty_thousand = Real48::from_regs(0x90, 0, 0x4350);
    land.cmp(rating) == Ordering::Less && money.cmp(fifty_thousand) == Ordering::Greater
}

pub fn may_borrow(money: Real48, amount: Real48) -> Result<bool, Real48Error> {
    Ok(money.mul(Real48::from_regs(0x82, 0, 0))?.cmp(amount) == Ordering::Greater)
}

pub fn may_lend(money: Real48, amount: Real48) -> bool {
    money.cmp(amount) == Ordering::Greater
}

pub fn term_end_month(month: u16, months: u16) -> u16 {
    let t = month.wrapping_add(months);
    if t > 12 {
        t - 12
    } else {
        t
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loan {
    pub amount: Real48,
    pub term_end: u16,
    pub day_of_month: u16,
}

impl Loan {
    fn slot(&self) -> usize {
        usize::from(self.term_end) - 1
    }

    fn due_day(&self, existing: u16) -> u16 {
        match existing {
            0 if self.day_of_month > 28 && self.term_end == 2 => 28,
            0 => self.day_of_month.wrapping_sub(1),
            day => day,
        }
    }
}

pub fn pay_out_credit(a: &mut Accounts, money: &mut Real48, amount: Real48) -> Result<(), Real48Error> {
    *money = money.add(amount)?;
    a.credit_total = a.credit_total.add(amount)?;
    Ok(())
}

pub fn fill_credit_slot(a: &mut Accounts, loan: Loan, credit_percent: u16) -> Result<(), Real48Error> {
    let m = loan.slot();
    a.credit_due_day[m] = loan.due_day(a.credit_due_day[m]);
    a.credit_balance[m] = a.credit_balance[m].add(loan.amount)?;
    a.credit_rate[m] = credit_percent;
    Ok(())
}

pub fn raise_credit_rate<R: Rolls + ?Sized>(credit_percent: &mut u16, borrow_count: &mut u8, r: &mut R) {
    let (c, n) = (*credit_percent, u16::from(*borrow_count));
    let drawn = r.random(n.wrapping_mul(c));
    *credit_percent = (c / 2).wrapping_mul(n).wrapping_add(c).wrapping_add(drawn);
    *borrow_count = borrow_count.wrapping_add(1);
}

pub fn lend(a: &mut Accounts, money: &mut Real48, loan: Loan, lent_percent: u16) -> Result<(), Real48Error> {
    let m = loan.slot();
    a.lent_due_day[m] = loan.due_day(a.lent_due_day[m]);
    a.lent_balance[m] = a.lent_balance[m].add(loan.amount)?;
    *money = money.sub(loan.amount)?;
    a.lent_total = a.lent_total.add(loan.amount)?;
    a.lent_rate[m] = lent_percent as u8;
    Ok(())
}
