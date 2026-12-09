use super::replay::{ran_out, replay, Quiet, ReplayInput, BANNER};
use adapter_highscores::HighScoreFiles;
use adapter_random::OriginalRandom;
use app::main_screen::GameState;
use app::ports::{Clock, Key, NoLog, PlayerInput, Presenter, RandomSource, Timestamp, View};
use komersant::{Machine, MonthEndProbe, NoScreen, ReadOnlyScores, Screen};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::path::PathBuf;

pub fn original() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/rada-1991"))
}

pub fn original_scores() -> ReadOnlyScores {
    ReadOnlyScores::new(HighScoreFiles::new(original()))
}

pub struct Ports<'a> {
    pub presenter: &'a mut dyn Presenter,
    pub input: &'a mut dyn PlayerInput,
    pub clock: &'a mut dyn Clock,
    pub screen: &'a dyn Screen,
    pub month_end_probe: Option<&'a mut dyn MonthEndProbe>,
    pub random: &'a mut dyn FnMut(Timestamp) -> Box<dyn RandomSource>,
}

pub fn play_on(p: Ports, state: &mut Option<GameState>) -> std::thread::Result<()> {
    let scores = original_scores();
    catch_unwind(AssertUnwindSafe(|| {
        let (mut speaker, mut log) = (Quiet, NoLog);
        let month_end_probe = p.month_end_probe.map(|probe| probe as &mut dyn MonthEndProbe);
        let m = Machine { presenter: p.presenter, input: p.input, clock: p.clock, speaker: &mut speaker, log: &mut log, screen: p.screen,
            scores: &scores, month_end_probe, music: super::shipped_music(), banner_len: BANNER, random: p.random };
        komersant::play_keeping(m, state).unwrap_or_else(|e| panic!("run-time error: {e}"))
    }))
}

pub struct Played<I> {
    pub views: Vec<(usize, View)>,
    pub state: Option<GameState>,
    pub input: I,
    pub ran_out: bool,
}

pub fn play<I: PlayerInput>(seed: u32, keys: Vec<Key>, wrap: impl FnOnce(ReplayInput) -> I) -> Played<I> {
    let last = keys.len();
    let (input, mut clock, mut presenter) = replay(keys);
    let mut input = wrap(input);
    let mut random = |_| Box::new(OriginalRandom::new(seed)) as Box<dyn RandomSource>;
    let mut state = None;
    let ports = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, screen: &NoScreen, month_end_probe: None, random: &mut random };
    let ran_out = match play_on(ports, &mut state) {
        Ok(()) => false,
        Err(p) if p.downcast_ref::<String>() == Some(&ran_out(last)) => true,
        Err(p) => {
            eprintln!("seed {seed:08x}: the replay panicked");
            resume_unwind(p)
        }
    };
    Played { views: presenter.views, state, input, ran_out }
}
