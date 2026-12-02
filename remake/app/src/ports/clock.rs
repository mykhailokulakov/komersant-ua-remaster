/// Date and time of day with hundredths (docs/architecture.md section 4, F11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timestamp {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub hundredths: u8,
}

impl Timestamp {
    /// Second of the day, which the day cycle and play time use.
    pub fn second_of_day(&self) -> u32 {
        self.hour as u32 * 3600 + self.minute as u32 * 60 + self.second as u32
    }
}

pub trait Clock {
    fn now(&self) -> Timestamp;
    /// Waits at least `ms` milliseconds (the original's `Crt.Delay`).
    fn sleep(&mut self, ms: u32);
}
