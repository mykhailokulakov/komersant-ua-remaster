//! The game loop of the composition root (docs/architecture.md § 7), shared by the binary, the debug log's replay (KOM-263), the
//! golden replay, the smoke-seed scan and the seed finder (KOM-272), and the log's replay itself.
use adapter_debuglog::replay::{finish, log_over, ReplayClock, ReplayInput, Script, Stop};
use adapter_debuglog::{LoggedClock, LoggedInput, LoggedPresenter, LoggedRandom, Notes, Shared};
use adapter_highscores::{check_score_text, HighScoreFiles};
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
    Clock, GameEnd, GameLog, HighScoreRepository, Note, PlayerInput, Presenter, RandomSource, SaveProblem, ScoreProblem, SoundCue, Speaker,
    Timestamp, View,
};
use app::quit::{normal_end, quit, QuitEnd};
use app::secretary::secretary_report;
use app::pause::pause;
use app::registration::{draw_frame, intro, title_and_registration};
use app::sound::Music;
use app::start_game::start_game;
use domain::bank::Accounts;
use domain::calendar::{Calendar, Turns};
use domain::high_scores::ScoreTable;
use domain::rolls::Rolls;
use domain::start::MAX_PLAYERS;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::process::{Command, Stdio};

/// Where the music file is looked for: the current directory, as the original does with «Comcase.cmr» (0DB6:5470; DOS names
/// ignore case), then the repository's read-only copy, so a run from the repository root plays it (KOM-143 Q4).
pub const MUSIC_FILES: [&str; 3] = ["comcase.cmr", "COMCASE.CMR", "original/COMCASE.CMR"];
/// Far above the shipped file's 1580 bytes; a larger file is no music (`spec/departures.md`, Music file).
const MUSIC_MAX: u64 = 1 << 20;

/// What the terminal does beside the ports: the intro's transition mode and the main screen kept under a visit.
pub trait Screen {
    fn set_transition_mode(&self, mode: u8);
    /// The pause screen's own generator for its decoration (`spec/departures.md`, Pause screen draws: F11 (b)).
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

/// No screen: the replay draws nothing.
pub struct NoScreen;
impl Screen for NoScreen {
    fn set_transition_mode(&self, _: u8) {}
    fn set_pause_random(&self, _: Box<dyn RandomSource>) {}
    fn save_main(&self) {}
    fn restore_main(&self) {}
}

/// Everything `play` runs on.
pub struct Machine<'a> {
    pub presenter: &'a mut dyn Presenter,
    pub input: &'a mut dyn PlayerInput,
    pub clock: &'a mut dyn Clock,
    pub speaker: &'a mut dyn Speaker,
    pub log: &'a mut dyn GameLog,
    pub screen: &'a dyn Screen,
    pub scores: &'a dyn HighScoreRepository,
    /// A test's probe around the month end; `None` runs it plain.
    pub month_end_probe: Option<&'a mut dyn MonthEndProbe>,
    pub music: Option<Music>,
    /// The banner's length in characters, for the intro's slide-in and letter loop (`spec/departures.md`, Translated banner).
    pub banner_len: usize,
    /// The game's generator, from the clock where `Randomize` (0AB6:0C42) reads it.
    pub random: &'a mut dyn FnMut(Timestamp) -> Box<dyn RandomSource>,
}

/// A test's view of the month end (`MonthEnd`, 0000:020E), which `play` builds on `Machine.scores`, the store the year's results
/// read too. The probe decides when to run it.
pub trait MonthEndProbe {
    fn run(&mut self, month_end: &mut MonthEnd, g: &mut GameState, p: &mut Ports) -> Result<MonthEndOutcome, GameError>;
}

/// The month end the tick calls: the real one, through the probe when there is one.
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

/// `Randomize` (1462:0ED6): `DS:1D08 := CX` (hour, minute), `DS:1D0A := DX` (second, hundredths) of `GetTime`.
pub fn randomize_seed(t: Timestamp) -> u32 {
    let cx = u32::from(t.hour) << 8 | u32::from(t.minute);
    let dx = u32::from(t.second) << 8 | u32::from(t.hundredths);
    dx << 16 | cx
}

