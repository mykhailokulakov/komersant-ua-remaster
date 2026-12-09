use domain::calendar::Date;
use domain::real48::Real48;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckEnd {
    Fell,
    Ended,
    GameOver,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameEnd {
    Quit,
    Over,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Note {
    Day { player: u8, date: Date },
    Check { label: &'static str, end: CheckEnd },
    Balances { player: u8, money: Real48, debt: Real48, deposit: Real48, oil: Real48 },
    MonthEnd,
    YearEnd,
    GameEnd(GameEnd),
}

pub trait GameLog {
    fn note(&mut self, note: Note);
}

pub struct NoLog;
impl GameLog for NoLog {
    fn note(&mut self, _: Note) {}
}
