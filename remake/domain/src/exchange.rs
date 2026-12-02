//! The exchange's rules of `spec/exchange.md` (`ExchangeBuy` 0000:33A2, `BrokerRefusal` 0DB6:15E3, the property screen
//! 0000:4399): the broker's wealth test, the line of the refusal of service and the random closing (rules 3, 4, 21), buying land
//! and oil with the panic (rules 6 to 13), selling them with the sale panic (rules 17 to 19), and the trade totals each purchase and sale writes: the amount added to `bought` or `sold`, the cost subtracted from
//! or the proceeds added to `result` (§ State, read by the secretary's report, `turn-calendar.md` rule 28). No text: a closing
//! reason is its number.
use crate::market::Market;
use crate::real48::{Real48, Real48Error};
use crate::rolls::{range1, Rolls};
use crate::start::{Player, PriceHistory, MAX_PLAYERS};
use core::cmp::Ordering;

/// The exchange's own cells: the closed flag and the closing reason, shared by every player, and each player's trade totals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Exchange {
    /// `exchange_closed_this_month` DS:469B: no trading until the month end clears it (`turn-calendar.md` rule 15)
    pub closed: bool,
    /// The number (1..10) of the reason in `msg_text` DS:47EA, 0 for its empty text at the start of a game (F-2)
    pub closing_reason: u8,
    /// Each player's trade totals; player `p` is at index `p - 1`
    pub totals: [TradeTotals; MAX_PLAYERS],
}

/// One player's trade totals (§ State): zero in the image (DS:03F8..DS:04AB), written only by the purchases and sales (rules 9,
/// 13, 19) and never reset (`turn-calendar.md` rule 28.5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TradeTotals {
    /// `land_bought` DS:03F8, `oil_bought` DS:0416 (element 1)
    pub land_bought: Real48,
    pub oil_bought: Real48,
    /// `land_sold` DS:0434, `oil_sold` DS:0452
    pub land_sold: Real48,
    pub oil_sold: Real48,
    /// `land_result` DS:0470, `oil_result` DS:048E: minus the cost of each purchase, plus the proceeds of each sale
    pub land_result: Real48,
    pub oil_result: Real48,
}

/// Rule 3: `t := Round(bc / 38.0 - 1.0)`; the broker refuses when `car < t` (signed Longint) and `bc / 38.0 - 1.0 < 8.0`.
pub fn broker_refuses(rating: Real48, car: u8) -> Result<bool, Real48Error> {
    let x = rating.div(Real48::from_regs(0x86, 0, 0x1800))?.sub(Real48::from_regs(0x81, 0, 0))?; // 38.0, 1.0, orig: 0000:3619-3648
    let t = x.round()?; // orig: 0000:364D
    Ok(i32::from(car) < t && x.cmp(Real48::from_regs(0x84, 0, 0)) == Ordering::Less) // 8.0, orig: 0000:3665-36AF
}

/// Rule 21: the line of the refusal, `Random(5) + 1` (0DB6:15F2).
pub fn refusal_line<R: Rolls + ?Sized>(r: &mut R) -> u8 {
    range1(r, 5) as u8
}

/// Rule 4: `RandomReal < 0.08` (always drawn, first) or a set flag closes the exchange; then the reason's number is
/// `Random(10) + 1`. `None` when it stays open.
pub fn random_closing<R: Rolls + ?Sized>(closed: bool, r: &mut R) -> Option<u8> {
    let draw = r.random_real(); // orig: 0000:36B9
    if draw.cmp(Real48::from_regs(0x717D, 0x0A3D, 0x23D7)) != Ordering::Less && !closed {
        return None; // 0.08, orig: 0000:36BE-36D3
    }
    Some(range1(r, 10) as u8) // orig: 0000:36E5-36E8
}

/// What the exchange trades: land in acres, oil in barrels. The panic is one rule; each commodity brings its constants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Commodity {
    Land,
    Oil,
}

fn two() -> Real48 {
    Real48::from_regs(0x82, 0, 0) // 2.0
}

impl Commodity {
    /// Rules 6 and 10: the upper bound of `ReadRealInRange(1.0, max)`.
    pub fn max_amount(self) -> Real48 {
        match self {
            Commodity::Land => Real48::from_regs(0xF4DA, 0x8F27, 0x4ECB), // 9.99999999999859E26, orig: 0000:381B-3821
            Commodity::Oil => Real48::from_regs(0xF9DE, 0x3978, 0x013F),  // 1.0000000000007597E28, orig: 0000:3CAA-3CB0
        }
    }

