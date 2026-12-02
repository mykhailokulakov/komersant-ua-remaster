//! KOM-263: the debug log over the ST6 year recording (`events-year-78563412`), played through the composition root's own game
//! loop on the golden harness's replay ports (VCLOCK's clock, the recorded keys): the log changes nothing the game shows, it
//! replays to a match, a changed line stops the replay at that line, and a different music file is refused.
#[allow(dead_code)]
mod support;

use adapter_debuglog::replay::Stop;
use adapter_debuglog::{Log, LoggedClock, LoggedInput, LoggedPresenter, Notes, Shared};
use adapter_random::OriginalRandom;
use app::ports::{NoLog, RandomSource, SoundCue, Timestamp, View};
use komersant::{logged_random, play, replay, sha256, Machine, NoScreen};
use std::cell::RefCell;
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::rc::Rc;
use support::play::{original, original_scores};
use support::replay::{ran_out, replay as script, Quiet, RecordingPresenter, BANNER};
use support::run::Run;

const YEAR: &str = "events-year-78563412";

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

fn music_path() -> PathBuf {
    original().join("COMCASE.CMR").canonicalize().unwrap()
}

/// The views and cues the year showed, with the log's text when `logged`.
struct Played {
    views: Vec<(usize, View)>,
    cues: Vec<(usize, SoundCue)>,
    log: String,
}

/// The ST6 year through `komersant::play` until its keys run out, with the debug log or without.
fn play_year(logged: bool) -> Played {
    let run = Run::load(YEAR).unwrap();
    let (input, clock, presenter) = script(run.keys.clone());
    let scores = original_scores();
    let music_bytes = std::fs::read(music_path()).unwrap();
    let music = app::sound::Music::from_bytes(&music_bytes);
    let out = Buffer::default();
    let at = Timestamp { year: 2026, month: 11, day: 30, hour: 21, minute: 14, second: 5, hundredths: 12 };
    let path = music_path().to_str().unwrap().to_string();
    let log: Shared = Log::create(Box::new(out.clone()), Box::new(move || at), "test", Some((&path, &sha256(&music_bytes))));
    let mut presenter = LoggedPresenter { inner: presenter, log: log.clone() };
    let mut input = LoggedInput { inner: input, log: log.clone() };
    let mut clock = LoggedClock { inner: clock, log: log.clone() };
    let mut notes = Notes(log.clone());
    let mut logged_seed = |_| logged_random(&log, run.seed);
    let mut plain_seed = |_| Box::new(OriginalRandom::new(run.seed)) as Box<dyn RandomSource>;
    let result = catch_unwind(AssertUnwindSafe(|| {
        let machine = if logged {
            Machine { presenter: &mut presenter, input: &mut input, clock: &mut clock, speaker: &mut Quiet, log: &mut notes, screen: &NoScreen,
                scores: &scores, month_end_probe: None, music, banner_len: BANNER, random: &mut logged_seed }
        } else {
            Machine { presenter: &mut presenter.inner, input: &mut input.inner, clock: &mut clock.inner, speaker: &mut Quiet, log: &mut NoLog,
                screen: &NoScreen, scores: &scores, month_end_probe: None, music, banner_len: BANNER, random: &mut plain_seed }
        };
        play(machine)
    }));
    let err = result.expect_err("the year ends when its keys run out");
    assert_eq!(err.downcast_ref::<String>(), Some(&ran_out(run.keys.len())));
    let RecordingPresenter { views, cues, .. } = presenter.inner;
    let log = String::from_utf8(out.0.borrow().clone()).unwrap();
    Played { views, cues, log }
}

fn body(log: &str) -> Vec<&str> {
    log.lines().filter(|l| !l.starts_with("# ")).map(|l| l.split_once(' ').unwrap().1).collect()
}

/// Debug off and debug on show the same views and play the same cues after the same keys: the decorators only forward.
#[test]
fn the_log_changes_nothing_the_game_shows() {
    let (plain, logged) = (play_year(false), play_year(true));
    assert!(plain.log.lines().all(|l| l.starts_with("# ")), "without the log nothing but the header is written");
    assert_eq!(plain.views.len(), logged.views.len());
    assert!(plain.views == logged.views, "the views differ");
    assert!(plain.cues == logged.cues, "the cues differ");
}

