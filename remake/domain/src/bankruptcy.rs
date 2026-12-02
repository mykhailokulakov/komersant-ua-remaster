//! Bankruptcy (`spec/bankruptcy.md`) and the poor-player tip (`spec/turn-calendar.md` rules 4.9, 13). The sale is computed
//! here in the original's order of draws; the boxes, lines and waits are the use case's.
use crate::market::Market;
use crate::real48::{Real48, Real48Error};
use crate::rolls::{range1, Rolls};
use crate::start::Player;
use alloc::vec::Vec;
use core::cmp::Ordering;

/// Months of the money-lent slots (`lent_balance[1..12, p]`, DS:4042).
pub const LENT_SLOTS: usize = 12;

/// One line of the «Акт на продажу имущества» window, with the values it prints (`bankruptcy.md` rules 4 to 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaleLine {
    /// `car` indexes `car_name` (0: no car, an empty name); `value` is the sale price.
    Car { car: u8, value: Real48 },
    House { rooms: u8, value: Real48 },
    Oil { barrels: Real48, unit: Real48, proceeds: Real48 },
    Land { acres: Real48, unit: Real48, proceeds: Real48 },
    /// `percent` is `Random(30) + 30`; `amount` is what is recovered.
    Lent { percent: Real48, amount: Real48 },
}

impl SaleLine {
    /// Rules 4 to 7 end with `WaitSeconds(2)`; the money-lent line does not.
    pub fn waits(&self) -> bool {
        !matches!(self, SaleLine::Lent { .. })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sale {
    /// `Random(2) + 2`, 2.0 or 3.0
    pub ratio: Real48,
    pub lines: Vec<SaleLine>,
    /// Money went above 0.0 (rule 9); otherwise the player is bankrupt (rule 10).
    pub avoided: bool,
}

/// What the original's money is checked against.
fn positive(x: Real48) -> bool {
    x.cmp(Real48::ZERO) == Ordering::Greater
}

fn abs(x: Real48) -> Real48 {
    let mut b = x.to_bytes();
    b[5] &= 0x7F; // `and dh, 7Fh`
    Real48::from_bytes(b)
}

/// Rules 6 and 7: sells `held` at `price / ratio` each, only as much as the debt needs. Returns the line's three values.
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

/// `Round(value / ratio)` through `LongToReal`, added to the money; the value is then 0 (rules 4, 5).
fn sell_whole(money: &mut Real48, value: &mut Real48, ratio: Real48) -> Result<Real48, Real48Error> {
    let price = Real48::from_i32(value.div(ratio)?.round()?);
    *money = money.add(price)?;
    *value = Real48::ZERO;
    Ok(price)
}

/// Rule 3: the ratio `Random(2) + 2`, which the box «Судебный исполнитель» shows before the sale starts (KOM-257).
pub fn sale_ratio<R: Rolls + ?Sized>(r: &mut R) -> Real48 {
    Real48::from_i32(i32::from(r.random(2)) + 2) // orig: 0DB6:47EE-47FC
}

/// `Bankruptcy` (0DB6:4796) after the ratio's box to the end of the sale (rules 4 to 9, 14). Draws `Random(30)` only when the
/// sale reaches rule 8. `market` holds `car_value`, `house_value`, `land_price` and `oil_price_bc[0]`.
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

    let value = sell_whole(money, &mut market.car_value, ratio)?; // orig: 0DB6:488E-4988
    sale.lines.push(SaleLine::Car { car: player.car, value });
    if positive(*money) {
        return Ok(sale); // orig: 0DB6:498E
    }
    let value = sell_whole(money, &mut market.house_value, ratio)?; // orig: 0DB6:49BD-4AAE
    sale.lines.push(SaleLine::House { rooms: player.house_rooms, value });
    if positive(*money) {
        return Ok(sale); // orig: 0DB6:4AB4
    }
    let (barrels, unit, proceeds) = sell_bulk(money, &mut player.oil, market.oil_price, ratio)?; // orig: 0DB6:4AE3-4CCD
    sale.lines.push(SaleLine::Oil { barrels, unit, proceeds });
    if positive(*money) {
        return Ok(sale); // orig: 0DB6:4D6D
    }
    let (acres, unit, proceeds) = sell_bulk(money, &mut player.land, market.land_price, ratio)?; // orig: 0DB6:4D9C-4F86
    sale.lines.push(SaleLine::Land { acres, unit, proceeds });
    if positive(*money) {
        return Ok(sale); // orig: 0DB6:5024
    }
    let percent = Real48::from_i32(i32::from(r.random(30)) + 30); // orig: 0DB6:5053-5061
    let hundred = Real48::from_regs(0x0087, 0x0000, 0x4800); // 100.0, 0DB6:509D
    *lent_total = lent_total.mul(percent)?.div(hundred)?; // orig: 0DB6:5071-50A5
    if positive(*lent_total) {
        // orig: 0DB6:50DA-5229
        sale.lines.push(SaleLine::Lent { percent, amount: *lent_total });
        *money = money.add(*lent_total)?;
        *lent_total = Real48::ZERO;
        *lent_balance = [Real48::ZERO; LENT_SLOTS];
    }
    sale.avoided = positive(*money); // orig: 0DB6:522B-5257
    Ok(sale)
}

/// Tick step 4.9 (0000:19F5-1A42).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoneyCheck {
    /// Money below 0.0: `Bankruptcy`, and the tick returns.
    Bankrupt,
    /// `PoorPlayerTip` (0000:0111) with the wish `money_wish[k]`, k in 1..=3 (DS:0056 + 44(k-1)).
    Tip(u16),
    Nothing,
}

/// Tick step 4.9 and rule 13: below 0.0 bankruptcy (no draw); below 1000.0 one `RandomReal`, and when it is below 0.1
/// one `RandomRange1(3)`.
pub fn check_money<R: Rolls + ?Sized>(money: Real48, r: &mut R) -> MoneyCheck {
    if money.cmp(Real48::ZERO) == Ordering::Less {
        return MoneyCheck::Bankrupt; // orig: 0000:19F5
    }
    let thousand = Real48::from_regs(0x008A, 0x0000, 0x7A00); // 1000.0, 0000:1A1E
    if money.cmp(thousand) != Ordering::Less {
        return MoneyCheck::Nothing; // orig: 0000:1A26
    }
    let tenth = Real48::from_regs(0xCD7D, 0xCCCC, 0x4CCC); // 0.10000000000002274, 0000:1A32
    if r.random_real().cmp(tenth) != Ordering::Less {
        return MoneyCheck::Nothing; // orig: 0000:1A2D-1A40
    }
    MoneyCheck::Tip(range1(r, 3)) // orig: 0000:0161-0164
}
