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
    fn step(&mut self) -> u32 {
        self.seed = self.seed.wrapping_mul(0x0808_8405).wrapping_add(1);
        self.seed
    }
}

impl Rolls for OriginalRandom {
    fn random(&mut self, n: u16) -> u16 {
        let high = (self.step() >> 16) as u16;
        high.checked_rem(n).unwrap_or(0)
    }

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
