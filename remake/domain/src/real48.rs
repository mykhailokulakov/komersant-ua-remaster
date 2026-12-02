//! Turbo Pascal 6-byte `Real`, bit-exact with the original SYSTEM routines (`re/decomp/rtl.md`).
//!
//! Memory order is exponent, then mantissa low byte first; sign is bit 7 of byte 5; the mantissa has an implied top bit;
//! exponent 0 is zero (no denormals). The register view is `ax` = bytes 0-1, `bx` = bytes 2-3, `dx` = bytes 4-5.
//! No `f64` takes part in any operation: every routine is a port of the listing, step by step. `to_f64` is for display.
//! Each function names the routine it ports (R13 addresses, segment `1462`). The original halts with a runtime error
//! where these return `Real48Error`.
use core::cmp::Ordering;

const MASK48: u64 = (1 << 48) - 1;

/// What the original reports as a runtime error (`rtl.md` Conventions).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Real48Error {
    /// 205, float overflow.
    Overflow,
    /// 200, division by zero.
    DivZero,
    /// 207, invalid float operation (`Round`/`Trunc` out of range, `Ln` of a value that is not above zero).
    Invalid,
}

impl Real48Error {
    pub fn code(self) -> u16 {
        match self {
            Real48Error::Overflow => 205,
            Real48Error::DivZero => 200,
            Real48Error::Invalid => 207,
        }
    }
}

/// `Default` is the zero bytes, 0.0, as the image's zeroed data segment holds it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Real48([u8; 6]);

impl Real48 {
    pub const ZERO: Real48 = Real48([0; 6]);

    pub fn from_bytes(bytes: [u8; 6]) -> Self {
        Real48(bytes)
    }

    /// The three register immediates the compiler loads (`mov ax`, `mov bx`, `mov dx`).
    pub fn from_regs(ax: u16, bx: u16, dx: u16) -> Self {
        let (a, b, d) = (ax.to_le_bytes(), bx.to_le_bytes(), dx.to_le_bytes());
        Real48([a[0], a[1], b[0], b[1], d[0], d[1]])
    }

    pub fn to_bytes(self) -> [u8; 6] {
        self.0
    }

    /// Exact conversion, as `tools/real48.py` decodes. Display and tests only.
    pub fn to_f64(self) -> f64 {
        let e = self.0[0] as u64;
        if e == 0 {
            return 0.0;
        }
        let m = u64::from_le_bytes([self.0[1], self.0[2], self.0[3], self.0[4], self.0[5], 0, 0, 0]);
        let sign = (m >> 39) & 1;
        let frac = m & ((1 << 39) - 1);
        f64::from_bits(sign << 63 | (e + 894) << 52 | frac << 13)
    }

    fn exp(self) -> u8 {
        self.0[0]
    }

    fn negative(self) -> bool {
        self.0[5] & 0x80 != 0
    }

    /// 48-bit register image `dx:bx:ah:00` with the implied top bit set.
    fn mant(self) -> u64 {
        let b = self.0;
        (u64::from(b[5] | 0x80) << 40) | u64::from(b[4]) << 32 | u64::from(b[3]) << 24 | u64::from(b[2]) << 16 | u64::from(b[1]) << 8
    }

    /// Rebuilds the bytes from a 48-bit mantissa image, an exponent and a sign byte (`0706`-`070B`).
    fn pack(m: u64, exp: u8, sign: u8) -> Self {
        Real48([exp, (m >> 8) as u8, (m >> 16) as u8, (m >> 24) as u8, (m >> 32) as u8, ((m >> 40) as u8 & 0x7F) | sign])
    }

    /// `System.RealAdd` `1462:0992`, core `1462:068E`.
    pub fn add(self, rhs: Real48) -> Result<Real48, Real48Error> {
        add_core(self, rhs)
    }

    /// `System.RealSub` `1462:0998`, core `1462:068A`: the second operand's sign flips first, even when it is zero.
    pub fn sub(self, rhs: Real48) -> Result<Real48, Real48Error> {
        let mut r = rhs;
        r.0[5] ^= 0x80;
        add_core(self, r)
    }

