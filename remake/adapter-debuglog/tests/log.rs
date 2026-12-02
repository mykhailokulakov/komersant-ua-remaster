//! KOM-263: the lines each decorator and note writes, the parsers a replay reads them back with, and the replay ports' rules.
//! Every expected line is written out by hand from the format in the issue's design note.
use adapter_debuglog::replay::{finish, log_over, parse_key, unquote, ReplayClock, ReplayInput, Script, Stop};
use adapter_debuglog::*;
use app::ports::*;
use domain::calendar::Date;
use domain::real48::Real48;
use domain::rolls::Rolls;
use std::cell::{Cell, RefCell};
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;

fn at(hour: u8, minute: u8, second: u8, hundredths: u8) -> Timestamp {
    Timestamp { year: 2026, month: 11, day: 30, hour, minute, second, hundredths }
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
impl Buffer {
    fn text(&self) -> String {
        String::from_utf8(self.0.borrow().clone()).unwrap()
    }
}

/// A log on a buffer whose real time is always 21:14:05.12.
fn log() -> (Shared, Buffer) {
    let out = Buffer::default();
    let log = Log::create(Box::new(out.clone()), Box::new(|| at(21, 14, 5, 12)), "abc1234", Some(("comcase.cmr", "00ff")));
    (log, out)
}

/// Keys handed out in order, and one scripted line. It refuses a read past the keys (R28: the terminal never invents a key) and a
/// line longer than the read's `max`, which the terminal could not return.
struct Keys(Vec<Key>);
impl PlayerInput for Keys {
    fn next_key(&mut self, _: u32) -> Option<Key> {
        assert!(!self.0.is_empty(), "a read past the scripted keys");
        Some(self.0.remove(0))
    }
    fn read_line(&mut self, max: usize) -> String {
        let line = "Михайло \"М\"";
        assert!(line.chars().count() <= max, "a line of {} characters is longer than {max}", line.chars().count());
        line.into()
    }
    fn flush(&mut self) {}
    fn key_pressed(&mut self) -> bool {
        !self.0.is_empty()
    }
    fn input_line(&mut self) -> &mut CrtLine {
        unreachable!("not used here")
    }
}

/// A clock that gives the scripted readings in order and refuses a reading past them.
struct Readings(RefCell<Vec<Timestamp>>);
impl Clock for Readings {
    fn now(&self) -> Timestamp {
        assert!(!self.0.borrow().is_empty(), "a reading past the script");
        self.0.borrow_mut().remove(0)
    }
    fn sleep(&mut self, _: u32) {}
}

/// Draws 3 for `random(6)` and one half for `random_real`; it refuses any other `n`, which these tests never ask for.
struct Draws;
impl Rolls for Draws {
    fn random(&mut self, n: u16) -> u16 {
        assert_eq!(n, 6, "only random(6) is scripted");
        3
    }
    fn random_real(&mut self) -> Real48 {
        Real48::from_regs(0x80, 0, 0)
    }
}
impl RandomSource for Draws {}

struct Shown(Rc<Cell<usize>>);
impl Presenter for Shown {
    fn show(&mut self, _: View) {
        self.0.set(self.0.get() + 1);
    }
    fn cue(&mut self, _: SoundCue) {}
}

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

fn balances(money: i32) -> Note {
    Note::Balances { player: 1, money: int(money), debt: int(0), deposit: int(0), oil: int(0) }
}

const HEADER: &str = "# komersant debug log 1\n# build abc1234\n# started 2026-11-30 21:14:05\n# music \"comcase.cmr\" sha256 00ff\n";

#[test]
#[should_panic(expected = "a read past the scripted keys")]
fn the_keys_fake_refuses_a_read_past_its_keys() {
    Keys(vec![]).next_key(NO_LIMIT);
}

#[test]
#[should_panic(expected = "longer than")]
fn the_keys_fake_refuses_a_line_longer_than_the_read_allows() {
    Keys(vec![]).read_line(10);
}

#[test]
#[should_panic(expected = "a reading past the script")]
fn the_clock_fake_refuses_a_reading_past_its_script() {
    Readings(RefCell::new(vec![])).now();
}

#[test]
#[should_panic(expected = "only random(6) is scripted")]
fn the_draws_fake_refuses_another_range() {
    Draws.random(7);
}

#[test]
fn each_port_and_note_writes_its_line() {
    let (log, out) = log();
    let shown = Rc::new(Cell::new(0));
    let mut presenter = LoggedPresenter { inner: Shown(shown.clone()), log: log.clone() };
    let mut input = LoggedInput { inner: Keys(vec![Key::Enter, Key::Char('М'), Key::Char('2'), Key::F(1)]), log: log.clone() };
    let readings = vec![at(12, 0, 1, 5), at(12, 0, 1, 90), at(12, 0, 2, 0)];
    let clock = LoggedClock { inner: Readings(RefCell::new(readings)), log: log.clone() };
    let mut random = LoggedRandom { inner: Draws, log: log.clone() };
    let mut notes = Notes(log.clone());
    assert_eq!(clock.now(), at(12, 0, 1, 5));
    assert_eq!(clock.now(), at(12, 0, 1, 90), "a reading in the same second writes nothing");
    assert_eq!(input.next_key(NO_LIMIT), Some(Key::Enter));
    log.borrow_mut().seed(0x004A_0C00);
    assert_eq!(input.next_key(20), Some(Key::Char('М')));
    assert_eq!(input.read_line(20), "Михайло \"М\"");
    notes.note(Note::Day { player: 1, date: Date { day_of_month: 2, month: 1, year: 1992 } });
    notes.note(balances(5000));
    assert_eq!(clock.now(), at(12, 0, 2, 0));
    assert_eq!(random.random(6), 3);
    assert_eq!(random.random_real(), Real48::from_regs(0x80, 0, 0));
    notes.note(Note::Check { label: "E6", end: CheckEnd::Fell });
    notes.note(Note::Check { label: "E7", end: CheckEnd::Fell });
    presenter.show(View::MessageBox { title: Line::msg("str_05d0_0bd1"), text: Line::msg("str_05d0_12b8") });
    assert_eq!(input.next_key(NO_LIMIT), Some(Key::Char('2')));
    notes.note(Note::Check { label: "E25", end: CheckEnd::Ended });
    notes.note(balances(5000));
    presenter.show(View::MainScreenRestore);
    assert!(input.key_pressed());
    assert_eq!(input.next_key(20), Some(Key::F(1)));
    notes.note(balances(4870));
    notes.note(Note::MonthEnd);
    notes.note(Note::YearEnd);
    notes.note(Note::GameEnd(GameEnd::Quit));
    assert_eq!(shown.get(), 2, "the views reach the presenter");
    let want = [
        "21:14:05.12 --.--.---- p0 clock 12:00:01.05 2026-11-30",
        "21:14:05.12 --.--.---- p0 key other Enter",
        "21:14:05.12 --.--.---- p0 seed 004A0C00",
        "21:14:05.12 --.--.---- p0 key other Char('М')",
        "21:14:05.12 --.--.---- p0 line \"Михайло \\\"М\\\"\"",
        "21:14:05.12 02.01.1992 p1 day",
        "21:14:05.12 02.01.1992 p1 money 5000.00 debt 0.00 deposit 0.00 oil 0.00",
        "21:14:05.12 02.01.1992 p1 clock 12:00:02.00 2026-11-30",
        "21:14:05.12 02.01.1992 p1 draw random(6) 3",
        "21:14:05.12 02.01.1992 p1 draw real 0.5000000000",
        "21:14:05.12 02.01.1992 p1 check E6 fell",
        "21:14:05.12 02.01.1992 p1 box str_05d0_0bd1 / str_05d0_12b8",
        "21:14:05.12 02.01.1992 p1 key box Char('2')",
        "21:14:05.12 02.01.1992 p1 check E25 ended",
        "21:14:05.12 02.01.1992 p1 pressed",
        "21:14:05.12 02.01.1992 p1 key main F(1)",
        "21:14:05.12 02.01.1992 p1 money 4870.00 debt 0.00 deposit 0.00 oil 0.00",
        "21:14:05.12 02.01.1992 p1 month-end",
        "21:14:05.12 02.01.1992 p1 year-end",
        "21:14:05.12 02.01.1992 p1 end quit",
    ];
    assert_eq!(out.text(), format!("{HEADER}{}\n", want.join("\n")));
}

#[test]
fn no_music_is_written_as_none() {
    let out = Buffer::default();
    Log::create(Box::new(out.clone()), Box::new(|| at(21, 14, 5, 12)), "unknown", None);
    assert!(out.text().ends_with("# build unknown\n# started 2026-11-30 21:14:05\n# music none\n"), "{}", out.text());
}

/// A write error is kept for the exit message and nothing is written after it (round 1, QUAL 4); the game goes on.
#[test]
fn a_write_error_is_kept_and_stops_writing() {
    struct Full(Rc<Cell<usize>>);
    impl Write for Full {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            self.0.set(self.0.get() + 1);
            Err(std::io::Error::other("disk full"))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let writes = Rc::new(Cell::new(0));
    let log = Log::create(Box::new(Full(writes.clone())), Box::new(|| at(0, 0, 0, 0)), "x", None);
    assert_eq!(writes.get(), 1, "the header's write failed");
    Notes(log.clone()).note(Note::MonthEnd);
    Notes(log.clone()).note(Note::YearEnd);
    assert_eq!(log.borrow().error.as_deref(), Some("disk full"));
    assert_eq!(writes.get(), 1, "no write after the error");
}

#[test]
fn keys_and_texts_read_back_as_written() {
    let keys = [Key::Enter, Key::Esc, Key::Backspace, Key::Home, Key::Del, Key::F(10), Key::Other(0xC8), Key::Char('М'), Key::Char('\''),
        Key::Char('\\'), Key::Char('\u{202e}'), Key::Char(' ')];
    for k in keys {
        assert_eq!(parse_key(&format!("{k:?}")), Some(k), "{k:?}");
    }
    assert_eq!(parse_key("Char('ab')"), None);
    assert_eq!(parse_key("F(x)"), None);
    for t in ["", "Михайло", "a \"b\" \\ c", "\u{202e}\t\n", "Ґ'"] {
        assert_eq!(unquote(&format!("{t:?}")).as_deref(), Some(t), "{t:?}");
    }
    assert_eq!(unquote("no quotes"), None);
}

const LOG: &str = "# komersant debug log 1\n# build abc1234\n# started 2026-11-30 21:14:05\n# music \"original/COMCASE.CMR\" sha256 3f9a\n\
21:14:05.12 --.--.---- p0 clock 12:00:01.05 2026-11-30\n\
21:14:06.00 --.--.---- p0 seed 004A0C00\n\
21:14:07.00 --.--.---- p0 key other Char('М')\n\
21:14:08.00 --.--.---- p0 line \"5000\"\n\
21:14:09.00 --.--.---- p0 pressed\n";

fn replayed(text: &str, play: impl FnOnce(&Shared)) -> Stop {
    let log = log_over(Script::parse(text).unwrap());
    let result = catch_unwind(AssertUnwindSafe(|| play(&log)));
    finish(&log, result)
}

#[test]
fn a_script_reads_its_header_and_seed() {
    let s = Script::parse(LOG).unwrap();
    assert_eq!((s.music, s.seed), (Some(("original/COMCASE.CMR".into(), "3f9a".into())), Some(0x004A_0C00)));
    assert!(Script::parse("# other\n").is_err(), "not a debug log");
}

/// Round 1, QUAL 2: a line with fewer than three game fields is refused with its line number, never skipped.
#[test]
fn a_malformed_line_is_refused_with_its_number() {
    let err = Script::parse(&format!("{LOG}21:14:10.00 --.--.----\n")).err().expect("refused");
    assert!(err.contains("line 10"), "{err}");
    assert!(Script::parse(&format!("{LOG}21:14:10.00\n")).err().is_some_and(|e| e.contains("line 10")));
}

/// The replay ports give the log back, and the game's own writes match it line by line.
#[test]
fn the_replay_ports_answer_from_the_log() {
    let stop = replayed(LOG, |log| {
        let clock = LoggedClock { inner: ReplayClock { log: log.clone() }, log: log.clone() };
        let mut input = LoggedInput { inner: ReplayInput::new(log.clone()), log: log.clone() };
        assert_eq!(clock.now(), at(12, 0, 1, 5));
        assert_eq!(clock.now(), at(12, 0, 1, 5), "no clock line next: the last reading again");
        assert_eq!(input.next_key(20), None, "a timed read with no key line next times out");
        log.borrow_mut().seed(0x004A_0C00);
        assert_eq!(input.next_key(NO_LIMIT), Some(Key::Char('М')));
        assert_eq!(input.read_line(10), "5000");
        assert_eq!(input.input_line().line(), "5000", "typed through Input's buffer");
        assert!(input.key_pressed());
        input.next_key(NO_LIMIT);
        unreachable!("the log ends before this read");
    });
    assert_eq!(stop, Stop::Matched { lines: 5 });
}

#[test]
fn a_different_line_stops_at_its_line_number() {
    let stop = replayed(LOG, |log| {
        let clock = LoggedClock { inner: ReplayClock { log: log.clone() }, log: log.clone() };
        clock.now();
        log.borrow_mut().seed(0x0000_0001);
    });
    assert_eq!(stop, Stop::Diverged { line: 6, log: "--.--.---- p0 seed 004A0C00".into(), replay: "--.--.---- p0 seed 00000001".into() });
}

#[test]
fn a_key_read_that_waits_for_ever_on_another_line_diverges() {
    let stop = replayed(LOG, |log| {
        ReplayInput::new(log.clone()).next_key(NO_LIMIT);
    });
    assert_eq!(stop, Stop::Diverged { line: 5, log: "--.--.---- p0 clock 12:00:01.05 2026-11-30".into(), replay: "<the game waits for a key>".into() });
}

#[test]
fn a_game_that_ends_before_the_log_diverges() {
    let stop = replayed(LOG, |_| {});
    assert_eq!(stop, Stop::Diverged { line: 5, log: "--.--.---- p0 clock 12:00:01.05 2026-11-30".into(), replay: "<the game ended>".into() });
}

#[test]
fn a_game_that_polls_for_ever_diverges() {
    let stop = replayed(LOG, |log| {
        let clock = LoggedClock { inner: ReplayClock { log: log.clone() }, log: log.clone() };
        let mut input = ReplayInput::new(log.clone());
        clock.now();
        loop {
            clock.now();
            input.next_key(20);
        }
    });
    assert!(matches!(stop, Stop::Diverged { line: 6, ref replay, .. } if replay.contains("times with no line written")), "{stop:?}");
}

/// The balances line comes only when a value changed, and a check that falls through only when something was written since the
/// last note.
#[test]
fn unchanged_balances_and_silent_checks_write_nothing() {
    let (log, out) = log();
    let mut notes = Notes(log.clone());
    notes.note(balances(1));
    notes.note(balances(1));
    notes.note(Note::Check { label: "E4", end: CheckEnd::Fell });
    notes.note(Note::Check { label: "E9", end: CheckEnd::GameOver });
    let text = out.text();
    let body: Vec<&str> = text.lines().skip(4).map(|l| l.split_once(' ').unwrap().1).collect();
    assert_eq!(body, ["--.--.---- p1 money 1.00 debt 0.00 deposit 0.00 oil 0.00", "--.--.---- p1 check E9 over"]);
}
