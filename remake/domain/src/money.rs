use crate::real48::{Real48, Real48Error};
use crate::real48_text::str_real;
use alloc::string::String;
use core::cmp::Ordering;

const S_MAX: u8 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Magnitude {
    Units { printed: u32 },
    Million,
    Billion,
    Trillion,
    Exponent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoneyText {
    number: String,
    magnitude: Magnitude,
    unit: bool,
}

impl MoneyText {
    pub fn number(&self) -> &str {
        &self.number
    }
    pub fn magnitude(&self) -> Magnitude {
        self.magnitude
    }
    pub fn unit(&self) -> bool {
        self.unit
    }
}

const MILLION: (u16, u16, u16) = (0x0094, 0x0000, 0x7424);
const BILLION: (u16, u16, u16) = (0x009E, 0x2800, 0x6E6B);
const TRILLION: (u16, u16, u16) = (0x00A8, 0xA510, 0x68D4);
const QUADRILLION: (u16, u16, u16) = (0xA0B2, 0xA931, 0x635F);

fn real((ax, bx, dx): (u16, u16, u16)) -> Real48 {
    Real48::from_regs(ax, bx, dx)
}

pub fn format_money(x: Real48, with_unit: bool) -> Result<MoneyText, Real48Error> {
    let mut b = x.to_bytes();
    let negative = x.cmp(Real48::ZERO) == Ordering::Less;
    b[5] &= 0x7F;
    let a = Real48::from_bytes(b);
    let sign = if negative { "-" } else { "" };
    let below = |limit: Real48| a.cmp(limit) == Ordering::Less;
    let (million, billion, trillion) = (real(MILLION), real(BILLION), real(TRILLION));
    let scaled = |div: Real48, magnitude| -> Result<MoneyText, Real48Error> {
        let s = str_real(a.div(div)?, 6, 3, S_MAX)?;
        Ok(MoneyText { number: [sign, &s].concat(), magnitude, unit: with_unit })
    };
    if below(million) {
        let s = str_real(a, 6, 0, S_MAX)?;
        let printed = s.bytes().filter(u8::is_ascii_digit).fold(0, |n, d| n * 10 + u32::from(d - b'0'));
        Ok(MoneyText { number: [sign, &s].concat(), magnitude: Magnitude::Units { printed }, unit: with_unit })
    } else if below(billion) {
        scaled(million, Magnitude::Million)
    } else if below(trillion) {
        scaled(billion, Magnitude::Billion)
    } else if below(real(QUADRILLION)) {
        scaled(trillion, Magnitude::Trillion)
    } else {
        let s = str_real(x, 17, -1, S_MAX)?;
        let number = [&s[..7], &s[13..]].concat();
        Ok(MoneyText { number, magnitude: Magnitude::Exponent, unit: with_unit })
    }
}
