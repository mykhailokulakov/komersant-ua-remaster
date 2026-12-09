use adapter_debuglog::replay::{finish, log_over, ReplayClock, ReplayInput, Script, Stop};
use adapter_debuglog::{LoggedClock, LoggedInput, LoggedPresenter, LoggedRandom, Notes, Shared};
use adapter_highscores::{check_score_text, find_any_case, HighScoreFiles};
use adapter_random::OriginalRandom;
use app::bank_visit::bank_visit;
use app::credits::copyright;
use app::market::market_visit;
use app::exchange::exchange_visit;
use app::property::property_visit;
use app::bankruptcy::Ports;
use app::high_scores::show_last_years_table;
use app::main_screen::{handle_key, note_balances, show_note, tick_with_note, Action, GameError, GameState, MonthEndOutcome, MonthEndStep, TickEnd};
use app::month_end::MonthEnd;
use app::ports::{
    Clock, MessageId, GameEnd, GameLog, HighScoreRepository, Note, Param, PlayerInput, Presenter, RandomSource, SaveProblem, ScoreProblem, Speaker,
    Timestamp, View,
};
use app::quit::{farewell, normal_end, quit, QuitEnd};
use app::secretary::secretary_report;
use app::pause::pause;
use app::registration::{draw_frame, intro, title_and_registration};
use app::sound::Music;
use app::start_game::start_game;
use domain::bank::Accounts;
use domain::calendar::{Calendar, Turns};
use domain::high_scores::ScoreTable;
use domain::rolls::Rolls;
use domain::market::MarketError;
use domain::start::{StartError, MAX_PLAYERS};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Read;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};

pub const MUSIC_NAME: &str = "COMCASE.CMR";
pub const REPOSITORY_MUSIC: &str = "data/rada-1991/COMCASE.CMR";
pub const BUILT_IN_MUSIC: &[u8] = include_bytes!("../../../data/rada-1991/COMCASE.CMR");
const OLD_REPOSITORY_MUSIC: &str = "original/COMCASE.CMR";
const MUSIC_MAX: u64 = 1 << 20;

pub trait Screen {
    fn set_transition_mode(&self, mode: u8);
    fn set_pause_random(&self, random: Box<dyn RandomSource>);
    fn save_main(&self);
    fn restore_main(&self);
}

impl Screen for adapter_terminal::Terminal {
    fn set_transition_mode(&self, mode: u8) {
        adapter_terminal::Terminal::set_transition_mode(self, mode);
    }
    fn set_pause_random(&self, random: Box<dyn RandomSource>) {
        adapter_terminal::Terminal::set_pause_random(self, random);
    }
    fn save_main(&self) {
        adapter_terminal::Terminal::save_main(self);
    }
    fn restore_main(&self) {
        adapter_terminal::Terminal::restore_main(self);
    }
}

pub struct NoScreen;
impl Screen for NoScreen {
    fn set_transition_mode(&self, _: u8) {}
    fn set_pause_random(&self, _: Box<dyn RandomSource>) {}
    fn save_main(&self) {}
    fn restore_main(&self) {}
}

pub struct Machine<'a> {
    pub presenter: &'a mut dyn Presenter,
    pub input: &'a mut dyn PlayerInput,
    pub clock: &'a mut dyn Clock,
    pub speaker: &'a mut dyn Speaker,
    pub log: &'a mut dyn GameLog,
    pub screen: &'a dyn Screen,
    pub scores: &'a dyn HighScoreRepository,
    pub month_end_probe: Option<&'a mut dyn MonthEndProbe>,
    pub music: Option<Music>,
    pub banner_len: usize,
    pub random: &'a mut dyn FnMut(Timestamp) -> Box<dyn RandomSource>,
}

pub trait MonthEndProbe {
    fn run(&mut self, month_end: &mut MonthEnd, g: &mut GameState, p: &mut Ports) -> Result<MonthEndOutcome, GameError>;
}

