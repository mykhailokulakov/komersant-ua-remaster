//! Turn/calendar (`spec/turn-calendar.md`): the shared `Date`, the `Calendar` the tick advances (rules 2 to 7, 21), and the turn
//! order with `NextPlayer` (rule 18), and the calendar steps of the month end and the year end (rules 15 to 17).
use crate::bank::{add_interest, new_rate_offers, Accounts};
use crate::events::amount_event;
use crate::market::{update_car_house_market, update_market_prices, MarketError};
use crate::real48::{Real48, Real48Error};
use crate::rolls::Rolls;
use crate::start::{Player, StartState, MAX_PLAYERS};
use core::cmp::Ordering;

/// The shared date (`day_of_month` DS:03A4, `month` DS:03A6, `year` DS:03A8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Date {
    pub day_of_month: u16,
    pub month: u16,
    pub year: u16,
}

impl Date {
    /// Friday 31 December 1999: the typed constants at DS:03A4, DS:03A6 and DS:03A8.
    pub const AT_START: Date = Date { day_of_month: 31, month: 12, year: 1999 };
}

/// What the tick and the play clock keep besides the turn order. Arrays are `[1..5]`; player `p` is at index `p - 1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Calendar {
    pub date: Date,
    /// DS:03A2, 1..7, Monday = 1
    pub weekday: u8,
    /// DS:03A3, `year - 1999`, written only at a year end (UC7)
    pub year_number: u8,
    /// DS:03C4, `year_number * 12 + month`, written at each month end (UC7)
    pub month_number: u16,
    /// DS:1D14, the second of the last counted day
    pub last_tick_second: u16,
    /// DS:4552, seconds since midnight, moved by pauses and waits
    pub play_time_origin: i32,
    /// DS:04CA
    pub play_seconds: [i32; MAX_PLAYERS],
    /// DS:03BE
    pub hospital_days_left: [u8; MAX_PLAYERS],
    /// `party_pending` DS:469F: a birthday or a bride; the restaurant's gift and festive bill (`restaurant.md` R3, R6)
    pub party_pending: bool,
    /// `anniversary_on` DS:46A0: a jubilee year (rule 16.5, `events.md` E5)
    pub anniversary_on: bool,
}

impl Calendar {
    /// The image's start values: weekday 5 (Friday) and the start date (typed constants DS:03A2..DS:03A8); `year_number` and
    /// `month_number` are typed constants 0 (DS:03A3, DS:03C4), and the rest is zero.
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

    /// Rule 2: a day passes when `clock_second mod game_speed_divisor = 0` and the second differs from the last counted one.
    pub fn day_due(&self, clock_second: u16, game_speed_divisor: u16) -> bool {
        clock_second % game_speed_divisor == 0 && clock_second != self.last_tick_second // orig: 0000:11F1-1209
    }

    /// Rules 2 and 4.2: the second is counted, the day goes up, and the weekday goes up with 8 becoming 1.
    pub fn next_day(&mut self, clock_second: u16) {
        self.last_tick_second = clock_second; // orig: 0000:1219
        self.date.day_of_month += 1; // orig: 0000:121C
        self.weekday = if self.weekday == 7 { 1 } else { self.weekday + 1 }; // orig: 0000:1220-122B
    }
}

/// Rule 3: Home makes the divisor 1 when it is 2, and 2 otherwise.
pub fn toggle_speed(game_speed_divisor: u16) -> u16 {
    if game_speed_divisor == 2 {
        1 // orig: 0000:5BD4-5BDB
    } else {
        2 // orig: 0000:5BE3
    }
}

/// Rule 7: the month ends on the first day past its length: February has 29 days when `year mod 4 = 0` (fault 3), April, June,
/// September and November 30, the others 31.
pub fn month_ends(date: &Date) -> bool {
    let past_end = match date.month {
        2 if date.year % 4 == 0 => 30, // orig: 0000:131E-1334
        2 => 29,                       // orig: 0000:1338-134E
        4 | 6 | 9 | 11 => 31,          // orig: 0000:1354-136F
        _ => 32,                       // orig: 0000:1375-137D
    };
    date.day_of_month == past_end
}

/// Rule 10, `HolidayGreeting` (0000:0052): the greeting of `holiday_greeting[1..3]` (DS:0002, 28 bytes apart) for 1 January, 7
/// January and 8 March, `None` on any other day.
pub fn holiday_greeting(date: &Date) -> Option<u8> {
    match (date.month, date.day_of_month) {
        (1, 1) => Some(1), // orig: 0000:0066-0076
        (1, 7) => Some(2), // orig: 0000:007D-0082
        (3, 8) => Some(3), // orig: 0000:0089-0095
        _ => None,
    }
}

