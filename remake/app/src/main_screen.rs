//! UC6: the main screen (`spec/turn-calendar.md` rules 1 to 9, 12, 20 to 23; `spec/bank.md` 17, 18, 21, 24;
//! `spec/high-scores.md` 1 to 6). `tick` is `CalendarTick` (0000:11C9) together with the main loop's key read (0000:5B6C), and
//! `handle_key` is the main loop's key table (0000:5B77-5C1C) as far as the skeleton has it (R26).
use crate::bankruptcy::{bankruptcy, message_box, poor_player_tip, Debtor, Outcome, Ports};
use crate::daily_events::{daily_events, Stop};
use core::ops::ControlFlow;
use crate::ports::{command_key, wait_for_key, GameLog, Key, Line, MessageId, Note, Panel, Param, Timestamp, View};
use crate::ports::{SOUND_OFF_NOTE, SOUND_ON_NOTE, SPEED_HIGH_NOTE, SPEED_NORMAL_NOTE};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use domain::bank::{collect_lent_due, pay_credit_due, Accounts};
use domain::bankruptcy::{check_money, MoneyCheck};
use domain::calendar::{hospital_bill, month_ends, toggle_speed, Calendar, Turns};
use domain::events::EventState;
use domain::exchange::Exchange;
use domain::high_scores::{compute_score, ScoreTable};
use domain::market::MarketError;
use domain::money::format_money;
use domain::real48::{Real48, Real48Error};
use domain::real48_text::str_real;
use domain::start::{StartState, MAX_PLAYERS};

/// The weekday colours of rule 8: 4 for Saturday and Sunday, 5 otherwise.
const WEEKEND_COLOUR: u8 = 4;
const WORKDAY_COLOUR: u8 = 5;
/// The longest key wait between two clock readings (`docs/architecture.md` § 5, departure F11 (a)).
pub(crate) const KEY_SLICE_MS: u32 = 20;
/// How long a toggle's note shows (R67), in hundredths of a second, and a day's hundredths, for a note across midnight.
const NOTE_HUNDREDTHS: u32 = 200;
const DAY_HUNDREDTHS: u32 = 86_400 * 100;
/// The local string of the panel's `Str` calls.
const TEXT_MAX: u8 = 80;

/// The state the main screen reads and writes, one field per capability. Player `p` is at index `p - 1`.
pub struct GameState {
    /// Players, rates, market and `game_speed_divisor` (UC3)
    pub start: StartState,
    pub turns: Turns,
    pub calendar: Calendar,
    pub accounts: [Accounts; MAX_PLAYERS],
    /// `player_name[1..5]`
    pub names: Vec<String>,
    /// `score` DS:4876
    pub score: u16,
    /// `sound_on` DS:469E
    pub sound_on: bool,
    /// `borrow_count` DS:1D0E, 0 at program start (0000:5ADA), halved at each month end (`bank.md` rule 15)
    pub borrow_count: u8,
    /// The daily events' own cells (`spec/events.md` § State), with the mafia's (`spec/mafia.md` § State)
    pub events: EventState,
    /// `COMCASE.CMR`'s records, read position and `colour_phase`, or `None` when it was not found (`DS:46A1`, R22 item 4)
    pub music: Option<crate::sound::Music>,
    /// The score table in memory (`high-scores.md` rules 11 to 13, 18)
    pub high_scores: HighScores,
    /// The exchange's closed flag, closing reason and each player's trade totals (`spec/exchange.md` § State)
    pub exchange: Exchange,
}

/// The score table in memory and its last insertion's rank.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HighScores {
    /// `high_score_table` DS:3D60: the table `LoadScoreTable` last loaded, zero bytes before the first (rule 11)
    pub table: ScoreTable,
    /// `high_score_rank` DS:03A1: the row of the last insertion, 0 when not placed; no load clears it (fault 1)
    pub rank: u8,
}

impl Default for HighScores {
    /// Before the first load: zero bytes, no rank.
    fn default() -> Self {
        HighScores { table: ScoreTable::zeroed(), rank: 0 }
    }
}

/// `MonthEnd` (0000:020E), which the tick calls at step 4.5 (rule 7). UC7 implements it.
pub trait MonthEndStep {
    fn run(&mut self, game: &mut GameState, ports: &mut Ports) -> Result<MonthEndOutcome, GameError>;
}

/// How a month end ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MonthEndOutcome {
    PlayOn,
    /// `NextPlayer` found every player out and halted the game (rule 18.1, 0DB6:1500).
    GameOver,
}

