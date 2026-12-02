//! A player's credit and money lent (`spec/bank.md` State): the month end's interest, rate offers and `borrow_count` (rules 13
//! to 15), the term ends the tick pays (rules 17, 18), and the visit's borrowing and lending (rules 5 to 12). Slot `m` (the
//! month the term ends, 1..12) is at index `m - 1`.
use crate::calendar::Date;
use crate::rolls::{range1, Rolls};
use crate::start::Rates;
use crate::real48::{Real48, Real48Error};
use core::cmp::Ordering;

/// Months of the credit and money-lent slots.
pub const SLOTS: usize = 12;

/// One player's slots and totals; the original keeps them as `[1..12, 1..5]` arrays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Accounts {
    /// `credit_balance` DS:41AA
    pub credit_balance: [Real48; SLOTS],
    /// `credit_rate` DS:4312, percent per month
    pub credit_rate: [u8; SLOTS],
    /// `credit_due_day` DS:4402, 0 = none
    pub credit_due_day: [u16; SLOTS],
    /// `lent_balance` DS:4042
    pub lent_balance: [Real48; SLOTS],
    /// `lent_rate` DS:434E, percent per month
    pub lent_rate: [u8; SLOTS],
    /// `lent_due_day` DS:438A, 0 = none
    pub lent_due_day: [u16; SLOTS],
    /// `credit_total` DS:401E, owed by the player
    pub credit_total: Real48,
    /// `lent_total` DS:4000, owed to the player
    pub lent_total: Real48,
}

