#[allow(dead_code)]
mod support;

use adapter_debuglog::{Log, LoggedClock, LoggedInput, LoggedPresenter, Notes, Shared};
use adapter_messages::MessagesUk;
use app::ports::presenter::INTRO_BANNER;
use app::ports::{Messages, Timestamp};
use komersant::{logged_random, play, score_files, sha256, Machine, NoScreen, BUILT_IN_MUSIC, REPOSITORY_MUSIC};
use std::cell::RefCell;
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::process::Command;
use std::rc::Rc;
use support::replay::{ran_out, replay as script, Quiet};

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

fn log_to_the_first_key(scores_dir: &Path) -> String {
    let (input, clock, presenter) = script(vec![]);
    let out = Buffer::default();
    let at = Timestamp { year: 2026, month: 12, day: 9, hour: 12, minute: 0, second: 0, hundredths: 0 };
    let log: Shared = Log::create(Box::new(out.clone()), Box::new(move || at), "test", Some((REPOSITORY_MUSIC, &sha256(BUILT_IN_MUSIC))));
    let mut presenter = LoggedPresenter { inner: presenter, log: log.clone() };
    let mut input = LoggedInput { inner: input, log: log.clone() };
    let mut clock = LoggedClock { inner: clock, log: log.clone() };
    let mut notes = Notes(log.clone());
    let mut random = |_| logged_random(&log, 0x7856_3412);
    let banner = MessagesUk::new().unwrap().text(INTRO_BANNER, &[]).unwrap().chars().count();
    let scores = score_files(scores_dir, Path::new(""));
    let music = app::sound::Music::from_bytes(BUILT_IN_MUSIC);
    let result = catch_unwind(AssertUnwindSafe(|| {
        play(Machine { presenter: &mut presenter, input: &mut input, clock: &mut clock, speaker: &mut Quiet, log: &mut notes, screen: &NoScreen,
            scores: &scores, month_end_probe: None, music, banner_len: banner, random: &mut random })
    }));
    let err = result.expect_err("the game stops at its first key read");
    assert_eq!(err.downcast_ref::<String>(), Some(&ran_out(0)));
    drop((presenter, input, clock, notes));
    let text = String::from_utf8(out.0.borrow().clone()).unwrap();
    text
}

#[test]
fn the_binary_replays_a_log_with_no_terminal() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("komersant-replay-start");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let text = log_to_the_first_key(&dir);
    assert!(text.lines().any(|l| !l.starts_with("# ")), "the log holds the intro: {text}");
    std::fs::write(dir.join("start.log"), &text).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_komersant"))
        .args(["--replay", "start.log"])
        .current_dir(&dir)
        .env("KOMERSANT_DATA_DIR", &dir)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && said.starts_with("komersant: replay matched "), "{said}");
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "the replay wrote nothing");
    std::fs::remove_dir_all(&dir).unwrap();
}