    /// `System.RealMul` `1462:09A4`, core `1462:0751`.
    pub fn mul(self, rhs: Real48) -> Result<Real48, Real48Error> {
        mul_core(self, rhs)
    }

    /// `System.RealSqr` `1462:099E`: the operand copied into the second register set, then `RealMul`.
    pub fn sqr(self) -> Result<Real48, Real48Error> {
        mul_core(self, self)
    }

    /// `System.RealDiv` `1462:09AA`, core `1462:0856`. A zero divisor is 200 even for a zero dividend.
    pub fn div(self, rhs: Real48) -> Result<Real48, Real48Error> {
        if rhs.exp() == 0 {
            return Err(Real48Error::DivZero);
        }
        div_core(self, rhs)
    }

    /// `System.RealCmp` `1462:09B4`, core `1462:08CD`. Zero has equal exponent 0 whatever its mantissa bytes.
    pub fn cmp(self, rhs: Real48) -> Ordering {
        if self.negative() != rhs.negative() {
            return if self.negative() { Ordering::Less } else { Ordering::Greater };
        }
        let key = |r: Real48| (r.0[0], r.0[5], r.0[4], r.0[3], r.0[2], r.0[1]);
        let o = if self.exp() != rhs.exp() {
            self.exp().cmp(&rhs.exp())
        } else if self.exp() == 0 {
            Ordering::Equal
        } else {
            key(self).cmp(&key(rhs))
        };
        if self.negative() {
            o.reverse()
        } else {
            o
        }
    }

    /// `System.LongToReal` `1462:09B8`, core `1462:08F7`. Exact, no rounding.
    pub fn from_i32(n: i32) -> Real48 {
        if n == 0 {
            return Real48::ZERO;
        }
        let mag = n.unsigned_abs();
        let lz = mag.leading_zeros();
        let m = u64::from(mag << lz) << 16;
        Real48::pack(m, (0xA0 - lz) as u8, if n < 0 { 0x80 } else { 0 })
    }

    /// `System.RealRound` `1462:09C4`, core `1462:0936`: to nearest, a tie goes away from zero.
    pub fn round(self) -> Result<i32, Real48Error> {
        to_long(self, true)
    }

    /// `System.RealTrunc` `1462:09BC`, core `1462:0936`: toward zero. The game does not call it.
    pub fn trunc(self) -> Result<i32, Real48Error> {
        to_long(self, false)
    }

    /// `System.Ln` `1462:0B66`: `ln m = 2 * atanh((y - 1) / (y + 1)) + ln2 / 2` with `y = m / sqrt 2`, plus `e * ln2`.
    pub fn ln(self) -> Result<Real48, Real48Error> {
        if self.exp() == 0 || self.negative() {
            return Err(Real48Error::Invalid);
        }
        // Nothing below can overflow: the operands are bounded by the reduction, so the unchecked ops of the listing
        // cannot set their carry.
        let ok = |r: Result<Real48, Real48Error>| r.unwrap_or(Real48::ZERO);
        let e = self.exp().wrapping_sub(0x81) as i8;
        let m = Real48([0x81, self.0[1], self.0[2], self.0[3], self.0[4], self.0[5]]);
        let y = ok(mul_core(m, Real48::from_regs(0xFB80, 0xF333, 0x3504)));
        let one = Real48::from_regs(0x0081, 0, 0);
        let minus_one = Real48::from_regs(0x0081, 0, 0x8000);
        let sum = ok(add_core(one, y));
        let diff = ok(add_core(minus_one, y));
        let s = ok(div_core(diff, sum));
        let z = ok(mul_core(s, s));
        let mut acc = LN_COEFF[0];
        acc = ok(mul_core(acc, z));
        for c in &LN_COEFF[1..] {
            acc = ok(add_core(acc, *c));
            acc = ok(mul_core(acc, z));
        }
        acc = ok(add_core(acc, one));
        let mut t = ok(mul_core(acc, s));
        t.0[0] = t.0[0].wrapping_add(1);
        let ln_m = ok(add_core(t, Real48::from_regs(0xD27F, 0x17F7, 0x3172)));
        let e_ln2 = ok(mul_core(Real48::from_i32(i32::from(e)), Real48::from_regs(0xD280, 0x17F7, 0x3172)));
        let r = ok(add_core(e_ln2, ln_m));
        Ok(if r.exp() < 0x67 { Real48::ZERO } else { r })
    }
}

