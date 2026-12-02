//! The two draws the original's generator offers (`1462:0E4F`, `1462:0E65`). The domain only asks; `adapter-random` answers
//! with the original LCG and tests answer with a scripted fake (docs/architecture.md section 2).
use crate::real48::Real48;

pub trait Rolls {
    /// `Random(n)`: 0 when `n` is 0, else a value below `n`.
    fn random(&mut self, n: u16) -> u16;
    /// `RandomReal`: a Real48 in [0, 1).
    fn random_real(&mut self) -> Real48;
}

/// `RandomRange1(n)` (`0DB6:19C0`) = `Random(n) + 1`, so 1..=n. Used game-wide (`spec/events.md`, `spec/restaurant.md`).
pub fn range1<R: Rolls + ?Sized>(r: &mut R, n: u16) -> u16 {
    r.random(n) + 1
}
