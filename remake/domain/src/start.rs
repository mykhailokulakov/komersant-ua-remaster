//! `InitRandomGameData` (`0AB6:0D4D`): the whole start state of a game, `spec/turn-calendar.md` § Game start. The draws are made in
//! the order of the listing (draws 2 to 76 for one player); the welcome box's draw 1 is not here.
use crate::market::{update_car_house_market, update_market_prices, Market, MarketError};
use crate::real48::{Real48, Real48Error};
use crate::rolls::{range1, Rolls};

/// The original's arrays are `[1..5]`; player `p` is at index `p - 1`.
pub const MAX_PLAYERS: usize = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Birthday {
    /// `birthday_month` DS:467E (element 1), 1..12
    pub month: u16,
    /// `birthday_day` DS:4674 (element 1), 1..28 in February, else 1..30
    pub day: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct Player {
    /// `player_money` DS:44F8 (element 1)
    pub money: Real48,
    /// `player_land` DS:4516 (element 1), acres
    pub land: Real48,
    /// `player_oil` DS:4534 (element 1), barrels
    pub oil: Real48,
    /// `oil_price_bc[p]`, DS:44D4 + 6p (bank.md 19, 20)
    pub rating: Real48,
    /// `player_car` DS:4879 (element 1), 1..7
    pub car: u8,
    /// `house_rooms` DS:487F (element 1), 1..7
    pub house_rooms: u8,
    pub birthday: Birthday,
    /// `mafia_share_percent` DS:403C (element 1; `[p + 403B]`, a Byte store at 0AB6:12CD), `mafia.md`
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
    /// DS:4480, `(Random(15) + 7) / 100.0`
    pub house_fee: Real48,
    /// DS:4486, `(Random(7) + 1) / 100.0`
    pub land_fee: Real48,
    /// DS:449E, percent `Random(3) + 1`
    pub income_tax: Real48,
    /// DS:4688
    pub credit_percent: u16,
    /// DS:468A
    pub lent_percent: u16,
    /// DS:4691
    pub car_insurance_percent: u8,
    /// DS:4692
    pub house_insurance_percent: u8,
}

/// Months 1..12 at index 0..11 (`exchange.md` 23, 24): land DS:45A2, oil DS:455A.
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
    /// DS:44B6
    pub oil_usage: Real48,
    /// `game_speed_divisor` DS:4672, set to 2 at 0AB6:1021 with no draw
    pub game_speed_divisor: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartError {
    /// The count is outside 1..=5.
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

/// Draws 2 to 75 + N of `spec/turn-calendar.md` § Game start for `player_count` players, call sites `0AB6:0D64`..`0AB6:12B0`.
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
        game_speed_divisor: 2, // 0AB6:1021
    };
    s.rates.house_fee = int(r.random(15) + 7).div(hundred)?; // 2: 0AB6:0D64
    s.rates.land_fee = int(r.random(7) + 1).div(hundred)?; // 3: 0AB6:0D8F
    s.market.land_price = int(200 + r.random(200)); // 4: 0AB6:0DB8
    s.market.oil_price = int(20 + r.random(20)); // 5: 0AB6:0DD6
    let (k50000, three) = (int(50000), int(3));
    for p in 0..n {
        // 6: 0AB6:0E06, bank.md 20
        let x = r.random_real().mul(k50000)?.add(k50000)?;
        s.players[p].rating = x.ln()?.div(three)?.sqr()?;
    }
    let (bc1, four) = (s.players[0].rating, int(4));
    // 7: 0AB6:0E65-0AB6:0EA9
    s.oil_usage = bc1.mul(r.random_real())?.div(four)?.add(bc1.div(four)?)?;
    for i in 0..12 {
        s.history.land[i] = int(200 + r.random(200)); // 8, 10, ..: 0AB6:0EC3
        s.history.oil[i] = int(20 + r.random(20)); // 9, 11, ..: 0AB6:0EF7
    }
    s.rates.income_tax = int(r.random(3) + 1); // 32: 0AB6:102B
    s.rates.credit_percent = r.random(10) + 8; // 33: 0AB6:1047
    s.rates.lent_percent = r.random(10) + 8; // 34: 0AB6:1056
    s.rates.car_insurance_percent = (r.random(50) + 50) as u8; // 35: 0AB6:1065
    s.rates.house_insurance_percent = (r.random(50) + 50) as u8; // 36: 0AB6:1074
    for p in 0..n {
        let land = int(r.random(50) + 50); // 37: 0AB6:10FC
        let oil = int(150 + r.random(150)); // 38: 0AB6:1130
        // 39: 0AB6:1164; the land price is the global one as the earlier players' walks left it (0AB6:118E reads DS:44CE)
        let money = land.mul(s.market.land_price)?.add(int(r.random(20000)))?.add(int(20000))?;
        let car = (r.random(7) + 1) as u8; // 40: 0AB6:11D9
        let house_rooms = (r.random(7) + 1) as u8; // 41: 0AB6:11F0
        let rating = s.players[p].rating;
        update_car_house_market(&mut s.market, rating, car, house_rooms, r)?; // 42-69: 0AB6:1203
        update_market_prices(&mut s.market, 12, r)?; // 70-74: 0AB6:1208
        let month = range1(r, 12); // 75: 0AB6:126C
        let day = if month == 2 { range1(r, 28) } else { range1(r, 30) }; // 76: 0AB6:1295 / 0AB6:12B0
        let pl = &mut s.players[p];
        pl.land = land;
        pl.oil = oil;
        pl.money = money;
        pl.car = car;
        pl.house_rooms = house_rooms;
        pl.birthday = Birthday { month, day };
        pl.mafia_share_percent = 0; // 0AB6:12CD
    }
    Ok(s)
}
