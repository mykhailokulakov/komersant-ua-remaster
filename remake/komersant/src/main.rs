use adapter_clock::SystemClock;
use adapter_debuglog::{Log, LoggedClock, LoggedInput, LoggedPresenter, Notes, Shared};
use adapter_messages::MessagesUk;
use adapter_random::OriginalRandom;
use adapter_sound::PcSpeaker;
use adapter_terminal::Terminal;
use app::ports::presenter::INTRO_BANNER;
use app::ports::{Clock, MessageId, Messages, NoLog, Param, RandomSource, Speaker, Timestamp};
use app::sound::Music;
use komersant::{catch_panic, end_with_run_time_error, find_music, logged_random, play, randomize_seed, score_files, sha256, Machine, RunTimeError, RUN_TIME_ERROR};
use adapter_highscores::HighScoreFiles;
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const BUILD: &str = env!("KOMERSANT_BUILD");

const SOUND_UNAVAILABLE: MessageId = MessageId("rmk_sound_unavailable");
const TERMINAL_SETUP: MessageId = MessageId("rmk_terminal_setup");
const DEBUG_LOG_FAILED: MessageId = MessageId("rmk_debug_log_failed");

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [flag, file] = &args[..] {
        if flag == "--replay" {
            return replay(Path::new(file));
        }
    }
    let debug = args.iter().any(|a| a == "--debug") || std::env::var("KOMERSANT_DEBUG").is_ok_and(|v| v == "1");
    komersant::quiet_panics();
    std::panic::catch_unwind(AssertUnwindSafe(|| start(debug))).unwrap_or_else(|p| panicked_outside_play(&*p))
}

fn start(debug: bool) -> ExitCode {
    let messages = match MessagesUk::new() {
        Ok(m) => m,
        Err(e) => return fail(&format!("the catalogue does not load: {e:?}")),
    };
    if let Some((id, params)) = komersant::start_refusal(&adapter_terminal::guard::size()) {
        return refuse(&messages, id, &params);
    }
    let banner_len = match banner_len(&messages) {
        Ok(n) => n,
        Err(e) => return fail(&e),
    };
    let [sound_unavailable, run_time_error, terminal_setup] = match [SOUND_UNAVAILABLE, RUN_TIME_ERROR, TERMINAL_SETUP].map(|id| row(&messages, id)) {
        [Ok(a), Ok(b), Ok(c)] => [a, b, c],
        rows => return fail(&rows.into_iter().find_map(Result::err).unwrap_or_default()),
    };
    let music = find_music(Path::new("."));
    let log = match debug.then(|| open_log(music.as_ref().map(|(f, b)| (f.as_str(), b.as_slice())))).transpose() {
        Ok(log) => log,
        Err(name) => return refuse(&messages, DEBUG_LOG_FAILED, &[Param::Text(format!("{name}."))]),
    };
    if let Some((path, _)) = &log {
        eprintln!("komersant: debug log {}", path.display());
    }
    let terminal = Terminal::new(Box::new(messages), Box::new(std::io::stdout()));
    let mut sound = PcSpeaker::open(Box::new(terminal.speaker()));
    if let (Err(why), Some((_, log))) = (&sound, &log) {
        log.borrow_mut().comment(&format!("sound unavailable: {why}"));
    }
    let mut bell = terminal.speaker();
    let guard = match adapter_terminal::guard::enter() {
        Ok(g) => g,
        Err(e) => {
            if let Some((_, log)) = &log {
                log.borrow_mut().comment(&format!("the terminal cannot be set up: {e}"));
            }
            eprintln!("{terminal_setup}");
            return ExitCode::FAILURE;
        }
    };
    let music = music.and_then(|(_, bytes)| Music::from_bytes(&bytes));
    let speaker: &mut dyn Speaker = match &mut sound {
        Ok(s) => s,
        Err(_) => &mut bell,
    };
    let result = catch_panic(|| run(&terminal, speaker, banner_len, music, log.as_ref().map(|(_, l)| l)));
    drop(guard);
    let trouble = match &sound {
        Ok(s) => s.trouble().inspect(|why| {
            if let Some((_, log)) = &log {
                log.borrow_mut().comment(&format!("sound unavailable: {why}"));
            }
        }),
        Err(why) => Some(why.clone()),
    };
    if trouble.is_some() {
        eprintln!("{sound_unavailable}");
    }
    if let Some((path, log)) = &log {
        let incomplete = log.borrow().error.clone().map_or(String::new(), |e| format!(" (incomplete: {})", printable::printable(&e)));
        eprintln!("komersant: debug log {}{incomplete}", path.display());
    }
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let (line, status) = end_with_run_time_error(&e, &run_time_error, log.as_ref().map(|(_, l)| l));
            eprintln!("{line}");
            ExitCode::from(status)
        }
    }
}

