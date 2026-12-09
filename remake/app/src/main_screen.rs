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

const WEEKEND_COLOUR: u8 = 4;
const WORKDAY_COLOUR: u8 = 5;
pub(crate) const KEY_SLICE_MS: u32 = 20;
const NOTE_HUNDREDTHS: u32 = 200;
const DAY_HUNDREDTHS: u32 = 86_400 * 100;
const TEXT_MAX: u8 = 80;

pub struct GameState {
    pub start: StartState,
    pub turns: Turns,
    pub calendar: Calendar,
    pub accounts: [Accounts; MAX_PLAYERS],
    pub names: Vec<String>,
    pub score: u16,
    pub sound_on: bool,
    pub borrow_count: u8,
    pub events: EventState,
    pub music: Option<crate::sound::Music>,
    pub high_scores: HighScores,
    pub exchange: Exchange,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HighScores {
    pub table: ScoreTable,
    pub rank: u8,
    pub rank_table: u8,
    pub stale: bool,
}

impl Default for HighScores {
    fn default() -> Self {
        HighScores { table: ScoreTable::zeroed(), rank: 0, rank_table: 0, stale: false }
    }
}

pub trait MonthEndStep {
    fn run(&mut self, game: &mut GameState, ports: &mut Ports) -> Result<MonthEndOutcome, GameError>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MonthEndOutcome {
    PlayOn,
    GameOver,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameError {
    Real48(Real48Error),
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TickEnd {
    Key(Key),
    GameOver,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Bank,
    Market,
    Exchange,
    Property,
    Quit,
    HighScores,
    Secretary,
    Pause,
    Credits,
    Note(MessageId),
    Nothing,
}

pub fn tick(g: &mut GameState, p: &mut Ports, month_end: &mut dyn MonthEndStep) -> Result<TickEnd, GameError> {
    tick_with_note(g, p, month_end, &mut None)
}

pub fn tick_with_note(g: &mut GameState, p: &mut Ports, month_end: &mut dyn MonthEndStep, note: &mut Option<Timestamp>) -> Result<TickEnd, GameError> {
    loop {
        let now = p.clock.now();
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
            return Ok(TickEnd::Key(key));
        }
    }
}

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

fn pass_day(g: &mut GameState, p: &mut Ports, month_end: &mut dyn MonthEndStep, second: u16) -> Result<Option<TickEnd>, GameError> {
    let i = current(g);
    let player = &mut g.start.players[i];
    g.score = compute_score(player, &g.accounts[i], &g.start.market, &mut g.calendar.play_seconds[i], g.calendar.year_number)?;
    g.calendar.next_day(second);
    p.log.note(Note::Day { player: g.turns.current, date: g.calendar.date });
    let days_left = &mut g.calendar.hospital_days_left[i];
    if *days_left == 1 {
        let amount = hospital_bill(g.accounts[i].lent_total, &mut g.start.players[i].money, p.random)?;
        message_box(p, Line::msg("str_0000_10bf"), Line::with("str_0000_10cf", vec![money(amount)?]));
    }
    if *days_left > 0 {
        *days_left -= 1;
    }
    if month_ends(&g.calendar.date) && month_end.run(g, p)? == MonthEndOutcome::GameOver {
        return Ok(Some(TickEnd::GameOver));
    }
    let i = current(g);
    let date = g.calendar.date;
    if pay_credit_due(&mut g.accounts[i], &mut g.start.players[i].money, &date)? {
        return Ok(Some(after_bankruptcy(go_bankrupt(g, p)?, p)));
    }
    collect_lent_due(&mut g.accounts[i], &mut g.start.players[i].money, &date)?;
    note_balances(g, p.log);
    p.presenter.show(View::Panel(panel(g)?));
    if g.calendar.date.day_of_month > 1 && g.calendar.hospital_days_left[i] == 0 {
        p.presenter.show(View::SaveScreen);
        if daily_events(g, p)? == ControlFlow::Break(Stop::Game) {
            return Ok(Some(TickEnd::GameOver));
        }
        p.presenter.show(View::RestoreScreen);
    }
    let i = current(g);
    note_balances(g, p.log);
    match check_money(g.start.players[i].money, p.random) {
        MoneyCheck::Bankrupt => Ok(Some(after_bankruptcy(go_bankrupt(g, p)?, p))),
        MoneyCheck::Tip(wish) => {
            poor_player_tip(wish, &g.names[i], p);
            Ok(None)
        }
        MoneyCheck::Nothing => Ok(None),
    }
}

pub fn note_balances(g: &GameState, log: &mut dyn GameLog) {
    let i = current(g);
    let (pl, acc) = (&g.start.players[i], &g.accounts[i]);
    log.note(Note::Balances { player: g.turns.current, money: pl.money, debt: acc.credit_total, deposit: acc.lent_total, oil: pl.oil });
}

pub(crate) fn current(g: &GameState) -> usize {
    usize::from(g.turns.current) - 1
}

pub(crate) fn go_bankrupt(g: &mut GameState, p: &mut Ports) -> Result<Outcome, MarketError> {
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
        high_scores: &mut g.high_scores,
        year_number: &mut g.calendar.year_number,
    };
    bankruptcy(d, p)
}

fn after_bankruptcy(outcome: Outcome, p: &mut Ports) -> TickEnd {
    match outcome {
        Outcome::Avoided | Outcome::PlayerOut => TickEnd::Key(wait_for_key(p.input)),
        Outcome::GameOver => TickEnd::GameOver,
    }
}

pub fn handle_key(key: Key, g: &mut GameState) -> Action {
    match command_key(key) {
        Key::F(1) => Action::Bank,
        Key::F(2) => Action::Market,
        Key::F(3) => Action::Exchange,
        Key::F(4) => Action::Property,
        Key::Esc => Action::Quit,
        Key::F(8) => Action::HighScores,
        Key::F(9) => Action::Secretary,
        Key::F(10) => Action::Pause,
        Key::Char('A' | 'Ф') => Action::Credits,
        Key::Del => {
            g.sound_on = !g.sound_on;
            Action::Note(if g.sound_on { SOUND_ON_NOTE } else { SOUND_OFF_NOTE })
        }
        Key::Home => {
            g.start.game_speed_divisor = toggle_speed(g.start.game_speed_divisor);
            Action::Note(if g.start.game_speed_divisor == 1 { SPEED_HIGH_NOTE } else { SPEED_NORMAL_NOTE })
        }
        _ => Action::Nothing,
    }
}

pub fn panel(g: &GameState) -> Result<Panel, Real48Error> {
    let i = current(g);
    let (c, pl, acc, rates) = (&g.calendar, &g.start.players[i], &g.accounts[i], &g.start.rates);
    let profit = pl.money.sub(g.turns.money_snapshot)?;
    let hundred = Real48::from_regs(0x87, 0, 0x4800);
    let stats = vec![
        Line::with("str_0000_1106", vec![money(pl.money)?]),
        Line::with("str_0000_1116", vec![money(acc.credit_total)?]),
        Line::with("str_0000_1126", vec![money(acc.lent_total)?]),
        Line::with("str_0000_1136", vec![money(profit)?]),
        Line::msg("str_0000_1146"),
        Line::with("str_0000_116b", vec![percent(rates.house_fee.mul(hundred)?)?]),
        Line::with("str_0000_117a", vec![percent(rates.land_fee.mul(hundred)?)?]),
        Line::with("str_0000_118b", vec![Param::Text(format!("{:4}", rates.credit_percent))]),
        Line::with("str_0000_119f", vec![Param::Text(format!("{:4}", rates.lent_percent))]),
        Line::with("str_0000_11b3", vec![Param::Text(str_real(rates.income_tax, 2, 0, TEXT_MAX)?)]),
        Line::with("str_0000_11c5", vec![Param::Text(str_real(pl.rating, 5, 0, TEXT_MAX)?)]),
    ];
    Ok(Panel {
        day: c.date.day_of_month,
        month: c.date.month,
        year: c.date.year,
        weekday: c.weekday,
        weekday_colour: if c.weekday > 5 { WEEKEND_COLOUR } else { WORKDAY_COLOUR },
        blank_rows: c.date.day_of_month % 7 == 0,
        stats,
    })
}

fn money(x: Real48) -> Result<Param, Real48Error> {
    Ok(Param::Money(format_money(x, true)?))
}

fn percent(x: Real48) -> Result<Param, Real48Error> {
    Ok(Param::Text(format!("{}%", str_real(x, 2, 1, TEXT_MAX)?)))
}
