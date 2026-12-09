use crate::real48::{Real48, Real48Error};
use crate::rolls::Rolls;
use crate::start::{Player, MAX_PLAYERS};
use core::cmp::Ordering;

pub const ROWS: usize = 11;

#[derive(Clone, Copy, Debug)]
pub struct Market {
    pub catalogue_size: u8,
    pub car_price: [Real48; ROWS],
    pub house_price: [Real48; ROWS],
    pub car_broken: [u8; ROWS],
    pub car_value: Real48,
    pub house_value: Real48,
    pub land_price: Real48,
    pub oil_price: Real48,
    pub car_insured: bool,
    pub house_insured: bool,
    pub held: [Held; MAX_PLAYERS],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Held {
    pub car_value: Real48,
    pub house_value: Real48,
    pub car_insured: bool,
    pub house_insured: bool,
}

impl Market {
    pub fn own(&self) -> Held {
        Held { car_value: self.car_value, house_value: self.house_value, car_insured: self.car_insured, house_insured: self.house_insured }
    }
}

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
        Market { catalogue_size: 0, car_price: [z; ROWS], house_price: [z; ROWS], car_broken: [0; ROWS], car_value: z, house_value: z, land_price: z, oil_price: z, car_insured: false, house_insured: false, held: [Held::default(); MAX_PLAYERS] }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purchase {
    Bought,
    Broken,
    NotEnoughMoney,
}

fn item(k: u8) -> Result<usize, MarketError> {
    usize::from(k).checked_sub(1).filter(|&i| i < ROWS).ok_or(MarketError::ItemOutOfRange)
}

pub fn buy_car(m: &mut Market, player: &mut Player, k: u8) -> Result<Purchase, MarketError> {
    let i = item(k)?;
    if m.car_broken[i] != 0 {
        return Ok(Purchase::Broken);
    }
    if !trade_in(&mut player.money, &mut m.car_value, m.car_price[i])? {
        return Ok(Purchase::NotEnoughMoney);
    }
    player.car = k;
    Ok(Purchase::Bought)
}

pub fn buy_house(m: &mut Market, player: &mut Player, k: u8) -> Result<Purchase, MarketError> {
    let i = item(k)?;
    if !trade_in(&mut player.money, &mut m.house_value, m.house_price[i])? {
        return Ok(Purchase::NotEnoughMoney);
    }
    player.house_rooms = k;
    Ok(Purchase::Bought)
}

fn trade_in(cash: &mut Real48, value: &mut Real48, price: Real48) -> Result<bool, MarketError> {
    if price.cmp(cash.add(*value)?) != Ordering::Less {
        return Ok(false);
    }
    *cash = cash.add(*value)?;
    *value = price;
    *cash = cash.sub(*value)?;
    Ok(true)
}

pub fn insurance_offer<R: Rolls + ?Sized>(value: Real48, r: &mut R) -> Result<(Real48, u8), Real48Error> {
    let quarter = value.div(c(0x83, 0) )?;
    let premium = r.random_real().mul(quarter)?.add(value.div(c(0x84, 0x2000) )?)?;
    Ok((premium, insurance_percent(premium, value)?.round()? as u8))
}

pub fn insurance_percent(premium: Real48, value: Real48) -> Result<Real48, Real48Error> {
    c(0x87, 0x4800) .mul(premium)?.div(value)?.add(c(0x87, 0x0C00) )
}

fn c(ax: u16, dx: u16) -> Real48 {
    Real48::from_regs(ax, 0, dx)
}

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
    let (one, k3000, k800) = (c(0x81, 0) , c(0x8C, 0x3B80) , c(0x8A, 0x4800) );
    let mut size = (rating.div(c(0x85, 0x2000) )?.round()?.wrapping_add(6)) as u8;
    if size > 11 {
        size = 11;
    }
    size = size.max(player_car).max(house_rooms);
    m.catalogue_size = size;
    for k in 1..=size {
        let kr = Real48::from_i32(i32::from(k));
        let t = if k < 8 { one } else { r.random_real().add(one)? };
        let ra = r.random_real();
        let rb = r.random_real();
        let rc = r.random_real();
        let rd = r.random_real();
        let km1 = kr.sub(one)?;
        let car = c(0x8D, 0x5AC0)
            .mul(kr)?
            .add(rb.mul(km1.mul(k3000)?)?)?
            .add(ra.mul(k3000)?.mul(kr)?.div(c(0x82, 0) )?)?
            .mul(t)?;
        let house = c(0x8A, 0x7A00)
            .mul(kr)?
            .add(rd.mul(km1.mul(k800)?)?)?
            .add(rc.mul(k800)?)?
            .mul(rating)?
            .div(c(0x82, 0x4000) )?
            .mul(t)?;
        let i = usize::from(k) - 1;
        m.car_price[i] = Real48::from_i32(car.round()?);
        m.house_price[i] = Real48::from_i32(house.round()?);
        m.car_broken[i] = 0;
    }
    if player_car != 0 {
        m.car_value = m.car_price[usize::from(player_car) - 1];
    }
    if house_rooms != 0 {
        m.house_value = m.house_price[usize::from(house_rooms) - 1];
    }
    Ok(())
}

pub fn hand_over<R: Rolls + ?Sized>(m: &mut Market, from: usize, to: usize, player: &Player, r: &mut R) -> Result<(), MarketError> {
    m.held[from] = m.own();
    let h = m.held[to];
    (m.car_value, m.house_value, m.car_insured, m.house_insured) = (h.car_value, h.house_value, h.car_insured, h.house_insured);
    update_car_house_market(m, player.rating, player.car, player.house_rooms, r)
}

pub fn update_market_prices<R: Rolls + ?Sized>(m: &mut Market, month: u16, r: &mut R) -> Result<(), MarketError> {
    let int = |v: u16| Real48::from_i32(i32::from(v));
    let a = r.random(month.wrapping_mul(20));
    let b = r.random(200);
    m.land_price = int(b).add(m.land_price)?.sub(int(a))?;
    if m.land_price.cmp(c(0x88, 0x1600) ) == Ordering::Less || m.land_price.cmp(c(0x8A, 0x4800) ) == Ordering::Greater {
        m.land_price = int(r.random(200) + 200);
    }
    let cc = r.random(month.wrapping_mul(2));
    let d = r.random(20);
    m.oil_price = m.oil_price.sub(int(d))?.add(int(cc))?;
    if m.oil_price.cmp(c(0x84, 0x7000) ) == Ordering::Less || m.oil_price.cmp(c(0x86, 0x7000) ) == Ordering::Greater {
        m.oil_price = int(r.random(20) + 20);
    }
    Ok(())
}
