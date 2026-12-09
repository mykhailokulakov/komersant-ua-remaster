use crate::market::{Market, MarketError, ROWS};
use crate::real48::Real48;
use crate::rolls::Rolls;
use crate::start::Player;
use core::cmp::Ordering;

fn row(car: u8) -> Result<usize, MarketError> {
    usize::from(car).checked_sub(1).filter(|&k| k < ROWS).ok_or(MarketError::ItemOutOfRange)
}

pub fn is_broken(car: u8, market: &Market) -> Result<bool, MarketError> {
    Ok(market.car_broken[row(car)?] != 0)
}

pub fn car_trouble<R: Rolls + ?Sized>(car: u8, market: &Market, r: &mut R) -> Result<bool, MarketError> {
    let k = i16::from(car);
    let odds = Real48::from_regs(0x717A, 0x0A3D, 0x23D7).div(Real48::from_i32(i32::from(k.wrapping_mul(k).wrapping_add(1))))?;
    if r.random_real().cmp(odds) == Ordering::Less {
        return Ok(true);
    }
    is_broken(car, market)
}

pub fn car_breakdown<R: Rolls + ?Sized>(player: &mut Player, market: &mut Market, r: &mut R) -> Result<bool, MarketError> {
    let k = row(player.car)?;
    if market.car_broken[k] != 0 {
        return Ok(false);
    }
    let divisor = r.random_real().mul(Real48::from_regs(0x85, 0, 0))?.add(Real48::from_regs(0x83, 0, 0))?;
    market.car_value = market.car_value.div(divisor)?;
    market.car_price[k] = market.car_value;
    market.car_broken[k] = 1;
    player.car = 0;
    Ok(true)
}

pub fn sell_car(player: &mut Player, market: &mut Market) -> Result<(), crate::real48::Real48Error> {
    player.money = player.money.add(market.car_value)?;
    market.car_value = Real48::ZERO;
    player.car = 0;
    Ok(())
}