/// Rule 5, the hospital bill (tick step 4.3): `A = lent_total / 100000.0 + money / 1000.0`, then `AmountEvent(A, -20.0, -1.0)`:
/// `amount = RandomReal * (20.0 * A) + A`, 1.0 when that is 0.0, and `money += -1.0 * amount`. One `RandomReal`. Returns the amount.
pub fn hospital_bill<R: Rolls + ?Sized>(lent_total: Real48, money: &mut Real48, r: &mut R) -> Result<Real48, Real48Error> {
    let lent_part = lent_total.div(Real48::from_regs(0x91, 0, 0x4350))?; // 100000.0, orig: 0000:1241-1264
    let a = money.div(Real48::from_regs(0x8A, 0, 0x7A00))?.add(lent_part)?; // 1000.0, orig: 0000:126C-1297
    amount_event(a, Real48::from_regs(0x85, 0, 0xA000), Real48::from_regs(0x81, 0, 0x8000), money, r) // -20.0, -1.0, orig: 0000:129F-12B5
}

/// Rule 21, `ElapsedPlaySeconds` (0DB6:19E6): `now - play_time_origin`, plus 86400 when negative; `now` is the second of the day.
pub fn elapsed_play_seconds(now: i32, play_time_origin: i32) -> i32 {
    let elapsed = now - play_time_origin; // orig: 0DB6:1A08-1A41
    if elapsed < 0 {
        elapsed + 86400 // orig: 0DB6:1A4B-1A67
    } else {
        elapsed
    }
}

/// The turn order. Player `p` (1-based, as `current_player`) is at index `p - 1` of `out`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Turns {
    /// DS:4694
    pub player_count: u8,
    /// DS:4695, 1-based
    pub current: u8,
    /// `player_out` DS:04DE
    pub out: [bool; MAX_PLAYERS],
    /// DS:03A0
    pub quit_flag: bool,
    /// DS:03B1
    pub round_wrapped: bool,
    /// `money_snapshot` DS:447A
    pub money_snapshot: Real48,
}

impl Turns {
    /// The turn state after setup (KOM-127 F2): the start loops use `current_player` as their loop variable and leave it at
    /// `player_count` (0AB6:0E02, 0AB6:0F3C, 0AB6:10B2); `round_wrapped` is its typed constant 1 (DS:03B1); `money_snapshot` is 0.0.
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

/// What `NextPlayer` did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NextTurn {
    /// Every player is out and `quit_flag` is 0: the box «Увы, Вы обанкротились, прощайте!», then `Halt(1)` (0DB6:14E8-14F6, 0DB6:1500).
    GameOver,
    /// Every player is out and `quit_flag` is set: nothing changes (0DB6:14DE-14E5).
    Unchanged,
    /// The turn moved; `announce` is the «<name>, теперь Ваша очередь» box, shown when `player_count > 1` (0DB6:1543).
    Moved { announce: bool },
}

/// `NextPlayer` (0DB6:148B), rule 18.
pub fn next_player(t: &mut Turns, players: &[Player; MAX_PLAYERS]) -> NextTurn {
    let n = usize::from(t.player_count);
    if t.out[..n].iter().all(|&o| o) {
        // orig: 0DB6:14AB-14D8
        return if t.quit_flag { NextTurn::Unchanged } else { NextTurn::GameOver };
    }
    t.quit_flag = false; // orig: 0DB6:1505
    let old = t.current;
    loop {
        // orig: 0DB6:150A-1530
        t.current = if t.current < t.player_count { t.current + 1 } else { 1 };
        if !t.out[usize::from(t.current) - 1] {
            break;
        }
    }
    t.round_wrapped = t.current <= old; // orig: 0DB6:1532-1540
    t.money_snapshot = players[usize::from(t.current) - 1].money; // orig: 0DB6:157D-159F
    NextTurn::Moved { announce: t.player_count > 1 }
}

/// A player leaves the game, by a confirmed quit (rule 19, 0000:5C86-5C9D) or a bankruptcy (`bankruptcy.md` rule 12,
/// 0DB6:5444-5450): he is marked out and `NextPlayer` runs. `NextPlayer` shows the turn box inside (0DB6:1577), so the caller shows
/// it right after this, then moves the date with [`first_of_january`] and [`year_step`]: the quit resets the date before
/// `NextPlayer` and the bankruptcy after it, and after a halt (rule 18.1, 0DB6:1500) the date is left alone.
pub fn leave_game(t: &mut Turns, players: &[Player; MAX_PLAYERS]) -> NextTurn {
    t.out[usize::from(t.current) - 1] = true; // orig: 0000:5C86, 0DB6:5444
    next_player(t, players) // orig: 0000:5C9D, 0DB6:5450
}

