use crate::real48::{Real48, Real48Error};
use alloc::string::String;
use alloc::vec::Vec;

const MASK48: u64 = (1 << 48) - 1;
const POW10_TABLE: [[u8; 6]; 10] = [
    [0x81, 0x00, 0x00, 0x00, 0x00, 0x00],
    [0x8e, 0x00, 0x00, 0x00, 0x40, 0x1c],
    [0x9b, 0x00, 0x00, 0x20, 0xbc, 0x3e],
    [0xa8, 0x00, 0x10, 0xa5, 0xd4, 0x68],
    [0xb6, 0x04, 0xbf, 0xc9, 0x1b, 0x0e],
    [0xc3, 0xac, 0xc5, 0xeb, 0x78, 0x2d],
    [0xd0, 0xcd, 0xce, 0x1b, 0xc2, 0x53],
    [0xde, 0xf9, 0x78, 0x39, 0x3f, 0x01],
    [0xeb, 0x2b, 0xa8, 0xad, 0xc5, 0x1d],
    [0xf8, 0xc9, 0x7b, 0xce, 0x97, 0x40],
];
const SCALE_LIMIT: i8 = 38;
const DIGITS: usize = 12;
const DECIMALS_LIMIT: i16 = 11;
const SIGN: u8 = 0x80;
const MAX_STRING: usize = 255;

fn mant48(b: [u8; 6]) -> u64 {
    (u64::from(b[5] | SIGN) << 40) | (u64::from(b[4]) << 32) | (u64::from(b[3]) << 24) | (u64::from(b[2]) << 16) | (u64::from(b[1]) << 8)
}

fn mul10(x: Real48) -> Option<Real48> {
    let b = x.to_bytes();
    if b[0] == 0 {
        return Some(x);
    }
    let mut exp = u16::from(b[0]);
    let m = mant48(b);
    let mut s = (m >> 2) + m;
    if s >> 48 != 0 {
        s = (s & MASK48) >> 1 | 1 << 47;
        exp += 1;
    }
    s &= MASK48;
    s += 0x80;
    if s >> 48 != 0 {
        s = (s & 0xFFFF_FFFF) | 0x8000 << 32;
        exp += 1;
    }
    exp += 3;
    if exp > 0xFF {
        return None;
    }
    Some(Real48::from_bytes([exp as u8, (s >> 8) as u8, (s >> 16) as u8, (s >> 24) as u8, (s >> 32) as u8, ((s >> 40) as u8) & 0x7F]))
}

struct ScaleFailed;

fn scale(x: Real48, n: i8) -> Result<Real48, ScaleFailed> {
    if !(-SCALE_LIMIT..=SCALE_LIMIT).contains(&n) {
        return Err(ScaleFailed);
    }
    let k = n.unsigned_abs();
    let mut t = Real48::from_bytes(POW10_TABLE[usize::from(k >> 2)]);
    for _ in 0..k & 3 {
        t = mul10(t).ok_or(ScaleFailed)?;
    }
    let r = if n < 0 { x.div(t) } else { x.mul(t) };
    r.map_err(|_| ScaleFailed)
}

struct Digits {
    ascii: [u8; DIGITS + 1],
    exp: i16,
}

fn digits_of(x: Real48) -> Result<Digits, Real48Error> {
    let mut b = x.to_bytes();
    if b[0] == 0 {
        let mut ascii = [b'0'; DIGITS + 1];
        ascii[DIGITS] = 0;
        return Ok(Digits { ascii, exp: 0 });
    }
    b[5] &= 0x7F;
    let guess = i16::from(b[0].wrapping_sub(0x80) as i8) * 0x4D + 5;
    let mut exp = i16::from((guess >> 8) as i8);
    if exp == -0x27 {
        exp += 1;
    }
    let mut v = scale(Real48::from_bytes(b), (-exp) as i8).unwrap_or(Real48::from_bytes(b));
    if v.to_bytes()[0] < 0x81 {
        v = mul10(v).ok_or(Real48Error::Overflow)?;
        exp -= 1;
    }
    let shift = 0x84u8.wrapping_sub(v.to_bytes()[0]);
    let mut m = if shift >= 48 { 0 } else { mant48(v.to_bytes()) >> shift };
    let mut ascii = [0u8; DIGITS + 1];
    for d in ascii.iter_mut().take(DIGITS) {
        *d = b'0' + (m >> 44) as u8;
        m = ((m & ((1 << 44) - 1)) * 10) & MASK48;
    }
    Ok(Digits { ascii, exp })
}

