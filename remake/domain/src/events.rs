//! The daily events' rules (`spec/events.md`): `AmountEvent` (E1) and the arms of `DailyEvents` (`05D0:19CE`) built so far, E6,
//! E7, E9 to E11, E13 to E24 and E26 to E32 (E12 is `taxes::tax_rate_event`). The chain itself, its order and its boxes are the use case's (`app::daily_events`).
use crate::bank::{Accounts, SLOTS};
use crate::mafia::MafiaState;
use crate::market::Market;
use crate::real48::{Real48, Real48Error};
use crate::rolls::{range1, Rolls};
use crate::start::{Player, MAX_PLAYERS};
use core::cmp::Ordering;

/// The events' own cells (`events.md` § State) that no other capability holds, and the mafia's (`mafia.md` § State, in `mafia`).
/// Player `p` is at index `p - 1`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EventState {
    /// `house_fire_pending` DS:0508 (element 1)
    pub house_fire_pending: [bool; MAX_PLAYERS],
    /// `car_accident` DS:050E (element 1)
    pub car_accident: [bool; MAX_PLAYERS],
    /// `stolen_oil_timer` DS:03D0 (element 1), Word
    pub stolen_oil_timer: [u16; MAX_PLAYERS],
    /// `court_timer` DS:03C6 (element 1), Word
    pub court_timer: [u16; MAX_PLAYERS],
    /// `restaurant_visits` DS:03B8 (element 1), Byte
    pub restaurant_visits: [u8; MAX_PLAYERS],
    /// `stolen_oil_flag` DS:04EA (element 1): the oil bought from the stranger is stolen
    pub stolen_oil_flag: [bool; MAX_PLAYERS],
    /// `court_case_pending` DS:04E4 (element 1)
    pub court_case_pending: [bool; MAX_PLAYERS],
    /// `oil_offer_barrels` DS:03DA (element 1)
    pub oil_offer_barrels: [Real48; MAX_PLAYERS],
    /// `oil_offer_price` DS:03AA, one cell for all players
    pub oil_offer_price: Real48,
    /// `oil_deal_cost` DS:4492, one cell for all players
    pub oil_deal_cost: Real48,
    /// The mafia's and the ransom's cells (`mafia.md` § State)
    pub mafia: MafiaState,
}

/// A house or a car lost by E9 or E10.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loss {
    /// The insurer's box «Мы выплатим N% …» follows the condolences.
    pub insurer_box: bool,
}


/// E1, `AmountEvent(A, B, C)`: a `B` not above 0 becomes `|B| * A`; `amount := U * B + A`, 1.0 when that is 0.0; then
/// `money := money + C * amount`. One draw. Returns the amount.
pub fn amount_event<R: Rolls + ?Sized>(a: Real48, b: Real48, c: Real48, money: &mut Real48, r: &mut R) -> Result<Real48, Real48Error> {
    let b = if b.cmp(Real48::ZERO) == Ordering::Greater { b } else { abs(b).mul(a)? }; // orig: 05D0:0013-0035
    let mut amount = r.random_real().mul(b)?.add(a)?; // orig: 05D0:0043-0064
    if amount.cmp(Real48::ZERO) == Ordering::Equal {
        amount = Real48::from_regs(0x81, 0, 0); // 1.0, orig: 05D0:0080-0093
    }
    *money = money.add(c.mul(amount)?)?; // orig: 05D0:0099-00F6
    Ok(amount)
}

/// `and dh, 7Fh`: the sign bit cleared.
fn abs(x: Real48) -> Real48 {
    let mut b = x.to_bytes();
    b[5] &= 0x7F;
    Real48::from_bytes(b)
}

/// `RandomReal < 0.009 / (n*n + 1)`, `n*n + 1` an Integer `imul`. One draw.
fn rolls_under<R: Rolls + ?Sized>(n: u8, r: &mut R) -> Result<bool, Real48Error> {
    let n = i16::from(n);
    let odds = Real48::from_regs(0x7F7A, 0xBC6A, 0x1374).div(Real48::from_i32(i32::from(n.wrapping_mul(n).wrapping_add(1))))?; // 0.009
    Ok(r.random_real().cmp(odds) == Ordering::Less)
}

/// E6, the fire roll: when it fires, `house_fire_pending := rooms > 0`. Falls through.
pub fn fire_roll<R: Rolls + ?Sized>(rooms: u8, pending: &mut bool, r: &mut R) -> Result<(), Real48Error> {
    if rolls_under(rooms, r)? {
        *pending = rooms > 0; // orig: 05D0:1A92-1AFA
    }
    Ok(())
}

/// E7, one countdown: down by 1 while above 1. Falls through.
pub fn count_down(timer: &mut u16) {
    if *timer > 1 {
        *timer -= 1; // orig: 05D0:1AFE-1B34
    }
}

/// `money + (percent * value) / 100`.
fn pay_out(money: Real48, percent: u8, value: Real48) -> Result<Real48, Real48Error> {
    money.add(Real48::from_i32(i32::from(percent)).mul(value)?.div(Real48::from_regs(0x87, 0, 0x4800))?) // 100.0
}

/// E9, the house fire, for player index `i`: nothing when no fire is pending; else the pending fire is cleared, the payout is
/// made when `house_insured`, and the house is gone. The caller clears `house_insured` after the boxes (05D0:21ED, KOM-257).
/// Ends the chain when it returns a loss.
pub fn house_fire(s: &mut EventState, i: usize, player: &mut Player, market: &mut Market, percent: u8) -> Result<Option<Loss>, Real48Error> {
    if !s.house_fire_pending[i] {
        return Ok(None); // orig: 05D0:20D6-20E4
    }
    s.house_fire_pending[i] = false; // orig: 05D0:20EE
    let insured = market.house_insured;
    if insured {
        player.money = pay_out(player.money, percent, market.house_value)?; // orig: 05D0:2114-2181
    }
    market.house_value = Real48::ZERO; // orig: 05D0:2185-2191
    player.house_rooms = 0; // orig: 05D0:219E
    Ok(Some(Loss { insurer_box: insured }))
}

