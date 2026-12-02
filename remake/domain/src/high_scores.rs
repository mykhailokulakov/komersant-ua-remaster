//! High scores (`spec/high-scores.md`). UC6 holds `ComputeScore` (rules 1 to 6, `spec/bank.md` rule 19), which every tick calls;
//! HS1 adds the table (rules 10 and 11); HS2 the insert, the date, the time text and the highlight (rules 7, 8, 13, 14, 18).
use crate::bank::Accounts;
use crate::market::Market;
use crate::real48::{Real48, Real48Error};
use crate::start::Player;
use alloc::format;
use alloc::string::{String, ToString};
use core::cmp::Ordering;

/// `ComputeScore` (0DB6:1B34) for one player. It writes the play-time floor and the player's BC (`rating`) and returns the score,
/// the low word of `Round` (0DB6:1E1D). `market` gives `car_value`, `house_value`, `land_price` and `oil_price_bc[0]`.
pub fn compute_score(
    player: &mut Player,
    accounts: &Accounts,
    market: &Market,
    play_seconds: &mut i32,
    year_number: u8,
) -> Result<u16, Real48Error> {
    if *play_seconds < 370 {
        *play_seconds = 800; // rule 1, orig: 0DB6:1B4D-1B6F
    }
    let one = Real48::from_regs(0x81, 0, 0);
    // rule 2, orig: 0DB6:1B84-1C67
    let land_worth = player.land.mul(market.land_price)?;
    let oil_worth = player.oil.mul(market.oil_price)?;
    let wealth = player.money.add(accounts.lent_total)?.sub(accounts.credit_total)?.add(market.car_value)?.add(market.house_value)?;
    let wealth = wealth.add(oil_worth)?.add(land_worth)?;
    // rule 3, orig: 0DB6:1C85-1CE4
    player.rating = if wealth.cmp(one) == Ordering::Less {
        one
    } else {
        wealth.ln()?.div(Real48::from_regs(0x82, 0, 0x4000))?.sqr()?
    };
    // rule 4, orig: 0DB6:1CF7-1E1D
    let per_year = Real48::from_i32(*play_seconds).div(Real48::from_i32(i32::from(year_number) + 1))?;
    let pace = Real48::from_regs(0x87, 0, 0x4800).div(per_year)?.add(one)?;
    let square = |n: u8| Real48::from_i32(i32::from(n) * i32::from(n));
    let score = player.rating.mul(Real48::from_regs(0x84, 0, 0x2000))?.mul(pace)?;
    let score = score.add(player.land.add(one)?.ln()?)?.add(player.oil.add(one)?.ln()?)?;
    let score = score.add(square(player.car))?.add(square(player.house_rooms))?;
    Ok(score.round()? as u16)
}

/// Rows in one table (`spec/formats.md` § .REC).
pub const TABLE_ROWS: usize = 15;

/// Characters in a stored name: `player_name[p]` is a string[10] (`spec/intro-credits.md` rule 11, 1462:182A).
pub const NAME_MAX: usize = 10;

/// The one rule of name characters (R29), shared by the name editor, the score reader and the writer: a space, an ASCII
/// letter, digit, punctuation mark or symbol, a letter of the one-column Latin, Greek and Cyrillic blocks (all of І і Ї ї Є є
/// Ґ ґ), or the apostrophes U+2019 and U+02BC. Control, format (bidi, invisible) and wide characters are not name characters.
pub fn is_name_char(c: char) -> bool {
    let one_column_letter = matches!(c, '\u{00C0}'..='\u{024F}' | '\u{0370}'..='\u{052F}' | '\u{1E00}'..='\u{1FFF}') && c.is_alphabetic();
    c == ' ' || c.is_ascii_graphic() || one_column_letter || matches!(c, '\u{2019}' | '\u{02BC}')
}

/// A name the score reader keeps and the writer may write: 1 to `NAME_MAX` characters, each `is_name_char`.
pub fn is_stored_name(name: &str) -> bool {
    (1..=NAME_MAX).contains(&name.chars().count()) && name.chars().all(is_name_char)
}

/// Characters in a stored date: the row's date is a string[8] (rule 13, 0DB6:20A5).
pub const DATE_MAX: usize = 8;

/// One row of a year's table: the 44-byte record of `spec/formats.md` § .REC.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoreRow {
    /// At most 10 characters.
    pub name: String,
    pub grobl: Real48,
    pub land: Real48,
    pub oil: Real48,
    /// Play time in seconds (LongInt).
    pub time: i32,
    pub score: u16,
    /// At most 8 characters, `D-MM-YY` or `DD-MM-YY`.
    pub date: String,
}