    /// `land_price` DS:44CE or `oil_price_bc[0]` DS:44D4.
    pub fn price(self, m: &mut Market) -> &mut Real48 {
        match self {
            Commodity::Land => &mut m.land_price,
            Commodity::Oil => &mut m.oil_price,
        }
    }

    /// `land_price_history` DS:45A2 or `oil_price_history` DS:455A.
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

    /// The `sold` and `result` totals of this commodity.
    fn sold_and_result(self, t: &mut TradeTotals) -> (&mut Real48, &mut Real48) {
        match self {
            Commodity::Land => (&mut t.land_sold, &mut t.land_result),
            Commodity::Oil => (&mut t.oil_sold, &mut t.oil_result),
        }
    }

    /// The `bought` and `result` totals of this commodity.
    fn bought_and_result(self, t: &mut TradeTotals) -> (&mut Real48, &mut Real48) {
        match self {
            Commodity::Land => (&mut t.land_bought, &mut t.land_result),
            Commodity::Oil => (&mut t.oil_bought, &mut t.oil_result),
        }
    }
}

/// Rules 6 and 10, and 8 and 12 after a panic: `cost := price * amount`; the money buys it unless `money < cost`.
pub fn affordable(money: Real48, price: Real48, amount: Real48) -> Result<bool, Real48Error> {
    Ok(money.cmp(price.mul(amount)?) != Ordering::Less) // orig: 0000:384E-3885, 0000:3A7F-3AB6
}

/// Rules 7 and 11: `T := R * (money / price / 2.0) + (money / price) / 2.0`, `RandomReal` drawn always; the order panics when
/// `amount > T` and then, drawn only then, land `Random(10000) + 2000 < amount` or oil `RandomReal * 500000.0 + 100000.0 <
/// amount`.
pub fn panics<R: Rolls + ?Sized>(c: Commodity, money: Real48, price: Real48, amount: Real48, r: &mut R) -> Result<bool, Real48Error> {
    let half = money.div(price)?.div(two())?; // orig: 0000:38B7-38C3, 0000:3D46-3D52
    let t = r.random_real().mul(half)?.add(half)?; // orig: 0000:38CB-3916, 0000:3D5A-3DA5
    if amount.cmp(t) != Ordering::Greater {
        return Ok(false); // orig: 0000:393D-3944, 0000:3DCC-3DD3
    }
    let cap = match c {
        Commodity::Land => Real48::from_i32(i32::from(r.random(10000)) + 2000), // orig: 0000:3947-3955
        Commodity::Oil => oil_cap(r)?, // orig: 0000:3DD6-3DF0
    };
    Ok(cap.cmp(amount) == Ordering::Less) // orig: 0000:3966-396B, 0000:3E01-3E06
}

/// The oil cap of a purchase (rule 11) and of a sale (rule 19): `RandomReal * 500000.0 + 100000.0`.
fn oil_cap<R: Rolls + ?Sized>(r: &mut R) -> Result<Real48, Real48Error> {
    r.random_real()
        .mul(Real48::from_regs(0x93, 0, 0x7424))? // 500000.0, orig: 0000:3DD6-3DE3, 0000:4DE8-4DF5
        .add(Real48::from_regs(0x91, 0, 0x4350)) // 100000.0, orig: 0000:3DE8-3DF0, 0000:4DFA-4E02
}

/// Rules 8 and 12: the panic factor, land `RandomReal * 2.1 + 2.0` (2.1 stored as 2.099999999998545), oil `RandomReal * 3.0 +
/// 2.0`.
pub fn panic_factor<R: Rolls + ?Sized>(c: Commodity, r: &mut R) -> Result<Real48, Real48Error> {
    let k = match c {
        Commodity::Land => Real48::from_regs(0x6682, 0x6666, 0x0666), // orig: 0000:3987-3990
        Commodity::Oil => Real48::from_regs(0x82, 0, 0x4000),         // 3.0, orig: 0000:3E22-3E2A
    };
    r.random_real().mul(k)?.add(two()) // orig: 0000:3982-399C, 0000:3E1D-3E36
}

/// Rules 8 and 12: the price after the panic, `price * f`.
pub fn panic_price(price: Real48, f: Real48) -> Result<Real48, Real48Error> {
    price.mul(f) // orig: 0000:39E5, 0000:3E7F
}

/// Rules 8 and 12: a refused order halves the panic price, so it ends at `old * f / 2` (F-1).
pub fn calmed_price(price: Real48) -> Result<Real48, Real48Error> {
    price.div(two()) // orig: 0000:3AF9, 0000:3F93
}