/// E10, the car accident, for player index `i`: the roll sets `car_accident := car > 0`; a set flag is cleared, pays by
/// `car_insured`, the car is gone, and the insurer's box goes by `house_insured` (F5), which the caller clears after the boxes
/// (05D0:2378, KOM-257). `car_insured` stays.
pub fn car_accident<R: Rolls + ?Sized>(
    s: &mut EventState,
    i: usize,
    player: &mut Player,
    market: &mut Market,
    percent: u8,
    r: &mut R,
) -> Result<Option<Loss>, Real48Error> {
    if rolls_under(player.car, r)? {
        s.car_accident[i] = player.car > 0; // orig: 05D0:21F5-225D
    }
    if !s.car_accident[i] {
        return Ok(None); // orig: 05D0:2261-226F
    }
    s.car_accident[i] = false; // orig: 05D0:2279
    if market.car_insured {
        player.money = pay_out(player.money, percent, market.car_value)?; // orig: 05D0:2298-230C
    }
    market.car_value = Real48::ZERO; // orig: 05D0:2310-231C
    player.car = 0; // orig: 05D0:2329
    let insurer_box = market.house_insured; // orig: 05D0:2340
    Ok(Some(Loss { insurer_box }))
}

/// How E11's estate settles: an inheritance or the creditors' bill, with the amount `AmountEvent` drew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estate {
    Legacy(Real48),
    Debts(Real48),
}

/// `-x` as the compiler emits it (`or al, al; je; xor dh, 80h`): the sign bit flips only when the exponent byte is not 0.
pub fn neg(x: Real48) -> Real48 {
    let mut b = x.to_bytes();
    if b[0] != 0 {
        b[5] ^= 0x80;
    }
    Real48::from_bytes(b)
}

/// `RandomReal < odds`. One draw.
pub(crate) fn under<R: Rolls + ?Sized>(odds: Real48, r: &mut R) -> bool {
    r.random_real().cmp(odds) == Ordering::Less
}

/// E11, first part: `U < 0.003`, then a discarded `Roll(12)` and the relative `Roll(6)`. Returns the relative, 1..=6.
pub fn relative_dies<R: Rolls + ?Sized>(r: &mut R) -> Option<u16> {
    if !under(Real48::from_regs(0x5478, 0xA5E3, 0x449B), r) {
        return None; // orig: 05D0:2380-2395
    }
    range1(r, 12); // orig: 05D0:2398-23A0, stored in the scratch byte DS:468C and not read
    Some(range1(r, 6)) // orig: 05D0:23B8-23BB
}

/// E11, second part, after the relative's box: `8.0 / BC` (a BC of 0 halts with DivZero before the draw), then `U < 8.0 / BC`
/// gives the inheritance `AmountEvent(1000, -100, +1)`, else the debts `AmountEvent(lent/10000 + money/1000, (-BC)/4, -1)`.
pub fn estate<R: Rolls + ?Sized>(player: &mut Player, lent_total: Real48, r: &mut R) -> Result<Estate, Real48Error> {
    let odds = Real48::from_regs(0x84, 0, 0).div(player.rating)?; // 8.0, orig: 05D0:23DC-2404
    if under(odds, r) {
        let (a, b) = (Real48::from_regs(0x8A, 0, 0x7A00), Real48::from_regs(0x87, 0, 0xC800)); // 1000.0, -100.0
        return Ok(Estate::Legacy(amount_event(a, b, Real48::from_regs(0x81, 0, 0), &mut player.money, r)?)); // orig: 05D0:241B-243C
    }
    let lent = lent_total.div(Real48::from_regs(0x8E, 0, 0x1C40))?; // 10000.0, orig: 05D0:247E-24A1
    let a = player.money.div(Real48::from_regs(0x8A, 0, 0x7A00))?.add(lent)?; // 1000.0, orig: 05D0:24A9-24D4
    let b = neg(player.rating).div(Real48::from_regs(0x83, 0, 0))?; // 4.0, orig: 05D0:24DC-2505
    Ok(Estate::Debts(amount_event(a, b, Real48::from_regs(0x81, 0, 0x8000), &mut player.money, r)?)) // -1.0, orig: 05D0:250D-2519
}

/// E13, the bank failure: false, and no draw, unless `lent_total > 0`; then `U < BC * 0.00005`. Nothing changes: the refund is
/// `failed_bank_refund`'s, after the first box (05D0:26E6). Ends the chain when it is true.
pub fn bank_failure<R: Rolls + ?Sized>(a: &Accounts, rating: Real48, r: &mut R) -> Result<bool, Real48Error> {
    if a.lent_total.cmp(Real48::ZERO) != Ordering::Greater {
        return Ok(false); // orig: 05D0:266B-2693
    }
    Ok(under(rating.mul(Real48::from_regs(0xE272, 0x1758, 0x51B7))?, r)) // 0.00005, orig: 05D0:2696-26D1
}

/// E13 after «Обанкротился банк Ivanov & Co.»: with `d = lent_total`, U1 then U2, `lent_total := (U2 * (d/3) + U1 * (d/5)) +
/// d/10`, which is returned; `repay_failed_bank` pays it after the second box.
pub fn failed_bank_refund<R: Rolls + ?Sized>(a: &mut Accounts, r: &mut R) -> Result<Real48, Real48Error> {
    let d = a.lent_total;
    let tenth = d.div(Real48::from_regs(0x84, 0, 0x2000))?; // 10.0, orig: 05D0:26E6-2709
    let fifth = d.div(Real48::from_regs(0x83, 0, 0x2000))?; // 5.0, orig: 05D0:2711-2734
    let u1 = r.random_real().mul(fifth)?; // orig: 05D0:273C-2744
    let third = d.div(Real48::from_regs(0x82, 0, 0x4000))?; // 3.0, orig: 05D0:274C-276F
    let u2 = r.random_real().mul(third)?; // orig: 05D0:2777-277F
    a.lent_total = u2.add(u1)?.add(tenth)?; // orig: 05D0:2787-27B1
    Ok(a.lent_total)
}

