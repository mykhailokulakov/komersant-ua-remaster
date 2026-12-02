//! The scripted `Rolls` fake (docs/test-strategy.md section 1). It checks method, n and value (KOM-79 QUAL 4).
use domain::real48::Real48;
use domain::rolls::Rolls;
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug)]
pub enum Draw {
    Random { n: u16, value: u16 },
    Real(Real48),
}

pub struct ScriptedRolls {
    script: VecDeque<Draw>,
    drawn: usize,
}

impl ScriptedRolls {
    pub fn new(script: &[Draw]) -> Self {
        Self { script: script.iter().copied().collect(), drawn: 0 }
    }
    fn next(&mut self, what: &str) -> Draw {
        let d = self.script.pop_front().unwrap_or_else(|| panic!("ScriptedRolls: extra draw {what} after {} draws", self.drawn));
        self.drawn += 1;
        d
    }
    /// Fails on entries not drawn. Also runs on drop, so a test cannot forget it.
    pub fn finish(&mut self) {
        let left = std::mem::take(&mut self.script);
        assert!(left.is_empty(), "ScriptedRolls: {} entries unused: {left:?}", left.len());
    }
}

impl Drop for ScriptedRolls {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            self.finish();
        }
    }
}

impl Rolls for ScriptedRolls {
    fn random(&mut self, n: u16) -> u16 {
        match self.next(&format!("random({n})")) {
            Draw::Random { n: want, value } => {
                assert_eq!(n, want, "ScriptedRolls: draw {} asked random({n}), script has random({want})", self.drawn);
                assert!(value < n || (n == 0 && value == 0), "ScriptedRolls: value {value} is not below n = {n}");
                value
            }
            Draw::Real(_) => panic!("ScriptedRolls: draw {} asked random({n}), script has random_real", self.drawn),
        }
    }
    fn random_real(&mut self) -> Real48 {
        match self.next("random_real") {
            Draw::Real(r) => {
                assert!(is_random_real(r), "ScriptedRolls: draw {} scripted {:02x?}, which RandomReal never returns", self.drawn, r.to_bytes());
                r
            }
            Draw::Random { n, .. } => panic!("ScriptedRolls: draw {} asked random_real, script has random({n})", self.drawn),
        }
    }
}

/// R28 (PR-105 QUAL 1 and 2): `RandomReal` returns `seed / 2^32` for a 32-bit seed. The seed is rebuilt from the exponent
/// (`80h - k`, `k` 0..31) and the mantissa, re-encoded as `adapter-random` does (`1462:0E65`-`0E81`), and compared byte for byte.
fn is_random_real(r: Real48) -> bool {
    let b = r.to_bytes();
    if !(0x61..=0x80).contains(&b[0]) {
        return b == [0; 6];
    }
    let m = u32::from_le_bytes([b[2], b[3], b[4], b[5]]) | 0x8000_0000;
    random_real_of(m >> (0x80 - b[0])) == r
}

/// The encoding of `OriginalRandom::random_real` (`remake/adapter-random/src/lib.rs`), which a test crate cannot depend on.
pub fn random_real_of(seed: u32) -> Real48 {
    if seed == 0 {
        return Real48::ZERO;
    }
    let k = seed.leading_zeros();
    let m = seed << k;
    Real48::from_regs(0x80 - k as u16, m as u16, (m >> 16) as u16 & 0x7FFF)
}