/// A run-time error of the original, which stops the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameError {
    Real48(Real48Error),
    /// A car or room number above the 11 price rows (`MarketError::ItemOutOfRange`).
    ItemOutOfRange,
}

impl From<Real48Error> for GameError {
    fn from(e: Real48Error) -> Self {
        GameError::Real48(e)
    }
}

impl From<MarketError> for GameError {
    fn from(e: MarketError) -> Self {
        match e {
            MarketError::Real48(e) => GameError::Real48(e),
            MarketError::ItemOutOfRange => GameError::ItemOutOfRange,
        }
    }
}

/// How the tick ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TickEnd {
    /// The key the main loop acts on: the one pressed, or the one read after a bankruptcy (rule 6).
    Key(Key),
    /// A bankruptcy, or `NextPlayer` at a year end with every player out (rule 18.1), ended the game (R26: no high-score table).
    GameOver,
}

/// What a main-loop key asks for besides what `handle_key` does itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// F1, the bank (UC8).
    Bank,
    /// F2, the market (`spec/market.md` rule 1).
    Market,
    /// F3, the exchange (`spec/exchange.md` rule 1).
    Exchange,
    /// F4, the property screen (`spec/exchange.md` rule 14).
    Property,
    /// Esc, the quit box (UC9).
    Quit,
    /// F8, `ShowHighScores(year_number - 1)` on the table in memory (`high-scores.md` rule 21).
    HighScores,
    /// F9, the secretary's report (rule 28).
    Secretary,
    /// F10, the pause screen (rule 24).
    Pause,
    /// `A`, the copyright box and the author box (`spec/intro-credits.md` rule 13).
    Credits,
    /// Del or Home (Tab) toggled the sound or the speed: the note of the new state to show (R67).
    Note(MessageId),
    Nothing,
}

/// Rules 1 to 4: passes days while no key is pressed. Each pass reads the clock, makes one day when rule 2 lets it (there is no
/// catch-up), and waits at most `KEY_SLICE_MS` for a key, so the next reading comes at most that long after a box or a wait ends.
/// Returns the key, or the end of a bankruptcy, which returns at once (rule 4.6, 4.9).
pub fn tick(g: &mut GameState, p: &mut Ports, month_end: &mut dyn MonthEndStep) -> Result<TickEnd, GameError> {
    tick_with_note(g, p, month_end, &mut None)
}

/// `tick` with a toggle's note shown since `note` (R67): a clock reading 2 s or more after it ends the note, and so does the
/// tick's end, before it returns. The note sleeps for nothing and reads no key, so it costs no game time.
pub fn tick_with_note(g: &mut GameState, p: &mut Ports, month_end: &mut dyn MonthEndStep, note: &mut Option<Timestamp>) -> Result<TickEnd, GameError> {
    loop {
        let now = p.clock.now(); // orig: 0000:11EC
        if note.is_some_and(|since| (hundredths(now) + DAY_HUNDREDTHS - hundredths(since)) % DAY_HUNDREDTHS >= NOTE_HUNDREDTHS) {
            end_note(p, note);
        }
        let second = u16::from(now.second);
        if g.calendar.day_due(second, g.start.game_speed_divisor) {
            if let Some(end) = pass_day(g, p, month_end, second)? {
                end_note(p, note);
                return Ok(end);
            }
        }
        if let Some(key) = p.input.next_key(KEY_SLICE_MS) {
            end_note(p, note);
            return Ok(TickEnd::Key(key)); // orig: 0000:1A45-1A4E, 0000:5B6C
        }
    }
}

/// R67: shows a toggle's note and starts its 2 s, replacing a note still shown.
pub fn show_note(text: MessageId, p: &mut Ports, note: &mut Option<Timestamp>) {
    p.presenter.show(View::ToggleNote { text });
    *note = Some(p.clock.now());
}

fn end_note(p: &mut Ports, note: &mut Option<Timestamp>) {
    if note.take().is_some() {
        p.presenter.show(View::ToggleNoteEnd);
    }
}

fn hundredths(t: Timestamp) -> u32 {
    t.second_of_day() * 100 + u32::from(t.hundredths)
}