/// MAIN (0000:5ABA): the intro, the key bar, registration, `InitRandomGameData`, `DrawMainScreen`, then the main loop until a
/// quit or a bankruptcy ends the game; after the last quit, `normal_end`: every year's table (`high-scores.md` rule 21), the
/// wipe's tone, the toolkit advert's two screens (`intro-credits.md` rule 18) and the wipe's tone again.
pub fn play(m: Machine) -> Result<(), String> {
    play_keeping(m, &mut None)
}

/// `play`, with the game state kept in `state` from `InitRandomGameData` on, also when a port's panic ends the game.
pub fn play_keeping(m: Machine, state: &mut Option<GameState>) -> Result<(), String> {
    // the intro's own Randomize (0AB6:0861) feeds only its presenter-local draws, here the transition's mode (0AB6:088B), and
    // never reaches gameplay (`spec/departures.md`, Clock seed)
    let mut intro_random = OriginalRandom::new(randomize_seed(m.clock.now()));
    m.screen.set_transition_mode(intro_random.random(10) as u8 + 1);
    let mut music = m.music; // orig: 0AB6:08A0
    let (presenter, input, clock, speaker, log) = (m.presenter, m.input, m.clock, m.speaker, m.log);
    let mut intro_ports = Ports { presenter: &mut *presenter, input: &mut *input, clock: &mut *clock, random: &mut intro_random, speaker: &mut *speaker, log: &mut *log };
    let sound_on = intro(&mut intro_ports, music.as_mut(), m.banner_len);
    // the intro's generator goes on as the pause's presenter-local one, so the pause draws nothing from the game's stream
    m.screen.set_pause_random(Box::new(intro_random));
    let mut random = (m.random)(clock.now()); // orig: 0AB6:0C42
    let mut p = Ports { presenter, input, clock, random: random.as_mut(), speaker, log };
    draw_frame(p.presenter); // orig: 0000:5B24
    let reg = title_and_registration(sound_on, &mut p); // orig: 0000:5B29
    let start = start_game(reg.player_count, p.random).map_err(|e| format!("{e:?}"))?; // orig: 0000:5B2E
    if let Some(m) = music.as_mut() {
        m.rewind(); // orig: 0AB6:0D5B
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
    p.presenter.show(View::MainScreen); // orig: 0000:5B33
    let mut month_end = Probed { month_end: MonthEnd::new(m.scores), probe: m.month_end_probe };
    let mut note = None; // when the toggle note on screen was shown (R67)
    loop {
        let key = match tick_with_note(g, &mut p, &mut month_end, &mut note).map_err(error)? {
            TickEnd::Key(key) => key,
            TickEnd::GameOver => {
                p.log.note(Note::GameEnd(GameEnd::Over));
                return Ok(());
            }
        };
        m.screen.save_main(); // orig: 0000:5B54-5B67
        let action = handle_key(key, g);
        match action {
            Action::Nothing | Action::Note(_) => {}
            Action::Bank => bank_visit(g, &mut p).map_err(error)?,
            Action::Market => {
                if market_visit(g, &mut p).map_err(error)?.is_break() {
                    p.log.note(Note::GameEnd(GameEnd::Over)); // the premium's bankruptcy ended the game (0DB6:540F-5436)
                    return Ok(());
                }
            }
            Action::Exchange => exchange_visit(g, &mut p).map_err(error)?,
            Action::Property => property_visit(g, &mut p).map_err(error)?,
            Action::HighScores => {
                show_last_years_table(&mut p, g).map_err(error)?;
            }
            Action::Secretary => secretary_report(g, &mut p).map_err(error)?,
            Action::Pause => pause(g, &mut p),
            Action::Credits => copyright(&mut p),
            Action::Quit => {
                if quit(g, &mut p) == QuitEnd::GameOver {
                    p.log.note(Note::GameEnd(GameEnd::Quit));
                    normal_end(&mut p, g, m.scores).map_err(error)?; // orig: 0000:5CD1-5CDE
                    return Ok(());
                }
            }
        }
        note_balances(g, p.log);
        m.screen.restore_main(); // orig: 0000:5CAF-5CC2
        if let Action::Note(text) = action {
            show_note(text, &mut p, &mut note); // after the restore, which would wipe it
        }
    }
}

fn error(e: GameError) -> String {
    format!("{e:?}")
}

/// The first music file found and read, with the name it was found under. A file the game cannot play, or none, leaves the game
/// without music, with no error, as the original runs when `FileExists` fails (0DB6:54C8).
pub fn find_music(dir: &Path) -> Option<(&'static str, Vec<u8>)> {
    MUSIC_FILES.iter().find_map(|f| read_regular(&dir.join(f)).map(|bytes| (*f, bytes))).filter(|(_, b)| Music::from_bytes(b).is_some())
}

/// A regular file's bytes, if it has at most `MUSIC_MAX`. The type is checked before the open, so a FIFO or a directory never
/// blocks the start (review round 1, QUAL 3).
fn read_regular(path: &Path) -> Option<Vec<u8>> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MUSIC_MAX {
        return None;
    }
    let mut bytes = vec![];
    // a file swapped after the check is still read no further than the cap
    std::fs::File::open(path).ok()?.take(MUSIC_MAX + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= MUSIC_MAX).then_some(bytes)
}

