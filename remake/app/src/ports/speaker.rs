/// The PC speaker as Crt drives it (`Sound` 1400:02C6, `NoSound` 1400:02F3). A tone runs from `sound` until `no_sound` or
/// the next `sound`; how long it runs is the use case's `Clock::sleep` or key wait, as the original's `Delay` was.
/// `sound` with `hz` 18 or less changes nothing, as `Crt.Sound` returns before it touches the speaker (1400:02D2).
pub trait Speaker {
    fn sound(&mut self, hz: u16);
    fn no_sound(&mut self);
}
