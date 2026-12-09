use crate::market::Market;
use crate::real48::{Real48, Real48Error};
use crate::rolls::{range1, Rolls};
use crate::start::Player;
use alloc::vec::Vec;
use core::cmp::Ordering;

pub const LENT_SLOTS: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaleLine {
    Car { car: u8, value: Real48 },
    House { rooms: u8, value: Real48 },
    Oil { barrels: Real48, unit: Real48, proceeds: Real48 },
    Land { acres: Real48, unit: Real48, proceeds: Real48 },
    Lent { percent: Real48, amount: Real48 },
}

impl SaleLine {
    pub fn waits(&self) -> bool {
        !matches!(self, SaleLine::Lent { .. })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sale {
    pub ratio: Real48,
    pub lines: Vec<SaleLine>,
    pub avoided: bool,
}

fn positive(x: Real48) -> bool {
    x.cmp(Real48::ZERO) == Ordering::Greater
}

fn abs(x: Real48) -> Real48 {
    let mut b = x.to_bytes();
    b[5] &= 0x7F;
    Real48::from_bytes(b)
}

fn sell_bulk(money: &mut Real48, held: &mut Real48, price: Real48, ratio: Real48) -> Result<(Real48, Real48, Real48), Real48Error> {
    let unit = price.div(ratio)?;
    let mut proceeds = held.mul(unit)?;
    let mut n = *held;
    if abs(*money).cmp(proceeds) == Ordering::Less {
        n = abs(*money).div(unit)?.add(Real48::from_i32(1))?;
        proceeds = n.mul(unit)?;
    }
    *held = held.sub(n)?;
    if held.cmp(Real48::ZERO) == Ordering::Less {
        *held = Real48::ZERO;
    }
    *money = money.add(proceeds)?;
    Ok((n, unit, proceeds))
}

fn sell_whole(money: &mut Real48, value: &mut Real48, ratio: Real48) -> Result<Real48, Real48Error> {
    let price = Real48::from_i32(value.div(ratio)?.round()?);
    *money = money.add(price)?;
    *value = Real48::ZERO;
    Ok(price)
}

pub fn sale_ratio<R: Rolls + ?Sized>(r: &mut R) -> Real48 {
    Real48::from_i32(i32::from(r.random(2)) + 2)
}

pub fn sell_assets<R: Rolls + ?Sized>(
    player: &mut Player,
    market: &mut Market,
    lent_total: &mut Real48,
    lent_balance: &mut [Real48; LENT_SLOTS],
    ratio: Real48,
    r: &mut R,
) -> Result<Sale, Real48Error> {
    let mut sale = Sale { ratio, lines: Vec::new(), avoided: true };
    let money = &mut player.money;

    let value = sell_whole(money, &mut market.car_value, ratio)?;
    sale.lines.push(SaleLine::Car { car: player.car, value });
    player.car = 0;
    if positive(*money) {
        return Ok(sale);
    }
    let value = sell_whole(money, &mut market.house_value, ratio)?;
    sale.lines.push(SaleLine::House { rooms: player.house_rooms, value });
    player.house_rooms = 0;
    if positive(*money) {
        return Ok(sale);
    }
    let (barrels, unit, proceeds) = sell_bulk(money, &mut player.oil, market.oil_price, ratio)?;
    sale.lines.push(SaleLine::Oil { barrels, unit, proceeds });
    if positive(*money) {
        return Ok(sale);
    }
    let (acres, unit, proceeds) = sell_bulk(money, &mut player.land, market.land_price, ratio)?;
    sale.lines.push(SaleLine::Land { acres, unit, proceeds });
    if positive(*money) {
        return Ok(sale);
    }
    let percent = Real48::from_i32(i32::from(r.random(30)) + 30);
    let hundred = Real48::from_regs(0x0087, 0x0000, 0x4800);
    *lent_total = lent_total.mul(percent)?.div(hundred)?;
    if positive(*lent_total) {
        sale.lines.push(SaleLine::Lent { percent, amount: *lent_total });
        *money = money.add(*lent_total)?;
        *lent_total = Real48::ZERO;
        *lent_balance = [Real48::ZERO; LENT_SLOTS];
    }
    sale.avoided = positive(*money);
    Ok(sale)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoneyCheck {
    Bankrupt,
    Tip(u16),
    Nothing,
}

pub fn check_money<R: Rolls + ?Sized>(money: Real48, r: &mut R) -> MoneyCheck {
    if money.cmp(Real48::ZERO) == Ordering::Less {
        return MoneyCheck::Bankrupt;
    }
    let thousand = Real48::from_regs(0x008A, 0x0000, 0x7A00);
    if money.cmp(thousand) != Ordering::Less {
        return MoneyCheck::Nothing;
    }
    let tenth = Real48::from_regs(0xCD7D, 0xCCCC, 0x4CCC);
    if r.random_real().cmp(tenth) != Ordering::Less {
        return MoneyCheck::Nothing;
    }
    MoneyCheck::Tip(range1(r, 3))
}
