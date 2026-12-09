use crate::real48::Real48;

pub trait Rolls {
    fn random(&mut self, n: u16) -> u16;
    fn random_real(&mut self) -> Real48;
}

pub fn range1<R: Rolls + ?Sized>(r: &mut R, n: u16) -> u16 {
    r.random(n) + 1
}