impl Default for Accounts {
    /// Rule 16: every slot starts empty and both totals at 0.0 (0AB6:0F27-1012, 0AB6:10C5, 0AB6:10E6).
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

/// Rule 17: when the credit slot of this month ends today, its balance is taken from money and from `credit_total`, and the
/// balance and the day are cleared (the rate byte stays). Returns true when that leaves money below 0.0, which is a bankruptcy.
pub fn pay_credit_due(a: &mut Accounts, money: &mut Real48, date: &Date) -> Result<bool, Real48Error> {
    let m = slot(date);
    if a.credit_due_day[m] != date.day_of_month {
        return Ok(false); // orig: 0000:1380-139F
    }
    let balance = a.credit_balance[m];
    *money = money.sub(balance)?; // orig: 0000:13A2-140C
    a.credit_total = a.credit_total.sub(balance)?; // orig: 0000:1410-147A
    a.credit_balance[m] = Real48::ZERO; // orig: 0000:147E-14A5
    a.credit_due_day[m] = 0; // orig: 0000:14AB-14C2
    Ok(money.cmp(Real48::ZERO) == Ordering::Less) // orig: 0000:14C6-14EC
}

/// Rule 18: when the money-lent slot of this month ends today, its balance is added to money and taken from `lent_total`, and the
/// balance and the day are cleared. No bankruptcy test.
pub fn collect_lent_due(a: &mut Accounts, money: &mut Real48, date: &Date) -> Result<(), Real48Error> {
    let m = slot(date);
    if a.lent_due_day[m] != date.day_of_month {
        return Ok(()); // orig: 0000:14F6-1515
    }
    let balance = a.lent_balance[m];
    *money = money.add(balance)?; // orig: 0000:1518-1582
    a.lent_total = a.lent_total.sub(balance)?; // orig: 0000:1586-15F0
    a.lent_balance[m] = Real48::ZERO; // orig: 0000:15F4-161B
    a.lent_due_day[m] = 0; // orig: 0000:1621-1638
    Ok(())
}

fn hundred() -> Real48 {
    Real48::from_regs(0x87, 0, 0x4800) // 100.0
}

/// Rule 13, at the month end for the player who is now current: both totals are cleared, then every slot with a balance above 0.0
/// gets a month of interest, `(LongToReal(rate) * balance) / 100.0 + balance`, and is added to its total; credit first, then lent.
pub fn add_interest(a: &mut Accounts) -> Result<(), Real48Error> {
    a.credit_total = Real48::ZERO; // orig: 0000:0B4C-0B67
    a.lent_total = Real48::ZERO; // orig: 0000:0B6D-0B88
    for m in 0..SLOTS {
        if is_positive(a.credit_balance[m]) {
            a.credit_balance[m] = with_interest(a.credit_balance[m], a.credit_rate[m])?; // orig: 0000:0BD2-0C94
            a.credit_total = a.credit_total.add(a.credit_balance[m])?; // orig: 0000:0C98-0D04
        }
        if is_positive(a.lent_balance[m]) {
            a.lent_balance[m] = with_interest(a.lent_balance[m], a.lent_rate[m])?; // orig: 0000:0D41-0E03
            a.lent_total = a.lent_total.add(a.lent_balance[m])?; // orig: 0000:0E07-0E73
        }
    }
    Ok(())
}

fn is_positive(x: Real48) -> bool {
    x.cmp(Real48::ZERO) == Ordering::Greater
}

fn with_interest(balance: Real48, rate: u8) -> Result<Real48, Real48Error> {
    Real48::from_i32(i32::from(rate)).mul(balance)?.div(hundred())?.add(balance)
}

/// Rule 14: the new rate offers from `A = oil_price_bc[p]` of the player who is now current and the new `month`: money lent
/// first, then credit, each `Round(R1 * (A / (month + 2)) + (R2 * (A / 8.0) + A / 10.0)) + 3` with its own two `RandomReal`; then a
/// lent rate above 40 becomes `RandomRange1(9) + 30`. Five draws at most.
pub fn new_rate_offers<R: Rolls + ?Sized>(rates: &mut Rates, a: Real48, month: u16, r: &mut R) -> Result<(), Real48Error> {
    rates.lent_percent = rate_offer(a, month, r)?; // orig: 0000:0E81-0F44
    rates.credit_percent = rate_offer(a, month, r)?; // orig: 0000:0F47-100A
    if rates.lent_percent > 40 {
        rates.lent_percent = range1(r, 9) + 30; // orig: 0000:100D-1021
    }
    Ok(())
}

fn rate_offer<R: Rolls + ?Sized>(a: Real48, month: u16, r: &mut R) -> Result<u16, Real48Error> {
    let (r1, r2) = (r.random_real(), r.random_real()); // orig: 0000:0EB7, 0000:0EF1 (0000:0F7D, 0000:0FB7 for credit)
    Ok(offer_sum(a, month, r1, r2)?.round()?.wrapping_add(3) as u16) // the low word, orig: 0000:0F39-0F44
}

/// Rule 14's sum before `Round`, in the listing's grouping (0000:0E81-0F34).
pub fn offer_sum(a: Real48, month: u16, r1: Real48, r2: Real48) -> Result<Real48, Real48Error> {
    let by_month = r1.mul(a.div(Real48::from_i32(i32::from(month.wrapping_add(2))))?)?;
    let by_eighth = r2.mul(a.div(Real48::from_regs(0x84, 0, 0))?)?; // 8.0
    let tenth = a.div(Real48::from_regs(0x84, 0, 0x2000))?; // 10.0
    by_month.add(by_eighth.add(tenth)?)
}

/// Rule 15: `borrow_count` is halved by signed division when above 0, which for a Byte is `div 2`.
pub fn halve_borrow_count(borrow_count: u8) -> u8 {
    borrow_count / 2 // orig: 0000:0953-0965
}

/// Rule 5: the bank refuses credit when the player's land is below his BC and his money is above 50000.0 (fault F-2).
pub fn refuses_credit(rating: Real48, land: Real48, money: Real48) -> bool {
    let fifty_thousand = Real48::from_regs(0x90, 0, 0x4350);
    land.cmp(rating) == Ordering::Less && money.cmp(fifty_thousand) == Ordering::Greater // orig: 0000:2354-2383
}

/// Rule 6: a credit is granted when `money * 2.0 > amount`.
pub fn may_borrow(money: Real48, amount: Real48) -> Result<bool, Real48Error> {
    Ok(money.mul(Real48::from_regs(0x82, 0, 0))?.cmp(amount) == Ordering::Greater) // 2.0, orig: 0000:23EC-2424
}

/// Rule 11: money is lent only when `money > amount`.
pub fn may_lend(money: Real48, amount: Real48) -> bool {
    money.cmp(amount) == Ordering::Greater // orig: 0000:267C-26A8
}

/// Rule 8, `AskLoanTerm` (0000:1D4B): the month in which a term of `months` (1..11) ends.
pub fn term_end_month(month: u16, months: u16) -> u16 {
    let t = month.wrapping_add(months); // orig: 0000:1D95-1DA2
    if t > 12 {
        t - 12 // orig: 0000:1DA9-1DBD
    } else {
        t
    }
}

/// A credit or money lent for the slot of `term_end` (1..12), taken on `day_of_month`.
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