struct Probed<'a, 'b> {
    month_end: MonthEnd<'a>,
    probe: Option<&'b mut dyn MonthEndProbe>,
}
impl MonthEndStep for Probed<'_, '_> {
    fn run(&mut self, g: &mut GameState, p: &mut Ports) -> Result<MonthEndOutcome, GameError> {
        match self.probe.as_deref_mut() {
            Some(probe) => probe.run(&mut self.month_end, g, p),
            None => self.month_end.run(g, p),
        }
    }
}

pub fn randomize_seed(t: Timestamp) -> u32 {
    let cx = u32::from(t.hour) << 8 | u32::from(t.minute);
    let dx = u32::from(t.second) << 8 | u32::from(t.hundredths);
    dx << 16 | cx
}

pub fn play(m: Machine) -> Result<(), RunTimeError> {
    play_keeping(m, &mut None)
}

pub fn play_keeping(m: Machine, state: &mut Option<GameState>) -> Result<(), RunTimeError> {
    let mut intro_random = OriginalRandom::new(randomize_seed(m.clock.now()));
    m.screen.set_transition_mode(intro_random.random(10) as u8 + 1);
    let mut music = m.music;
    let (presenter, input, clock, speaker, log) = (m.presenter, m.input, m.clock, m.speaker, m.log);
    let mut intro_ports = Ports { presenter: &mut *presenter, input: &mut *input, clock: &mut *clock, random: &mut intro_random, speaker: &mut *speaker, log: &mut *log };
    let sound_on = intro(&mut intro_ports, music.as_mut(), m.banner_len);
    m.screen.set_pause_random(Box::new(intro_random));
    let mut random = (m.random)(clock.now());
    let mut p = Ports { presenter, input, clock, random: random.as_mut(), speaker, log };
    draw_frame(p.presenter);
    let Some(reg) = title_and_registration(sound_on, &mut p) else {
        p.log.note(Note::GameEnd(GameEnd::Quit));
        farewell(&mut p);
        return Ok(());
    };
    let start = start_game(reg.player_count, p.random).map_err(RunTimeError::from)?;
    if let Some(m) = music.as_mut() {
        m.rewind();
    }
    let g = state.insert(GameState {
        turns: Turns::at_start(reg.player_count),
        start,
        calendar: Calendar::at_start(),
        accounts: [Accounts::default(); MAX_PLAYERS],
        names: reg.names,
        score: 0,
        sound_on: reg.sound_on,
        borrow_count: 0,
        events: domain::events::EventState::default(),
        music,
        high_scores: Default::default(),
        exchange: Default::default(),
    });
    p.presenter.show(View::MainScreen);
    let mut month_end = Probed { month_end: MonthEnd::new(m.scores), probe: m.month_end_probe };
    let mut note = None;
    loop {
        let key = match tick_with_note(g, &mut p, &mut month_end, &mut note).map_err(error)? {
            TickEnd::Key(key) => key,
            TickEnd::GameOver => {
                p.log.note(Note::GameEnd(GameEnd::Over));
                return Ok(());
            }
        };
        m.screen.save_main();
        let action = handle_key(key, g);
        match action {
            Action::Nothing => {}
            Action::Note(_) => p.speaker.set_on(g.sound_on),
            Action::Bank => bank_visit(g, &mut p).map_err(error)?,
            Action::Market => {
                if market_visit(g, &mut p).map_err(error)?.is_break() {
                    p.log.note(Note::GameEnd(GameEnd::Over));
                    return Ok(());
                }
            }
            Action::Exchange => exchange_visit(g, &mut p).map_err(error)?,
            Action::Property => property_visit(g, &mut p).map_err(error)?,
            Action::HighScores => {
                show_last_years_table(&mut p, g, m.scores).map_err(error)?;
            }
            Action::Secretary => secretary_report(g, &mut p).map_err(error)?,
            Action::Pause => pause(g, &mut p),
            Action::Credits => copyright(&mut p),
            Action::Quit => {
                if quit(g, &mut p).map_err(error)? == QuitEnd::GameOver {
                    p.log.note(Note::GameEnd(GameEnd::Quit));
                    normal_end(&mut p, g, m.scores).map_err(error)?;
                    return Ok(());
                }
            }
        }
        note_balances(g, p.log);
        m.screen.restore_main();
        if let Action::Note(text) = action {
            show_note(text, &mut p, &mut note);
        }
    }
}

