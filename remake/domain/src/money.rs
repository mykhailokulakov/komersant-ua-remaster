//! `FormatMoney` (`0DB6:0B1E`, `spec/bank.md` rule 24): the number part of a money amount and which words follow it. The
//! words themselves are catalogue rows that `adapter-messages` adds (S1); this module holds no text.
use crate::real48::{Real48, Real48Error};
use crate::real48_text::str_real;
use alloc::string::String;
use core::cmp::Ordering;

/// The local `s: string[20]` of the routine.
const S_MAX: u8 = 20;

/// Which word follows the number (rule 24's branches).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Magnitude {
    /// Below 1.0E6: « грив» and the ending. `printed` is the integer the digits of `Str(|x|:6:0)` show, which picks the
    /// ending (R27; Hunt 13: 10.6 prints 11). `Str` rounds on digits made with Real48 arithmetic, so 11.5 prints 11.
    Units { printed: u32 },
    /// « млн», « млрд», « трлн», then the short unit.
    Million,
    Billion,
    Trillion,
    /// From 1.0E15: the exponent form, then the short unit.
    Exponent,
}

/// A money amount as the original prints it, before the words. Only [`format_money`] builds one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoneyText {
    number: String,
    magnitude: Magnitude,
    unit: bool,
}

impl MoneyText {
    /// The sign and the digits (in the exponent form the sign cell is part of `Str`).
    pub fn number(&self) -> &str {
        &self.number
    }
    pub fn magnitude(&self) -> Magnitude {
        self.magnitude
    }
    /// The unit flag: without it no money word is written (the « млн»-style word still is).
    pub fn unit(&self) -> bool {
        self.unit
    }
}

/// The listing's thresholds and divisors (`mov cx`, `mov si`, `mov di` before each `RealCmp`/`RealDiv`).
const MILLION: (u16, u16, u16) = (0x0094, 0x0000, 0x7424); // 1.0E6, 0DB6:0C7C, 0DB6:0CEE
const BILLION: (u16, u16, u16) = (0x009E, 0x2800, 0x6E6B); // 1.0E9, 0DB6:0CD2, 0DB6:0D90
const TRILLION: (u16, u16, u16) = (0x00A8, 0xA510, 0x68D4); // 1.0E12, 0DB6:0D74, 0DB6:0E33
const QUADRILLION: (u16, u16, u16) = (0xA0B2, 0xA931, 0x635F); // 1.0E15, 0DB6:0E17

fn real((ax, bx, dx): (u16, u16, u16)) -> Real48 {
    Real48::from_regs(ax, bx, dx)
}

/// `FormatMoney(x, with_unit)` (`0DB6:0B1E`).
pub fn format_money(x: Real48, with_unit: bool) -> Result<MoneyText, Real48Error> {
    let mut b = x.to_bytes();
    let negative = x.cmp(Real48::ZERO) == Ordering::Less; // orig: 0DB6:0B3C
    b[5] &= 0x7F; // orig: 0DB6:0B55
    let a = Real48::from_bytes(b);
    let sign = if negative { "-" } else { "" }; // orig: DS:018A
    let below = |limit: Real48| a.cmp(limit) == Ordering::Less;
    let (million, billion, trillion) = (real(MILLION), real(BILLION), real(TRILLION));
    let scaled = |div: Real48, magnitude| -> Result<MoneyText, Real48Error> {
        let s = str_real(a.div(div)?, 6, 3, S_MAX)?; // orig: 0DB6:0D0D
        Ok(MoneyText { number: [sign, &s].concat(), magnitude, unit: with_unit })
    };
    if below(million) {
        // orig: 0DB6:0B67-0DB6:0B7A, 0DB6:0C8B-0DB6:0CC1
        let s = str_real(a, 6, 0, S_MAX)?;
        let printed = s.bytes().filter(u8::is_ascii_digit).fold(0, |n, d| n * 10 + u32::from(d - b'0'));
        Ok(MoneyText { number: [sign, &s].concat(), magnitude: Magnitude::Units { printed }, unit: with_unit })
    } else if below(billion) {
        scaled(million, Magnitude::Million) // orig: 0DB6:0CD2-0DB6:0D46
    } else if below(trillion) {
        scaled(billion, Magnitude::Billion) // orig: 0DB6:0D74-0DB6:0DE9
    } else if below(real(QUADRILLION)) {
        scaled(trillion, Magnitude::Trillion) // orig: 0DB6:0E17-0DB6:0E8C
    } else {
        // orig: 0DB6:0EB1-0DB6:0F5E. `Pos('E')` is always 14 in `Str(x:17:-1)` (bank 24), so only the `Copy` branch runs.
        let s = str_real(x, 17, -1, S_MAX)?;
        let number = [&s[..7], &s[13..]].concat();
        Ok(MoneyText { number, magnitude: Magnitude::Exponent, unit: with_unit })
    }
}