/// E13 after «Мы сможем вернуть лишь …» (KOM-257): `lent_total` is paid into money, then it and the 12 month slots of
/// `lent_balance` are zeroed.
pub fn repay_failed_bank(a: &mut Accounts, money: &mut Real48) -> Result<(), Real48Error> {
    *money = money.add(a.lent_total)?; // orig: 05D0:2800-285E
    a.lent_total = Real48::ZERO; // orig: 05D0:2862-287D
    a.lent_balance = [Real48::ZERO; SLOTS]; // orig: 05D0:2883-28C2
    Ok(())
}

/// `U < BC * 0.00004`, the chance of E14, E15 and E29. One draw.
fn seized<R: Rolls + ?Sized>(rating: Real48, r: &mut R) -> Result<bool, Real48Error> {
    Ok(under(rating.mul(Real48::from_regs(0x1B72, 0xAC47, 0x27C5))?, r))
}

/// E14, the car confiscated: `U < BC * 0.00004`; then, after the box, `confiscate_car`. Falls through.
pub fn car_confiscated<R: Rolls + ?Sized>(rating: Real48, r: &mut R) -> Result<bool, Real48Error> {
    seized(rating, r) // orig: 05D0:28C7-2900
}

/// E14 after «ОМОН» (KOM-257): the car and `car_value` are 0, whether there was a car or not.
pub fn confiscate_car(player: &mut Player, market: &mut Market) {
    player.car = 0; // orig: 05D0:291B
    market.car_value = Real48::ZERO; // orig: 05D0:2920-292C
}

/// E15, the house requisitioned: `U < BC * 0.00004`; then, after the box, `requisition_house`. Falls through.
pub fn house_requisitioned<R: Rolls + ?Sized>(rating: Real48, r: &mut R) -> Result<bool, Real48Error> {
    seized(rating, r) // orig: 05D0:2932-296B
}

/// E15 after «Горсовет» (KOM-257): the rooms and `house_value` are 0, whether there was a house or not.
pub fn requisition_house(player: &mut Player, market: &mut Market) {
    player.house_rooms = 0; // orig: 05D0:2986
    market.house_value = Real48::ZERO; // orig: 05D0:298B-2997
}

/// E16, the chance: `U < BC * 0.00001`, then the newspaper `Roll(10)`. Returns the newspaper, 1..=10.
pub fn banknote_decree<R: Rolls + ?Sized>(rating: Real48, r: &mut R) -> Result<Option<u16>, Real48Error> {
    if !under(rating.mul(Real48::from_regs(0x1B70, 0xAC47, 0x27C5))?, r) {
        return Ok(None); // 0.00001, orig: 05D0:299D-29D8
    }
    Ok(Some(range1(r, 10))) // orig: 05D0:29DB-29E3
}

/// What E16's exchange took from the money and gave back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exchange {
    pub lost: Real48,
    pub back: Real48,
}

/// E16, after the decree's box: `lost := (money * (Random(30) + 10)) / 100` is taken, then `back := lost / (U * 3.0 + 1.2)` is
/// given back.
/// The caller takes `lost` from the money after the «У Вас было …» box and adds `back` after «Мы можем обменять лишь …»
/// (05D0:2A85-2AD0, 05D0:2B4F-2B98, KOM-257).
pub fn banknote_exchange<R: Rolls + ?Sized>(money: Real48, r: &mut R) -> Result<Exchange, Real48Error> {
    let share = Real48::from_i32(i32::from(r.random(30)) + 10); // orig: 05D0:29F8-2A06
    let lost = money.mul(share)?.div(Real48::from_regs(0x87, 0, 0x4800))?; // 100.0, orig: 05D0:2A0E-2A39
    let rate = r.random_real().mul(Real48::from_regs(0x82, 0, 0x4000))?.add(Real48::from_regs(0x9A81, 0x9999, 0x1999))?; // 3.0, 1.2, orig: 05D0:2AD2-2AED
    let back = lost.div(rate)?; // orig: 05D0:2AF5-2B03
    Ok(Exchange { lost, back })
}

/// E16's advert: `U < 0.2`. One draw.
pub fn advert<R: Rolls + ?Sized>(r: &mut R) -> bool {
    under(Real48::from_regs(0xCD7E, 0xCCCC, 0x4CCC), r) // 0.2, orig: 05D0:2BF9-2C0C
}

/// What E17's boxes show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OilShock {
    /// `Random(4) + 1.12`
    pub factor: Real48,
    pub fell: bool,
    /// `oil_news`, 1..=5
    pub news: u16,
    /// `city`, 1..=10, drawn only for news 4
    pub city: Option<u16>,
}