fn error(e: GameError) -> RunTimeError {
    RunTimeError::from(e)
}

pub const RUN_TIME_ERROR: MessageId = MessageId("rtl_1462_01ef");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunTimeError {
    pub code: Option<u16>,
    detail: String,
}

impl From<GameError> for RunTimeError {
    fn from(e: GameError) -> Self {
        let code = match e {
            GameError::Real48(r) => Some(r.code()),
            GameError::ItemOutOfRange => None,
        };
        RunTimeError { code, detail: format!("{e:?}") }
    }
}

impl From<StartError> for RunTimeError {
    fn from(e: StartError) -> Self {
        let code = match e {
            StartError::Market(MarketError::Real48(r)) => Some(r.code()),
            StartError::Market(MarketError::ItemOutOfRange) | StartError::PlayerCount => None,
        };
        RunTimeError { code, detail: format!("{e:?}") }
    }
}

impl std::fmt::Display for RunTimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.detail)
    }
}

pub fn end_with_run_time_error(e: &RunTimeError, prefix: &str, log: Option<&Shared>) -> (String, u8) {
    if let Some(log) = log {
        log.borrow_mut().comment(&format!("run-time error: {e}"));
    }
    match e.code {
        Some(n) => (format!("{prefix}{n:03}."), u8::try_from(n).unwrap_or(1)),
        None => (format!("{}.", prefix.trim_end()), 1),
    }
}

impl RunTimeError {
    pub fn panic(payload: &(dyn std::any::Any + Send)) -> Self {
        let message = payload.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| payload.downcast_ref::<String>().cloned());
        RunTimeError { code: None, detail: format!("panic: {}", message.as_deref().unwrap_or("no message")) }
    }
}

pub fn catch_panic<T>(f: impl FnOnce() -> Result<T, RunTimeError>) -> Result<T, RunTimeError> {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|p| Err(RunTimeError::panic(&*p)))
}

pub fn quiet_panics() {
    std::panic::set_hook(Box::new(|_| {}));
}

pub const TERMINAL_SMALL: MessageId = MessageId("rmk_terminal_small");
pub const NOT_A_TERMINAL: MessageId = MessageId("rmk_not_a_terminal");

pub fn start_refusal(size: &std::io::Result<(u16, u16)>) -> Option<(MessageId, Vec<Param>)> {
    match size {
        Ok((cols, rows)) if *cols >= 80 && *rows >= 25 => None,
        Ok((cols, rows)) => Some((TERMINAL_SMALL, vec![Param::Text(format!("{cols} × {rows}."))])),
        Err(_) => Some((NOT_A_TERMINAL, vec![])),
    }
}

pub fn find_music(dir: &Path) -> Option<(String, Vec<u8>)> {
    let here = find_any_case(dir, MUSIC_NAME).ok().flatten();
    here.into_iter()
        .chain([REPOSITORY_MUSIC.to_owned()])
        .find_map(|f| music_bytes(dir, &f).filter(|b| Music::from_bytes(b).is_some()).map(|bytes| (f, bytes)))
}

fn music_bytes(dir: &Path, name: &str) -> Option<Vec<u8>> {
    if name == REPOSITORY_MUSIC || name == OLD_REPOSITORY_MUSIC {
        return Some(BUILT_IN_MUSIC.to_vec());
    }
    read_regular(&dir.join(name))
}

