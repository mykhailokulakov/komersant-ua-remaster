use crate::market::{update_car_house_market, update_market_prices, Market, MarketError};
use crate::real48::{Real48, Real48Error};
use crate::rolls::{range1, Rolls};

pub const MAX_PLAYERS: usize = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Birthday {
    pub month: u16,
    pub day: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct Player {
    pub money: Real48,
    pub land: Real48,
    pub oil: Real48,
    pub rating: Real48,
    pub car: u8,
    pub house_rooms: u8,
    pub birthday: Birthday,
    pub mafia_share_percent: u8,
}

impl Default for Player {
    fn default() -> Self {
        let z = Real48::ZERO;
        Player { money: z, land: z, oil: z, rating: z, car: 0, house_rooms: 0, birthday: Birthday::default(), mafia_share_percent: 0 }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Rates {
    pub house_fee: Real48,
    pub land_fee: Real48,
    pub income_tax: Real48,
    pub credit_percent: u16,
    pub lent_percent: u16,
    pub car_insurance_percent: u8,
    pub house_insurance_percent: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct PriceHistory {
    pub land: [Real48; 12],
    pub oil: [Real48; 12],
}

#[derive(Clone, Copy, Debug)]
pub struct StartState {
    pub player_count: u8,
    pub players: [Player; MAX_PLAYERS],
    pub rates: Rates,
    pub market: Market,
    pub history: PriceHistory,
    pub oil_usage: Real48,
    pub game_speed_divisor: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartError {
    PlayerCount,
    Market(MarketError),
}

impl From<MarketError> for StartError {
    fn from(e: MarketError) -> Self {
        StartError::Market(e)
    }
}
impl From<Real48Error> for StartError {
    fn from(e: Real48Error) -> Self {
        StartError::Market(MarketError::Real48(e))
    }
}

fn int(v: u16) -> Real48 {
    Real48::from_i32(i32::from(v))
}

pub fn init_random_game_data<R: Rolls + ?Sized>(player_count: u8, r: &mut R) -> Result<StartState, StartError> {
    let n = usize::from(player_count);
    if n == 0 || n > MAX_PLAYERS {
        return Err(StartError::PlayerCount);
    }
    let hundred = int(100);
    let mut s = StartState {
        player_count,
        players: [Player::default(); MAX_PLAYERS],
        rates: Rates {
            house_fee: Real48::ZERO,
            land_fee: Real48::ZERO,
            income_tax: Real48::ZERO,
            credit_percent: 0,
            lent_percent: 0,
            car_insurance_percent: 0,
            house_insurance_percent: 0,
        },
        market: Market::default(),
        history: PriceHistory { land: [Real48::ZERO; 12], oil: [Real48::ZERO; 12] },
        oil_usage: Real48::ZERO,
        game_speed_divisor: 2,
    };
    s.rates.house_fee = int(r.random(15) + 7).div(hundred)?;
    s.rates.land_fee = int(r.random(7) + 1).div(hundred)?;
    s.market.land_price = int(200 + r.random(200));
    s.market.oil_price = int(20 + r.random(20));
    let (k50000, three) = (int(50000), int(3));
    for p in 0..n {
        let x = r.random_real().mul(k50000)?.add(k50000)?;
        s.players[p].rating = x.ln()?.div(three)?.sqr()?;
    }
    let (bc1, four) = (s.players[0].rating, int(4));
    s.oil_usage = bc1.mul(r.random_real())?.div(four)?.add(bc1.div(four)?)?;
    for i in 0..12 {
        s.history.land[i] = int(200 + r.random(200));
        s.history.oil[i] = int(20 + r.random(20));
    }
    s.rates.income_tax = int(r.random(3) + 1);
    s.rates.credit_percent = r.random(10) + 8;
    s.rates.lent_percent = r.random(10) + 8;
    s.rates.car_insurance_percent = (r.random(50) + 50) as u8;
    s.rates.house_insurance_percent = (r.random(50) + 50) as u8;
    for p in 0..n {
        let land = int(r.random(50) + 50);
        let oil = int(150 + r.random(150));
        let money = land.mul(s.market.land_price)?.add(int(r.random(20000)))?.add(int(20000))?;
        let car = (r.random(7) + 1) as u8;
        let house_rooms = (r.random(7) + 1) as u8;
        let rating = s.players[p].rating;
        update_car_house_market(&mut s.market, rating, car, house_rooms, r)?;
        s.market.held[p] = s.market.own();
        update_market_prices(&mut s.market, 12, r)?;
        let month = range1(r, 12);
        let day = if month == 2 { range1(r, 28) } else { range1(r, 30) };
        let pl = &mut s.players[p];
        pl.land = land;
        pl.oil = oil;
        pl.money = money;
        pl.car = car;
        pl.house_rooms = house_rooms;
        pl.birthday = Birthday { month, day };
        pl.mafia_share_percent = 0;
    }
    Ok(s)
}
