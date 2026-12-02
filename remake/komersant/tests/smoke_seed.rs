//! The guard of the terminal smoke's seed (KOM-193 r2 QUAL 1, KOM-170 Q2): `SEED` of `smoke.rs` is played through
//! `komersant::play`, for one player «a» from the intro to the end of January, with the bank
//! visited on each day in turn (the smoke visits it on 1 January; a visit can draw) or not at all. The days pass with no key;
//! a box, or any other read that waits for a key, fails the scan with its day. A change to the daily draws that makes the smoke
//! wait on a box therefore fails here, by name.
/// Only the replay's model constants and its quiet speaker: the scan has its own fakes.
#[allow(dead_code)]
#[path = "support/replay.rs"]
mod replay;

use adapter_highscores::HighScoreFiles;
use adapter_random::OriginalRandom;
use app::bankruptcy::Ports;
use app::main_screen::{GameError, GameState, MonthEndOutcome, MonthEndStep};
use app::month_end::MonthEnd;
use app::ports::{Clock, CrtLine, Key, NoLog, PlayerInput, Presenter, RandomSource, SoundCue, Timestamp, View, NO_LIMIT};
use komersant::{Machine, MonthEndProbe, NoScreen};
use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;
use replay::{Quiet, BANNER};

/// The seed `smoke.rs` passes in `KOMERSANT_SEED`, read from its `const SEED` line so that the two cannot part.
fn smoke_seed() -> u32 {
    let line = include_str!("smoke.rs").lines().find(|l| l.starts_with("const SEED: &str = \"")).expect("smoke.rs has a SEED line");
    u32::from_str_radix(line.split('"').nth(1).unwrap(), 16).unwrap()
}

/// Where the scan is: the intro, registration and the year end take keys; January takes none.
#[derive(Clone, Copy, PartialEq)]
enum Phase {
    /// The intro: Enter at the picture, then Del at the animation (sound off), as the smoke types them.
    Intro,
    /// Registration: `1` at each box (the welcome boxes and the player count), then the name «a» and Enter, as the smoke types.
    Boxes,
    /// After the name: Enter at the year end's two charts and its box.
    YearEnd,
    January,
}

#[derive(Clone)]
struct Shared {
    phase: Rc<Cell<Phase>>,
    /// Milliseconds since 12:00:00 of the clock.
    ms: Rc<Cell<u64>>,
    day: Rc<Cell<u16>>,
    /// The bank is visited when the panel of this day has been shown: F1, then Esc at its table.
    visit: Option<u16>,
    bank_keys: Rc<Cell<u8>>,
    /// A box was shown since the last key.
    boxed: Rc<Cell<bool>>,
    /// The name's letter was typed.
    named: Rc<Cell<bool>>,
}

struct Input(Shared, CrtLine);
impl PlayerInput for Input {
    fn next_key(&mut self, wait_ms: u32) -> Option<Key> {
        let s = &self.0;
        let phase = s.phase.get();
        if phase == Phase::Intro {
            if wait_ms == NO_LIMIT {
                return Some(Key::Enter); // the picture's key (rule 2)
            }
            s.phase.set(Phase::Boxes);
            return Some(Key::Del); // the animation's first read (rule 6)
        }
        if phase == Phase::January && s.visit.is_some_and(|v| s.day.get() >= v) && s.bank_keys.get() < 2 {
            s.bank_keys.set(s.bank_keys.get() + 1);
            return Some(if s.bank_keys.get() == 1 { Key::F(1) } else { Key::Esc });
        }
        if wait_ms != NO_LIMIT {
            // the tick's poll: no key, and the clock moves by the wait
            s.ms.set(s.ms.get() + u64::from(wait_ms));
            assert!(s.ms.get() < 3_600_000, "the scan ran an hour of play without reaching February");
            return None;
        }
        match phase {
            Phase::Boxes if s.boxed.replace(false) => Some(Key::Char('1')),
            Phase::Boxes if !s.named.replace(true) => Some(Key::Char('a')),
            Phase::Boxes => {
                s.phase.set(Phase::YearEnd);
                Some(Key::Enter)
            }
            Phase::YearEnd => Some(Key::Enter),
            Phase::Intro => unreachable!("the intro's reads are answered above"),
            Phase::January => panic!("a read that waits for a key on {} January", s.day.get()),
        }
    }
    fn read_line(&mut self, _max: usize) -> String {
        panic!("registration reads its line key by key")
    }
    fn flush(&mut self) {}
    fn key_pressed(&mut self) -> bool {
        panic!("a key is polled on {} January", self.0.day.get())
    }
    fn input_line(&mut self) -> &mut CrtLine {
        &mut self.1
    }
}

