use domain::high_scores::ScoreTable;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScoreProblem {
    NotAFile,
    Unreadable,
    BadSize(usize),
    BadText { row: usize, field: &'static str, len: u8 },
    BadFormat { line: usize },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveProblem {
    BadText { row: usize, field: &'static str },
    Unwritable,
}

pub trait HighScoreRepository {
    fn load(&self, table_number: u8) -> Result<ScoreTable, ScoreProblem>;
    fn save(&self, table_number: u8, table: &ScoreTable) -> Result<(), SaveProblem>;
}
