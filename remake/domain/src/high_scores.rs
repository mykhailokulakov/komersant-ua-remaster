use crate::bank::Accounts;
use crate::market::Market;
use crate::real48::{Real48, Real48Error};
use crate::start::Player;
use alloc::format;
use alloc::string::{String, ToString};
use core::cmp::Ordering;

pub fn compute_score(
    player: &mut Player,
    accounts: &Accounts,
    market: &Market,
    play_seconds: &mut i32,
    year_number: u8,
) -> Result<u16, Real48Error> {
    if *play_seconds < 370 {
        *play_seconds = 800;
    }
    let one = Real48::from_regs(0x81, 0, 0);
    let land_worth = player.land.mul(market.land_price)?;
    let oil_worth = player.oil.mul(market.oil_price)?;
    let wealth = player.money.add(accounts.lent_total)?.sub(accounts.credit_total)?.add(market.car_value)?.add(market.house_value)?;
    let wealth = wealth.add(oil_worth)?.add(land_worth)?;
    player.rating = if wealth.cmp(one) == Ordering::Less {
        one
    } else {
        wealth.ln()?.div(Real48::from_regs(0x82, 0, 0x4000))?.sqr()?
    };
    let per_year = Real48::from_i32(*play_seconds).div(Real48::from_i32(i32::from(year_number) + 1))?;
    let pace = Real48::from_regs(0x87, 0, 0x4800).div(per_year)?.add(one)?;
    let square = |n: u8| Real48::from_i32(i32::from(n) * i32::from(n));
    let score = player.rating.mul(Real48::from_regs(0x84, 0, 0x2000))?.mul(pace)?;
    let score = score.add(player.land.add(one)?.ln()?)?.add(player.oil.add(one)?.ln()?)?;
    let score = score.add(square(player.car))?.add(square(player.house_rooms))?;
    Ok(score.round()? as u16)
}

pub const TABLE_ROWS: usize = 15;

pub const NAME_MAX: usize = 10;

pub fn is_name_char(c: char) -> bool {
    let one_column_letter = matches!(c, '\u{00C0}'..='\u{024F}' | '\u{0370}'..='\u{052F}' | '\u{1E00}'..='\u{1FFF}') && c.is_alphabetic();
    c == ' ' || c.is_ascii_graphic() || one_column_letter || matches!(c, '\u{2019}' | '\u{02BC}')
}

pub fn is_stored_name(name: &str) -> bool {
    (1..=NAME_MAX).contains(&name.chars().count()) && name.chars().all(is_name_char)
}

pub const DATE_MAX: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShippedPlayer {
    Roman,
    Viktor,
    Boris,
    Vitalii,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoreRow {
    pub name: String,
    pub grobl: Real48,
    pub land: Real48,
    pub oil: Real48,
    pub time: i32,
    pub score: u16,
    pub date: String,
    pub shipped: Option<ShippedPlayer>,
}

impl ScoreRow {
    pub fn placeholder() -> Self {
        ScoreRow {
            name: String::from("**********"),
            grobl: Real48::ZERO,
            land: Real48::ZERO,
            oil: Real48::ZERO,
            time: 0,
            score: 0,
            date: String::from("DD-MM-YY"),
            shipped: None,
        }
    }

    pub fn blank() -> Self {
        ScoreRow { name: String::new(), grobl: Real48::ZERO, land: Real48::ZERO, oil: Real48::ZERO, time: 0, score: 0, date: String::new(), shipped: None }
    }

    pub fn is_placeholder(&self) -> bool {
        *self == Self::placeholder()
    }

    pub fn is_entry(&self) -> bool {
        !self.is_placeholder() && *self != Self::blank()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoreTable {
    pub rows: [ScoreRow; TABLE_ROWS],
}

impl ScoreTable {
    pub fn empty() -> Self {
        ScoreTable { rows: core::array::from_fn(|_| ScoreRow::placeholder()) }
    }

    pub fn zeroed() -> Self {
        ScoreTable { rows: core::array::from_fn(|_| ScoreRow::blank()) }
    }

    pub fn insert(&mut self, row: ScoreRow) -> u8 {
        let Some(k) = self.rows.iter().position(|r| r.score < row.score) else {
            return 0;
        };
        self.rows[k..].rotate_right(1);
        self.rows[k] = row;
        k as u8 + 1
    }
}

pub fn zero_pad2(n: i32) -> String {
    let text = n.to_string();
    if text.len() == 1 { format!("0{text}") } else { text }
}

pub fn format_hms(secs: i32) -> String {
    let q = secs / 60;
    format!("{}:{}:{}", zero_pad2(q / 60), zero_pad2(q % 60), zero_pad2(secs % 60))
}

pub fn today_string(year: u16, month: u8, day: u8) -> String {
    let yy = if year < 2000 { i32::from(year) - 1900 } else { i32::from(year) - 2000 };
    format!("{day}-{}-{}", zero_pad2(i32::from(month)), zero_pad2(yy))
}

pub fn highlighted(rank: u8, rank_table: u8, row: u8, n: u8, year_number: u8) -> bool {
    rank == row && n == rank_table && u16::from(n) == u16::from(year_number).wrapping_sub(1)
}

pub fn title_year(n: u8) -> u16 {
    if n == u8::MAX { 1999 } else { 2000 + u16::from(n) }
}
