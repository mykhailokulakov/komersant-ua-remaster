use app::ports::*;
use std::cell::Cell;
use std::rc::Rc;

pub const START: Timestamp = Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 };
const STEP: u64 = 37;
pub const BANNER: usize = 15;
const DAY: u64 = 24 * 360_000;

pub fn replay(keys: Vec<Key>) -> (ReplayInput, ReplayClock, RecordingPresenter) {
    for k in &keys {
        if let Key::F(n) = k {
            assert!((1..=10).contains(n), "replay: F{n} is not a key the original reads (F1 to F10)");
        }
        if let Key::Other(b) = k {
            assert!(adapter_terminal::keys::is_other_byte(*b), "replay: Other({b:#04X}) is not a byte the terminal adapter gives");
        }
    }
    let consumed = Rc::new(Cell::new(0));
    let input = ReplayInput { keys, consumed: consumed.clone(), line: CrtLine::default() };
    let clock = ReplayClock { consumed: consumed.clone(), slept: vec![] };
    (input, clock, RecordingPresenter { consumed, views: vec![] })
}

const RAN_OUT: &str = "replay: keys ran out after";

pub fn ran_out(consumed: usize) -> String {
    format!("{RAN_OUT} {consumed} keys")
}

pub fn is_ran_out(message: &str) -> bool {
    message.starts_with(RAN_OUT)
}

pub struct ReplayInput {
    keys: Vec<Key>,
    consumed: Rc<Cell<usize>>,
    line: CrtLine,
}
impl ReplayInput {
    pub fn consumed(&self) -> usize {
        self.consumed.get()
    }
    pub fn script(&self) -> &[Key] {
        &self.keys
    }
    pub fn counter(&self) -> Rc<Cell<usize>> {
        self.consumed.clone()
    }
    fn take(&mut self) -> Key {
        let n = self.consumed.get();
        let key = *self.keys.get(n).unwrap_or_else(|| panic!("{}", ran_out(n)));
        self.consumed.set(n + 1);
        key
    }
}
impl PlayerInput for ReplayInput {
    fn next_key(&mut self, _wait_ms: u32) -> Option<Key> {
        Some(self.take())
    }
    fn read_line(&mut self, max: usize) -> String {
        self.line.start();
        for _ in 0..=self.keys.len() {
            let key = self.take();
            if self.line.key(key, max) {
                return self.line.line();
            }
        }
        panic!("replay: the line entry read past the script")
    }
    fn flush(&mut self) {}
    fn key_pressed(&mut self) -> bool {
        let n = self.consumed.get();
        assert!(n < self.keys.len(), "{}", ran_out(n));
        true
    }
    fn input_line(&mut self) -> &mut CrtLine {
        &mut self.line
    }
}

pub struct ReplayClock {
    consumed: Rc<Cell<usize>>,
    pub slept: Vec<u32>,
}
impl Clock for ReplayClock {
    fn now(&self) -> Timestamp {
        let keys = self.consumed.get() as u64;
        let h = 12 * 360_000 + STEP * keys;
        assert!(h < DAY, "replay: the clock passed midnight after {keys} keys");
        Timestamp {
            hour: (h / 360_000) as u8,
            minute: (h / 6000 % 60) as u8,
            second: (h / 100 % 60) as u8,
            hundredths: (h % 100) as u8,
            ..START
        }
    }
    fn sleep(&mut self, ms: u32) {
        self.slept.push(ms);
    }
}

pub struct RecordingPresenter {
    consumed: Rc<Cell<usize>>,
    pub views: Vec<(usize, View)>,
}
impl RecordingPresenter {
    pub fn views_after(&self, keys: usize) -> impl Iterator<Item = &View> {
        self.views.iter().filter(move |(k, _)| *k == keys).map(|(_, v)| v)
    }
}
impl Presenter for RecordingPresenter {
    fn show(&mut self, view: View) {
        self.views.push((self.consumed.get(), view));
    }
}

pub struct Quiet;
impl Speaker for Quiet {
    fn sound(&mut self, _: u16) {}
    fn no_sound(&mut self) {}
    fn beep(&mut self) {}
    fn set_on(&mut self, _: bool) {}
}