fn panicked_outside_play(payload: &(dyn std::any::Any + Send)) -> ExitCode {
    match MessagesUk::new().map_err(|e| format!("{e:?}")).and_then(|m| row(&m, RUN_TIME_ERROR)) {
        Ok(prefix) => {
            let (line, status) = end_with_run_time_error(&RunTimeError::panic(payload), &prefix, None);
            eprintln!("{line}");
            ExitCode::from(status)
        }
        Err(e) => fail(&e),
    }
}

fn row(messages: &MessagesUk, id: MessageId) -> Result<String, String> {
    messages.text(id, &[]).map_err(|e| format!("the catalogue has no {}: {e:?}", id.0))
}

fn refuse(messages: &MessagesUk, id: MessageId, params: &[Param]) -> ExitCode {
    match messages.text(id, params) {
        Ok(line) => {
            eprintln!("{line}");
            ExitCode::FAILURE
        }
        Err(e) => fail(&format!("the catalogue has no {}: {e:?}", id.0)),
    }
}

fn fail(why: &str) -> ExitCode {
    eprintln!("komersant: {}", printable::printable(why));
    ExitCode::FAILURE
}

fn banner_len(messages: &MessagesUk) -> Result<usize, String> {
    messages.text(INTRO_BANNER, &[]).map(|t| t.chars().count()).map_err(|e| format!("the catalogue has no banner: {e:?}"))
}

fn game_seed(now: Timestamp) -> u32 {
    std::env::var("KOMERSANT_SEED").ok().and_then(|s| u32::from_str_radix(&s, 16).ok()).unwrap_or_else(|| randomize_seed(now))
}

#[cfg(windows)]
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;

fn open_log(music: Option<(&str, &[u8])>) -> Result<(PathBuf, Shared), String> {
    let t = SystemClock.now();
    let name = format!("komersant-debug-{:04}{:02}{:02}-{:02}{:02}{:02}.log", t.year, t.month, t.day, t.hour, t.minute, t.second);
    let mut options = std::fs::File::options();
    options.write(true).create_new(true);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::custom_flags(&mut options, FILE_FLAG_OPEN_REPARSE_POINT);
    let file = options.open(&name).map_err(|_| name.clone())?;
    let sha = music.map(|(f, bytes)| (f, sha256(bytes)));
    let log = Log::create(Box::new(file), Box::new(|| SystemClock.now()), BUILD, sha.as_ref().map(|(f, s)| (*f, s.as_str())));
    Ok((PathBuf::from(name), log))
}

fn run(terminal: &Terminal, speaker: &mut dyn Speaker, banner_len: usize, music: Option<Music>, log: Option<&Shared>) -> Result<(), RunTimeError> {
    let scores = scores();
    let (mut presenter, mut input, mut clock) = (terminal.presenter(), terminal.input(), SystemClock);
    let Some(log) = log else {
        let mut random = |now| Box::new(OriginalRandom::new(game_seed(now))) as Box<dyn RandomSource>;
        let (presenter, input, clock, log) = (&mut presenter, &mut input, &mut clock, &mut NoLog);
        return play(Machine { presenter, input, clock, speaker, log, screen: terminal, scores: &scores, month_end_probe: None, music, banner_len, random: &mut random });
    };
    let mut presenter = LoggedPresenter { inner: presenter, log: log.clone() };
    let mut input = LoggedInput { inner: input, log: log.clone() };
    let mut clock = LoggedClock { inner: clock, log: log.clone() };
    let mut random = |now| logged_random(log, game_seed(now));
    let (presenter, input, clock, log) = (&mut presenter, &mut input, &mut clock, &mut Notes(log.clone()));
    play(Machine { presenter, input, clock, speaker, log, screen: terminal, scores: &scores, month_end_probe: None, music, banner_len, random: &mut random })
}

fn scores() -> HighScoreFiles {
    let (base, below) = komersant::data_dir(std::env::consts::OS, |name| std::env::var_os(name), |path| path.is_dir());
    score_files(&base, &below)
}

fn replay(file: &Path) -> ExitCode {
    let text = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) => return fail(&format!("{}: {e}", file.display())),
    };
    let banner = MessagesUk::new().map_err(|e| format!("the catalogue does not load: {e:?}")).and_then(|m| banner_len(&m));
    match banner.and_then(|n| komersant::replay(&text, Path::new("."), scores(), n)) {
        Ok(stop @ adapter_debuglog::replay::Stop::Matched { .. }) => {
            println!("komersant: {}", printable::printable(&stop.to_string()));
            ExitCode::SUCCESS
        }
        Ok(stop) => fail(&stop.to_string()),
        Err(e) => fail(&e),
    }
}
