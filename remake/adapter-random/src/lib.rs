//! The original generator (`1462:0E4F` Random, `1462:0E65` RandomReal, seed step `1462:0E9E`) behind `RandomSource`.
use app::ports::RandomSource;
use domain::real48::Real48;
use domain::rolls::Rolls;

pub struct OriginalRandom {
    seed: u32,
}

impl OriginalRandom {
    pub fn new(seed: u32) -> Self {
        Self { seed }
    }
    pub fn seed(&self) -> u32 {
        self.seed
    }
    /// `seed := seed * 08088405h + 1` (`1462:0E9E`-`0ED3`).
    fn step(&mut self) -> u32 {
        self.seed = self.seed.wrapping_mul(0x0808_8405).wrapping_add(1);
        self.seed
    }
}

impl Rolls for OriginalRandom {
    /// The high word of the new seed mod `n`, 0 when `n` is 0 (`1462:0E4F`-`0E62`). The seed advances either way.
    fn random(&mut self, n: u16) -> u16 {
        let high = (self.step() >> 16) as u16;
        high.checked_rem(n).unwrap_or(0)
    }

    /// The new seed as a fraction of 2^32, normalised (`1462:0E65`-`0E81`): shift left until bit 31 is set, one exponent
    /// step down from 80h per shift, then clear that bit (the hidden 1). A zero seed has no bit and gives zero.
    fn random_real(&mut self) -> Real48 {
        let seed = self.step();
        if seed == 0 {
            return Real48::ZERO;
        }
        let k = seed.leading_zeros();
        let m = seed << k;
        Real48::from_regs(0x80 - k as u16, m as u16, (m >> 16) as u16 & 0x7FFF)
    }
}

impl RandomSource for OriginalRandom {}
