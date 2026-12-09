#[allow(dead_code)]
mod support;

use adapter_debuglog::replay::Stop;
use adapter_highscores::HighScoreFiles;
use adapter_debuglog::{Log, LoggedClock, LoggedInput, LoggedPresenter, Notes, Shared};
use app::ports::{Key, Timestamp, View};
use komersant::{logged_random, play, replay, Machine, NoScreen};
use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;
use support::play::{original, original_scores};
use support::replay::{replay as script, Quiet, BANNER};
use support::run::Run;

fn keys() -> (u32, Vec<Key>) {
    let run = Run::load("bank-seed-78563412-aligned").unwrap();
    let mut keys = run.keys[..3].to_vec();
    keys.extend([Key::Esc, Key::Char('1'), Key::Enter, Key::Enter]);
    (run.seed, keys)
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_quit_at_the_count_ends_with_both_advert_screens_and_no_game() {
    let (seed, keys) = keys();
    let played = support::play::play(seed, keys, |input| input);
    assert!(!played.ran_out, "the game ends after the second advert screen's key");
    assert!(played.state.is_none(), "no game state was built");
    let views: Vec<&View> = played.views.iter().map(|(_, v)| v).collect();
    assert!(!views.iter().any(|v| matches!(v, View::MainScreen | View::HighScores { .. })), "no main screen and no year results");
    let adverts: Vec<(usize, &View)> =
        played.views.iter().filter(|(_, v)| matches!(v, View::ToolkitAdvert | View::ToolkitAdvertMore)).map(|(k, v)| (*k, v)).collect();
    assert_eq!(adverts, [(5, &View::ToolkitAdvert), (6, &View::ToolkitAdvertMore)]);
}

#[derive(Clone, Default)]
struct Buffer(Rc<RefCell<Vec<u8>>>);
impl Write for Buffer {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.borrow_mut().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_quit_at_the_count_logs_end_quit_and_replays() {
    let (seed, keys) = keys();
    let (input, clock, presenter) = script(keys);
    let out = Buffer::default();
    let at = Timestamp { year: 2026, month: 12, day: 8, hour: 21, minute: 0, second: 0, hundredths: 0 };
    let log: Shared = Log::create(Box::new(out.clone()), Box::new(move || at), "test", None);
    let mut presenter = LoggedPresenter { inner: presenter, log: log.clone() };
    let mut input = LoggedInput { inner: input, log: log.clone() };
    let mut clock = LoggedClock { inner: clock, log: log.clone() };
    let mut notes = Notes(log.clone());
    let mut random = |_| logged_random(&log, seed);
    let scores = original_scores();
    let machine = Machine { presenter: &mut presenter, input: &mut input, clock: &mut clock, speaker: &mut Quiet, log: &mut notes, screen: &NoScreen,
        scores: &scores, month_end_probe: None, music: None, banner_len: BANNER, random: &mut random };
    play(machine).expect("the quit ends the program");
    let text = String::from_utf8(out.0.borrow().clone()).unwrap();
    let body: Vec<&str> = text.lines().filter(|l| !l.starts_with("# ")).collect();
    assert_eq!(body.iter().filter(|l| l.ends_with(" end quit")).count(), 1, "{body:?}");
    assert_eq!(replay(&text, &original(), HighScoreFiles::with_shipped(original()), BANNER), Ok(Stop::Matched { lines: body.len() }));
}
