//! The purchases of `spec/market.md` rules 5 to 7 (`MarketBuyCarOrHouse` 0000:298C) and the price updates of rules 11-19:
//! `UpdateCarHouseMarket` (`0DB6:0FD1`) and `UpdateMarketPrices` (`0DB6:12F1`).
use crate::real48::{Real48, Real48Error};
use crate::rolls::Rolls;
use crate::start::Player;
use core::cmp::Ordering;

/// Rows of the price lists (`market.md` State). Row `k` is at index `k - 1`.
pub const ROWS: usize = 11;

/// The market cells the two updates touch. All are single cells shared by every player (`market.md` F-3).
#[derive(Clone, Copy, Debug)]
pub struct Market {
    /// DS:4693
    pub catalogue_size: u8,
    /// DS:45EA
    pub car_price: [Real48; ROWS],
    /// DS:462C
    pub house_price: [Real48; ROWS],
    /// DS:3FF4
    pub car_broken: [u8; ROWS],
    /// DS:44C2
    pub car_value: Real48,
    /// DS:44C8
    pub house_value: Real48,
    /// DS:44CE
    pub land_price: Real48,
    /// `oil_price_bc[0]`, DS:44D4
    pub oil_price: Real48,
    /// `car_insured` DS:4697: the answer to the last car offer, one byte for all players (`events.md` F4)
    pub car_insured: bool,
    /// `house_insured` DS:4698: the answer to the last house offer, one byte for all players (`events.md` F4)
    pub house_insured: bool,
}

/// What the updates can report: a Real48 runtime error of the original, or an item number above the 11 rows. The original writes
/// past its array for the second (`DS:4878[p]` and `DS:487E[p]` are 0..11 in play, 0 meaning none, so it is unreachable; R18
/// does not apply).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarketError {
    Real48(Real48Error),
    ItemOutOfRange,
}

impl From<Real48Error> for MarketError {
    fn from(e: Real48Error) -> Self {
        MarketError::Real48(e)
    }
}

impl Default for Market {
    fn default() -> Self {
        let z = Real48::ZERO;
        Market { catalogue_size: 0, car_price: [z; ROWS], house_price: [z; ROWS], car_broken: [0; ROWS], car_value: z, house_value: z, land_price: z, oil_price: z, car_insured: false, house_insured: false }
    }
}

/// How a purchase ended (rules 5 to 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purchase {
    /// Bought; the insurance offer follows (rule 8, 0000:2F1C).
    Bought,
    /// Rule 5: «Механик» / «Эта машина сломана!».
    Broken,
    /// `NotEnoughMoney` (0000:0021).
    NotEnoughMoney,
}

/// Item `k` (1..11) of a price list is index `k - 1`.
fn item(k: u8) -> Result<usize, MarketError> {
    usize::from(k).checked_sub(1).filter(|&i| i < ROWS).ok_or(MarketError::ItemOutOfRange)
}

/// Rules 5 and 6: car `k` for `player`, the current player. A broken model is refused first (0000:2C7A); then `trade_in` with
/// `car_value` and `car_price[k]` (0000:2CA5-2DC9), storing `player_car[p] := k` (0000:2D01) when it succeeds. No draw.
pub fn buy_car(m: &mut Market, player: &mut Player, k: u8) -> Result<Purchase, MarketError> {
    let i = item(k)?;
    if m.car_broken[i] != 0 {
        return Ok(Purchase::Broken); // orig: 0000:2C7A-2C93
    }
    if !trade_in(&mut player.money, &mut m.car_value, m.car_price[i])? {
        return Ok(Purchase::NotEnoughMoney); // orig: 0000:2DCF
    }
    player.car = k; // orig: 0000:2D01
    Ok(Purchase::Bought)
}

/// Rule 7: a house of `k` rooms. `house_rooms` is stored before the money test, so a refusal leaves it at `k` (F-1); there is
/// no broken test. Then `trade_in` with `house_value` and `house_price[k]` (0000:2DFC-2F10). No draw.
pub fn buy_house(m: &mut Market, player: &mut Player, k: u8) -> Result<Purchase, MarketError> {
    let i = item(k)?;
    player.house_rooms = k; // orig: 0000:2DE9
    if !trade_in(&mut player.money, &mut m.house_value, m.house_price[i])? {
        return Ok(Purchase::NotEnoughMoney); // orig: 0000:2F16
    }
    Ok(Purchase::Bought)
}

/// Rules 6 and 7's money steps: the price must be below `cash + value` (`RealAdd`, then `RealCmp` and a strict `jb`; car
/// 0000:2CBD/2CE6/2CEB, house 0000:2E14/2E42/2E47); then the old item is taken back at its stored `value` and the new one paid,
/// two Real48 steps in this order (car 0000:2D2C, 0000:2DA7; house 0000:2E73, 0000:2EEE). Returns whether it was bought.
fn trade_in(cash: &mut Real48, value: &mut Real48, price: Real48) -> Result<bool, MarketError> {
    if price.cmp(cash.add(*value)?) != Ordering::Less {
        return Ok(false);
    }
    *cash = cash.add(*value)?;
    *value = price;
    *cash = cash.sub(*value)?;
    Ok(true)
}

/// The offer of rule 8 for the value `V` just bought: `premium := RandomReal * (V / 4.0) + V / 10.0`, `V / 4.0` taken before
/// the draw (car 0000:2F34-2F79, house 0000:3022-3067), and the percent byte, the low byte of `RealRound` of
/// [`insurance_percent`] (0000:2FBB-2FC0, 0000:30A9-30AE). One draw.
pub fn insurance_offer<R: Rolls + ?Sized>(value: Real48, r: &mut R) -> Result<(Real48, u8), Real48Error> {
    let quarter = value.div(c(0x83, 0) /* 4.0 */)?;
    let premium = r.random_real().mul(quarter)?.add(value.div(c(0x84, 0x2000) /* 10.0 */)?)?;
    Ok((premium, insurance_percent(premium, value)?.round()? as u8))
}