struct Screen(Shared);
impl Presenter for Screen {
    fn show(&mut self, view: View) {
        match view {
            View::MessageBox { .. } if self.0.phase.get() == Phase::Boxes => self.0.boxed.set(true),
            View::Panel(p) if self.0.phase.get() == Phase::January => self.0.day.set(p.day),
            View::MessageBox { title, text } if self.0.phase.get() == Phase::January => {
                panic!("a box on {} January: {:?} / {:?}", self.0.day.get(), title.ids().collect::<Vec<_>>(), text.ids().collect::<Vec<_>>())
            }
            _ => {}
        }
    }
    fn cue(&mut self, _: SoundCue) {}
}

struct Time(Shared);
impl Clock for Time {
    fn now(&self) -> Timestamp {
        let ms = 12 * 3_600_000 + self.0.ms.get();
        let s = ms / 1000;
        Timestamp { year: 2000, month: 1, day: 1, hour: (s / 3600) as u8, minute: (s / 60 % 60) as u8, second: (s % 60) as u8, hundredths: (ms % 1000 / 10) as u8 }
    }
    fn sleep(&mut self, ms: u32) {
        self.0.ms.set(self.0.ms.get() + u64::from(ms));
    }
}

/// The real month end for the year end before January; the next month end is the end of the scan.
struct Ends {
    phase: Rc<Cell<Phase>>,
}
impl MonthEndProbe for Ends {
    fn run(&mut self, month_end: &mut MonthEnd, g: &mut GameState, p: &mut Ports) -> Result<MonthEndOutcome, GameError> {
        if self.phase.get() == Phase::January {
            return Ok(MonthEndOutcome::GameOver);
        }
        let out = month_end.run(g, p)?;
        self.phase.set(Phase::January);
        Ok(out)
    }
}

/// One game from `seed` to the end of January, the bank visited on `visit`; the first box or key wait, as text.
fn scan(seed: u32, visit: Option<u16>) -> Result<(), String> {
    let s = Shared { phase: Rc::new(Cell::new(Phase::Intro)), ms: Rc::default(), day: Rc::default(), visit, bank_keys: Rc::default(), boxed: Rc::default(), named: Rc::default() };
    let dir = std::env::temp_dir().join(format!("kom-smoke-seed-{}-{seed:08x}-{visit:?}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let scores = HighScoreFiles::new(&dir);
    let result = catch_unwind(AssertUnwindSafe(|| {
        let (mut presenter, mut input, mut clock) = (Screen(s.clone()), Input(s.clone(), CrtLine::default()), Time(s.clone()));
        let mut random = |_| Box::new(OriginalRandom::new(seed)) as Box<dyn RandomSource>;
        let mut ends = Ends { phase: s.phase.clone() };
        let m = Machine { presenter: &mut presenter, input: &mut input, clock: &mut clock, speaker: &mut Quiet, log: &mut NoLog,
            screen: &NoScreen, scores: &scores, month_end_probe: Some(&mut ends), music: None, banner_len: BANNER, random: &mut random };
        komersant::play(m).unwrap();
    }));
    std::fs::remove_dir_all(&dir).unwrap();
    result.map_err(|e| e.downcast_ref::<String>().cloned().unwrap_or_else(|| "a panic".into()))?;
    if s.day.get() != 31 {
        return Err(format!("the scan ended on {} January", s.day.get()));
    }
    if visit.is_some() && s.bank_keys.get() != 2 {
        return Err("the bank was not visited".into());
    }
    Ok(())
}

#[test]
fn the_smoke_seed_opens_no_box_in_january() {
    let seed = smoke_seed();
    for visit in [None].into_iter().chain((1..=31).map(Some)) {
        if let Err(e) = scan(seed, visit) {
            panic!("seed {seed:08x}, bank visit {visit:?}: {e}");
        }
    }
}

/// The scan sees a box, and names it: the old seed 2e5aa50b, with E34's racetrack draw and its casino draws on the weekend of 2
/// and 3 January in the chain, meets E11's relative («Инюрколлегия» / «С прискорбием сообщаем, что у Вас умер» + «ла тетя») on 6
/// January (KOM-173; without the casino's draws it was E12's new tax rate, KOM-172). Without the presenter's box check the box's
/// key read would fail instead, with another message, so this test fails too.
#[test]
fn the_scan_fails_on_a_box() {
    let e = scan(0x2e5a_a50b, None).unwrap_err();
    assert!(e.starts_with("a box on 6 January: [MessageId(\"str_05d0_0e5b\")] / [MessageId(\"str_05d0_0e68\"), MessageId(\"ds_1502\")]"), "{e}");
}
