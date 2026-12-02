//! `GameLog`: the debug mode's notes of what the game did (KOM-263, R53). Use cases call it; the domain never does. `NoLog`, the
//! default, drops every note, so a game without the debug mode does exactly what it did before.
use domain::calendar::Date;
use domain::real48::Real48;

/// How one check of the daily chain ended (`daily_events`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckEnd {
    /// Control went on to the next check.
    Fell,
    /// The check ended the chain for the day (05D0:4E59).
    Ended,
    /// A bankruptcy inside the check ended the game.
    GameOver,
}

/// How the game ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameEnd {
    /// The last player quit with Esc.
    Quit,
    /// A bankruptcy, or every player out at a year end, halted the game.
    Over,
}

/// One note. Values only, never text: the adapter formats them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Note {
    /// A day passed for `player` (1-based); `date` is the new date.
    Day { player: u8, date: Date },
    /// One check of the daily chain, by its `spec/events.md` number (`E25`, or `E8/M2` for the mafia's, `spec/mafia.md`).
    Check { label: &'static str, end: CheckEnd },
    /// `player`'s money, debt (`credit_total`), deposit (`lent_total`) and oil, written by the adapter only when one changed.
    Balances { player: u8, money: Real48, debt: Real48, deposit: Real48, oil: Real48 },
    MonthEnd,
    /// The current player's year end (`spec/turn-calendar.md` rule 16).
    YearEnd,
    GameEnd(GameEnd),
}

pub trait GameLog {
    fn note(&mut self, note: Note);
}

/// The log of a game without the debug mode: it keeps nothing.
pub struct NoLog;
impl GameLog for NoLog {
    fn note(&mut self, _: Note) {}
}