/// Rule 8's percent before its `Round`: `100.0 * premium / V + 70.0`, multiplied, then divided (0000:2F87-2FB6, 0000:3075-30A4).
pub fn insurance_percent(premium: Real48, value: Real48) -> Result<Real48, Real48Error> {
    c(0x87, 0x4800) /* 100.0 */.mul(premium)?.div(value)?.add(c(0x87, 0x0C00) /* 70.0 */)
}

/// Rule 10: the premium of the offer just shown is charged when either flag is set, whichever kind was bought (F-2,
/// 0000:310D-3161).
pub fn charge_premium(m: &Market, cash: &mut Real48, premium: Real48) -> Result<(), Real48Error> {
    if m.house_insured || m.car_insured {
        *cash = cash.sub(premium)?;
    }
    Ok(())
}

fn c(ax: u16, dx: u16) -> Real48 {
    Real48::from_regs(ax, 0, dx)
}

/// `UpdateCarHouseMarket` (`0DB6:0FD1`) for the player whose rating `oil_price_bc[p]` is `rating`. Draws `4N + max(0, N - 7)`
/// times (`N` = the size after its raises), in the order of `market.md` rule 13. `System.RealAdd` `1462:0992`, `RealSub` `0998`,
/// `RealMul` `09A4`, `RealDiv` `09AA`, `LongToReal` `09B8`, `RealRound` `09C4`.
pub fn update_car_house_market<R: Rolls + ?Sized>(
    m: &mut Market,
    rating: Real48,
    player_car: u8,
    house_rooms: u8,
    r: &mut R,
) -> Result<(), MarketError> {
    if usize::from(player_car) > ROWS || usize::from(house_rooms) > ROWS {
        return Err(MarketError::ItemOutOfRange);
    }
    let (one, k3000, k800) = (c(0x81, 0) /* 1.0 */, c(0x8C, 0x3B80) /* 3000.0 */, c(0x8A, 0x4800) /* 800.0 */);
    // 0DB6:0FEE-0DB6:1012: a Byte; 0DB6:1015 cap; 0DB6:102C and 0DB6:104B raises
    let mut size = (rating.div(c(0x85, 0x2000) /* 20.0 */)?.round()?.wrapping_add(6)) as u8;
    if size > 11 {
        size = 11;
    }
    size = size.max(player_car).max(house_rooms);
    m.catalogue_size = size;
    for k in 1..=size {
        let kr = Real48::from_i32(i32::from(k));
        let t = if k < 8 { one } else { r.random_real().add(one)? }; // 0DB6:1090
        let ra = r.random_real(); // 0DB6:10BF
        let rb = r.random_real(); // 0DB6:1113
        let rc = r.random_real(); // 0DB6:11A0
        let rd = r.random_real(); // 0DB6:11DA
        let km1 = kr.sub(one)?;
        let car = c(0x8D, 0x5AC0) /* 7000.0 */
            .mul(kr)?
            .add(rb.mul(km1.mul(k3000)?)?)?
            .add(ra.mul(k3000)?.mul(kr)?.div(c(0x82, 0) /* 2.0 */)?)?
            .mul(t)?;
        let house = c(0x8A, 0x7A00) /* 1000.0 */
            .mul(kr)?
            .add(rd.mul(km1.mul(k800)?)?)?
            .add(rc.mul(k800)?)?
            .mul(rating)?
            .div(c(0x82, 0x4000) /* 3.0 */)?
            .mul(t)?;
        let i = usize::from(k) - 1;
        m.car_price[i] = Real48::from_i32(car.round()?);
        m.house_price[i] = Real48::from_i32(house.round()?);
        m.car_broken[i] = 0; // 0DB6:1265
    }
    if player_car != 0 {
        m.car_value = m.car_price[usize::from(player_car) - 1]; // 0DB6:1275-0DB6:12AD
    }
    if house_rooms != 0 {
        m.house_value = m.house_price[usize::from(house_rooms) - 1]; // 0DB6:12B1-0DB6:12E9
    }
    Ok(())
}

/// `UpdateMarketPrices` (`0DB6:12F1`): the land and oil walk, `market.md` rules 16-18. `month * 20` and `month * 2` are 16-bit
/// products. `RealCmp` `1462:09B4`.
pub fn update_market_prices<R: Rolls + ?Sized>(m: &mut Market, month: u16, r: &mut R) -> Result<(), MarketError> {
    let int = |v: u16| Real48::from_i32(i32::from(v));
    let a = r.random(month.wrapping_mul(20)); // 0DB6:1304
    let b = r.random(200); // 0DB6:1317
    m.land_price = int(b).add(m.land_price)?.sub(int(a))?;
    if m.land_price.cmp(c(0x88, 0x1600) /* 150.0 */) == Ordering::Less || m.land_price.cmp(c(0x8A, 0x4800) /* 800.0 */) == Ordering::Greater {
        m.land_price = int(r.random(200) + 200); // 0DB6:137F
    }
    let cc = r.random(month.wrapping_mul(2)); // 0DB6:139F
    let d = r.random(20); // 0DB6:13B2
    m.oil_price = m.oil_price.sub(int(d))?.add(int(cc))?;
    if m.oil_price.cmp(c(0x84, 0x7000) /* 15.0 */) == Ordering::Less || m.oil_price.cmp(c(0x86, 0x7000) /* 60.0 */) == Ordering::Greater {
        m.oil_price = int(r.random(20) + 20); // 0DB6:141F
    }
    Ok(())
}
