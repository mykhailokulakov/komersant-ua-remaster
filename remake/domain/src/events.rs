use crate::bank::{Accounts, SLOTS};
use crate::mafia::MafiaState;
use crate::market::Market;
use crate::real48::{Real48, Real48Error};
use crate::rolls::{range1, Rolls};
use crate::start::{Player, MAX_PLAYERS};
use core::cmp::Ordering;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EventState {
    pub house_fire_pending: [bool; MAX_PLAYERS],
    pub car_accident: [bool; MAX_PLAYERS],
    pub stolen_oil_timer: [u16; MAX_PLAYERS],
    pub court_timer: [u16; MAX_PLAYERS],
    pub restaurant_visits: [u8; MAX_PLAYERS],
    pub stolen_oil_flag: [bool; MAX_PLAYERS],
    pub court_case_pending: [bool; MAX_PLAYERS],
    pub oil_offer_barrels: [Real48; MAX_PLAYERS],
    pub oil_offer_price: Real48,
    pub oil_deal_cost: Real48,
    pub mafia: MafiaState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loss {
    pub insurer_box: bool,
}


pub fn amount_event<R: Rolls + ?Sized>(a: Real48, b: Real48, c: Real48, money: &mut Real48, r: &mut R) -> Result<Real48, Real48Error> {
    let b = if b.cmp(Real48::ZERO) == Ordering::Greater { b } else { abs(b).mul(a)? };
    let mut amount = r.random_real().mul(b)?.add(a)?;
    if amount.cmp(Real48::ZERO) == Ordering::Equal {
        amount = Real48::from_regs(0x81, 0, 0);
    }
    *money = money.add(c.mul(amount)?)?;
    Ok(amount)
}

fn abs(x: Real48) -> Real48 {
    let mut b = x.to_bytes();
    b[5] &= 0x7F;
    Real48::from_bytes(b)
}

fn rolls_under<R: Rolls + ?Sized>(n: u8, r: &mut R) -> Result<bool, Real48Error> {
    let n = i16::from(n);
    let odds = Real48::from_regs(0x7F7A, 0xBC6A, 0x1374).div(Real48::from_i32(i32::from(n.wrapping_mul(n).wrapping_add(1))))?;
    Ok(r.random_real().cmp(odds) == Ordering::Less)
}

pub fn fire_roll<R: Rolls + ?Sized>(rooms: u8, pending: &mut bool, r: &mut R) -> Result<(), Real48Error> {
    if rolls_under(rooms, r)? {
        *pending = rooms > 0;
    }
    Ok(())
}

pub fn count_down(timer: &mut u16) {
    if *timer > 1 {
        *timer -= 1;
    }
}

fn pay_out(money: Real48, percent: u8, value: Real48) -> Result<Real48, Real48Error> {
    money.add(Real48::from_i32(i32::from(percent)).mul(value)?.div(Real48::from_regs(0x87, 0, 0x4800))?)
}

pub fn house_fire(s: &mut EventState, i: usize, player: &mut Player, market: &mut Market, percent: u8) -> Result<Option<Loss>, Real48Error> {
    if !s.house_fire_pending[i] {
        return Ok(None);
    }
    s.house_fire_pending[i] = false;
    let insured = market.house_insured;
    if insured {
        player.money = pay_out(player.money, percent, market.house_value)?;
    }
    market.house_value = Real48::ZERO;
    player.house_rooms = 0;
    Ok(Some(Loss { insurer_box: insured }))
}

pub fn car_accident<R: Rolls + ?Sized>(
    s: &mut EventState,
    i: usize,
    player: &mut Player,
    market: &mut Market,
    percent: u8,
    r: &mut R,
) -> Result<Option<Loss>, Real48Error> {
    if rolls_under(player.car, r)? {
        s.car_accident[i] = player.car > 0;
    }
    if !s.car_accident[i] {
        return Ok(None);
    }
    s.car_accident[i] = false;
    let insured = market.car_insured;
    if insured {
        player.money = pay_out(player.money, percent, market.car_value)?;
    }
    market.car_value = Real48::ZERO;
    player.car = 0;
    Ok(Some(Loss { insurer_box: insured }))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estate {
    Legacy(Real48),
    Debts(Real48),
}

pub fn neg(x: Real48) -> Real48 {
    let mut b = x.to_bytes();
    if b[0] != 0 {
        b[5] ^= 0x80;
    }
    Real48::from_bytes(b)
}

pub(crate) fn under<R: Rolls + ?Sized>(odds: Real48, r: &mut R) -> bool {
    r.random_real().cmp(odds) == Ordering::Less
}

pub fn relative_dies<R: Rolls + ?Sized>(r: &mut R) -> Option<u16> {
    if !under(Real48::from_regs(0x5478, 0xA5E3, 0x449B), r) {
        return None;
    }
    range1(r, 12);
    Some(range1(r, 6))
}

pub fn estate<R: Rolls + ?Sized>(player: &mut Player, lent_total: Real48, r: &mut R) -> Result<Estate, Real48Error> {
    let odds = Real48::from_regs(0x84, 0, 0).div(player.rating)?;
    if under(odds, r) {
        let (a, b) = (Real48::from_regs(0x8A, 0, 0x7A00), Real48::from_regs(0x87, 0, 0xC800));
        return Ok(Estate::Legacy(amount_event(a, b, Real48::from_regs(0x81, 0, 0), &mut player.money, r)?));
    }
    let lent = lent_total.div(Real48::from_regs(0x8E, 0, 0x1C40))?;
    let a = player.money.div(Real48::from_regs(0x8A, 0, 0x7A00))?.add(lent)?;
    let b = neg(player.rating).div(Real48::from_regs(0x83, 0, 0))?;
    Ok(Estate::Debts(amount_event(a, b, Real48::from_regs(0x81, 0, 0x8000), &mut player.money, r)?))
}

pub fn bank_failure<R: Rolls + ?Sized>(a: &Accounts, rating: Real48, r: &mut R) -> Result<bool, Real48Error> {
    if a.lent_total.cmp(Real48::ZERO) != Ordering::Greater {
        return Ok(false);
    }
    Ok(under(rating.mul(Real48::from_regs(0xE272, 0x1758, 0x51B7))?, r))
}

pub fn failed_bank_refund<R: Rolls + ?Sized>(a: &mut Accounts, r: &mut R) -> Result<Real48, Real48Error> {
    let d = a.lent_total;
    let tenth = d.div(Real48::from_regs(0x84, 0, 0x2000))?;
    let fifth = d.div(Real48::from_regs(0x83, 0, 0x2000))?;
    let u1 = r.random_real().mul(fifth)?;
    let third = d.div(Real48::from_regs(0x82, 0, 0x4000))?;
    let u2 = r.random_real().mul(third)?;
    a.lent_total = u2.add(u1)?.add(tenth)?;
    Ok(a.lent_total)
}

pub fn repay_failed_bank(a: &mut Accounts, money: &mut Real48) -> Result<(), Real48Error> {
    *money = money.add(a.lent_total)?;
    a.lent_total = Real48::ZERO;
    a.lent_balance = [Real48::ZERO; SLOTS];
    Ok(())
}

fn seized<R: Rolls + ?Sized>(rating: Real48, r: &mut R) -> Result<bool, Real48Error> {
    Ok(under(rating.mul(Real48::from_regs(0x1B72, 0xAC47, 0x27C5))?, r))
}

pub fn car_confiscated<R: Rolls + ?Sized>(rating: Real48, r: &mut R) -> Result<bool, Real48Error> {
    seized(rating, r)
}

pub fn confiscate_car(player: &mut Player, market: &mut Market) {
    player.car = 0;
    market.car_value = Real48::ZERO;
}

pub fn house_requisitioned<R: Rolls + ?Sized>(rating: Real48, r: &mut R) -> Result<bool, Real48Error> {
    seized(rating, r)
}

pub fn requisition_house(player: &mut Player, market: &mut Market) {
    player.house_rooms = 0;
    market.house_value = Real48::ZERO;
}

pub fn banknote_decree<R: Rolls + ?Sized>(rating: Real48, r: &mut R) -> Result<Option<u16>, Real48Error> {
    if !under(rating.mul(Real48::from_regs(0x1B70, 0xAC47, 0x27C5))?, r) {
        return Ok(None);
    }
    Ok(Some(range1(r, 10)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exchange {
    pub lost: Real48,
    pub back: Real48,
}

pub fn banknote_exchange<R: Rolls + ?Sized>(money: Real48, r: &mut R) -> Result<Exchange, Real48Error> {
    let share = Real48::from_i32(i32::from(r.random(30)) + 10);
    let lost = money.mul(share)?.div(Real48::from_regs(0x87, 0, 0x4800))?;
    let rate = r.random_real().mul(Real48::from_regs(0x82, 0, 0x4000))?.add(Real48::from_regs(0x9A81, 0x9999, 0x1999))?;
    let back = lost.div(rate)?;
    Ok(Exchange { lost, back })
}

pub fn advert<R: Rolls + ?Sized>(r: &mut R) -> bool {
    under(Real48::from_regs(0xCD7E, 0xCCCC, 0x4CCC), r)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OilShock {
    pub factor: Real48,
    pub fell: bool,
    pub news: u16,
    pub city: Option<u16>,
}

pub fn oil_shock<R: Rolls + ?Sized>(oil: Real48, market: &mut Market, r: &mut R) -> Result<Option<OilShock>, Real48Error> {
    if !under(Real48::from_regs(0x5479, 0xA5E3, 0x449B), r) || oil.cmp(Real48::from_regs(0x8A, 0, 0x7A00)) != Ordering::Greater {
        return Ok(None);
    }
    let factor = Real48::from_i32(i32::from(r.random(4))).add(Real48::from_regs(0xC381, 0x28F5, 0x0F5C))?;
    let fell = under(Real48::from_regs(0x9A7F, 0x9999, 0x1999), r);
    let moved = if fell { market.oil_price.div(factor)? } else { market.oil_price.mul(factor)? };
    market.oil_price = Real48::from_i32(moved.round()?);
    let news = range1(r, 5);
    let city = if news == 4 { Some(range1(r, 10)) } else { None };
    Ok(Some(OilShock { factor, fell, news, city }))
}

pub fn shop_bill<R: Rolls + ?Sized>(player: &mut Player, r: &mut R) -> Result<Option<(u16, Real48)>, Real48Error> {
    if !under(player.rating.mul(Real48::from_regs(0xE273, 0x1758, 0x51B7))?, r) {
        return Ok(None);
    }
    let shop = range1(r, 8);
    let a = player.money.div(Real48::from_regs(0x8C, 0, 0x7A00))?;
    let b = neg(Real48::from_i32(i32::from(shop)).div(Real48::from_regs(0x82, 0, 0))?);
    Ok(Some((shop, amount_event(a, b, Real48::from_regs(0x81, 0, 0x8000), &mut player.money, r)?)))
}

pub fn parking_fine<R: Rolls + ?Sized>(player: &mut Player, r: &mut R) -> Result<Option<Real48>, Real48Error> {
    if !under(player.rating.mul(Real48::from_regs(0xE272, 0x1758, 0x51B7))?, r) || player.car == 0 {
        return Ok(None);
    }
    let a = player.money.div(Real48::from_regs(0x8E, 0, 0x1C40))?;
    let (b, c) = (Real48::from_regs(0x82, 0, 0x8000), Real48::from_regs(0x81, 0, 0x8000));
    Ok(Some(amount_event(a, b, c, &mut player.money, r)?))
}

pub fn lottery<R: Rolls + ?Sized>(player: &mut Player, month_number: u16, r: &mut R) -> Result<Option<Real48>, Real48Error> {
    if month_number <= 3 {
        return Ok(None);
    }
    let odds = Real48::from_regs(0x717A, 0x0A3D, 0x23D7).div(player.rating)?;
    if !under(odds, r) {
        return Ok(None);
    }
    let (a, b) = (Real48::from_regs(0x8A, 0, 0x7A00), Real48::from_regs(0x8A, 0, 0xFA00));
    Ok(Some(amount_event(a, b, Real48::from_regs(0x81, 0, 0), &mut player.money, r)?))
}

fn five_percent() -> Real48 {
    Real48::from_regs(0xCD7C, 0xCCCC, 0x4CCC)
}
fn minus_one() -> Real48 {
    Real48::from_regs(0x81, 0, 0x8000)
}

fn days<R: Rolls + ?Sized>(r: &mut R, n: u16, k: u16) -> u8 {
    (range1(r, n) + k) as u8
}

pub fn homeless_illness<R: Rolls + ?Sized>(rooms: u8, r: &mut R) -> Option<(u16, u8)> {
    if rooms != 0 || !under(five_percent(), r) {
        return None;
    }
    let disease = range1(r, 6);
    Some((disease, days(r, 14, 10)))
}

pub fn food_poisoning<R: Rolls + ?Sized>(visits: &mut u8, r: &mut R) -> Option<(u16, u8)> {
    if *visits != 5 || !under(five_percent(), r) {
        return None;
    }
    *visits += 1;
    let dish = range1(r, 10);
    Some((dish, days(r, 7, 10)))
}

pub fn alcoholism<R: Rolls + ?Sized>(visits: &mut u8, r: &mut R) -> Option<u8> {
    let bar = range1(r, 5) + 15;
    if u16::from(*visits) <= bar || !under(Real48::from_regs(0x7179, 0x0A3D, 0x23D7), r) {
        return None;
    }
    *visits = 0;
    Some(days(r, 10, 20))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    Cold(u16, u8),
    Breakdown,
}

pub fn house_trouble<R: Rolls + ?Sized>(oil: Real48, rooms: u8, month: u16, r: &mut R) -> Option<Trouble> {
    if oil.cmp(Real48::ZERO) != Ordering::Equal || !under(five_percent(), r) || rooms == 0 {
        return None;
    }
    if !matches!(month, 1 | 2 | 10 | 11 | 12) {
        return Some(Trouble::Breakdown);
    }
    let disease = range1(r, 6);
    Some(Trouble::Cold(disease, days(r, 10, 7)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Damage {
    Flood(Real48),
    Burglary(Real48),
}

pub fn breakdown<R: Rolls + ?Sized>(money: &mut Real48, house_value: Real48, r: &mut R) -> Result<Damage, Real48Error> {
    if range1(r, 4) < 2 {
        let a = house_value.div(Real48::from_regs(0x83, 0, 0))?;
        return Ok(Damage::Flood(amount_event(a, Real48::from_regs(0x82, 0, 0x8000), minus_one(), money, r)?));
    }
    let a = money.div(Real48::from_regs(0x87, 0, 0x4800))?;
    Ok(Damage::Burglary(amount_event(a, Real48::from_regs(0x85, 0, 0xC800), minus_one(), money, r)?))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    Seized,
    CaseOpened,
}

pub fn stolen_oil_found(s: &mut EventState, i: usize, oil: &mut Real48) -> Result<Option<Found>, Real48Error> {
    if s.stolen_oil_timer[i] != 1 {
        return Ok(None);
    }
    if !s.stolen_oil_flag[i] {
        return Ok(Some(Found::CaseOpened));
    }
    *oil = oil.sub(s.oil_offer_barrels[i])?;
    s.oil_offer_barrels[i] = Real48::ZERO;
    Ok(Some(Found::Seized))
}

pub fn open_case<R: Rolls + ?Sized>(s: &mut EventState, i: usize, r: &mut R) {
    s.court_timer[i] = range1(r, 20) + 10;
    s.stolen_oil_timer[i] = 0;
}

pub fn court_answer<R: Rolls + ?Sized>(
    s: &mut EventState,
    i: usize,
    digit_one: bool,
    oil: Real48,
    money: &mut Real48,
    oil_price: Real48,
    r: &mut R,
) -> Result<Option<Real48>, Real48Error> {
    s.court_case_pending[i] = digit_one;
    if oil.cmp(Real48::ZERO) != Ordering::Less {
        return Ok(None);
    }
    let a = abs(oil).mul(oil_price)?;
    Ok(Some(amount_event(a, Real48::ZERO, minus_one(), money, r)?))
}

pub fn end_seizure<R: Rolls + ?Sized>(s: &mut EventState, i: usize, fined: bool, oil: &mut Real48, r: &mut R) {
    if fined {
        *oil = Real48::ZERO;
    }
    s.stolen_oil_flag[i] = false;
    s.stolen_oil_timer[i] = if s.court_case_pending[i] { range1(r, 5) + 5 } else { 0 };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Verdict {
    pub won: bool,
    pub value: Real48,
}

pub fn court_verdict<R: Rolls + ?Sized>(s: &mut EventState, i: usize, r: &mut R) -> Result<Option<Verdict>, Real48Error> {
    if s.court_timer[i] != 1 {
        return Ok(None);
    }
    s.court_case_pending[i] = false;
    s.court_timer[i] = 0;
    let value = s.oil_offer_barrels[i].mul(s.oil_offer_price)?;
    let won = !under(Real48::from_regs(0xCD7D, 0xCCCC, 0x4CCC), r);
    Ok(Some(Verdict { won, value }))
}

pub fn court_costs<R: Rolls + ?Sized>(v: Verdict, deal_cost: &mut Real48, money: &mut Real48, r: &mut R) -> Result<Real48, Real48Error> {
    let costs = if v.won {
        *money = money.add(*deal_cost)?;
        *deal_cost = Real48::ZERO;
        let part = v.value.div(Real48::from_regs(0x85, 0, 0x2000))?;
        r.random_real().mul(part)?.add(Real48::from_regs(0x84, 0, 0x2000))?
    } else {
        let part = v.value.div(Real48::from_regs(0x87, 0, 0x4800))?;
        r.random_real().mul(part)?.add(Real48::from_regs(0x81, 0, 0))?
    };
    Ok(costs)
}

pub fn oil_fire<R: Rolls + ?Sized>(oil: Real48, r: &mut R) -> bool {
    oil.cmp(Real48::from_regs(0x8A, 0, 0x6100)) == Ordering::Greater && under(Real48::from_regs(0x8D77, 0x6E97, 0x0312), r)
}

pub fn burn_oil<R: Rolls + ?Sized>(oil: Real48, r: &mut R) -> Result<Real48, Real48Error> {
    let hundredth = oil.div(Real48::from_regs(0x87, 0, 0x4800))?;
    let half = oil.div(Real48::from_regs(0x82, 0, 0))?;
    r.random_real().mul(half)?.add(hundredth)
}

pub fn earthquake<R: Rolls + ?Sized>(player: &Player, r: &mut R) -> Result<bool, Real48Error> {
    if player.land.cmp(Real48::from_regs(0x88, 0, 0x4800)) != Ordering::Greater {
        return Ok(false);
    }
    seized(player.rating, r)
}

pub fn bomber<R: Rolls + ?Sized>(player: &Player, r: &mut R) -> Result<bool, Real48Error> {
    if player.land.cmp(Real48::from_regs(0x8A, 0, 0x1600)) != Ordering::Greater {
        return Ok(false);
    }
    Ok(under(player.rating.mul(Real48::from_regs(0x1B71, 0xAC47, 0x27C5))?, r))
}

pub fn lose_land<R: Rolls + ?Sized>(land: Real48, divisor: Real48, r: &mut R) -> Result<Real48, Real48Error> {
    let part = land.div(divisor)?;
    let bound = land.div(Real48::from_regs(0x82, 0, 0))?.round()? as u16;
    Real48::from_i32(i32::from(r.random(bound))).add(part)
}

pub fn parcel<R: Rolls + ?Sized>(player: &mut Player, r: &mut R) -> Result<Option<Real48>, Real48Error> {
    if !under(Real48::from_regs(0x8D76, 0x6E97, 0x0312), r) {
        return Ok(None);
    }
    let a = player.rating.mul(Real48::from_regs(0x84, 0, 0x2000))?;
    let (b, c) = (Real48::from_regs(0x83, 0, 0xA000), Real48::from_regs(0x81, 0, 0x8000));
    Ok(Some(amount_event(a, b, c, &mut player.money, r)?))
}

pub fn parcel_gift<R: Rolls + ?Sized>(money: Real48, land_price: Real48, r: &mut R) -> Result<Option<Real48>, Real48Error> {
    if !under(Real48::from_regs(0xCD80, 0xCCCC, 0x4CCC), r) {
        return Ok(None);
    }
    let share = money.div(land_price)?.mul(Real48::from_regs(0x80, 0, 0))?;
    Ok(Some(r.random_real().mul(share)?.add(Real48::from_regs(0x86, 0, 0x2000))?))
}

pub fn parcel_bomb(player: &mut Player, market: &mut Market) {
    market.car_value = Real48::ZERO;
    market.house_value = Real48::ZERO;
    player.car = 0;
    player.house_rooms = 0;
}

pub fn wounded<R: Rolls + ?Sized>(r: &mut R) -> Option<u8> {
    shock(12, r)
}

fn tenth() -> Real48 {
    Real48::from_regs(0xCD7D, 0xCCCC, 0x4CCC)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Call {
    pub surname: u16,
    pub number: [u8; 7],
    pub form: u16,
}

pub fn phone_call<R: Rolls + ?Sized>(r: &mut R) -> Option<Call> {
    if !under(Real48::from_regs(0x8D79, 0x6E97, 0x0312), r) {
        return None;
    }
    let surname = range1(r, 18);
    let mut number = [0; 7];
    for d in &mut number {
        *d = (range1(r, 10) - 1) as u8;
    }
    if number[0] == 0 {
        number[0] = 9;
    }
    let form = range1(r, 5);
    Some(Call { surname, number, form })
}

pub fn ring_count<R: Rolls + ?Sized>(r: &mut R) -> u8 {
    range1(r, 7) as u8 + 2
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer {
    pub city: u16,
    pub price: Real48,
    pub acres: Real48,
}

pub fn land_offer<R: Rolls + ?Sized>(rings: u8, money: Real48, land_price: Real48, r: &mut R) -> Result<Option<Offer>, Real48Error> {
    let city = range1(r, 10);
    let price = land_price.div(Real48::from_i32(i32::from(r.random(2))).add(Real48::from_regs(0x9A81, 0x9999, 0x1999))?)?;
    let quarter = money.div(Real48::from_regs(0x83, 0, 0))?;
    let part = r.random_real().mul(quarter)?;
    let acres = money.div(Real48::from_regs(0x84, 0, 0x2000))?.add(part)?.div(price)?;
    if rings > 7 || acres.cmp(Real48::from_regs(0x81, 0, 0)) == Ordering::Less {
        return Ok(None);
    }
    Ok(Some(Offer { city, price, acres }))
}

pub fn ticket<R: Rolls + ?Sized>(bc: Real48, money: &mut Real48, r: &mut R) -> Result<Real48, Real48Error> {
    amount_event(bc.mul(Real48::from_regs(0x86, 0, 0x4800))?, Real48::from_regs(0x82, 0, 0xC000), minus_one(), money, r)
}

pub fn crash<R: Rolls + ?Sized>(r: &mut R) -> bool {
    under(tenth(), r)
}

pub fn shock<R: Rolls + ?Sized>(k: u16, r: &mut R) -> Option<u8> {
    under(tenth(), r).then(|| days(r, k, k))
}

pub fn hijack<R: Rolls + ?Sized>(r: &mut R) -> Option<u16> {
    under(Real48::from_regs(0xCD7E, 0xCCCC, 0x4CCC), r).then(|| range1(r, 6))
}

pub fn flight_back<R: Rolls + ?Sized>(bc: Real48, money: &mut Real48, r: &mut R) -> Result<Real48, Real48Error> {
    amount_event(bc.mul(Real48::from_regs(0x87, 0, 0x4800))?, Real48::from_regs(0x84, 0, 0xA000), minus_one(), money, r)
}

pub fn briefcase<R: Rolls + ?Sized>(bc: Real48, r: &mut R) -> Result<bool, Real48Error> {
    Ok(under(bc.mul(Real48::from_regs(0x8D77, 0x6E97, 0x0312))?, r))
}

pub fn briefcase_stolen<R: Rolls + ?Sized>(bc: Real48, money: &mut Real48, r: &mut R) -> Result<Real48, Real48Error> {
    let b = money.div(Real48::from_regs(0x84, 0, 0x2000))?;
    amount_event(bc.mul(Real48::from_regs(0x8A, 0, 0x7A00))?, b, minus_one(), money, r)
}

pub fn land_deal<R: Rolls + ?Sized>(ticket: Real48, offer: Offer, player: &mut Player, r: &mut R) -> Result<Real48, Real48Error> {
    let amount = amount_event(ticket, Real48::from_regs(0x83, 0, 0x8000), minus_one(), &mut player.money, r)?;
    player.money = player.money.sub(offer.price.mul(offer.acres)?)?;
    player.land = player.land.add(offer.acres)?;
    Ok(amount)
}
