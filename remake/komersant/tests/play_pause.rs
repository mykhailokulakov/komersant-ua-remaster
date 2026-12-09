#[allow(dead_code)]
mod support;

use app::ports::{Key, View};
use support::play::play;
use support::run::Run;

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn zero_and_f10_pause_and_the_ending_key_is_not_the_main_loops() {
    let run = Run::load("bank-seed-78563412-aligned").unwrap();
    let plain = play(run.seed, run.keys[..10].to_vec(), |input| input);
    for key in [Key::Char('0'), Key::F(10)] {
        let mut keys = run.keys[..10].to_vec();
        keys.extend([key, Key::Esc]);
        let played = play(run.seed, keys, |input| input);
        assert!(played.ran_out, "{key:?}: the game asks for key 13 on the main screen");
        let begins: Vec<usize> = played.views.iter().filter(|(_, v)| matches!(v, View::PauseBegin)).map(|(k, _)| *k).collect();
        assert_eq!(begins, vec![11], "{key:?}: one pause, after the 11th key");
        let ends: Vec<usize> = played.views.iter().filter(|(_, v)| matches!(v, View::PauseEnd)).map(|(k, _)| *k).collect();
        assert_eq!(ends, vec![12], "{key:?}: the pause ends on the 12th key (review r1 QUAL 3)");
        let boxes = played.views.iter().filter(|(k, v)| *k >= 11 && matches!(v, View::MessageBox { .. })).count();
        assert_eq!(boxes, 0, "{key:?}: Esc ended the pause, not the game");
        let (g, p) = (played.state.as_ref().unwrap(), plain.state.as_ref().unwrap());
        assert_eq!((g.calendar.date, g.calendar.weekday), (p.calendar.date, p.calendar.weekday), "{key:?}: no day");
    }
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn the_pause_generator_is_handed_over_once_before_the_main_loop() {
    use std::cell::RefCell;
    struct Recording(RefCell<Vec<&'static str>>);
    impl komersant::Screen for Recording {
        fn set_transition_mode(&self, _: u8) {}
        fn set_pause_random(&self, _: Box<dyn app::ports::RandomSource>) {
            self.0.borrow_mut().push("pause_random");
        }
        fn save_main(&self) {
            self.0.borrow_mut().push("save_main");
        }
        fn restore_main(&self) {}
    }
    let run = Run::load("bank-seed-78563412-aligned").unwrap();
    let (mut input, mut clock, mut presenter) = support::replay::replay(run.keys[..11].to_vec());
    let seed = run.seed;
    let mut random = |_| Box::new(adapter_random::OriginalRandom::new(seed)) as Box<dyn app::ports::RandomSource>;
    let screen = Recording(RefCell::new(vec![]));
    let ports = support::play::Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, screen: &screen, month_end_probe: None, random: &mut random };
    let _ = support::play::play_on(ports, &mut None);
    let calls = screen.0.into_inner();
    assert_eq!(calls.first(), Some(&"pause_random"), "{calls:?}");
    assert_eq!(calls.iter().filter(|c| **c == "pause_random").count(), 1, "{calls:?}");
    assert!(calls.contains(&"save_main"), "the main loop ran: {calls:?}");
}