/// Rules 9 and 13: `money := money - amount * price`; the holding and the `bought` total grow by `amount`; the `result` total
/// falls by the cost. Land's result subtracts the `cost` of rule 6 or 8 and oil's a fresh `amount * price`; both are
/// `amount * price` at the price paid.
pub fn buy(c: Commodity, player: &mut Player, totals: &mut TradeTotals, amount: Real48, price: Real48) -> Result<(), Real48Error> {
    let cost = amount.mul(price)?;
    player.money = player.money.sub(cost)?; // orig: 0000:3B2F-3B8E, 0000:3FC9-4028
    let holding = c.holding(player);
    *holding = holding.add(amount)?; // orig: 0000:3B92-3BDB, 0000:402C-4075
    let (bought, result) = c.bought_and_result(totals);
    *bought = bought.add(amount)?; // orig: 0000:3BDF-3C28, 0000:4079-40C2
    *result = result.sub(cost)?; // orig: 0000:3C2C-3C72, 0000:40C6-4125
    Ok(())
}

/// Rules 17 and 19: the player holds the amount unless `holding < amount` (strict, 0000:492D, 0000:4D41).
pub fn holds(c: Commodity, player: &mut Player, amount: Real48) -> Result<bool, Real48Error> {
    Ok(c.holding(player).cmp(amount) != Ordering::Less) // orig: 0000:4901-492D, 0000:4D15-4D41
}

/// Rules 18 and 19: `L := (holding / 2.0) * R + holding / 2.0`, `RandomReal` drawn always; the sale panics when `amount > L` and
/// then, drawn only then, land `RandomReal * 8100.0 + 2000.0 < amount` or oil `RandomReal * 500000.0 + 100000.0 < amount`.
pub fn sale_panics<R: Rolls + ?Sized>(c: Commodity, holding: Real48, amount: Real48, r: &mut R) -> Result<bool, Real48Error> {
    let half = holding.div(two())?; // orig: 0000:4966, 0000:4D7A
    let l = half.add(r.random_real().mul(half)?)?; // orig: 0000:496E-49A8, 0000:4D82-4DBC
    if amount.cmp(l) != Ordering::Greater {
        return Ok(false); // orig: 0000:49CA-49D1, 0000:4DDE-4DE5
    }
    let cap = match c {
        Commodity::Land => r
            .random_real()
            .mul(Real48::from_regs(0x8D, 0, 0x7D20))? // 8100.0, orig: 0000:49D4-49E1
            .add(Real48::from_regs(0x8B, 0, 0x7A00))?, // 2000.0, orig: 0000:49E6-49EE
        Commodity::Oil => oil_cap(r)?, // orig: 0000:4DE8-4E02
    };
    Ok(cap.cmp(amount) == Ordering::Less) // orig: 0000:49FF-4A04, 0000:4E13-4E18
}

/// Rules 18 and 19: the sale panic factor, `RandomReal * 3.0 + 2.0` for land and oil.
pub fn sale_factor<R: Rolls + ?Sized>(r: &mut R) -> Result<Real48, Real48Error> {
    r.random_real().mul(Real48::from_regs(0x82, 0, 0x4000))?.add(two()) // 3.0, orig: 0000:4A1B-4A34, 0000:4E2F-4E48
}

/// Rules 18 and 19: the price after the sale panic, `price / f`.
pub fn sale_panic_price(price: Real48, f: Real48) -> Result<Real48, Real48Error> {
    price.div(f) // orig: 0000:4A75, 0000:4E89
}

/// Rules 18 and 19: a refused sale doubles the panic price, so it ends at `2 * old / f` (F-1).
pub fn sale_calmed_price(price: Real48) -> Result<Real48, Real48Error> {
    price.mul(two()) // orig: 0000:4B2F, 0000:4F43
}

/// Rule 19: `money := money + amount * price`; the holding falls by `amount`; the `sold` total grows by `amount`; the `result`
/// total grows by the proceeds. The listing computes `amount * price` twice, with the same bytes.
pub fn sell(c: Commodity, player: &mut Player, totals: &mut TradeTotals, amount: Real48, price: Real48) -> Result<(), Real48Error> {
    let proceeds = amount.mul(price)?;
    player.money = player.money.add(proceeds)?; // orig: 0000:4B65-4BC4, 0000:4F79-4FD8
    let holding = c.holding(player);
    *holding = holding.sub(amount)?; // orig: 0000:4BC8-4C11, 0000:4FDC-5025
    let (sold, result) = c.sold_and_result(totals);
    *sold = sold.add(amount)?; // orig: 0000:4C15-4C5E, 0000:5029-5072
    *result = result.add(proceeds)?; // orig: 0000:4C62-4CC1, 0000:5076-50D5
    Ok(())
}