/// E17, the oil price shock: `U < 0.006` (drawn first), then `oil > 1000.0`; `factor := Random(4) + 1.12`; `fell := U < 0.3`;
/// the price becomes `Round(price / factor)` or `Round(price * factor)`; the news `Roll(5)`, and for news 4 the city `Roll(10)`;
/// the caller writes `history.oil[month] := price` after the second box (05D0:2DFC-2E1B, KOM-257). Ends the chain when it returns
/// a shock.
pub fn oil_shock<R: Rolls + ?Sized>(oil: Real48, market: &mut Market, r: &mut R) -> Result<Option<OilShock>, Real48Error> {
    if !under(Real48::from_regs(0x5479, 0xA5E3, 0x449B), r) || oil.cmp(Real48::from_regs(0x8A, 0, 0x7A00)) != Ordering::Greater {
        return Ok(None); // 0.006, 1000.0, orig: 05D0:2C23-2C65
    }
    let factor = Real48::from_i32(i32::from(r.random(4))).add(Real48::from_regs(0xC381, 0x28F5, 0x0F5C))?; // 1.12, orig: 05D0:2C68-2C81
    let fell = under(Real48::from_regs(0x9A7F, 0x9999, 0x1999), r); // 0.3, orig: 05D0:2CB3-2CCE
    let moved = if fell { market.oil_price.div(factor)? } else { market.oil_price.mul(factor)? }; // orig: 05D0:2CD8-2D22
    market.oil_price = Real48::from_i32(moved.round()?); // orig: 05D0:2CF4-2D38
    let news = range1(r, 5); // orig: 05D0:2D3C-2D44
    let city = if news == 4 { Some(range1(r, 10)) } else { None }; // orig: 05D0:2D47-2D73
    Ok(Some(OilShock { factor, fell, news, city }))
}

/// E22, the shop bill: `U < BC * 0.0001`, then `shop := Roll(8)` and `AmountEvent(money / 4000, -(shop / 2.0), -1)`. Returns the
/// shop, 1..=8, and the amount.
pub fn shop_bill<R: Rolls + ?Sized>(player: &mut Player, r: &mut R) -> Result<Option<(u16, Real48)>, Real48Error> {
    if !under(player.rating.mul(Real48::from_regs(0xE273, 0x1758, 0x51B7))?, r) {
        return Ok(None); // 0.0001, orig: 05D0:3175-31B0
    }
    let shop = range1(r, 8); // orig: 05D0:31B3-31BB
    let a = player.money.div(Real48::from_regs(0x8C, 0, 0x7A00))?; // 4000.0, orig: 05D0:31BE-31E1
    let b = neg(Real48::from_i32(i32::from(shop)).div(Real48::from_regs(0x82, 0, 0))?); // 2.0, orig: 05D0:31E9-3205
    Ok(Some((shop, amount_event(a, b, Real48::from_regs(0x81, 0, 0x8000), &mut player.money, r)?))) // -1.0, orig: 05D0:3217
}

/// E23, the parking fine: `U < BC * 0.00005` (drawn first), then a car; `AmountEvent(money / 10000, -2.0, -1)`. Returns the fine.
pub fn parking_fine<R: Rolls + ?Sized>(player: &mut Player, r: &mut R) -> Result<Option<Real48>, Real48Error> {
    if !under(player.rating.mul(Real48::from_regs(0xE272, 0x1758, 0x51B7))?, r) || player.car == 0 {
        return Ok(None); // 0.00005, orig: 05D0:32CE-331A
    }
    let a = player.money.div(Real48::from_regs(0x8E, 0, 0x1C40))?; // 10000.0, orig: 05D0:331D-3340
    let (b, c) = (Real48::from_regs(0x82, 0, 0x8000), Real48::from_regs(0x81, 0, 0x8000)); // -2.0, -1.0
    Ok(Some(amount_event(a, b, c, &mut player.money, r)?)) // orig: 05D0:335F
}

/// E24, the lottery: nothing, and no draw, unless `month_number > 3`; then `0.01 / BC`, divided before the draw (a BC of 0 halts
/// with DivZero), and `U < 0.01 / BC` wins `AmountEvent(1000, -1000, +1)`. Returns the prize.
pub fn lottery<R: Rolls + ?Sized>(player: &mut Player, month_number: u16, r: &mut R) -> Result<Option<Real48>, Real48Error> {
    if month_number <= 3 {
        return Ok(None); // orig: 05D0:33A1-33A8
    }
    let odds = Real48::from_regs(0x717A, 0x0A3D, 0x23D7).div(player.rating)?; // 0.01, orig: 05D0:33C9-33D5
    if !under(odds, r) {
        return Ok(None); // orig: 05D0:33DD-33EA
    }
    let (a, b) = (Real48::from_regs(0x8A, 0, 0x7A00), Real48::from_regs(0x8A, 0, 0xFA00)); // 1000.0, -1000.0
    Ok(Some(amount_event(a, b, Real48::from_regs(0x81, 0, 0), &mut player.money, r)?)) // +1.0, orig: 05D0:33EC-340D
}

/// 0.05, the chance of E18, E19 and E21.
fn five_percent() -> Real48 {
    Real48::from_regs(0xCD7C, 0xCCCC, 0x4CCC)
}
/// -1.0, the `C` of a charge.
fn minus_one() -> Real48 {
    Real48::from_regs(0x81, 0, 0x8000)
}

/// `Roll(n) + k` as the byte the original stores.
fn days<R: Rolls + ?Sized>(r: &mut R, n: u16, k: u16) -> u8 {
    (range1(r, n) + k) as u8
}

/// E18, homeless illness: nothing, and no draw, unless `rooms = 0`; then `U < 0.05`, the disease `Roll(6)` and `days :=
/// Roll(14) + 10`. Returns the disease, 1..=6, and the days, which the caller sets after the box (05D0:2E7E-2E94, KOM-257). Ends
/// the chain when it returns one.
pub fn homeless_illness<R: Rolls + ?Sized>(rooms: u8, r: &mut R) -> Option<(u16, u8)> {
    if rooms != 0 || !under(five_percent(), r) {
        return None; // orig: 05D0:2E22-2E43
    }
    let disease = range1(r, 6); // orig: 05D0:2E5A-2E5D
    Some((disease, days(r, 14, 10))) // orig: 05D0:2E7E-2E94
}

