//! The car on a trip (`spec/car.md` C3, `spec/bank.md` rule 3): the car-trouble draw and `CarBreakdown` (0000:1B21). Car `k`
//! (1..11) is row `k - 1` of the market's lists.
use crate::market::{Market, MarketError, ROWS};
use crate::real48::Real48;
use crate::rolls::Rolls;
use crate::start::Player;
use core::cmp::Ordering;

fn row(car: u8) -> Result<usize, MarketError> {
    usize::from(car).checked_sub(1).filter(|&k| k < ROWS).ok_or(MarketError::ItemOutOfRange)
}

/// `car_broken[k]` (C2): the model is broken.
pub fn is_broken(car: u8, market: &Market) -> Result<bool, MarketError> {
    Ok(market.car_broken[row(car)?] != 0)
}

/// Bank rule 3: the trip goes wrong when `RandomReal < 0.01 / (k*k + 1)` (always drawn, first) or the model is broken.
pub fn car_trouble<R: Rolls + ?Sized>(car: u8, market: &Market, r: &mut R) -> Result<bool, MarketError> {
    let k = i16::from(car);
    let odds = Real48::from_regs(0x717A, 0x0A3D, 0x23D7).div(Real48::from_i32(i32::from(k.wrapping_mul(k).wrapping_add(1))))?; // 0.01, orig: 0000:2263-2297
    if r.random_real().cmp(odds) == Ordering::Less {
        return Ok(true); // orig: 0000:229F-22AC
    }
    is_broken(car, market) // orig: 0000:22AE-22C2
}

/// C3 step 2, when the model is not broken yet: `car_value / (RandomReal * 16.0 + 4.0)` becomes the value and the model's price,
/// the model is broken, and the player has no car. A broken model changes nothing and makes no draw (step 3). Returns whether it
/// broke now.
pub fn car_breakdown<R: Rolls + ?Sized>(player: &mut Player, market: &mut Market, r: &mut R) -> Result<bool, MarketError> {
    let k = row(player.car)?;
    if market.car_broken[k] != 0 {
        return Ok(false); // orig: 0000:1B8C-1B93
    }
    let divisor = r.random_real().mul(Real48::from_regs(0x85, 0, 0))?.add(Real48::from_regs(0x83, 0, 0))?; // 16.0, 4.0, orig: 0000:1B96-1BAE
    market.car_value = market.car_value.div(divisor)?; // orig: 0000:1BB6-1BD0
    market.car_price[k] = market.car_value; // orig: 0000:1BD4-1C04
    market.car_broken[k] = 1; // orig: 0000:1C17
    player.car = 0; // orig: 0000:1C23
    Ok(true)
}

/// C5: `player_money += car_value; car_value := 0; player_car := 0`, with no check; `car_broken` is not touched.
pub fn sell_car(player: &mut Player, market: &mut Market) -> Result<(), crate::real48::Real48Error> {
    player.money = player.money.add(market.car_value)?; // orig: 0000:4846-488F
    market.car_value = Real48::ZERO; // orig: 0000:4893
    player.car = 0; // orig: 0000:48AC
    Ok(())
}