/// Rule 4, one day for the current player. A year end inside the month end can move the turn, so steps 4.6 to 4.9 take the
/// player again (0000:1380 re-reads DS:4695).
fn pass_day(g: &mut GameState, p: &mut Ports, month_end: &mut dyn MonthEndStep, second: u16) -> Result<Option<TickEnd>, GameError> {
    let i = current(g);
    let player = &mut g.start.players[i];
    g.score = compute_score(player, &g.accounts[i], &g.start.market, &mut g.calendar.play_seconds[i], g.calendar.year_number)?; // orig: 0000:120E
    g.calendar.next_day(second);
    p.log.note(Note::Day { player: g.turns.current, date: g.calendar.date });
    let days_left = &mut g.calendar.hospital_days_left[i];
    if *days_left == 1 {
        let amount = hospital_bill(g.accounts[i].lent_total, &mut g.start.players[i].money, p.random)?; // orig: 0000:1237-12B5
        message_box(p, Line::msg("str_0000_10bf"), Line::with("str_0000_10cf", vec![money(amount)?])); // orig: 0000:12BA-12EE
    }
    if *days_left > 0 {
        *days_left -= 1; // orig: 0000:12FD-130B
    }
    if month_ends(&g.calendar.date) && month_end.run(g, p)? == MonthEndOutcome::GameOver {
        return Ok(Some(TickEnd::GameOver)); // orig: 0000:130F-137D
    }
    let i = current(g);
    let date = g.calendar.date;
    if pay_credit_due(&mut g.accounts[i], &mut g.start.players[i].money, &date)? {
        return Ok(Some(after_bankruptcy(go_bankrupt(g, p)?, p))); // orig: 0000:14EE-14F3
    }
    collect_lent_due(&mut g.accounts[i], &mut g.start.players[i].money, &date)?;
    note_balances(g, p.log);
    p.presenter.show(View::Panel(panel(g)?)); // orig: 0000:163C-1969
    if g.calendar.date.day_of_month > 1 && g.calendar.hospital_days_left[i] == 0 {
        p.presenter.show(View::SaveScreen); // orig: 0000:1979-19A1
        if daily_events(g, p)? == ControlFlow::Break(Stop::Game) {
            return Ok(Some(TickEnd::GameOver)); // a bankruptcy in the chain halted the game
        }
        p.presenter.show(View::RestoreScreen); // orig: 0000:19AB-19CF
    }
    let i = current(g); // a bankruptcy in the chain can move the turn, orig: 0000:19D4
    note_balances(g, p.log);
    match check_money(g.start.players[i].money, p.random) {
        MoneyCheck::Bankrupt => Ok(Some(after_bankruptcy(go_bankrupt(g, p)?, p))), // orig: 0000:19F5-1A01
        MoneyCheck::Tip(wish) => {
            poor_player_tip(wish, &g.names[i], p); // orig: 0000:1A42
            Ok(None)
        }
        MoneyCheck::Nothing => Ok(None),
    }
}

/// The debug log's balances of the current player (KOM-263).
pub fn note_balances(g: &GameState, log: &mut dyn GameLog) {
    let i = current(g);
    let (pl, acc) = (&g.start.players[i], &g.accounts[i]);
    log.note(Note::Balances { player: g.turns.current, money: pl.money, debt: acc.credit_total, deposit: acc.lent_total, oil: pl.oil });
}

pub(crate) fn current(g: &GameState) -> usize {
    usize::from(g.turns.current) - 1
}

/// UC4's `Bankruptcy` for the current player.
pub(crate) fn go_bankrupt(g: &mut GameState, p: &mut Ports) -> Result<Outcome, Real48Error> {
    let i = current(g);
    let accounts = &mut g.accounts[i];
    let d = Debtor {
        players: &mut g.start.players,
        names: &g.names,
        market: &mut g.start.market,
        turns: &mut g.turns,
        date: &mut g.calendar.date,
        lent_total: &mut accounts.lent_total,
        lent_balance: &mut accounts.lent_balance,
        play_time_origin: &mut g.calendar.play_time_origin,
        sound_on: g.sound_on,
        high_scores: &g.high_scores,
        year_number: g.calendar.year_number,
    };
    bankruptcy(d, p)
}

/// The tick's end after a bankruptcy at the main loop: when play goes on, the main loop's next key (0000:5B6C, rule 6).
fn after_bankruptcy(outcome: Outcome, p: &mut Ports) -> TickEnd {
    match outcome {
        Outcome::Avoided | Outcome::PlayerOut => TickEnd::Key(wait_for_key(p.input)),
        Outcome::GameOver => TickEnd::GameOver,
    }
}