/// The sha256 of `bytes` in hex, from macOS's `shasum` as `stand` takes it (R24: this machine only), or `unknown`.
pub fn sha256(bytes: &[u8]) -> String {
    let run = || -> Option<String> {
        let mut child = Command::new("/usr/bin/shasum").args(["-a", "256"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().ok()?;
        child.stdin.take()?.write_all(bytes).ok()?;
        let out = child.wait_with_output().ok()?;
        let hex = String::from_utf8(out.stdout).ok()?.split_whitespace().next()?.to_string();
        (out.status.success() && hex.len() == 64).then_some(hex)
    };
    run().unwrap_or_else(|| "unknown".into())
}

/// The file here is the one the log was written with: both hashes known and equal. `unknown` is a hash that could not be taken,
/// so it matches nothing, itself included (round 1, SPEC 1).
pub fn same_music(here: &str, logged: &str) -> bool {
    here != "unknown" && here == logged
}

/// A presenter that draws nothing.
pub struct Blank;
impl Presenter for Blank {
    fn show(&mut self, _: View) {}
    fn cue(&mut self, _: SoundCue) {}
}

/// A speaker that plays nothing.
pub struct Silent;
impl Speaker for Silent {
    fn sound(&mut self, _: u16) {}
    fn no_sound(&mut self) {}
}

/// The score files of the folder, read and never written: a replay changes no file. A table saved during the run is kept in
/// memory and read back for the rest of it, as from the stand's own copy (KOM-275 QUAL 10); a table the files' `save` refuses is
/// refused here too (R28).
pub struct ReadOnlyScores {
    files: HighScoreFiles,
    saved: RefCell<BTreeMap<u8, ScoreTable>>,
}
impl ReadOnlyScores {
    pub fn new(files: HighScoreFiles) -> Self {
        ReadOnlyScores { files, saved: RefCell::default() }
    }
}
impl HighScoreRepository for ReadOnlyScores {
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

/// The game's generator, logged, with its `seed` line.
pub fn logged_random(log: &Shared, seed: u32) -> Box<dyn RandomSource> {
    log.borrow_mut().seed(seed);
    Box::new(LoggedRandom { inner: OriginalRandom::new(seed), log: log.clone() })
}

/// Replays the log `text` of a game started in `dir` (its music file and score files, which are only read), headless and silent,
/// with the intro's banner `banner_len` characters long. A music file that differs from the logged one is refused.
pub fn replay(text: &str, dir: &Path, banner_len: usize) -> Result<Stop, String> {
    let script = Script::parse(text)?;
    let music = match &script.music {
        None => None,
        Some((path, sha)) => {
            let bytes = read_regular(&dir.join(path)).ok_or(format!("the log was written with the music file {path:?}, which is not here"))?;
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
    let scores = ReadOnlyScores::new(HighScoreFiles::new(dir));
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

    /// A fresh scratch directory for one music-file case.
    fn dir(case: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("kom143-music-{case}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("original")).unwrap();
        d
    }

    fn load_music_from(d: &Path) -> Option<Music> {
        find_music(d).and_then(|(_, b)| Music::from_bytes(&b))
    }

    /// QUAL 3: what `find_music` takes and refuses. A refused or missing file is no music, with no error.
    #[test]
    fn load_music_takes_only_a_playable_regular_file() {
        assert!(load_music_from(&dir("missing")).is_none(), "missing");
        let d = dir("directory");
        std::fs::create_dir(d.join("comcase.cmr")).unwrap();
        assert!(load_music_from(&d).is_none(), "a directory");
        for (case, bytes) in [("empty", vec![]), ("odd", vec![53, 0x37, 1]), ("over", vec![0; MUSIC_MAX as usize + 2])] {
            let d = dir(case);
            std::fs::write(d.join("comcase.cmr"), bytes).unwrap();
            assert!(load_music_from(&d).is_none(), "{case}");
        }
        let d = dir("valid");
        std::fs::write(d.join("comcase.cmr"), [53, 0x37]).unwrap();
        assert_eq!(load_music_from(&d).map(|mut m| m.next_note().hz), Some(165), "valid");
        let d = dir("fallback");
        std::fs::write(d.join("original/COMCASE.CMR"), [33, 0x37]).unwrap();
        assert_eq!(load_music_from(&d).map(|mut m| m.next_note().hz), Some(147), "original/ when the current directory has none");
        assert_eq!(find_music(&d).map(|(f, _)| f), Some("original/COMCASE.CMR"), "the name it was found under");
    }

    /// QUAL 3: a FIFO named like the music file is refused before it is opened, so the start does not block on it.
    #[test]
    fn a_fifo_never_blocks_the_start() {
        let d = dir("fifo");
        let made = std::process::Command::new("mkfifo").arg(d.join("comcase.cmr")).status().unwrap();
        assert!(made.success());
        let (done, wait) = std::sync::mpsc::channel();
        let path = d.clone();
        std::thread::spawn(move || done.send(load_music_from(&path).is_none()).unwrap());
        assert_eq!(wait.recv_timeout(std::time::Duration::from_secs(5)), Ok(true), "refused at once");
    }

    /// The stand's seed `78563412` is the bytes at DS:1D08 (docs/test-strategy.md § 3), the LongInt 12345678h: CX = 5678h at
    /// DS:1D08, DX = 1234h at DS:1D0A, so a time of 56h:78h:12h.34h gives it; and 12:00:00.74 gives 004A0C00h.
    #[test]
    fn the_seed_packs_the_time_as_randomize_does() {
        let t = |hour, minute, second, hundredths| Timestamp { year: 1991, month: 9, day: 27, hour, minute, second, hundredths };
        assert_eq!(randomize_seed(t(0x56, 0x78, 0x12, 0x34)), 0x1234_5678);
        assert_eq!(randomize_seed(t(12, 0, 0, 74)), 0x004A_0C00);
    }

    /// Round 1, SPEC 1: two hashes that could not be taken are no match.
    #[test]
    fn unknown_music_hashes_never_match() {
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(same_music(abc, abc));
        assert!(!same_music("unknown", "unknown"));
        assert!(!same_music(abc, "unknown") && !same_music("unknown", abc));
    }

    /// KOM-263: the sha256 of `abc` (FIPS 180-2's first example).
    #[test]
    fn sha256_of_abc() {
        assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    /// KOM-275 QUAL 10: a saved table is read back in the same run, as from the stand's own copy, and nothing is written.
    #[test]
    fn read_only_scores_keep_a_save_for_the_run() {
        let d = std::env::temp_dir().join(format!("kom183-scores-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let rec = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../original/COMERS00.REC")).unwrap();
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

    /// PR-183 QUAL 1 (R28): a table the real `save` refuses is refused here too and not kept, its name or its date.
    #[test]
    fn read_only_scores_refuse_what_the_files_refuse() {
        let scores = ReadOnlyScores::new(HighScoreFiles::new(std::env::temp_dir().join("kom183-no-such-folder")));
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