/// E19, food poisoning: nothing, and no draw, unless `visits = 5`; then `U < 0.05`, visits + 1, the dish `Roll(10)` and `days
/// := Roll(7) + 10`. Returns the dish, 1..=10. Ends the chain when it returns one.
/// The caller sets the days after the box (05D0:2F01-2F17, KOM-257).
pub fn food_poisoning<R: Rolls + ?Sized>(visits: &mut u8, r: &mut R) -> Option<(u16, u8)> {
    if *visits != 5 || !under(five_percent(), r) {
        return None; // orig: 05D0:2E9B-2EBC
    }
    *visits += 1; // orig: 05D0:2EC5
    let dish = range1(r, 10); // orig: 05D0:2EDE-2EE1
    Some((dish, days(r, 7, 10))) // orig: 05D0:2F01-2F17
}

/// E20, alcoholism: `Roll(5)` always, then `visits > roll + 15`, then `U < 0.005`; visits := 0 and `days := Roll(10) + 20`.
/// Returns the days, which the caller sets after both boxes (05D0:2F83-2F99, KOM-257). Ends the chain when it returns them.
pub fn alcoholism<R: Rolls + ?Sized>(visits: &mut u8, r: &mut R) -> Option<u8> {
    let bar = range1(r, 5) + 15; // orig: 05D0:2F1E-2F2B
    if u16::from(*visits) <= bar || !under(Real48::from_regs(0x7179, 0x0A3D, 0x23D7), r) {
        return None; // 0.005, orig: 05D0:2F3A-2F51
    }
    *visits = 0; // orig: 05D0:2F5A
    Some(days(r, 10, 20)) // orig: 05D0:2F83-2F99
}

/// What E21 does when it fires.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// The cold-house illness, with the disease 1..=6 and the days, which the caller sets after the box (05D0:303D, KOM-257).
    Cold(u16, u8),
    /// «Не работает энергетическая установка!», then `breakdown`.
    Breakdown,
}

/// E21, house trouble: nothing, and no draw, unless oil is exactly 0.0 (F3); then `U < 0.05`, then `rooms > 0`. In months 1, 2,
/// 10, 11 and 12 (set 05D0:1186) the disease `Roll(6)` and `days := Roll(10) + 7`; in the others a breakdown. Ends the chain
/// when it returns one.
pub fn house_trouble<R: Rolls + ?Sized>(oil: Real48, rooms: u8, month: u16, r: &mut R) -> Option<Trouble> {
    if oil.cmp(Real48::ZERO) != Ordering::Equal || !under(five_percent(), r) || rooms == 0 {
        return None; // orig: 05D0:2FA0-2FF1
    }
    if !matches!(month, 1 | 2 | 10 | 11 | 12) {
        return Some(Trouble::Breakdown); // orig: 05D0:2FF4-3002
    }
    let disease = range1(r, 6); // orig: 05D0:3019-301C
    Some(Trouble::Cold(disease, days(r, 10, 7))) // orig: 05D0:303D-3053
}

/// What E21's breakdown cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Damage {
    Flood(Real48),
    Burglary(Real48),
}

/// E21's breakdown, after its box: `Roll(4)`; 1 floods, `AmountEvent(house_value / 4.0, -2.0, -1.0)`; 2 to 4 is a burglary,
/// `AmountEvent(money / 100.0, -25.0, -1.0)`.
pub fn breakdown<R: Rolls + ?Sized>(money: &mut Real48, house_value: Real48, r: &mut R) -> Result<Damage, Real48Error> {
    if range1(r, 4) < 2 {
        // orig: 05D0:306C-307C
        let a = house_value.div(Real48::from_regs(0x83, 0, 0))?; // 4.0, orig: 05D0:307E-3090
        return Ok(Damage::Flood(amount_event(a, Real48::from_regs(0x82, 0, 0x8000), minus_one(), money, r)?)); // -2.0, orig: 05D0:30AF
    }
    let a = money.div(Real48::from_regs(0x87, 0, 0x4800))?; // 100.0, orig: 05D0:30F1-3114
    Ok(Damage::Burglary(amount_event(a, Real48::from_regs(0x85, 0, 0xC800), minus_one(), money, r)?)) // -25.0, orig: 05D0:3133
}

/// What E26 found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    /// The stolen oil is taken; the police ask about the court.
    Seized,
    /// No stolen oil: the court takes the case, «Мы приняли дело на рассмотрение».
    CaseOpened,
}

/// E26, stolen oil found, for player index `i`: nothing, and no draw, unless `stolen_oil_timer = 1`. With the stolen flag, `oil
/// := oil - barrels` and the barrels are 0. Without it the case opens; its timers are `open_case`'s, after the box. Falls through.
pub fn stolen_oil_found(s: &mut EventState, i: usize, oil: &mut Real48) -> Result<Option<Found>, Real48Error> {
    if s.stolen_oil_timer[i] != 1 {
        return Ok(None); // orig: 05D0:34AB-34BB
    }
    if !s.stolen_oil_flag[i] {
        return Ok(Some(Found::CaseOpened));
    }
    *oil = oil.sub(s.oil_offer_barrels[i])?; // orig: 05D0:34CF-352D
    s.oil_offer_barrels[i] = Real48::ZERO; // orig: 05D0:3540-354C
    Ok(Some(Found::Seized))
}

/// E26 after «Мы приняли дело на рассмотрение»: `court_timer := Roll(20) + 10` and `stolen_oil_timer := 0`.
pub fn open_case<R: Rolls + ?Sized>(s: &mut EventState, i: usize, r: &mut R) {
    s.court_timer[i] = range1(r, 20) + 10; // orig: 05D0:36AB-36C3
    s.stolen_oil_timer[i] = 0; // orig: 05D0:36D2
}