/// The six coefficients at `1462:0BEB`: 1/13, 1/11, 1/9, 1/7, 1/5, 1/3.
const LN_COEFF: [Real48; 6] = [
    Real48([0x7D, 0x8A, 0x9D, 0xD8, 0x89, 0x1D]),
    Real48([0x7D, 0xE9, 0xA2, 0x8B, 0x2E, 0x3A]),
    Real48([0x7D, 0x8E, 0xE3, 0x38, 0x8E, 0x63]),
    Real48([0x7E, 0x49, 0x92, 0x24, 0x49, 0x12]),
    Real48([0x7E, 0xCD, 0xCC, 0xCC, 0xCC, 0x4C]),
    Real48([0x7F, 0xAB, 0xAA, 0xAA, 0xAA, 0x2A]),
];

/// `1462:068E`. Rounding adds 0x80 to the guard byte (half up, `06FB`); the alignment shift drops bits (no sticky bit).
fn add_core(a: Real48, b: Real48) -> Result<Real48, Real48Error> {
    if b.exp() == 0 {
        return Ok(a);
    }
    if a.exp() == 0 {
        return Ok(b);
    }
    let (a, b) = if a.exp() > b.exp() { (b, a) } else { (a, b) };
    let diff = b.exp() - a.exp();
    if diff >= 0x28 {
        return Ok(b);
    }
    let mut sign = a.0[5] & 0x80;
    let mut exp = b.exp();
    let (sa, sb) = (a.mant() >> diff, b.mant());
    let mut m;
    if (a.0[5] ^ b.0[5]) & 0x80 == 0 {
        m = sa + sb;
        if m >> 48 != 0 {
            m = ((m & MASK48) >> 1) | 1 << 47;
            exp = exp.wrapping_add(1);
            if exp == 0 {
                return Err(Real48Error::Overflow);
            }
        }
    } else {
        if sa >= sb {
            m = sa - sb;
        } else {
            m = sb - sa;
            sign ^= 0x80;
        }
        if m == 0 {
            return Ok(Real48::ZERO);
        }
        while m >> 47 == 0 {
            m = (m << 1) & MASK48;
            exp = exp.wrapping_sub(1);
            if exp == 0 {
                return Ok(Real48::ZERO);
            }
        }
    }
    m += 0x80;
    if m >> 48 != 0 {
        m = 1 << 47;
        exp = exp.wrapping_add(1);
        if exp == 0 {
            return Err(Real48Error::Overflow);
        }
    }
    Ok(Real48::pack(m, exp, sign))
}

/// `1462:0751`. The general case is the full 40 x 40 bit product cut at bit 32 (`07A7`-`081B` add every partial
/// product). When one mantissa has zero low 24 bits (`0773`-`0788`) the listing multiplies the high word by the other
/// mantissa and uses only the high byte of that word times the other's low byte, so the last bit can differ from the
/// full product (see `tests/real48.rs`).
fn mul_core(a: Real48, b: Real48) -> Result<Real48, Real48Error> {
    if a.exp() == 0 || b.exp() == 0 {
        return Ok(Real48::ZERO);
    }
    let sign: u16 = if (a.0[5] ^ b.0[5]) & 0x80 != 0 { 0x80 } else { 0 };
    let sum = u16::from(a.exp()) + u16::from(b.exp());
    let cx = ((sign + (sum >> 8)) << 8) | (sum & 0xFF);
    let top = |r: Real48| u64::from(u16::from_le_bytes([r.0[4], r.0[5] | 0x80]));
    let mid = |r: Real48| u64::from(u16::from_le_bytes([r.0[2], r.0[3]]));
    let short = |r: Real48| r.0[1] == 0 && r.0[2] == 0 && r.0[3] == 0;
    let fast = |s: Real48, o: Real48| (top(s) * top(o) << 16) + top(s) * mid(o) + (top(s) >> 8) * u64::from(o.0[1]);
    let r = if short(a) {
        fast(a, b)
    } else if short(b) {
        fast(b, a)
    } else {
        ((u128::from(a.mant()) * u128::from(b.mant())) >> 48) as u64
    };
    let (mut r, mut cx) = (r, cx);
    if r >> 47 == 0 {
        r = (r << 1) & MASK48;
        cx = cx.wrapping_sub(1);
    }
    finish(r, cx.wrapping_sub(0x8081))
}

