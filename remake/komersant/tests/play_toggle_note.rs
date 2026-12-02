//! KOM-331 (R67): `komersant::play`'s main loop shows the toggle note after the key's screen restore, so `restore_main` does
//! not wipe it, and the next key ends it before the screen is saved again.
#[allow(dead_code)]
mod support;

use app::ports::{Presenter, SoundCue, View, Key, SPEED_HIGH_NOTE, SPEED_NORMAL_NOTE};
use std::cell::RefCell;
use std::rc::Rc;
use support::run::Run;

/// The screen saves and restores and the note's views, in the order the game made them.
#[derive(Clone, Default)]
struct Log(Rc<RefCell<Vec<String>>>);
impl komersant::Screen for Log {
    fn set_transition_mode(&self, _: u8) {}
    fn set_pause_random(&self, _: Box<dyn app::ports::RandomSource>) {}
    fn save_main(&self) {
        self.0.borrow_mut().push("save".into());
    }
    fn restore_main(&self) {
        self.0.borrow_mut().push("restore".into());
    }
}
impl Presenter for Log {
    fn show(&mut self, view: View) {
        match view {
            View::ToggleNote { text } => self.0.borrow_mut().push(format!("note {}", text.0)),
            View::ToggleNoteEnd => self.0.borrow_mut().push("end".into()),
            _ => {}
        }
    }
    fn cue(&mut self, _: SoundCue) {}
}

/// After the bank-seed run's first 10 keys the main screen reads key 11. Home there makes the divisor 1 (it starts at 2,
/// 0AB6:1021), so the note is «Швидкість: висока», shown after that key's restore; the second Home first ends it (the tick's
/// end), then shows «Швидкість: звичайна» after its own restore.
#[test]
fn the_main_loop_shows_the_note_after_the_restore_and_ends_it_before_the_next_save() {
    let run = Run::load("bank-seed-78563412-aligned").unwrap();
    let mut keys = run.keys[..10].to_vec();
    keys.extend([Key::Home, Key::Home]);
    let (mut input, mut clock, _) = support::replay::replay(keys);
    let seed = run.seed;
    let mut random = |_| Box::new(adapter_random::OriginalRandom::new(seed)) as Box<dyn app::ports::RandomSource>;
    let log = Log::default();
    let mut presenter = log.clone();
    let ports = support::play::Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, screen: &log, month_end_probe: None, random: &mut random };
    let _ = support::play::play_on(ports, &mut None); // ends when the keys run out, at key 13
    let calls = log.0.borrow().clone();
    let last: Vec<&str> = calls[calls.len().saturating_sub(7)..].iter().map(String::as_str).collect();
    let (high, normal) = (format!("note {}", SPEED_HIGH_NOTE.0), format!("note {}", SPEED_NORMAL_NOTE.0));
    assert_eq!(last, ["save", "restore", high.as_str(), "end", "save", "restore", normal.as_str()], "{calls:?}");
}