/// E26 after the seizure's box: `court_case_pending := digit_one` (only the digit `1`, 05D0:3564); oil below 0 is fined
/// `AmountEvent(|oil| * oil_price, 0.0, -1.0)`. Returns the fine; `end_seizure` follows, after the fine's box when there is one.
pub fn court_answer<R: Rolls + ?Sized>(
    s: &mut EventState,
    i: usize,
    digit_one: bool,
    oil: Real48,
    money: &mut Real48,
    oil_price: Real48,
    r: &mut R,
) -> Result<Option<Real48>, Real48Error> {
    s.court_case_pending[i] = digit_one; // orig: 05D0:3564-357A
    if oil.cmp(Real48::ZERO) != Ordering::Less {
        return Ok(None);
    }
    let a = abs(oil).mul(oil_price)?; // orig: 05D0:35A9-35D3
    Ok(Some(amount_event(a, Real48::ZERO, minus_one(), money, r)?)) // orig: 05D0:35F0
}

/// E26's end: a fined oil is set to 0; the flag is cleared; `stolen_oil_timer := Roll(5) + 5` when a case is pending, else 0.
pub fn end_seizure<R: Rolls + ?Sized>(s: &mut EventState, i: usize, fined: bool, oil: &mut Real48, r: &mut R) {
    if fined {
        *oil = Real48::ZERO; // orig: 05D0:362F-364A
    }
    s.stolen_oil_flag[i] = false; // orig: 05D0:3657
    s.stolen_oil_timer[i] = if s.court_case_pending[i] { range1(r, 5) + 5 } else { 0 }; // orig: 05D0:365C-3693
}

/// E27's verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Verdict {
    pub won: bool,
    /// `oil_offer_barrels[p] * oil_offer_price`
    pub value: Real48,
}

/// E27, the court verdict, for player index `i`: nothing, and no draw, unless `court_timer = 1`; then the case and the timer are
/// cleared, `value := oil_offer_barrels[p] * oil_offer_price` as they stand (OQ3), and the case is lost on `U < 0.1`.
pub fn court_verdict<R: Rolls + ?Sized>(s: &mut EventState, i: usize, r: &mut R) -> Result<Option<Verdict>, Real48Error> {
    if s.court_timer[i] != 1 {
        return Ok(None); // orig: 05D0:36D6-36E6
    }
    s.court_case_pending[i] = false; // orig: 05D0:36F0
    s.court_timer[i] = 0; // orig: 05D0:3700
    let value = s.oil_offer_barrels[i].mul(s.oil_offer_price)?; // orig: 05D0:3713-372B
    let won = !under(Real48::from_regs(0xCD7D, 0xCCCC, 0x4CCC), r); // 0.1, orig: 05D0:373B-374E
    Ok(Some(Verdict { won, value }))
}

/// E27 after the verdict's box: a won case pays `oil_deal_cost` back and zeroes it, and costs `U * (value / 20.0) + 10.0`; a lost
/// one costs `U * (value / 100.0) + 1.0`. Returns the costs, which the caller takes from money after their box (05D0:3891-38DA,
/// KOM-257).
pub fn court_costs<R: Rolls + ?Sized>(v: Verdict, deal_cost: &mut Real48, money: &mut Real48, r: &mut R) -> Result<Real48, Real48Error> {
    let costs = if v.won {
        *money = money.add(*deal_cost)?; // orig: 05D0:37B6-37FF
        *deal_cost = Real48::ZERO; // orig: 05D0:3803-380F
        let part = v.value.div(Real48::from_regs(0x85, 0, 0x2000))?; // 20.0, orig: 05D0:3815-3828
        r.random_real().mul(part)?.add(Real48::from_regs(0x84, 0, 0x2000))? // 10.0, orig: 05D0:3830-3845
    } else {
        let part = v.value.div(Real48::from_regs(0x87, 0, 0x4800))?; // 100.0, orig: 05D0:3762-3775
        r.random_real().mul(part)?.add(Real48::from_regs(0x81, 0, 0))? // 1.0, orig: 05D0:377D-3791
    };
    Ok(costs)
}

/// E28, the chance: nothing, and no draw, unless `oil > 900.0`; then `U < 0.001`.
pub fn oil_fire<R: Rolls + ?Sized>(oil: Real48, r: &mut R) -> bool {
    oil.cmp(Real48::from_regs(0x8A, 0, 0x6100)) == Ordering::Greater && under(Real48::from_regs(0x8D77, 0x6E97, 0x0312), r) // 900.0, 0.001, orig: 05D0:38DE-3920
}

/// E28, after the fire's box: `burnt := U * (oil/2) + oil/100`. Returns the barrels burnt, which the caller takes from the oil
/// after the report's box (05D0:39F0-3A39, KOM-257).
pub fn burn_oil<R: Rolls + ?Sized>(oil: Real48, r: &mut R) -> Result<Real48, Real48Error> {
    let hundredth = oil.div(Real48::from_regs(0x87, 0, 0x4800))?; // 100.0, orig: 05D0:3935-3958
    let half = oil.div(Real48::from_regs(0x82, 0, 0))?; // 2.0, orig: 05D0:3960-3982
    r.random_real().mul(half)?.add(hundredth) // orig: 05D0:398A-399A
}

/// E29, the earthquake's chance: nothing, and no draw, unless `land > 200.0`; then `U < BC * 0.00004`.
pub fn earthquake<R: Rolls + ?Sized>(player: &Player, r: &mut R) -> Result<bool, Real48Error> {
    if player.land.cmp(Real48::from_regs(0x88, 0, 0x4800)) != Ordering::Greater {
        return Ok(false); // 200.0, orig: 05D0:3A40-3A6A
    }
    seized(player.rating, r) // orig: 05D0:3A6D-3AA8
}