impl Digits {
    fn round_to(&mut self, places: Option<usize>) {
        let Some(si) = places else {
            self.ascii[0] = 0;
            return;
        };
        let si = si.min(DIGITS - 1);
        let up = self.ascii[si] >= b'5';
        self.ascii[si] = 0;
        if !up {
            return;
        }
        for k in (0..si).rev() {
            self.ascii[k] += 1;
            if self.ascii[k] <= b'9' {
                return;
            }
            self.ascii[k] = 0;
        }
        self.ascii[0] = b'1';
        self.ascii[1] = 0;
        self.exp += 1;
    }

    fn next(&mut self, at: &mut usize) -> u8 {
        match self.ascii[*at] {
            0 => b'0',
            c => {
                *at += 1;
                c
            }
        }
    }
}

fn format_core(x: Real48, decimals: i16) -> Result<Vec<u8>, Real48Error> {
    let d = decimals.clamp(-DECIMALS_LIMIT, DECIMALS_LIMIT);
    let negative = x.to_bytes()[5] & SIGN != 0;
    let mut g = digits_of(x)?;
    let kept = if d >= 0 { i32::from(d) + i32::from(g.exp) + 1 } else { -i32::from(d) };
    g.round_to(usize::try_from(kept).ok());
    let mut out = Vec::new();
    let mut at = 0;
    if d >= 0 {
        fixed(&mut out, &mut g, &mut at, negative, d);
    } else {
        exponent_form(&mut out, &mut g, &mut at, negative, d);
    }
    Ok(out)
}

fn fixed(out: &mut Vec<u8>, g: &mut Digits, at: &mut usize, negative: bool, d: i16) {
    if negative {
        out.push(b'-');
    }
    if g.exp < 0 {
        out.push(b'0');
    } else {
        for _ in 0..=g.exp {
            out.push(g.next(at));
        }
    }
    if d == 0 {
        return;
    }
    out.push(b'.');
    let zeros = usize::try_from(-1 - i32::from(g.exp)).unwrap_or(0).min(usize::try_from(d).unwrap_or(0));
    out.extend(core::iter::repeat_n(b'0', zeros));
    for _ in 0..usize::try_from(d).unwrap_or(0) - zeros {
        out.push(g.next(at));
    }
}

fn exponent_form(out: &mut Vec<u8>, g: &mut Digits, at: &mut usize, negative: bool, d: i16) {
    out.push(if negative { b'-' } else { b' ' });
    out.push(g.next(at));
    if d != -1 {
        out.push(b'.');
        for _ in 0..-d - 1 {
            out.push(g.next(at));
        }
    }
    out.push(b'E');
    out.push(if g.exp < 0 { b'-' } else { b'+' });
    let e = g.exp.unsigned_abs();
    out.push(b'0' + (e / 10) as u8);
    out.push(b'0' + (e % 10) as u8);
}

pub fn str_real(x: Real48, width: i16, decimals: i16, max_len: u8) -> Result<String, Real48Error> {
    let decimals = if decimals < 0 { 6i16.wrapping_sub(width).min(-2) } else { decimals };
    let text = format_core(x, decimals)?;
    let limit = usize::from(max_len);
    let text = &text[..text.len().min(limit)];
    let padded = usize::try_from(width).unwrap_or(0).min(limit);
    let pad = padded.saturating_sub(text.len());
    Ok(core::iter::repeat_n(' ', pad).chain(text.iter().map(|&c| char::from(c))).collect())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValError {
    pub position: u16,
}

struct Cursor<'a> {
    s: &'a [u8],
    at: usize,
}