impl ScoreRow {
    /// The row `LoadScoreTable` fills each of the 15 with when the file does not exist (rule 11).
    pub fn placeholder() -> Self {
        // orig: 0DB6:1860-190E, name literal 0DB6:176F, date literal 0DB6:177A
        ScoreRow {
            name: String::from("**********"),
            grobl: Real48::ZERO,
            land: Real48::ZERO,
            oil: Real48::ZERO,
            time: 0,
            score: 0,
            date: String::from("DD-MM-YY"),
        }
    }

    /// A row of the table before any load: `high_score_table` is zero bytes (rule 11), so an empty name and date and zeros.
    pub fn blank() -> Self {
        ScoreRow { name: String::new(), grobl: Real48::ZERO, land: Real48::ZERO, oil: Real48::ZERO, time: 0, score: 0, date: String::new() }
    }

    /// The row is the original's empty entry in every field (R40 item 2).
    pub fn is_placeholder(&self) -> bool {
        *self == Self::placeholder()
    }

    /// The row holds a result: it is neither the empty entry nor the blank row (R40 item 2: only real entries are shown).
    pub fn is_entry(&self) -> bool {
        !self.is_placeholder() && *self != Self::blank()
    }
}

/// A year's table, rows in file order (sorted by score, descending, in every file the game writes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoreTable {
    pub rows: [ScoreRow; TABLE_ROWS],
}

impl ScoreTable {
    /// The table `LoadScoreTable` builds when the file does not exist (rule 11).
    pub fn empty() -> Self {
        ScoreTable { rows: core::array::from_fn(|_| ScoreRow::placeholder()) }
    }

    /// The table before any load: the uninitialised `high_score_table` is zero bytes (rule 11), so 15 blank rows.
    pub fn zeroed() -> Self {
        ScoreTable { rows: core::array::from_fn(|_| ScoreRow::blank()) }
    }

    /// `InsertHighScore`'s table step (rule 13, 0DB6:1F3E-20A5): `row` goes in at the first row whose score is below its own
    /// (unsigned, so an equal score stays above), the rows from there move down one and the last is lost. Returns the rank,
    /// 1 to 15, or 0 when the row is not placed and the table is unchanged.
    pub fn insert(&mut self, row: ScoreRow) -> u8 {
        let Some(k) = self.rows.iter().position(|r| r.score < row.score) else {
            return 0; // orig: 0DB6:1F3E-1F5D, `jae`
        };
        self.rows[k..].rotate_right(1); // orig: 0DB6:1F7B-1FAA, rows k..14 move down, the old row 15 comes round to k
        self.rows[k] = row; // orig: 0DB6:1FE5-20A5
        k as u8 + 1
    }
}

/// `ZeroPad2` (0DB6:167B, rule 8): `Str(n)`, with a leading '0' when that is one character.
pub fn zero_pad2(n: i32) -> String {
    let text = n.to_string(); // orig: 0DB6:169E-16CF
    if text.len() == 1 { format!("0{text}") } else { text }
}

/// `FormatHMS` (0DB6:1A80, rule 7): hours, not reduced modulo 24, then minutes and seconds, each `ZeroPad2`, joined by ':'.
pub fn format_hms(secs: i32) -> String {
    let q = secs / 60; // orig: 0DB6:1A99, `LongDivMod` truncates as `/` does
    format!("{}:{}:{}", zero_pad2(q / 60), zero_pad2(q % 60), zero_pad2(secs % 60)) // orig: 0DB6:1AAE-1B08
}

/// `TodayString` (0DB6:1E2E, rule 14) of a DOS date: `Str(day)-ZeroPad2(month)-ZeroPad2(yy)`, `yy` counted from 1900 before
/// 2000 and from 2000 after.
pub fn today_string(year: u16, month: u8, day: u8) -> String {
    let yy = if year < 2000 { i32::from(year) - 1900 } else { i32::from(year) - 2000 }; // orig: 0DB6:1E79-1E92
    format!("{day}-{}-{}", zero_pad2(i32::from(month)), zero_pad2(yy)) // orig: 0DB6:1EBF-1EDC
}

/// Rule 18 (0DB6:4196-41B6): row `row` of table `n` is highlighted when it is the last insertion's rank and `n` is
/// `year_number - 1`. That compare is a Word, so with `year_number = 0` it is `0FFFFh`, which no Byte `n` equals.
pub fn highlighted(rank: u8, row: u8, n: u8, year_number: u8) -> bool {
    rank == row && u16::from(n) == u16::from(year_number).wrapping_sub(1)
}
