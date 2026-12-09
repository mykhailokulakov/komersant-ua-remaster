use crate::events::amount_event;
use crate::real48::{Real48, Real48Error};
use crate::rolls::{range1, Rolls};
use core::cmp::Ordering;

fn one() -> Real48 {
    Real48::from_regs(0x81, 0, 0)
}

pub fn gift<R: Rolls + ?Sized>(bc: Real48, year_number: u8, money: &mut Real48, r: &mut R) -> Result<Real48, Real48Error> {
    let a = Real48::from_i32(i32::from(year_number)).mul(bc)?.mul(Real48::from_regs(0x89, 0, 0x7A00))?;
    amount_event(a, Real48::from_regs(0x83, 0, 0x8000), one(), money, r)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer {
    pub stolen: bool,
    pub price: Real48,
    pub barrels: Real48,
}

pub fn offer<R: Rolls + ?Sized>(bc: Real48, oil_price: Real48, money: Real48, r: &mut R) -> Result<Offer, Real48Error> {
    let chance = bc.mul(Real48::from_regs(0x7179, 0x0A3D, 0x23D7))?;
    let stolen = r.random_real().cmp(chance) == Ordering::Less;
    let price = oil_price.div(Real48::from_i32(i32::from(r.random(3)) + 2))?;
    let thousand = Real48::from_regs(0x8A, 0, 0x7A00);
    let mut barrels = bc.mul(Real48::from_regs(0x8B, 0, 0x7A00))?.mul(r.random_real())?.add(bc.mul(thousand)?)?;
    if barrels.mul(price)?.cmp(money) == Ordering::Greater {
        let part = money.mul(r.random_real())?.div(Real48::from_regs(0x82, 0, 0x4000))?;
        barrels = part.add(money.div(Real48::from_regs(0x86, 0, 0x4800))?)?.div(price)?;
    }
    if barrels.cmp(Real48::ZERO) == Ordering::Equal {
        barrels = one();
    }
    Ok(Offer { stolen, price, barrels })
}

pub fn buy<R: Rolls + ?Sized>(o: &Offer, timer: &mut u16, oil: &mut Real48, money: &mut Real48, r: &mut R) -> Result<Real48, Real48Error> {
    if o.stolen {
        *timer = range1(r, 10) + 6;
    }
    *oil = oil.add(o.barrels)?;
    let cost = o.barrels.mul(o.price)?;
    *money = money.sub(cost)?;
    Ok(cost)
}

pub fn shift(sum: u8) -> i32 {
    i32::from(sum / 4) * 34
}

pub fn bill<R: Rolls + ?Sized>(bc: Real48, festive: bool, money: &mut Real48, r: &mut R) -> Result<Real48, Real48Error> {
    let half2 = bc.div(Real48::from_regs(0x82, 0, 0))?.sqr()?;
    let ten = Real48::from_regs(0x84, 0, 0x2000);
    let amount = half2.mul(ten)?.mul(r.random_real())?.add(half2)?;
    if festive {
        let b = money.div(Real48::from_regs(0x8A, 0, 0x7A00))?;
        return amount_event(amount.mul(ten)?, b, Real48::from_regs(0x81, 0, 0x8000), money, r);
    }
    *money = money.sub(amount)?;
    Ok(amount)
}