pub fn data_dir(os: &str, var: impl Fn(&str) -> Option<OsString>, is_dir: impl Fn(&Path) -> bool) -> (PathBuf, PathBuf) {
    let set = |name: &str| var(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let named = set("KOMERSANT_DATA_DIR").filter(|d| !d.components().any(|c| c == std::path::Component::ParentDir));
    if let Some(dir) = named {
        return adapter_highscores::split(dir);
    }
    let usable = |name: &str| set(name).filter(|p| p.is_absolute() && is_dir(p));
    if os == "windows" {
        return usable("APPDATA").map_or_else(|| (PathBuf::from("."), PathBuf::new()), |appdata| (appdata, PathBuf::from("komersant")));
    }
    let xdg = (os != "macos").then(|| usable("XDG_DATA_HOME")).flatten();
    let below = if os == "macos" { "Library/Application Support/komersant" } else { ".local/share/komersant" };
    match (xdg, usable("HOME")) {
        (Some(xdg), _) => (xdg, PathBuf::from("komersant")),
        (None, Some(home)) => (home, PathBuf::from(below)),
        (None, None) => (PathBuf::from("."), PathBuf::new()),
    }
}

fn is_music_name(path: &str) -> bool {
    path.eq_ignore_ascii_case(MUSIC_NAME) || path == REPOSITORY_MUSIC || path == OLD_REPOSITORY_MUSIC
}

fn not_a_music_name(path: &str) -> String {
    format!("the log names the music file {path:?}, which is not a name the game gives its music ({MUSIC_NAME} in any letter case, {REPOSITORY_MUSIC})")
}

fn read_regular(path: &Path) -> Option<Vec<u8>> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MUSIC_MAX {
        return None;
    }
    let mut bytes = vec![];
    std::fs::File::open(path).ok()?.take(MUSIC_MAX + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= MUSIC_MAX).then_some(bytes)
}

pub fn sha256(bytes: &[u8]) -> String {
    sha256::hex(bytes)
}

pub fn same_music(here: &str, logged: &str) -> bool {
    here != "unknown" && here == logged
}

pub struct Blank;
impl Presenter for Blank {
    fn show(&mut self, _: View) {}
}

pub struct Silent;
impl Speaker for Silent {
    fn sound(&mut self, _: u16) {}
    fn no_sound(&mut self) {}
    fn beep(&mut self) {}
    fn set_on(&mut self, _: bool) {}
}

pub struct ReadOnlyScores<R = HighScoreFiles> {
    files: R,
    saved: RefCell<BTreeMap<u8, ScoreTable>>,
}
impl<R: HighScoreRepository> ReadOnlyScores<R> {
    pub fn new(files: R) -> Self {
        ReadOnlyScores { files, saved: RefCell::default() }
    }
}
impl<R: HighScoreRepository> HighScoreRepository for ReadOnlyScores<R> {
    fn load(&self, table_number: u8) -> Result<ScoreTable, ScoreProblem> {
        match self.saved.borrow().get(&table_number) {
            Some(table) => Ok(table.clone()),
            None => self.files.load(table_number),
        }
    }
    fn save(&self, table_number: u8, table: &ScoreTable) -> Result<(), SaveProblem> {
        check_score_text(table)?;
        self.saved.borrow_mut().insert(table_number, table.clone());
        Ok(())
    }
}

pub fn score_files(base: &Path, below: &Path) -> HighScoreFiles {
    HighScoreFiles::with_shipped_below(base, below)
}

pub fn logged_random(log: &Shared, seed: u32) -> Box<dyn RandomSource> {
    log.borrow_mut().seed(seed);
    Box::new(LoggedRandom { inner: OriginalRandom::new(seed), log: log.clone() })
}

