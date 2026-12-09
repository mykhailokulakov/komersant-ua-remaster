use crate::market::Market;
use crate::real48::{Real48, Real48Error};
use crate::rolls::{range1, Rolls};
use crate::start::{Player, PriceHistory, MAX_PLAYERS};
use core::cmp::Ordering;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Exchange {
    pub closed: bool,
    pub closing_reason: u8,
    pub totals: [TradeTotals; MAX_PLAYERS],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TradeTotals {
    pub land_bought: Real48,
    pub oil_bought: Real48,
    pub land_sold: Real48,
    pub oil_sold: Real48,
    pub land_result: Real48,
    pub oil_result: Real48,
}

pub fn broker_refuses(rating: Real48, car: u8) -> Result<bool, Real48Error> {
    let x = rating.div(Real48::from_regs(0x86, 0, 0x1800))?.sub(Real48::from_regs(0x81, 0, 0))?;
    let t = x.round()?;
    Ok(car <= LAST_SNUBBED_CAR && i32::from(car) < t && x.cmp(Real48::from_regs(0x84, 0, 0)) == Ordering::Less)
}

const LAST_SNUBBED_CAR: u8 = 4;

pub fn refusal_line<R: Rolls + ?Sized>(r: &mut R) -> u8 {
    range1(r, 5) as u8
}

pub fn random_closing<R: Rolls + ?Sized>(closed: bool, r: &mut R) -> Option<u8> {
    let draw = r.random_real();
    if draw.cmp(Real48::from_regs(0x717D, 0x0A3D, 0x23D7)) != Ordering::Less && !closed {
        return None;
    }
    Some(range1(r, 10) as u8)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Commodity {
    Land,
    Oil,
}

fn two() -> Real48 {
    Real48::from_regs(0x82, 0, 0)
}

impl Commodity {
    pub fn max_amount(self) -> Real48 {
        match self {
            Commodity::Land => Real48::from_regs(0xF4DA, 0x8F27, 0x4ECB),
            Commodity::Oil => Real48::from_regs(0xF9DE, 0x3978, 0x013F),
        }
    }

    pub fn price(self, m: &mut Market) -> &mut Real48 {
        match self {
            Commodity::Land => &mut m.land_price,
            Commodity::Oil => &mut m.oil_price,
        }
    }

    pub fn history(self, h: &mut PriceHistory) -> &mut [Real48; 12] {
        match self {
            Commodity::Land => &mut h.land,
            Commodity::Oil => &mut h.oil,
        }
    }

    fn holding(self, p: &mut Player) -> &mut Real48 {
        match self {
            Commodity::Land => &mut p.land,
            Commodity::Oil => &mut p.oil,
        }
    }

    fn sold_and_result(self, t: &mut TradeTotals) -> (&mut Real48, &mut Real48) {
        match self {
            Commodity::Land => (&mut t.land_sold, &mut t.land_result),
            Commodity::Oil => (&mut t.oil_sold, &mut t.oil_result),
        }
    }

    fn bought_and_result(self, t: &mut TradeTotals) -> (&mut Real48, &mut Real48) {
        match self {
            Commodity::Land => (&mut t.land_bought, &mut t.land_result),
            Commodity::Oil => (&mut t.oil_bought, &mut t.oil_result),
        }
    }
}

pub fn affordable(money: Real48, price: Real48, amount: Real48) -> Result<bool, Real48Error> {
    Ok(money.cmp(price.mul(amount)?) != Ordering::Less)
}

pub fn panics<R: Rolls + ?Sized>(c: Commodity, money: Real48, price: Real48, amount: Real48, r: &mut R) -> Result<bool, Real48Error> {
    let half = money.div(price)?.div(two())?;
    let t = r.random_real().mul(half)?.add(half)?;
    if amount.cmp(t) != Ordering::Greater {
        return Ok(false);
    }
    let cap = match c {
        Commodity::Land => Real48::from_i32(i32::from(r.random(10000)) + 2000),
        Commodity::Oil => oil_cap(r)?,
    };
    Ok(cap.cmp(amount) == Ordering::Less)
}

fn oil_cap<R: Rolls + ?Sized>(r: &mut R) -> Result<Real48, Real48Error> {
    r.random_real()
        .mul(Real48::from_regs(0x93, 0, 0x7424))?
        .add(Real48::from_regs(0x91, 0, 0x4350))
}

pub fn panic_factor<R: Rolls + ?Sized>(c: Commodity, r: &mut R) -> Result<Real48, Real48Error> {
    let k = match c {
        Commodity::Land => Real48::from_regs(0x6682, 0x6666, 0x0666),
        Commodity::Oil => Real48::from_regs(0x82, 0, 0x4000),
    };
    r.random_real().mul(k)?.add(two())
}

pub fn panic_price(price: Real48, f: Real48) -> Result<Real48, Real48Error> {
    price.mul(f)
}

pub fn calmed_price(price: Real48) -> Result<Real48, Real48Error> {
    price.div(two())
}

pub fn buy(c: Commodity, player: &mut Player, totals: &mut TradeTotals, amount: Real48, price: Real48) -> Result<(), Real48Error> {
    let cost = amount.mul(price)?;
    player.money = player.money.sub(cost)?;
    let holding = c.holding(player);
    *holding = holding.add(amount)?;
    let (bought, result) = c.bought_and_result(totals);
    *bought = bought.add(amount)?;
    *result = result.sub(cost)?;
    Ok(())
}

pub fn holds(c: Commodity, player: &mut Player, amount: Real48) -> Result<bool, Real48Error> {
    Ok(c.holding(player).cmp(amount) != Ordering::Less)
}

pub fn sale_panics<R: Rolls + ?Sized>(c: Commodity, holding: Real48, amount: Real48, r: &mut R) -> Result<bool, Real48Error> {
    let half = holding.div(two())?;
    let l = half.add(r.random_real().mul(half)?)?;
    if amount.cmp(l) != Ordering::Greater {
        return Ok(false);
    }
    let cap = match c {
        Commodity::Land => r
            .random_real()
            .mul(Real48::from_regs(0x8D, 0, 0x7D20))?
            .add(Real48::from_regs(0x8B, 0, 0x7A00))?,
        Commodity::Oil => oil_cap(r)?,
    };
    Ok(cap.cmp(amount) == Ordering::Less)
}

pub fn sale_factor<R: Rolls + ?Sized>(r: &mut R) -> Result<Real48, Real48Error> {
    r.random_real().mul(Real48::from_regs(0x82, 0, 0x4000))?.add(two())
}

pub fn sale_panic_price(price: Real48, f: Real48) -> Result<Real48, Real48Error> {
    price.div(f)
}

pub fn sale_calmed_price(price: Real48) -> Result<Real48, Real48Error> {
    price.mul(two())
}

pub fn sell(c: Commodity, player: &mut Player, totals: &mut TradeTotals, amount: Real48, price: Real48) -> Result<(), Real48Error> {
    let proceeds = amount.mul(price)?;
    player.money = player.money.add(proceeds)?;
    let holding = c.holding(player);
    *holding = holding.sub(amount)?;
    let (sold, result) = c.sold_and_result(totals);
    *sold = sold.add(amount)?;
    *result = result.add(proceeds)?;
    Ok(())
}