/// E30, the atomic bomber's chance: nothing, and no draw, unless `land > 600.0`; then `U < BC * 0.00002`.
pub fn bomber<R: Rolls + ?Sized>(player: &Player, r: &mut R) -> Result<bool, Real48Error> {
    if player.land.cmp(Real48::from_regs(0x8A, 0, 0x1600)) != Ordering::Greater {
        return Ok(false); // 600.0, orig: 05D0:3BB5-3BDF
    }
    Ok(under(player.rating.mul(Real48::from_regs(0x1B71, 0xAC47, 0x27C5))?, r)) // 0.00002, orig: 05D0:3BE2-3C1D
}

/// E29 and E30, after the first box: `lost := Random(Round(land/2)) + land/divisor`, divisor 100.0 for the earthquake and 10.0
/// for the bomber. Only the low word of the rounded value is the bound (F6), so at a multiple of 65536 it is `Random(0)`.
/// Returns the acres lost, which the caller takes from the land after the report's box (05D0:3B65, 05D0:3CDA, KOM-257).
pub fn lose_land<R: Rolls + ?Sized>(land: Real48, divisor: Real48, r: &mut R) -> Result<Real48, Real48Error> {
    let part = land.div(divisor)?; // orig: 05D0:3ABD-3AE0, 05D0:3C32-3C55
    let bound = land.div(Real48::from_regs(0x82, 0, 0))?.round()? as u16; // 2.0, `push ax`, orig: 05D0:3AE8-3B14, 05D0:3C5D-3C89
    Real48::from_i32(i32::from(r.random(bound))).add(part) // orig: 05D0:3B15-3B24, 05D0:3C8A-3C99
}

/// E31, the parcel: `U < 0.0005`, then the delivery fee `AmountEvent(BC * 10.0, -5.0, -1.0)`. Returns the fee.
pub fn parcel<R: Rolls + ?Sized>(player: &mut Player, r: &mut R) -> Result<Option<Real48>, Real48Error> {
    if !under(Real48::from_regs(0x8D76, 0x6E97, 0x0312), r) {
        return Ok(None); // 0.0005, orig: 05D0:3D2A-3D3F
    }
    let a = player.rating.mul(Real48::from_regs(0x84, 0, 0x2000))?; // 10.0, orig: 05D0:3D42-3D65
    let (b, c) = (Real48::from_regs(0x83, 0, 0xA000), Real48::from_regs(0x81, 0, 0x8000)); // -5.0, -1.0
    Ok(Some(amount_event(a, b, c, &mut player.money, r)?)) // orig: 05D0:3D6D-3D84
}

/// E31, after the fee's box: `U < 0.8` is the gift, `acres := U * ((money / land_price) * 0.5) + 40.0`. Returns the acres,
/// which the caller adds to the land after the gift's box (05D0:3E81-3ECA, KOM-257), or `None` for the bomb.
pub fn parcel_gift<R: Rolls + ?Sized>(money: Real48, land_price: Real48, r: &mut R) -> Result<Option<Real48>, Real48Error> {
    if !under(Real48::from_regs(0xCD80, 0xCCCC, 0x4CCC), r) {
        return Ok(None); // 0.8, orig: 05D0:3DC3-3DD8
    }
    let share = money.div(land_price)?.mul(Real48::from_regs(0x80, 0, 0))?; // 0.5, orig: 05D0:3DDB-3E0E
    Ok(Some(r.random_real().mul(share)?.add(Real48::from_regs(0x86, 0, 0x2000))?)) // 40.0, orig: 05D0:3E16-3E2B
}

/// E31's bomb, after its box: car and house are gone, `car_value`, `house_value`, `player_car[p]` and `house_rooms[p]` all 0,
/// whether there were any or not. The insurance bytes stay.
pub fn parcel_bomb(player: &mut Player, market: &mut Market) {
    market.car_value = Real48::ZERO; // orig: 05D0:3F7E-3F8A
    market.house_value = Real48::ZERO; // orig: 05D0:3F90-3F9C
    player.car = 0; // orig: 05D0:3FA9
    player.house_rooms = 0; // orig: 05D0:3FB5
}

/// E31's bomb, after the insurer's box: `U < 0.1` wounds, and then `days := Roll(12) + 12`.
pub fn wounded<R: Rolls + ?Sized>(r: &mut R) -> Option<u8> {
    shock(12, r) // orig: 05D0:401F-4032, 05D0:4046-405C
}

/// 0.1 (CD7D CCCC 4CCC), the crash's and the doctors' chance.
fn tenth() -> Real48 {
    Real48::from_regs(0xCD7D, 0xCCCC, 0x4CCC)
}

/// E32's caller: `surname[1..18]`, the seven digits 0 to 9 of the number, and `address_form[1..5]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Call {
    pub surname: u16,
    pub number: [u8; 7],
    pub form: u16,
}

/// E32 step 1: `U < 0.004`, then the surname `Roll(18)`, seven digits `Roll(10) - 1` with a first 0 made 9, and the address
/// form `Roll(5)`, in that order (`events.md` Random draws).
pub fn phone_call<R: Rolls + ?Sized>(r: &mut R) -> Option<Call> {
    if !under(Real48::from_regs(0x8D79, 0x6E97, 0x0312), r) {
        return None; // 0.004, orig: 05D0:4076-4089
    }
    let surname = range1(r, 18); // orig: 05D0:408E-4096
    let mut number = [0; 7];
    for d in &mut number {
        *d = (range1(r, 10) - 1) as u8; // orig: 05D0:40BE-4107
    }
    if number[0] == 0 {
        number[0] = 9; // orig: 05D0:410E-4115
    }
    let form = range1(r, 5); // orig: 05D0:411A-415A
    Some(Call { surname, number, form })
}

/// E32 step 3: the rings, `Roll(7) + 2`, so 3 to 9.
pub fn ring_count<R: Rolls + ?Sized>(r: &mut R) -> u8 {
    range1(r, 7) as u8 + 2 // orig: 05D0:4500-450D
}

