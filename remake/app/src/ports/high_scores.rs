use domain::high_scores::ScoreTable;

/// Why a table file was refused (`spec/high-scores.md` rule 16.1). The caller then uses `ScoreTable::empty()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScoreProblem {
    /// A directory, a device, a FIFO, or a symlink to one.
    NotAFile,
    /// The file exists but could not be opened or read.
    Unreadable,
    /// Not 660 bytes; a longer file reads as 661.
    BadSize(usize),
    /// A string's length byte is over its field's maximum (`field` is `"name"` or `"date"`, `row` is 0-based).
    BadText { row: usize, field: &'static str, len: u8 },
    /// The remake's own `COMERSnn.TXT` breaks its format (`spec/formats.md` § .TXT) at `line`, 1-based. A file over the size
    /// cap is refused at line 0.
    BadFormat { line: usize },
}

/// Why a table was not written (`spec/high-scores.md` rule 16.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveProblem {
    /// A name or date the reader would refuse (`field` is `"name"` or `"date"`, `row` is 0-based); nothing is written.
    BadText { row: usize, field: &'static str },
    /// The file could not be written; the file that was there, if any, is unchanged or set aside whole.
    Unwritable,
}

/// Loads and saves a year's table (docs/architecture.md section 4).
pub trait HighScoreRepository {
    /// `LoadScoreTable(table_number)` (0DB6:1783): table `n` holds the year 2000 + n. A missing file gives
    /// `Ok(ScoreTable::empty())`, as in the original (rule 11).
    fn load(&self, table_number: u8) -> Result<ScoreTable, ScoreProblem>;
    /// The year end's write of table `table_number` (0000:09D9-0A54), in the remake's own UTF-8 file (R15, R29, rule 16.2).
    fn save(&self, table_number: u8, table: &ScoreTable) -> Result<(), SaveProblem>;
}
