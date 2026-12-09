#[allow(dead_code)]
mod support;

use adapter_debuglog::{Log, Shared};
use adapter_messages::MessagesUk;
use adapter_random::OriginalRandom;
use app::bankruptcy::Ports;
use app::main_screen::{GameError, GameState, MonthEndOutcome, MonthEndStep};
use app::month_end::MonthEnd;
use app::ports::{MessageId, Messages, NoLog, RandomSource, Timestamp};
use domain::real48::{Real48, Real48Error};
use komersant::{end_with_run_time_error, Machine, MonthEndProbe, NoScreen, RunTimeError};
use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;
use support::play::original_scores;
use support::replay::{is_ran_out, replay, Quiet, BANNER};
use support::run::Run;

fn uk_row(id: &str) -> String {
    let tsv = include_str!("../../../spec/catalogue/part3.tsv");
    let row = tsv.lines().find(|l| l.starts_with(&format!("{id}\t"))).unwrap_or_else(|| panic!("no row {id}"));
    row.split('\t').nth(2).unwrap().to_string()
}

fn prefix() -> String {
    MessagesUk::new().unwrap().text(MessageId(komersant::RUN_TIME_ERROR.0), &[]).unwrap()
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

fn log() -> (Buffer, Shared) {
    let out = Buffer::default();
    let at = Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 };
    let log = Log::create(Box::new(out.clone()), Box::new(move || at), "test", None);
    (out, log)
}

struct DivZeroAtMonthEnd;
impl MonthEndProbe for DivZeroAtMonthEnd {
    fn run(&mut self, month_end: &mut MonthEnd, g: &mut GameState, p: &mut Ports) -> Result<MonthEndOutcome, GameError> {
        Real48::from_i32(1).div(Real48::ZERO)?;
        month_end.run(g, p)
    }
}

struct FlatOil;
impl MonthEndProbe for FlatOil {
    fn run(&mut self, month_end: &mut MonthEnd, g: &mut GameState, p: &mut Ports) -> Result<MonthEndOutcome, GameError> {
        g.start.history.oil = [g.start.history.oil[0]; 12];
        month_end.run(g, p)
    }
}

fn play_to_the_year_end(probe: &mut dyn MonthEndProbe) -> Result<(), RunTimeError> {
    let run = Run::load("bank-seed-78563412-aligned").unwrap();
    let mut keys = run.keys[..10].to_vec();
    keys.extend([app::ports::Key::Enter; 20]);
    let (mut input, mut clock, mut presenter) = replay(keys);
    let mut random = |_| Box::new(OriginalRandom::new(run.seed)) as Box<dyn RandomSource>;
    let (mut speaker, mut nolog, scores) = (Quiet, NoLog, original_scores());
    let m = Machine { presenter: &mut presenter, input: &mut input, clock: &mut clock, speaker: &mut speaker, log: &mut nolog,
        screen: &NoScreen, scores: &scores, month_end_probe: Some(probe), music: support::shipped_music(), banner_len: BANNER,
        random: &mut random };
    komersant::play(m)
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_divide_by_zero_in_play_ends_with_the_uk_line_status_200_and_the_detail_in_the_log() {
    let e = play_to_the_year_end(&mut DivZeroAtMonthEnd).expect_err("the probe's division is a run-time error");
    let (out, log) = log();
    let (line, status) = end_with_run_time_error(&e, &prefix(), Some(&log));
    assert_eq!(line, format!("{}200.", uk_row("rtl_1462_01ef")));
    assert_eq!(status, 200);
    let text = String::from_utf8(out.0.borrow().clone()).unwrap();
    assert!(text.ends_with("# run-time error: Real48(DivZero)\n"), "{text}");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_flat_year_ends_with_no_run_time_error() {
    let e = komersant::catch_panic(|| play_to_the_year_end(&mut FlatOil)).expect_err("the replay ends when its keys run out");
    let (out, log) = log();
    end_with_run_time_error(&e, &prefix(), Some(&log));
    let text = String::from_utf8(out.0.borrow().clone()).unwrap();
    assert!(text.contains("panic: ") && is_ran_out(text.rsplit("panic: ").next().unwrap()), "{text}");
}

#[test]
fn each_real48_error_prints_its_number_and_exits_with_it() {
    for (e, n) in [(Real48Error::DivZero, 200), (Real48Error::Overflow, 205), (Real48Error::Invalid, 207)] {
        let (line, status) = end_with_run_time_error(&RunTimeError::from(GameError::Real48(e)), &prefix(), None);
        assert_eq!(line, format!("{}{n}.", uk_row("rtl_1462_01ef")));
        assert_eq!(u16::from(status), n);
    }
}

#[test]
fn an_error_with_no_original_number_prints_no_number_and_exits_1() {
    let (line, status) = end_with_run_time_error(&RunTimeError::from(GameError::ItemOutOfRange), &prefix(), None);
    assert_eq!(line, format!("{}.", uk_row("rtl_1462_01ef").trim_end()));
    assert_eq!(status, 1);
}


#[test]
fn a_panic_ends_with_the_uk_line_status_1_and_its_message_in_the_log() {
    for (payload, detail) in [(None, "a fault in the remake"), (Some("the remake"), "a fault in the remake")] {
        let e = komersant::catch_panic(|| -> Result<(), RunTimeError> {
            match payload {
                None => panic!("a fault in the remake"),
                Some(what) => panic!("a fault in {what}"),
            }
        })
        .expect_err("the panic is caught");
        let (out, log) = log();
        let (line, status) = end_with_run_time_error(&e, &prefix(), Some(&log));
        assert_eq!(line, format!("{}.", uk_row("rtl_1462_01ef").trim_end()));
        assert_eq!(status, 1);
        let text = String::from_utf8(out.0.borrow().clone()).unwrap();
        assert!(text.ends_with(&format!("# run-time error: panic: {detail}\n")), "{text}");
    }
}

#[test]
fn a_caught_panic_prints_nothing_under_the_quiet_hook() {
    if std::env::var_os("KOMERSANT_RUN_TIME_ERROR_CHILD").is_some() {
        komersant::quiet_panics();
        let caught = komersant::catch_panic(|| -> Result<(), RunTimeError> { panic!("loud report") });
        assert!(caught.is_err());
        return;
    }
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "a_caught_panic_prints_nothing_under_the_quiet_hook", "--nocapture", "--test-threads=1"])
        .env("KOMERSANT_RUN_TIME_ERROR_CHILD", "1")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert!(!stderr.contains("loud report") && !stderr.contains("panicked"), "{stderr}");
}