/// The lines a scripted run writes, each worked out from the recording rather than from the log code: VCLOCK's start as the first
/// clock line, the run's seed, every recorded key once (a line entry is its characters and Enter), and the year's month ends.
#[test]
fn the_year_writes_the_expected_lines() {
    let run = Run::load(YEAR).unwrap();
    let log = play_year(true).log;
    eprintln!("ST6 year log: {} bytes, {} lines", log.len(), log.lines().count());
    let lines = body(&log);
    assert_eq!(lines[0], "--.--.---- p0 clock 12:00:00.00 1991-09-27", "VCLOCK starts at 12:00:00.00 on 1991-09-27 (R19)");
    assert!(lines.contains(&format!("--.--.---- p0 seed {:08X}", run.seed).as_str()), "the run.in seed");
    let keys: usize = lines
        .iter()
        .map(|l| match l.split(' ').nth(2) {
            Some("key") => 1,
            Some("line") => adapter_debuglog::replay::unquote(l.splitn(4, ' ').nth(3).unwrap()).unwrap().chars().count() + 1,
            _ => 0,
        })
        .sum();
    assert_eq!(keys, run.keys.len(), "every recorded key is in the log once");
    let month_ends: Vec<&&str> = lines.iter().filter(|l| l.ends_with(" month-end")).collect();
    // the game starts on 31 December 1999, so its first day ends that year (the 1999 box), and the run ends on 2 January 2001
    // (run.in's first line)
    assert_eq!(month_ends.len(), 13, "December 1999, then January to December 2000: {month_ends:?}");
    assert_eq!((*month_ends[0], *month_ends[12]), ("32.12.1999 p1 month-end", "32.12.2000 p1 month-end"));
    assert_eq!(lines.iter().filter(|l| l.ends_with(" year-end")).count(), 2);
    assert_eq!(lines.iter().filter(|l| l.ends_with(" p1 day")).last(), Some(&"02.01.2001 p1 day"));
}

#[test]
fn the_year_replays_to_a_match() {
    let log = play_year(true).log;
    let lines = body(&log).len();
    assert_eq!(replay(&log, &original(), BANNER), Ok(Stop::Matched { lines }));
}

/// A changed draw, balance or key line stops the replay at exactly that line of the file. A key line's key is the replay's input,
/// so its place is changed.
#[test]
fn a_changed_line_stops_the_replay_at_that_line() {
    let log = play_year(true).log;
    let rows: Vec<&str> = log.lines().collect();
    let changes: [(&str, fn(&str) -> String); 3] = [
        (" draw real 0.", |b| b.replacen(" draw real 0.", " draw real 1.", 1)),
        (" money ", |b| b.replacen(" money ", " money 1", 1)),
        (" key main ", |b| b.replacen(" key main ", " key box ", 1)),
    ];
    for (kind, change) in changes {
        // a line well into the year, past the start-up
        let n = (rows.len() / 2..rows.len()).find(|&k| rows[k].contains(kind)).unwrap();
        let (time, game) = rows[n].split_once(' ').unwrap();
        let mut text: Vec<String> = rows.iter().map(|l| l.to_string()).collect();
        text[n] = format!("{time} {}", change(&format!(" {game}"))[1..].to_string());
        assert_ne!(text[n], rows[n], "{kind}: the line must change");
        let stop = replay(&(text.join("\n") + "\n"), &original(), BANNER).unwrap();
        assert!(matches!(stop, Stop::Diverged { line, .. } if line == n + 1), "{kind} at line {}: {stop:?}", n + 1);
    }
}

#[test]
fn a_different_music_file_is_refused() {
    let log = play_year(true).log;
    let changed = log.replacen(" sha256 ", " sha256 0", 1);
    let err = replay(&changed, &original(), BANNER).unwrap_err();
    assert!(err.contains("differs from the one the log was written with"), "{err}");
}