pub fn replay(text: &str, music_dir: &Path, scores: impl HighScoreRepository, banner_len: usize) -> Result<Stop, String> {
    let script = Script::parse(text)?;
    let music = match &script.music {
        None => None,
        Some((logged, sha)) => {
            if !is_music_name(logged) {
                return Err(not_a_music_name(logged));
            }
            let path = logged.as_str();
            let bytes = music_bytes(music_dir, path).ok_or(format!("the log was written with the music file {path:?}, which is not here"))?;
            let here = sha256(&bytes);
            if !same_music(&here, sha) {
                return Err(format!("the music file {path:?} differs from the one the log was written with (sha256 {here}, the log has {sha})"));
            }
            Music::from_bytes(&bytes)
        }
    };
    let seed = script.seed;
    let log = log_over(script);
    let mut presenter = LoggedPresenter { inner: Blank, log: log.clone() };
    let mut input = LoggedInput { inner: ReplayInput::new(log.clone()), log: log.clone() };
    let mut clock = LoggedClock { inner: ReplayClock { log: log.clone() }, log: log.clone() };
    let mut notes = Notes(log.clone());
    let scores = ReadOnlyScores::new(scores);
    let mut random = |now| logged_random(&log, seed.unwrap_or_else(|| randomize_seed(now)));
    let machine = Machine {
        presenter: &mut presenter,
        input: &mut input,
        clock: &mut clock,
        speaker: &mut Silent,
        log: &mut notes,
        screen: &NoScreen,
        scores: &scores,
        month_end_probe: None,
        music,
        banner_len,
        random: &mut random,
    };
    match catch_unwind(AssertUnwindSafe(|| play(machine))) {
        Ok(Err(e)) => Err(format!("run-time error: {e}")),
        Ok(Ok(())) => Ok(finish(&log, Ok(()))),
        Err(p) => Ok(finish(&log, Err(p))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn a_terminal_under_80_by_25_or_none_is_refused() {
        assert_eq!(start_refusal(&Ok((80, 25))), None);
        assert_eq!(start_refusal(&Ok((132, 50))), None);
        assert_eq!(start_refusal(&Ok((79, 25))), Some((TERMINAL_SMALL, vec![Param::Text("79 × 25.".into())])));
        assert_eq!(start_refusal(&Ok((80, 24))), Some((TERMINAL_SMALL, vec![Param::Text("80 × 24.".into())])));
        assert_eq!(start_refusal(&Err(std::io::Error::other("not a tty"))), Some((NOT_A_TERMINAL, vec![])));
    }

    fn dir(case: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("komersant-music-{case}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("data/rada-1991")).unwrap();
        d
    }

    fn load_music_from(d: &Path) -> Option<Music> {
        find_music(d).and_then(|(_, b)| Music::from_bytes(&b))
    }

    fn music_in(d: &Path) -> Option<(String, bool)> {
        find_music(d).map(|(f, b)| (f, b == BUILT_IN_MUSIC))
    }

    #[test]
    fn load_music_takes_only_a_playable_regular_file() {
        let built_in = Some((REPOSITORY_MUSIC.to_owned(), true));
        assert_eq!(music_in(&dir("missing")), built_in, "missing");
        let d = dir("directory");
        std::fs::create_dir(d.join("comcase.cmr")).unwrap();
        assert_eq!(music_in(&d), built_in, "a directory");
        for (case, bytes) in [("empty", vec![]), ("odd", vec![53, 0x37, 1]), ("over", vec![0; MUSIC_MAX as usize + 2])] {
            let d = dir(case);
            std::fs::write(d.join("comcase.cmr"), bytes).unwrap();
            assert_eq!(music_in(&d), built_in, "{case}");
        }
        let d = dir("valid");
        std::fs::write(d.join("comcase.cmr"), [53, 0x37]).unwrap();
        assert_eq!(load_music_from(&d).map(|mut m| m.next_note().hz), Some(165), "valid");
        assert_eq!(music_in(&d).map(|(_, built_in)| built_in), Some(false), "the folder's file first");
        let d = dir("ignored");
        std::fs::write(d.join("data/rada-1991/COMCASE.CMR"), [33, 0x37]).unwrap();
        assert_eq!(music_in(&d), built_in, "data/rada-1991/ is not read at run time");
    }

    #[test]
    fn the_built_in_music_is_the_shipped_file() {
        let shipped = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/rada-1991/COMCASE.CMR")).unwrap();
        assert!(BUILT_IN_MUSIC == shipped.as_slice(), "the built-in music is not data/rada-1991/COMCASE.CMR");
        assert!(Music::from_bytes(BUILT_IN_MUSIC).is_some());
    }

    fn abs(name: &str) -> String {
        if cfg!(windows) { format!("C:\\{name}") } else { format!("/{name}") }
    }

    fn data_dir_with(os: &str, vars: &[(&str, &str)]) -> (PathBuf, PathBuf) {
        let folders = [abs("h"), abs("x")].map(PathBuf::from);
        data_dir(os, |k| vars.iter().find(|(n, _)| *n == k).map(|(_, v)| OsString::from(v)), |p| folders.iter().any(|f| f == p))
    }

    #[test]
    fn the_data_folder_per_system() {
        let p = |base: &str, below: &str| (PathBuf::from(base), PathBuf::from(below));
        let (h, x, gone) = (abs("h"), abs("x"), abs("gone"));
        let (h, x, gone) = (h.as_str(), x.as_str(), gone.as_str());
        let mac = p(h, "Library/Application Support/komersant");
        let linux = p(h, ".local/share/komersant");
        let windows = p(h, "komersant");
        assert_eq!(data_dir_with("macos", &[("HOME", h)]), mac);
        assert_eq!(data_dir_with("macos", &[("HOME", h), ("XDG_DATA_HOME", x)]), mac, "macOS has no XDG");
        assert_eq!(data_dir_with("macos", &[("XDG_DATA_HOME", x)]), p(".", ""), "macOS has no XDG, even with no HOME");
        assert_eq!(data_dir_with("linux", &[("HOME", h)]), linux);
        assert_eq!(data_dir_with("linux", &[("HOME", h), ("XDG_DATA_HOME", x)]), p(x, "komersant"));
        assert_eq!(data_dir_with("linux", &[("XDG_DATA_HOME", x)]), p(x, "komersant"), "no HOME, a usable XDG_DATA_HOME (SPEC 5)");
        for xdg in ["", "x", "./x", gone] {
            assert_eq!(data_dir_with("linux", &[("HOME", h), ("XDG_DATA_HOME", xdg)]), linux, "XDG_DATA_HOME {xdg:?}");
            assert_eq!(data_dir_with("linux", &[("XDG_DATA_HOME", xdg)]), p(".", ""), "XDG_DATA_HOME {xdg:?} and no HOME");
        }
        assert_eq!(data_dir_with("windows", &[("APPDATA", h)]), windows);
        assert_eq!(data_dir_with("windows", &[("APPDATA", h), ("HOME", x), ("XDG_DATA_HOME", x)]), windows, "Windows has no HOME or XDG");
        assert_eq!(data_dir_with("windows", &[("HOME", h), ("XDG_DATA_HOME", x)]), p(".", ""), "no APPDATA: the current folder");
        let not_absolute: &[&str] = if cfg!(windows) { &["\\h", "C:h"] } else { &[] };
        for (os, home, var) in [("macos", &mac, "HOME"), ("linux", &linux, "HOME"), ("windows", &windows, "APPDATA")] {
            for (dir, want) in [("/d", p("/", "d")), ("/d/", p("/", "d")), ("/d/.", p("/", "d")), (&*format!("{h}/k"), p(h, "k")), (".", p(".", "")), ("x", p(".", "x")), ("s/c/", p("s", "c"))] {
                assert_eq!(data_dir_with(os, &[(var, h), ("XDG_DATA_HOME", x), ("KOMERSANT_DATA_DIR", dir)]), want, "{os}: the override {dir:?}");
            }
            for dir in ["", "..", "../x", "a/../b", &*format!("{h}/..")] {
                assert_eq!(&data_dir_with(os, &[(var, h), ("KOMERSANT_DATA_DIR", dir)]), home, "{os}: the override {dir:?} is refused");
            }
            for v in [None, Some(""), Some("h"), Some(gone)].into_iter().chain(not_absolute.iter().map(|v| Some(*v))) {
                let vars: Vec<(&str, &str)> = v.map(|v| (var, v)).into_iter().collect();
                assert_eq!(data_dir_with(os, &vars), p(".", ""), "{os}: {var} {v:?}");
            }
        }
    }

    fn case_sensitive(d: &Path) -> bool {
        std::fs::write(d.join("probe"), "").unwrap();
        let sensitive = !d.join("PROBE").exists();
        std::fs::remove_file(d.join("probe")).unwrap();
        assert!(sensitive || !cfg!(target_os = "linux"), "{d:?} ignores letter case on Linux");
        sensitive
    }

    #[test]
    fn the_music_file_is_found_in_any_letter_case() {
        let d = dir("mixed");
        if !case_sensitive(&d) {
            return;
        }
        std::fs::write(d.join("Comcase.cmr"), [53, 0x37]).unwrap();
        assert_eq!(find_music(&d).map(|(f, _)| f).as_deref(), Some("Comcase.cmr"), "the original's spelling");
        std::fs::write(d.join("comcase.cmr"), [63, 0x37]).unwrap();
        assert_eq!(find_music(&d).map(|(f, _)| f).as_deref(), Some("Comcase.cmr"), "C (43h) before c (63h)");
        std::fs::write(d.join("COMCASE.CMR"), [83, 0x37]).unwrap();
        assert_eq!(find_music(&d).map(|(f, b)| (f, b[0])), Some(("COMCASE.CMR".to_owned(), 83)), "the upper-case name first");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_log_may_name_the_music_in_any_letter_case() {
        for path in ["Comcase.cmr", "comcase.cmr", "COMCASE.CMR", "cOmCaSe.CmR", "data/rada-1991/COMCASE.CMR", "original/COMCASE.CMR"] {
            assert!(is_music_name(path), "{path}");
        }
        for path in ["original/comcase.cmr", "data/rada-1991/comcase.cmr", "../COMCASE.CMR", "/tmp/COMCASE.CMR", "./COMCASE.CMR", "COMCASE.CMR/", "COMCASE.CMR ", ""] {
            assert!(!is_music_name(path), "{path}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_fifo_never_blocks_the_start() {
        let d = dir("fifo");
        let made = std::process::Command::new("mkfifo").arg(d.join("comcase.cmr")).status().unwrap();
        assert!(made.success());
        let (done, wait) = std::sync::mpsc::channel();
        let path = d.clone();
        std::thread::spawn(move || done.send(music_in(&path).is_some_and(|(_, built_in)| built_in)).unwrap());
        assert_eq!(wait.recv_timeout(std::time::Duration::from_secs(5)), Ok(true), "refused at once");
    }

    #[test]
    fn a_music_path_find_music_cannot_give_is_refused_unread() {
        let d = std::env::temp_dir().join(format!("komersant-hash-check-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("sub")).unwrap();
        let decoy = d.join("COMCASE.CMR");
        std::fs::write(&decoy, [53, 0x37]).unwrap();
        let sha = sha256(&[53, 0x37]);
        let log = |path: &str| format!("{}\n# music {path:?} sha256 {sha}\n", adapter_debuglog::FORMAT);
        for path in [decoy.to_str().unwrap(), "../COMCASE.CMR", "../NOFILE.CMR"] {
            let got = replay(&log(path), &d.join("sub"), score_files(&d.join("sub"), Path::new("")), 10);
            let refusal = format!("the log names the music file {path:?}, which is not a name the game gives its music (COMCASE.CMR in any letter case, data/rada-1991/COMCASE.CMR)");
            assert_eq!(got, Err(refusal), "{path}");
            assert!(!got.unwrap_err().contains(&sha), "{path}: no hash");
        }
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_log_naming_the_repository_music_replays_with_the_built_in_music() {
        let d = dir("old-music-path");
        std::fs::write(d.join("data/rada-1991/COMCASE.CMR"), [53, 0x37]).unwrap();
        for path in [REPOSITORY_MUSIC, OLD_REPOSITORY_MUSIC] {
            let log = |sha: &str| format!("{}\n# music {path:?} sha256 {sha}\n", adapter_debuglog::FORMAT);
            let same = replay(&log(&sha256(BUILT_IN_MUSIC)), &d, score_files(&d, Path::new("")), 10);
            assert!(!same.as_ref().is_err_and(|e| e.contains("music")), "{path} replays: {same:?}");
            let changed = replay(&log(&sha256(&[53, 0x37])), &d, score_files(&d, Path::new("")), 10).unwrap_err();
            assert!(changed.contains("differs from the one the log was written with"), "{path}: {changed}");
        }
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_seed_packs_the_time_as_randomize_does() {
        let t = |hour, minute, second, hundredths| Timestamp { year: 1991, month: 9, day: 27, hour, minute, second, hundredths };
        assert_eq!(randomize_seed(t(0x56, 0x78, 0x12, 0x34)), 0x1234_5678);
        assert_eq!(randomize_seed(t(12, 0, 0, 74)), 0x004A_0C00);
    }

    #[test]
    fn unknown_music_hashes_never_match() {
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(same_music(abc, abc));
        assert!(!same_music("unknown", "unknown"));
        assert!(!same_music(abc, "unknown") && !same_music("unknown", abc));
    }

    #[test]
    fn sha256_of_abc() {
        assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn score_files_fall_back_to_the_built_in_shipped_tables() {
        let d = dir("scores");
        std::fs::remove_dir_all(d.join("data")).unwrap();
        let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/rada-1991");
        let table = score_files(&d, Path::new("")).load(0).unwrap();
        assert_eq!(table, HighScoreFiles::new(&shipped).load(0).unwrap());
        assert_ne!(table, ScoreTable::empty());
        assert_eq!(HighScoreFiles::new(&d).load(0).unwrap(), ScoreTable::empty(), "the folder itself has none");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn read_only_scores_keep_a_save_for_the_run() {
        let d = std::env::temp_dir().join(format!("komersant-scores-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let rec = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/rada-1991/COMERS00.REC")).unwrap();
        std::fs::write(d.join("COMERS00.REC"), &rec).unwrap();
        let scores = ReadOnlyScores::new(HighScoreFiles::new(d.clone()));
        let mut table = scores.load(0).unwrap();
        table.rows[0].name = String::from("a");
        table.rows[0].score = 999;
        scores.save(0, &table).unwrap();
        assert_eq!(scores.load(0).unwrap(), table, "table 0 reads back as saved");
        assert_eq!(scores.load(1).unwrap(), ScoreTable::empty(), "table 1 is still the folder's (no file: the empty table)");
        let names: Vec<_> = std::fs::read_dir(&d).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(names, ["COMERS00.REC"], "nothing written");
        assert_eq!(std::fs::read(d.join("COMERS00.REC")).unwrap(), rec, "the file unchanged");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn read_only_scores_refuse_what_the_files_refuse() {
        let scores = ReadOnlyScores::new(HighScoreFiles::new(std::env::temp_dir().join("komersant-no-such-folder")));
        for (field, row) in [("name", 2), ("date", 6)] {
            let mut t = ScoreTable::empty();
            if field == "name" {
                t.rows[row].name = "a\tb".into();
            } else {
                t.rows[row].date = "123456789".into();
            }
            assert_eq!(scores.save(0, &t), Err(SaveProblem::BadText { row, field }), "{field}");
            assert_eq!(scores.load(0).unwrap(), ScoreTable::empty(), "{field}: not kept");
        }
    }
}
