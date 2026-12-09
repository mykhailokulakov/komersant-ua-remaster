pub trait Speaker {
    fn sound(&mut self, hz: u16);
    fn no_sound(&mut self);
    fn beep(&mut self);
    fn set_on(&mut self, on: bool);
}