/// The main loop's key table (rule 12), read through `command_key` (R36). Home toggles the speed (rule 3) and Del the sound,
/// each asking for its note (R67);
/// F8 asks for the score table, F2 for the market, F3 for the exchange, F4 for the property screen, F9 for the secretary's report,
/// F10 for the pause and `A` (41h only; `Ф` on a Ukrainian layout, R49 item 4) for the credits. Every key outside the table, `a`
/// and `ф` as well, is read and ignored with no draw and no game time (R26 item 2).
pub fn handle_key(key: Key, g: &mut GameState) -> Action {
    match command_key(key) {
        Key::F(1) => Action::Bank, // orig: 0000:5B77
        Key::F(2) => Action::Market, // orig: 0000:5B85
        Key::F(3) => Action::Exchange, // orig: 0000:5B8F
        Key::F(4) => Action::Property, // orig: 0000:5B95-5B9C
        Key::Esc => Action::Quit,  // orig: 0000:5C18
        Key::F(8) => Action::HighScores, // orig: 0000:5B9F-5BAF
        Key::F(9) => Action::Secretary, // orig: 0000:5BB1-5BB8
        Key::F(10) => Action::Pause, // orig: 0000:5BEB-5BF2
        Key::Char('A' | 'Ф') => Action::Credits, // orig: 0000:5BF4-5C16
        Key::Del => {
            g.sound_on = !g.sound_on; // orig: 0000:5BBA-5BCB
            Action::Note(if g.sound_on { SOUND_ON_NOTE } else { SOUND_OFF_NOTE })
        }
        Key::Home => {
            g.start.game_speed_divisor = toggle_speed(g.start.game_speed_divisor); // orig: 0000:5BD0-5BE3
            Action::Note(if g.start.game_speed_divisor == 1 { SPEED_HIGH_NOTE } else { SPEED_NORMAL_NOTE })
        }
        _ => Action::Nothing,
    }
}

/// The panel of rule 8 and `bank.md` rule 21 for the current player.
pub fn panel(g: &GameState) -> Result<Panel, Real48Error> {
    let i = current(g);
    let (c, pl, acc, rates) = (&g.calendar, &g.start.players[i], &g.accounts[i], &g.start.rates);
    let profit = pl.money.sub(g.turns.money_snapshot)?; // orig: 0000:17A6-17CD
    let hundred = Real48::from_regs(0x87, 0, 0x4800);
    let stats = vec![
        Line::with("str_0000_1106", vec![money(pl.money)?]), // orig: 0000:1726-1749
        Line::with("str_0000_1116", vec![money(acc.credit_total)?]), // orig: 0000:174E-1771
        Line::with("str_0000_1126", vec![money(acc.lent_total)?]), // orig: 0000:1776-1799
        Line::with("str_0000_1136", vec![money(profit)?]), // orig: 0000:179E-17D5
        Line::msg("str_0000_1146"), // orig: 0000:17DA-17E5
        Line::with("str_0000_116b", vec![percent(rates.house_fee.mul(hundred)?)?]), // orig: 0000:17EA-1832
        Line::with("str_0000_117a", vec![percent(rates.land_fee.mul(hundred)?)?]), // orig: 0000:183C-1884
        Line::with("str_0000_118b", vec![Param::Text(format!("{:4}", rates.credit_percent))]), // orig: 0000:188E-18AE
        Line::with("str_0000_119f", vec![Param::Text(format!("{:4}", rates.lent_percent))]), // orig: 0000:18BD-18DD
        Line::with("str_0000_11b3", vec![Param::Text(str_real(rates.income_tax, 2, 0, TEXT_MAX)?)]), // orig: 0000:18EC-1914
        Line::with("str_0000_11c5", vec![Param::Text(str_real(pl.rating, 5, 0, TEXT_MAX)?)]), // orig: 0000:1923-195A
    ];
    Ok(Panel {
        day: c.date.day_of_month, // orig: 0000:165C-1674
        month: c.date.month,      // orig: 0000:1684-169A
        year: c.date.year,        // orig: 0000:16A0-16AF
        weekday: c.weekday,       // orig: 0000:16DD-16EF
        weekday_colour: if c.weekday > 5 { WEEKEND_COLOUR } else { WORKDAY_COLOUR }, // orig: 0000:16BE-16CF
        blank_rows: c.date.day_of_month % 7 == 0, // orig: 0000:16F4-1724
        stats,
    })
}

/// A stat line's amount, `FormatMoney(x, 1)` (`bank.md` rule 24; `PrintStatLine` passes the unit flag).
fn money(x: Real48) -> Result<Param, Real48Error> {
    Ok(Param::Money(format_money(x, true)?))
}

/// `Write(x:2:1, '%')`.
fn percent(x: Real48) -> Result<Param, Real48Error> {
    Ok(Param::Text(format!("{}%", str_real(x, 2, 1, TEXT_MAX)?)))
}