/// `1462:0856`: restoring division, 16 + 16 + 10 quotient bits stored inverted, then the shared tail `0834`.
fn div_core(a: Real48, b: Real48) -> Result<Real48, Real48Error> {
    if a.exp() == 0 {
        return Ok(Real48::ZERO);
    }
    let sign: u16 = if (a.0[5] ^ b.0[5]) & 0x80 != 0 { 0x80 } else { 0 };
    let diff = a.exp().wrapping_sub(b.exp());
    let borrow = u16::from(a.exp() < b.exp());
    let cx = ((sign.wrapping_sub(borrow)) << 8) | u16::from(diff);
    let v = b.mant() >> 8;
    let mut d = a.mant() >> 8;
    let mut q = [0u16; 3];
    let mut overflow = false;
    for (g, bits) in [16u32, 16, 10].into_iter().enumerate() {
        for _ in 0..bits {
            let bit = if overflow {
                d = d.wrapping_sub(v) & ((1 << 40) - 1);
                0
            } else if d >= v {
                d -= v;
                0
            } else {
                1
            };
            q[g] = (q[g] << 1) | bit;
            d <<= 1;
            overflow = d >> 40 != 0;
            d &= (1 << 40) - 1;
        }
    }
    let (ax, bx, dx) = (!(q[2] << 6), !q[1], !q[0]);
    let mut r = u64::from(dx) << 32 | u64::from(bx) << 16 | u64::from(ax);
    let mut cx = cx;
    if dx & 0x8000 == 0 {
        r = (r << 1) & MASK48;
        cx = cx.wrapping_sub(1);
    }
    finish(r, cx.wrapping_add(0x8080))
}

/// The tail `1462:0834`: round at the guard byte, then the exponent and sign come out of `cx`.
fn finish(mut r: u64, mut cx: u16) -> Result<Real48, Real48Error> {
    r += 0x80;
    if r >> 48 != 0 {
        r = 1 << 47;
        cx = cx.wrapping_add(1);
    }
    if cx & 0x4000 != 0 {
        return Ok(Real48::ZERO);
    }
    cx = cx.wrapping_add(1);
    if cx & 0x100 != 0 {
        return Err(Real48Error::Overflow);
    }
    let mut b = Real48::pack(r, cx as u8, 0);
    b.0[5] = ((r >> 40) as u8) ^ (cx >> 8) as u8;
    Ok(b)
}

/// `1462:0936`: shift the top 32 mantissa bits right by `0xA0 - exponent`; the bit shifted out last rounds.
fn to_long(x: Real48, round: bool) -> Result<i32, Real48Error> {
    let e = x.exp();
    if e > 0x9F {
        return Err(Real48Error::Invalid);
    }
    let n = 0xA0 - u32::from(e);
    if n > 0x20 {
        return Ok(0);
    }
    let v = (x.mant() >> 16) as u32;
    let mut mag = if n == 32 { 0 } else { v >> n };
    if round && (u64::from(v) >> (n - 1)) & 1 == 1 {
        mag += 1;
        if mag >> 31 != 0 {
            return Err(Real48Error::Invalid);
        }
    }
    Ok(if x.negative() { -(mag as i32) } else { mag as i32 })
}
