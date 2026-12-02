//! The restaurant visit's money rules (`spec/restaurant.md` R3, R5, R6): the gift, the stranger's offer and purchase, the
//! play-time shift and the bill. The visit's order, boxes and music are the use case's (`app::restaurant`).
use crate::events::amount_event;
use crate::real48::{Real48, Real48Error};
use crate::rolls::{range1, Rolls};
use core::cmp::Ordering;

fn one() -> Real48 {
    Real48::from_regs(0x81, 0, 0)
}

/// R3, the friends' gift: `AmountEvent(BC * year_number * 500.0, -4.0, +1.0)`. One draw. Returns the gift.
pub fn gift<R: Rolls + ?Sized>(bc: Real48, year_number: u8, money: &mut Real48, r: &mut R) -> Result<Real48, Real48Error> {
    let a = Real48::from_i32(i32::from(year_number)).mul(bc)?.mul(Real48::from_regs(0x89, 0, 0x7A00))?; // 500.0, orig: 05D0:0314-034E
    amount_event(a, Real48::from_regs(0x83, 0, 0x8000), one(), money, r) // -4.0, orig: 05D0:0353-036C
}

/// The stranger's offer (R5.2 to R5.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer {
    /// `stolen_oil_flag[p]`
    pub stolen: bool,
    /// `oil_offer_price`, per barrel
    pub price: Real48,
    /// `oil_offer_barrels[p]`
    pub barrels: Real48,
}

/// R5.2 to R5.4: stolen when `U < BC * 0.005`; the price is `oil_price / (Random(3) + 2)`; the barrels are
/// `BC * 2000.0 * U + BC * 1000.0`, cut to `(money * U / 3.0 + money / 50.0) / price` when they cost more than `money` (a second
/// `U` only then), and a zero count becomes 1.0. Three or four draws.
pub fn offer<R: Rolls + ?Sized>(bc: Real48, oil_price: Real48, money: Real48, r: &mut R) -> Result<Offer, Real48Error> {
    let chance = bc.mul(Real48::from_regs(0x7179, 0x0A3D, 0x23D7))?; // 0.005
    let stolen = r.random_real().cmp(chance) == Ordering::Less; // orig: 05D0:0502-0550
    let price = oil_price.div(Real48::from_i32(i32::from(r.random(3)) + 2))?; // orig: 05D0:0550-0580
    let thousand = Real48::from_regs(0x8A, 0, 0x7A00);
    let mut barrels = bc.mul(Real48::from_regs(0x8B, 0, 0x7A00))?.mul(r.random_real())?.add(bc.mul(thousand)?)?; // 2000.0, orig: 05D0:0584-060C
    if barrels.mul(price)?.cmp(money) == Ordering::Greater {
        // orig: 05D0:0610-06FC
        let part = money.mul(r.random_real())?.div(Real48::from_regs(0x82, 0, 0x4000))?; // 3.0
        barrels = part.add(money.div(Real48::from_regs(0x86, 0, 0x4800))?)?.div(price)?; // 50.0
    }
    if barrels.cmp(Real48::ZERO) == Ordering::Equal {
        barrels = one(); // orig: 05D0:0704-0747
    }
    Ok(Offer { stolen, price, barrels })
}

/// R5.6, the purchase: a stolen lot first sets `timer := Roll(10) + 6`; then `oil += barrels` and `money -= barrels * price`,
/// with no cash check. Returns `oil_deal_cost`.
pub fn buy<R: Rolls + ?Sized>(o: &Offer, timer: &mut u16, oil: &mut Real48, money: &mut Real48, r: &mut R) -> Result<Real48, Real48Error> {
    if o.stolen {
        *timer = range1(r, 10) + 6; // orig: 05D0:086F-0887
    }
    *oil = oil.add(o.barrels)?; // orig: 05D0:088B-08E9
    let cost = o.barrels.mul(o.price)?; // orig: 05D0:08ED-0920
    *money = money.sub(cost)?; // orig: 05D0:0924-096D
    Ok(cost)
}

/// R5.7: the play-time shift, `(sum div 4) * 34` seconds, `sum` the four music rolls.
pub fn shift(sum: u8) -> i32 {
    i32::from(sum / 4) * 34 // orig: 05D0:09DA-09F6
}

/// R6, the bill: `half = BC / 2.0`, `amount = half² * 10.0 * U + half²`; a festive bill (a party or a jubilee) is
/// `AmountEvent(amount * 10.0, money / 1000.0, -1.0)`, any other is `money -= amount`. Returns the amount charged.
pub fn bill<R: Rolls + ?Sized>(bc: Real48, festive: bool, money: &mut Real48, r: &mut R) -> Result<Real48, Real48Error> {
    let half2 = bc.div(Real48::from_regs(0x82, 0, 0))?.sqr()?; // orig: 05D0:09FA-0A21
    let ten = Real48::from_regs(0x84, 0, 0x2000);
    let amount = half2.mul(ten)?.mul(r.random_real())?.add(half2)?; // orig: 05D0:0A26-0A7D
    if festive {
        let b = money.div(Real48::from_regs(0x8A, 0, 0x7A00))?; // 1000.0
        return amount_event(amount.mul(ten)?, b, Real48::from_regs(0x81, 0, 0x8000), money, r); // -1.0, orig: 05D0:0A93-0AD9
    }
    *money = money.sub(amount)?; // orig: 05D0:0AEA-0B33
    Ok(amount)
}