    /// Rule 9: an empty slot gets the day before today, or the 28th for a February term taken after the 28th; a day already
    /// set is kept (F-3).
    fn due_day(&self, existing: u16) -> u16 {
        match existing {
            0 if self.day_of_month > 28 && self.term_end == 2 => 28, // orig: 0000:2514-2536
            0 => self.day_of_month.wrapping_sub(1),                 // orig: 0000:253E-2559
            day => day,
        }
    }
}

/// Rule 7: the amount goes to money and to `credit_total`, before the term is asked (`AskLoanTerm` is called at 0000:24F5).
pub fn pay_out_credit(a: &mut Accounts, money: &mut Real48, amount: Real48) -> Result<(), Real48Error> {
    *money = money.add(amount)?; // orig: 0000:245A-24A3
    a.credit_total = a.credit_total.add(amount)?; // orig: 0000:24A7-24F0
    Ok(())
}

/// Rule 9, after the term: the amount goes into the slot, whose rate becomes `Lo(credit_percent)` for the whole slot (F-1, F-3).
pub fn fill_credit_slot(a: &mut Accounts, loan: Loan, credit_percent: u16) -> Result<(), Real48Error> {
    let m = loan.slot();
    a.credit_due_day[m] = loan.due_day(a.credit_due_day[m]); // orig: 0000:24F8-2559
    a.credit_balance[m] = a.credit_balance[m].add(loan.amount)?; // orig: 0000:255D-25BE
    a.credit_rate[m] = credit_percent as u8; // orig: 0000:25C2-25D9
    Ok(())
}

/// Rule 10, after every credit: `credit_percent + (credit_percent div 2) * borrow_count + Random(borrow_count * credit_percent)`,
/// all 16-bit; `Random(0)` is still drawn. Then `borrow_count` goes up by 1.
pub fn raise_credit_rate<R: Rolls + ?Sized>(credit_percent: &mut u16, borrow_count: &mut u8, r: &mut R) {
    let (c, n) = (*credit_percent, u16::from(*borrow_count));
    // LongToReal then RealRound (0000:25EE-25F3) give the drawn Word back unchanged.
    let drawn = r.random(n.wrapping_mul(c)); // orig: 0000:25DD-25E7
    *credit_percent = (c / 2).wrapping_mul(n).wrapping_add(c).wrapping_add(drawn); // orig: 0000:25FA-2619
    *borrow_count = borrow_count.wrapping_add(1); // orig: 0000:261C
}

/// Rule 12: into the slot first, then the amount leaves money and goes to `lent_total`; the slot's rate becomes `Lo(lent_percent)`.
pub fn lend(a: &mut Accounts, money: &mut Real48, loan: Loan, lent_percent: u16) -> Result<(), Real48Error> {
    let m = loan.slot();
    a.lent_due_day[m] = loan.due_day(a.lent_due_day[m]); // orig: 0000:26C9-272A
    a.lent_balance[m] = a.lent_balance[m].add(loan.amount)?; // orig: 0000:272E-278F
    *money = money.sub(loan.amount)?; // orig: 0000:2793-27DC
    a.lent_total = a.lent_total.add(loan.amount)?; // orig: 0000:27E0-2829
    a.lent_rate[m] = lent_percent as u8; // orig: 0000:282D-2844
    Ok(())
}
