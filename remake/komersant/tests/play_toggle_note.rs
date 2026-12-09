#[allow(dead_code)]
mod support;

use app::ports::{Presenter, View, Key, SPEED_HIGH_NOTE, SPEED_NORMAL_NOTE};
use std::cell::RefCell;
use std::rc::Rc;
use support::run::Run;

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
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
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
    let _ = support::play::play_on(ports, &mut None);
    let calls = log.0.borrow().clone();
    let last: Vec<&str> = calls[calls.len().saturating_sub(7)..].iter().map(String::as_str).collect();
    let (high, normal) = (format!("note {}", SPEED_HIGH_NOTE.0), format!("note {}", SPEED_NORMAL_NOTE.0));
    assert_eq!(last, ["save", "restore", high.as_str(), "end", "save", "restore", normal.as_str()], "{calls:?}");
}

#[derive(Default)]
struct Switch(Vec<bool>);
impl app::ports::Speaker for Switch {
    fn sound(&mut self, _: u16) {}
    fn no_sound(&mut self) {}
    fn beep(&mut self) {}
    fn set_on(&mut self, on: bool) {
        self.0.push(on);
    }
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn the_main_loop_tells_the_speaker_when_the_sound_goes_off() {
    let run = Run::load("bank-seed-78563412-aligned").unwrap();
    let mut keys = run.keys[..10].to_vec();
    keys.extend([Key::Del, Key::Home, Key::Del]);
    let (mut input, mut clock, mut presenter) = support::replay::replay(keys);
    let seed = run.seed;
    let mut random = |_| Box::new(adapter_random::OriginalRandom::new(seed)) as Box<dyn app::ports::RandomSource>;
    let scores = support::play::original_scores();
    let mut speaker = Switch::default();
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let m = komersant::Machine { presenter: &mut presenter, input: &mut input, clock: &mut clock, speaker: &mut speaker,
            log: &mut app::ports::NoLog, screen: &komersant::NoScreen, scores: &scores, month_end_probe: None,
            music: support::shipped_music(), banner_len: support::replay::BANNER, random: &mut random };
        komersant::play(m)
    }));
    assert_eq!(speaker.0, [true, true, false, false, true]);
}