/// The successor of a player who left starts on 1 January (0000:5C8B-5C91, 0DB6:5453-5459).
pub fn first_of_january(date: &mut Date) {
    date.month = 1;
    date.day_of_month = 1;
}

/// After [`leave_game`], one year on when the new index is below `old`, the index of the player who left (0000:5CA5-5CAB,
/// 0DB6:545F-5468).
pub fn year_step(date: &mut Date, t: &Turns, old: u8) {
    if t.current < old {
        date.year += 1;
    }
}

impl Calendar {
    /// Rule 15's calendar part: the 1st of the next month (13 is passed to the year end), and `month_number` from the
    /// `year_number` before any year end.
    pub fn start_next_month(&mut self) {
        self.date.day_of_month = 1; // orig: 0000:0933
        self.date.month += 1; // orig: 0000:093E
        self.month_number = (u16::from(self.year_number) * 12).wrapping_add(self.date.month); // orig: 0000:0942-0950
    }

    /// Rule 16.2's play time (`high-scores.md` rule 9) for the player at index `p`: `ElapsedPlaySeconds` at `now`, the second of
    /// the day, is added (LongInt).
    pub fn add_year_play_time(&mut self, p: usize, now: i32) {
        self.play_seconds[p] = self.play_seconds[p].wrapping_add(elapsed_play_seconds(now, self.play_time_origin)); // orig: 0000:0981-09B9
    }
}

/// Rules 16.3 and 16.4: the play-time origin at `now` (the second of the day), month 1 and `NextPlayer`. `NextPlayer` shows the
/// turn box inside (0DB6:1577), so the caller shows it right after this and then runs [`start_year`]. When `NextPlayer` ends the
/// game it halts there (rule 18.1), so nothing after it changes.
pub fn close_year(c: &mut Calendar, t: &mut Turns, players: &[Player; MAX_PLAYERS], now: i32) -> NextTurn {
    c.play_time_origin = now; // orig: 0000:0A6F-0ABD
    c.date.month = 1; // orig: 0000:0AC1
    next_player(t, players) // orig: 0000:0AC7
}

/// Rules 16.4 to 16.7 after `NextPlayer` returned: `party_pending` and `anniversary_on`, the year step when the round wrapped, and
/// `year_number`.
pub fn start_year(c: &mut Calendar, t: &mut Turns) {
    c.party_pending = false; // orig: 0000:0ACC
    c.anniversary_on = c.date.year > 2000 && c.date.year % 5 == 0; // the year before its step, orig: 0000:0AD1-0AEE
    if t.round_wrapped {
        c.date.year = c.date.year.wrapping_add(1); // orig: 0000:0AF1-0AF8
    }
    t.round_wrapped = false; // orig: 0000:0AFC
    c.year_number = c.date.year.wrapping_sub(1999) as u8; // orig: 0000:0B01-0B07
}

/// Rule 17 for the player at index `p`, who is now current, in the new `month` (1..12): interest (`bank.md` 13), rate offers
/// (`bank.md` 14), `UpdateCarHouseMarket` when `RandomReal < 0.7` and `UpdateMarketPrices` when `RandomReal < 0.75` (both rolls
/// always drawn, `market.md` 11 and 15), then the month's entries of the price histories (`exchange.md` 23).
pub fn finish_month<R: Rolls + ?Sized>(s: &mut StartState, a: &mut Accounts, p: usize, month: u16, r: &mut R) -> Result<(), MarketError> {
    add_interest(a)?;
    let player = s.players[p];
    new_rate_offers(&mut s.rates, player.rating, month, r)?;
    if r.random_real().cmp(Real48::from_regs(0x3380, 0x3333, 0x3333)) == Ordering::Less {
        // 0.6999999999998181, orig: 0000:1024-1039
        update_car_house_market(&mut s.market, player.rating, player.car, player.house_rooms, r)?;
    }
    if r.random_real().cmp(Real48::from_regs(0x80, 0, 0x4000)) == Ordering::Less {
        // 0.75, orig: 0000:103E-1052
        update_market_prices(&mut s.market, month, r)?;
    }
    let m = usize::from(month) - 1;
    s.history.land[m] = s.market.land_price; // orig: 0000:1057-1076
    s.history.oil[m] = s.market.oil_price; // orig: 0000:107A-1099
    Ok(())
}