/// E32's offer: `city[1..10]`, the price per acre and the acres.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer {
    pub city: u16,
    pub price: Real48,
    pub acres: Real48,
}

/// E32 step 3 after the rings: the city `Roll(10)`, `price := land_price / (Random(2) + 1.2)`, `acres := (money/4 * U +
/// money/10) / price`. Every draw is made; `None` («Никого нет дома») when `rings > 7` or `acres < 1.0`.
pub fn land_offer<R: Rolls + ?Sized>(rings: u8, money: Real48, land_price: Real48, r: &mut R) -> Result<Option<Offer>, Real48Error> {
    let city = range1(r, 10); // orig: 05D0:4556-4576
    let price = land_price.div(Real48::from_i32(i32::from(r.random(2))).add(Real48::from_regs(0x9A81, 0x9999, 0x1999))?)?; // 1.2, orig: 05D0:457B-45AF
    let quarter = money.div(Real48::from_regs(0x83, 0, 0))?; // 4.0, before the draw, orig: 05D0:45BA-45DC
    let part = r.random_real().mul(quarter)?; // orig: 05D0:45E4-45EC
    let acres = money.div(Real48::from_regs(0x84, 0, 0x2000))?.add(part)?.div(price)?; // 10.0, orig: 05D0:45F1-4630
    if rings > 7 || acres.cmp(Real48::from_regs(0x81, 0, 0)) == Ordering::Less {
        return Ok(None); // orig: 05D0:4640-465E
    }
    Ok(Some(Offer { city, price, acres }))
}

/// E32 step 5: the ticket, `AmountEvent(BC*50, -3.0, -1.0)`. Returns its price.
pub fn ticket<R: Rolls + ?Sized>(bc: Real48, money: &mut Real48, r: &mut R) -> Result<Real48, Real48Error> {
    amount_event(bc.mul(Real48::from_regs(0x86, 0, 0x4800))?, Real48::from_regs(0x82, 0, 0xC000), minus_one(), money, r) // 50.0, -3.0, orig: 05D0:471E-4760
}

/// `U < 0.1`: the crash news of step 5.
pub fn crash<R: Rolls + ?Sized>(r: &mut R) -> bool {
    under(tenth(), r) // orig: 05D0:47DE-47F1
}

/// `U < 0.1`, then `days := Roll(k) + k`: E31's wound (k 12) and the doctor after E32's crash (k 5, 05D0:4834-4871) or hijack
/// (k 7, 05D0:4A5E-4A9B). Returns the days, which the caller sets after the doctor's box (KOM-257).
pub fn shock<R: Rolls + ?Sized>(k: u16, r: &mut R) -> Option<u8> {
    // orig: 05D0:401F-4032, 05D0:4834-4847, 05D0:4A5E-4A71; the days 05D0:4046-405C, 05D0:485B-4871, 05D0:4A85-4A9B
    under(tenth(), r).then(|| days(r, k, k))
}

/// E32 step 6: `U < 0.2`, then the country `Roll(6)`.
pub fn hijack<R: Rolls + ?Sized>(r: &mut R) -> Option<u16> {
    under(Real48::from_regs(0xCD7E, 0xCCCC, 0x4CCC), r).then(|| range1(r, 6)) // 0.2, orig: 05D0:4875-4888, 05D0:48AF-48BA
}

/// E32 step 6: the flight back, `AmountEvent(BC*100, -10.0, -1.0)`. Returns its price.
pub fn flight_back<R: Rolls + ?Sized>(bc: Real48, money: &mut Real48, r: &mut R) -> Result<Real48, Real48Error> {
    amount_event(bc.mul(Real48::from_regs(0x87, 0, 0x4800))?, Real48::from_regs(0x84, 0, 0xA000), minus_one(), money, r) // 100.0, -10.0, orig: 05D0:48D8-491A
}

/// E32 step 6: `U < BC * 0.001`, the briefcase's chance.
pub fn briefcase<R: Rolls + ?Sized>(bc: Real48, r: &mut R) -> Result<bool, Real48Error> {
    Ok(under(bc.mul(Real48::from_regs(0x8D77, 0x6E97, 0x0312))?, r)) // 0.001, orig: 05D0:496B-49A4
}

/// E32 step 6, after «Полиция» / «У вас террористы украли …» (KOM-257): `AmountEvent(BC*1000, money/10, -1.0)`. Returns the sum
/// stolen.
pub fn briefcase_stolen<R: Rolls + ?Sized>(bc: Real48, money: &mut Real48, r: &mut R) -> Result<Real48, Real48Error> {
    let b = money.div(Real48::from_regs(0x84, 0, 0x2000))?; // 10.0
    amount_event(bc.mul(Real48::from_regs(0x8A, 0, 0x7A00))?, b, minus_one(), money, r) // 1000.0, orig: 05D0:49BB-4A1D
}

/// E32 step 7, the deal: `AmountEvent(ticket, -4.0, -1.0)` takes the return ticket, then `money := money - price*acres - amount`
/// takes it again (F1); `land += acres`. Returns the return ticket.
pub fn land_deal<R: Rolls + ?Sized>(ticket: Real48, offer: Offer, player: &mut Player, r: &mut R) -> Result<Real48, Real48Error> {
    let amount = amount_event(ticket, Real48::from_regs(0x83, 0, 0x8000), minus_one(), &mut player.money, r)?; // -4.0, orig: 05D0:4AB4-4AD7
    player.money = player.money.sub(offer.price.mul(offer.acres)?)?.sub(amount)?; // orig: 05D0:4ADA-4B4A
    player.land = player.land.add(offer.acres)?; // orig: 05D0:4B4E-4B97
    Ok(amount)
}
