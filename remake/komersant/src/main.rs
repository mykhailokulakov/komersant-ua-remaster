//! The composition root (docs/architecture.md § 7): builds the adapters and runs MAIN (0000:5ABA) on them, in a terminal of at
//! least 80 × 25. `KOMERSANT_DEBUG=1` or `--debug` also writes the gameplay log, and `--replay FILE` replays one (KOM-263).
use adapter_clock::SystemClock;
use adapter_debuglog::{Log, LoggedClock, LoggedInput, LoggedPresenter, Notes, Shared};
use adapter_highscores::HighScoreFiles;
use adapter_messages::MessagesUk;
use adapter_random::OriginalRandom;
use adapter_sound::PcSpeaker;
use adapter_terminal::Terminal;
use app::ports::presenter::INTRO_BANNER;
use app::ports::{Clock, Messages, NoLog, RandomSource, Speaker, Timestamp};
use app::sound::Music;
use komersant::{find_music, logged_random, play, randomize_seed, sha256, Machine};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The build the log names: the git commit `build.rs` found, or `unknown`.
const BUILD: &str = env!("KOMERSANT_BUILD");

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [flag, file] = &args[..] {
        if flag == "--replay" {
            return replay(Path::new(file));
        }
    }
    let debug = args.iter().any(|a| a == "--debug") || std::env::var("KOMERSANT_DEBUG").is_ok_and(|v| v == "1");
    match adapter_terminal::guard::size() {
        Ok((cols, rows)) if cols >= 80 && rows >= 25 => {}
        Ok((cols, rows)) => return fail(&format!("the terminal is {cols} x {rows}; Komersant needs at least 80 x 25")),
        Err(e) => return fail(&format!("not a terminal: {e}")),
    }
    let messages = match MessagesUk::new() {
        Ok(m) => m,
        Err(e) => return fail(&format!("the catalogue does not load: {e:?}")),
    };
    // the slide-in and the letter loop run over the translated banner (`spec/departures.md`, Translated banner)
    let banner_len = match banner_len(&messages) {
        Ok(n) => n,
        Err(e) => return fail(&e),
    };
    let music = find_music(Path::new("."));
    // printed before the alternate screen, so it is still there after Ctrl-C or a signal ends the game (KOM-263 Q4)
    let log = match debug.then(|| open_log(music.as_ref().map(|(f, b)| (*f, b.as_slice())))).transpose() {
        Ok(log) => log,
        Err(e) => return fail(&e),
    };
    if let Some((path, _)) = &log {
        eprintln!("komersant: debug log {}", path.display());
    }
    let guard = match adapter_terminal::guard::enter() {
        Ok(g) => g,
        Err(e) => return fail(&format!("the terminal cannot be set up: {e}")),
    };
    let terminal = Terminal::new(Box::new(messages), Box::new(std::io::stdout()));
    let music = music.and_then(|(_, bytes)| Music::from_bytes(&bytes));
    let result = run(&terminal, banner_len, music, log.as_ref().map(|(_, l)| l));
    drop(guard);
    if let Some((path, log)) = &log {
        let incomplete = log.borrow().error.clone().map_or(String::new(), |e| format!(" (incomplete: {})", printable::printable(&e)));
        eprintln!("komersant: debug log {}{incomplete}", path.display());
    }
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => fail(&format!("run-time error: {e}")),
    }
}

fn fail(why: &str) -> ExitCode {
    eprintln!("komersant: {}", printable::printable(why));
    ExitCode::FAILURE
}

fn banner_len(messages: &MessagesUk) -> Result<usize, String> {
    messages.text(INTRO_BANNER, &[]).map(|t| t.chars().count()).map_err(|e| format!("the catalogue has no banner: {e:?}"))
}

/// The game's `Randomize` seed: the clock's, or the hex value of `KOMERSANT_SEED`, which the terminal smoke test sets so that no
/// daily event opens a box during the days it plays (KOM-171 review TL 1).
fn game_seed(now: Timestamp) -> u32 {
    std::env::var("KOMERSANT_SEED").ok().and_then(|s| u32::from_str_radix(&s, 16).ok()).unwrap_or_else(|| randomize_seed(now))
}

/// `komersant-debug-YYYYMMDD-HHMMSS.log` in the current folder, new (never over another file or through a symlink), its header
/// written.
fn open_log(music: Option<(&str, &[u8])>) -> Result<(PathBuf, Shared), String> {
    let t = SystemClock.now();
    let name = format!("komersant-debug-{:04}{:02}{:02}-{:02}{:02}{:02}.log", t.year, t.month, t.day, t.hour, t.minute, t.second);
    let file = std::fs::File::options().write(true).create_new(true).open(&name).map_err(|e| format!("the debug log {name}: {e}"))?;
    let sha = music.map(|(f, bytes)| (f, sha256(bytes)));
    let log = Log::create(Box::new(file), Box::new(|| SystemClock.now()), BUILD, sha.as_ref().map(|(f, s)| (*f, s.as_str())));
    Ok((PathBuf::from(name), log))
}

/// The game on the terminal; with a log, every port but the speaker goes through its decorator.
fn run(terminal: &Terminal, banner_len: usize, music: Option<Music>, log: Option<&Shared>) -> Result<(), String> {
    let mut speaker = speaker(terminal);
    let scores = HighScoreFiles::new(".");
    let (mut presenter, mut input, mut clock) = (terminal.presenter(), terminal.input(), SystemClock);
    let Some(log) = log else {
        let mut random = |now| Box::new(OriginalRandom::new(game_seed(now))) as Box<dyn RandomSource>;
        let (presenter, input, clock, log) = (&mut presenter, &mut input, &mut clock, &mut NoLog);
        return play(Machine { presenter, input, clock, speaker: speaker.as_mut(), log, screen: terminal, scores: &scores, month_end_probe: None, music, banner_len, random: &mut random });
    };
    let mut presenter = LoggedPresenter { inner: presenter, log: log.clone() };
    let mut input = LoggedInput { inner: input, log: log.clone() };
    let mut clock = LoggedClock { inner: clock, log: log.clone() };
    let mut random = |now| logged_random(log, game_seed(now));
    let (presenter, input, clock, log) = (&mut presenter, &mut input, &mut clock, &mut Notes(log.clone()));
    play(Machine { presenter, input, clock, speaker: speaker.as_mut(), log, screen: terminal, scores: &scores, month_end_probe: None, music, banner_len, random: &mut random })
}

/// The Mac's audio, or the terminal's bell when there is no output device (KOM-143 Q2).
fn speaker(terminal: &Terminal) -> Box<dyn Speaker> {
    match PcSpeaker::open(Box::new(terminal.speaker())) {
        Ok(s) => Box::new(s),
        Err(_) => Box::new(terminal.speaker()),
    }
}

/// `--replay FILE`: the log replayed headless from the current folder; exit 0 when every line matched.
fn replay(file: &Path) -> ExitCode {
    let text = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) => return fail(&format!("{}: {e}", file.display())),
    };
    let banner = MessagesUk::new().map_err(|e| format!("the catalogue does not load: {e:?}")).and_then(|m| banner_len(&m));
    match banner.and_then(|n| komersant::replay(&text, Path::new("."), n)) {
        Ok(stop @ adapter_debuglog::replay::Stop::Matched { .. }) => {
            println!("komersant: {}", printable::printable(&stop.to_string()));
            ExitCode::SUCCESS
        }
        Ok(stop) => fail(&stop.to_string()),
        Err(e) => fail(&e),
    }
}