impl Cursor<'_> {
    fn peek(&self) -> Option<u8> {
        self.s.get(self.at).copied()
    }

    fn position(&self) -> u16 {
        (self.at + 1) as u16
    }
}

fn digit_run(c: &mut Cursor, acc: &mut Real48) -> Result<i16, ()> {
    let mut count = 0;
    while let Some(ch) = c.peek().filter(u8::is_ascii_digit) {
        c.at += 1;
        count += 1;
        let ten = mul10(*acc).ok_or(())?;
        *acc = ten.add(Real48::from_i32(i32::from(ch - b'0'))).map_err(|_| ())?;
    }
    Ok(count)
}

fn long_value(c: &mut Cursor) -> Result<i32, ()> {
    let negative = c.peek() == Some(b'-');
    if matches!(c.peek(), Some(b'+' | b'-')) {
        c.at += 1;
    }
    c.peek().ok_or(())?;
    let mut v: u32 = 0;
    if c.peek() == Some(b'$') {
        c.at += 1;
        c.peek().ok_or(())?;
        while let Some(h) = c.peek().and_then(|b| char::from(b.to_ascii_uppercase()).to_digit(16)) {
            if v >> 28 != 0 {
                return Err(());
            }
            v = v << 4 | h;
            c.at += 1;
        }
    } else {
        while let Some(d) = c.peek().and_then(|b| char::from(b).to_digit(10)) {
            if v & 0xF000_0000 != 0 {
                return Err(());
            }
            v = v * 10 + d;
            if v >> 31 != 0 {
                return Err(());
            }
            c.at += 1;
        }
    }
    Ok(if negative { v.wrapping_neg() as i32 } else { v as i32 })
}

fn parse(c: &mut Cursor) -> Result<Real48, ()> {
    let negative = c.peek() == Some(b'-');
    if matches!(c.peek(), Some(b' ' | b'+' | b'-')) {
        c.at += 1;
    }
    let mut acc = Real48::ZERO;
    let mut exp10: i16 = 0;
    let int_digits = digit_run(c, &mut acc)?;
    if int_digits == 0 || c.peek() == Some(b'.') {
        if c.peek() != Some(b'.') {
            return Err(());
        }
        c.at += 1;
        exp10 = -digit_run(c, &mut acc)?;
    }
    if matches!(c.peek(), Some(b'E' | b'e')) {
        c.at += 1;
        let n = long_value(c)?;
        exp10 = exp10.wrapping_add(n as i16);
        if i32::from(n as i16) != n || !(-63..=63).contains(&n) {
            return Err(());
        }
    }
    finish_scale(acc, exp10 as i8, negative)
}

fn finish_scale(acc: Real48, n: i8, negative: bool) -> Result<Real48, ()> {
    let mut v = acc;
    let mut n = n;
    if n < -36 {
        v = scale(v, -36).map_err(|_| ())?;
        n = n.wrapping_add(36);
    }
    let v = scale(v, n).map_err(|_| ())?;
    let mut b = v.to_bytes();
    if b[0] != 0 && negative {
        b[5] |= SIGN;
    }
    Ok(Real48::from_bytes(b))
}

pub fn val_long(s: &[u8]) -> Result<i32, ValError> {
    if s.len() > MAX_STRING {
        return Err(ValError { position: MAX_STRING as u16 + 1 });
    }
    let mut c = Cursor { s, at: s.iter().take_while(|&&b| b == b' ').count() };
    let v = long_value(&mut c).map_err(|()| ValError { position: c.position() })?;
    if c.at < s.len() {
        return Err(ValError { position: c.position() });
    }
    Ok(v)
}

pub fn val_real(s: &[u8]) -> Result<Real48, ValError> {
    if s.len() > MAX_STRING {
        return Err(ValError { position: MAX_STRING as u16 + 1 });
    }
    let skipped = s.iter().take_while(|&&b| b == b' ').count();
    let mut c = Cursor { s, at: skipped };
    let fail = |c: &Cursor| ValError { position: c.position() };
    let v = parse(&mut c).map_err(|()| fail(&c))?;
    if c.at < s.len() {
        return Err(fail(&c));
    }
    Ok(v)
}
