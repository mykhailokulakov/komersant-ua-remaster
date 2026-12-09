use crate::bank::{add_interest, new_rate_offers, Accounts};
use crate::events::amount_event;
use crate::market::{update_car_house_market, update_market_prices, MarketError};
use crate::real48::{Real48, Real48Error};
use crate::rolls::Rolls;
use crate::start::{Player, StartState, MAX_PLAYERS};
use core::cmp::Ordering;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Date {
    pub day_of_month: u16,
    pub month: u16,
    pub year: u16,
}

impl Date {
    pub const AT_START: Date = Date { day_of_month: 31, month: 12, year: 1999 };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Calendar {
    pub date: Date,
    pub weekday: u8,
    pub year_number: u8,
    pub month_number: u16,
    pub last_tick_second: u16,
    pub play_time_origin: i32,
    pub play_seconds: [i32; MAX_PLAYERS],
    pub hospital_days_left: [u8; MAX_PLAYERS],
    pub party_pending: bool,
    pub anniversary_on: bool,
}

impl Calendar {
    pub fn at_start() -> Calendar {
        Calendar {
            date: Date::AT_START,
            weekday: 5,
            year_number: 0,
            month_number: 0,
            last_tick_second: 0,
            play_time_origin: 0,
            play_seconds: [0; MAX_PLAYERS],
            hospital_days_left: [0; MAX_PLAYERS],
            party_pending: false,
            anniversary_on: false,
        }
    }

    pub fn day_due(&self, clock_second: u16, game_speed_divisor: u16) -> bool {
        clock_second % game_speed_divisor == 0 && clock_second != self.last_tick_second
    }

    pub fn next_day(&mut self, clock_second: u16) {
        self.last_tick_second = clock_second;
        self.date.day_of_month += 1;
        self.weekday = if self.weekday == 7 { 1 } else { self.weekday + 1 };
    }
}

pub fn toggle_speed(game_speed_divisor: u16) -> u16 {
    if game_speed_divisor == 2 {
        1
    } else {
        2
    }
}

pub fn month_ends(date: &Date) -> bool {
    let past_end = match date.month {
        2 if date.year % 4 == 0 => 30,
        2 => 29,
        4 | 6 | 9 | 11 => 31,
        _ => 32,
    };
    date.day_of_month == past_end
}

pub fn holiday_greeting(date: &Date) -> Option<u8> {
    match (date.month, date.day_of_month) {
        (1, 1) => Some(1),
        (1, 7) => Some(2),
        (3, 8) => Some(3),
        _ => None,
    }
}

pub fn hospital_bill<R: Rolls + ?Sized>(lent_total: Real48, money: &mut Real48, r: &mut R) -> Result<Real48, Real48Error> {
    let lent_part = lent_total.div(Real48::from_regs(0x91, 0, 0x4350))?;
    let a = money.div(Real48::from_regs(0x8A, 0, 0x7A00))?.add(lent_part)?;
    amount_event(a, Real48::from_regs(0x85, 0, 0xA000), Real48::from_regs(0x81, 0, 0x8000), money, r)
}

pub fn elapsed_play_seconds(now: i32, play_time_origin: i32) -> i32 {
    let elapsed = now - play_time_origin;
    if elapsed < 0 {
        elapsed + 86400
    } else {
        elapsed
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Turns {
    pub player_count: u8,
    pub current: u8,
    pub out: [bool; MAX_PLAYERS],
    pub quit_flag: bool,
    pub round_wrapped: bool,
    pub money_snapshot: Real48,
}

impl Turns {
    pub fn at_start(player_count: u8) -> Turns {
        Turns {
            player_count,
            current: player_count,
            out: [false; MAX_PLAYERS],
            quit_flag: false,
            round_wrapped: true,
            money_snapshot: Real48::ZERO,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NextTurn {
    GameOver,
    Unchanged,
    Moved { announce: bool },
}

pub fn next_player(t: &mut Turns) -> NextTurn {
    let n = usize::from(t.player_count);
    if t.out[..n].iter().all(|&o| o) {
        return if t.quit_flag { NextTurn::Unchanged } else { NextTurn::GameOver };
    }
    t.quit_flag = false;
    let old = t.current;
    loop {
        t.current = if t.current < t.player_count { t.current + 1 } else { 1 };
        if !t.out[usize::from(t.current) - 1] {
            break;
        }
    }
    t.round_wrapped = t.current <= old;
    NextTurn::Moved { announce: t.player_count > 1 }
}

pub fn take_money_snapshot(t: &mut Turns, players: &[Player; MAX_PLAYERS]) {
    t.money_snapshot = players[usize::from(t.current) - 1].money;
}

pub fn leave_game(t: &mut Turns) -> NextTurn {
    t.out[usize::from(t.current) - 1] = true;
    next_player(t)
}

pub fn first_of_january(date: &mut Date) {
    date.month = 1;
    date.day_of_month = 1;
}

pub fn year_step(date: &mut Date, year_number: &mut u8, t: &Turns, old: u8) -> bool {
    if t.current >= old {
        return false;
    }
    date.year += 1;
    if *year_number == 0 {
        return false;
    }
    *year_number = year_number_of(date.year);
    true
}

fn year_number_of(year: u16) -> u8 {
    year.wrapping_sub(1999) as u8
}

impl Calendar {
    pub fn start_next_month(&mut self) {
        self.date.day_of_month = 1;
        self.date.month += 1;
        self.month_number = (u16::from(self.year_number) * 12).wrapping_add(self.date.month);
    }

    pub fn add_year_play_time(&mut self, p: usize, now: i32) {
        self.play_seconds[p] = self.play_seconds[p].wrapping_add(elapsed_play_seconds(now, self.play_time_origin));
    }
}

pub fn close_year(c: &mut Calendar, t: &mut Turns, now: i32) -> NextTurn {
    c.play_time_origin = now;
    c.date.month = 1;
    next_player(t)
}

pub fn start_year(c: &mut Calendar, t: &mut Turns) {
    c.party_pending = false;
    c.anniversary_on = c.date.year > 2000 && c.date.year % 5 == 0;
    if t.round_wrapped {
        c.date.year = c.date.year.wrapping_add(1);
    }
    t.round_wrapped = false;
    c.year_number = year_number_of(c.date.year);
}

pub fn finish_month<R: Rolls + ?Sized>(s: &mut StartState, a: &mut Accounts, p: usize, month: u16, r: &mut R) -> Result<(), MarketError> {
    add_interest(a)?;
    let player = s.players[p];
    new_rate_offers(&mut s.rates, player.rating, month, r)?;
    if r.random_real().cmp(Real48::from_regs(0x3380, 0x3333, 0x3333)) == Ordering::Less {
        update_car_house_market(&mut s.market, player.rating, player.car, player.house_rooms, r)?;
    }
    if r.random_real().cmp(Real48::from_regs(0x80, 0, 0x4000)) == Ordering::Less {
        update_market_prices(&mut s.market, month, r)?;
    }
    let m = usize::from(month) - 1;
    s.history.land[m] = s.market.land_price;
    s.history.oil[m] = s.market.oil_price;
    Ok(())
}
