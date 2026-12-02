//! The replay fake of docs/test-strategy.md § 3: one script of keys behind `PlayerInput` and `Clock`, and a `Presenter`
//! that records what was shown after how many keys. The three share the key count, because a use case takes the input
//! and the clock as two separate `&mut` arguments.
use app::ports::*;
use std::cell::Cell;
use std::rc::Rc;

/// VCLOCK's start (R19, build-process § Stand).
pub const START: Timestamp = Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 };
/// VCLOCK adds 37 hundredths at each key read (INT 16h AH=00h), and nothing else moves it (R19).
const STEP: u64 = 37;
/// The original's 15-character banner: a replay models the original, and no test compares the intro's screens.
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
    (input, clock, RecordingPresenter { consumed, views: vec![], cues: vec![] })
}

const RAN_OUT: &str = "replay: keys ran out after";

/// The panic message when the game asks for a key after the last one: the end signal of a stage.
pub fn ran_out(consumed: usize) -> String {
    format!("{RAN_OUT} {consumed} keys")
}

/// Whether `message` is `ran_out`'s, after any count: for a panic hook, which does not know the count.
pub fn is_ran_out(message: &str) -> bool {
    message.starts_with(RAN_OUT)
}

pub struct ReplayInput {
    keys: Vec<Key>,
    consumed: Rc<Cell<usize>>,
    /// `Input`'s buffer, as the terminal adapter keeps it (`CrtLine`).
    line: CrtLine,
}
impl ReplayInput {
    pub fn consumed(&self) -> usize {
        self.consumed.get()
    }
    /// The whole script of keys, read or not.
    pub fn script(&self) -> &[Key] {
        &self.keys
    }
    /// The shared key count, for a probe that notes state while the ports are lent to the game.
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
    /// Under VCLOCK no game time passes while the original waits, so every wait ends with the next typed key (R19).
    fn next_key(&mut self, _wait_ms: u32) -> Option<Key> {
        Some(self.take())
    }
    /// Each key of the entry is one key read, Enter included, edited by Crt's line editor as the terminal adapter does
    /// (`CrtLine`; it drops what the line rule refuses, R28, PR-148 r1 QUAL 1).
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
    /// Drops nothing. The stand only types key k at `wait + (k-1)·pace`, but every golden stage passes with this, so no recorded
    /// key was drained (KOM-131 F2; modelling a drained key needs typing times the recording does not have, KOM-129).
    fn flush(&mut self) {}
    /// The VCLOCK feed answers "ready" at the phone's loop (DR-3, the ST4 feed table), and the key stays for the main loop. With
    /// no key left it fails as a read does, since the loop would otherwise poll for ever.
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
        self.slept.push(ms); // recorded; `Crt.Delay` does not move VCLOCK
    }
}

pub struct RecordingPresenter {
    consumed: Rc<Cell<usize>>,
    /// Each view with the keys consumed when it was shown.
    pub views: Vec<(usize, View)>,
    pub cues: Vec<(usize, SoundCue)>,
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
    fn cue(&mut self, cue: SoundCue) {
        self.cues.push((self.consumed.get(), cue));
    }
}

/// A `Speaker` that keeps nothing: no recorded run holds sound, since the stand captures none. `Speaker` returns nothing and
/// its adapters take every call, so R28 gives it nothing to refuse.
pub struct Quiet;
impl Speaker for Quiet {
    fn sound(&mut self, _: u16) {}
    fn no_sound(&mut self) {}
}
