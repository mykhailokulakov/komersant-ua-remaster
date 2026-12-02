//! The one rig that replays a script through the game loop the binary runs (`komersant::play_keeping`, KOM-281): the fixed half
//! of `Machine` (a quiet speaker, no log, the shipped music, the original's banner `BANNER`, the score files of `original/`) lives here,
//! and a test brings only the ports it varies.
use super::replay::{ran_out, replay, Quiet, ReplayInput, BANNER};
use adapter_highscores::HighScoreFiles;
use adapter_random::OriginalRandom;
use app::main_screen::GameState;
use app::ports::{Clock, Key, NoLog, PlayerInput, Presenter, RandomSource, Timestamp, View};
use komersant::{Machine, MonthEndProbe, NoScreen, ReadOnlyScores, Screen};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::path::PathBuf;

/// `original/`, which the stand copies whole before a run.
pub fn original() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../original"))
}

/// The score files of `original/`, read and never written, as the stand's copy holds them (KOM-272, PR-181 R2 QUAL 15).
pub fn original_scores() -> ReadOnlyScores {
    ReadOnlyScores::new(HighScoreFiles::new(original()))
}

/// The ports a replay varies; `play_on` fixes the rest of `Machine`.
pub struct Ports<'a> {
    pub presenter: &'a mut dyn Presenter,
    pub input: &'a mut dyn PlayerInput,
    pub clock: &'a mut dyn Clock,
    pub screen: &'a dyn Screen,
    pub month_end_probe: Option<&'a mut dyn MonthEndProbe>,
    pub random: &'a mut dyn FnMut(Timestamp) -> Box<dyn RandomSource>,
}

/// `play_keeping` on `p` and the fixed half of `Machine`, the state kept in `state`. A run-time error panics; the panic that
/// ended the game, if any, is returned.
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

/// What a replay of `play` showed and kept.
pub struct Played<I> {
    /// Each view with the keys read when it was shown.
    pub views: Vec<(usize, View)>,
    pub state: Option<GameState>,
    /// The replay input, as `wrap` made it.
    pub input: I,
    /// The game asked for a key after the last one; otherwise it ended with keys left or none.
    pub ran_out: bool,
}

/// The game on `seed` and `keys`, the replay input wrapped by `wrap`, until the keys run out or the game ends. Any other panic
/// fails the caller, with the seed.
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
