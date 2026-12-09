#![cfg(unix)]
use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Game {
    child: Child,
    out: Arc<Mutex<Vec<u8>>>,
    seen: usize,
    dir: std::path::PathBuf,
    home: std::path::PathBuf,
    reader: Option<std::thread::JoinHandle<()>>,
}

const HANG_GUARD: Duration = Duration::from_secs(300);

impl Drop for Game {
    fn drop(&mut self) {
        if let Some(pid) = self.game_pid() {
            let _ = Command::new("kill").args(["-TERM", &pid]).status();
            let end = Instant::now() + Duration::from_secs(2);
            while Instant::now() < end && Command::new("kill").args(["-0", &pid]).stderr(Stdio::null()).status().is_ok_and(|s| s.success()) {
                std::thread::sleep(Duration::from_millis(50));
            }
            let _ = Command::new("kill").args(["-KILL", &pid]).stderr(Stdio::null()).status();
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
        let _ = std::fs::remove_dir_all(&self.home);
    }
}

const SEED: &str = "2e5aa50d";

const PICTURE: &str = "ONTRACT";

#[cfg(not(target_os = "linux"))]
fn pty(cols: u16, rows: u16) -> Command {
    let mut c = Command::new("script");
    c.args(["-q", "/dev/null", "sh", "-c", &format!("stty cols {cols} rows {rows}; exec \"$0\""), env!("CARGO_BIN_EXE_komersant")]);
    c
}

#[cfg(target_os = "linux")]
fn pty(cols: u16, rows: u16) -> Command {
    let game = env!("CARGO_BIN_EXE_komersant").replace('\'', "'\\''");
    let mut c = Command::new("script");
    c.env("SHELL", "/bin/sh").args(["-q", "-e", "-c", &format!("stty cols {cols} rows {rows}; exec '{game}'"), "/dev/null"]);
    c
}

static GAMES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

impl Game {
    fn start() -> Game {
        Game::start_in(80)
    }

    fn start_in(cols: u16) -> Game {
        Game::start_with(cols, None)
    }

    fn start_with(cols: u16, debug: Option<&str>) -> Game {
        Game::start_sized(cols, 25, debug, true, |_| {})
    }

    fn start_sized(cols: u16, rows: u16, debug: Option<&str>, scores_here: bool, prepare: impl FnOnce(&std::path::Path)) -> Game {
        let n = GAMES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("kom-smoke-{}-{n}", std::process::id()));
        let home = dir.with_extension("home");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::create_dir_all(&home).unwrap();
        prepare(&dir);
        let mut child = pty(cols, rows)
            .current_dir(&dir)
            .env("HOME", &home)
            .env_remove("XDG_DATA_HOME")
            .env_remove("KOMERSANT_DATA_DIR")
            .envs(scores_here.then(|| ("KOMERSANT_DATA_DIR", &dir)))
            .env("KOMERSANT_SEED", SEED)
            .env_remove("KOMERSANT_DEBUG")
            .envs(debug.map(|d| ("KOMERSANT_DEBUG", d)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("script(1) runs");
        let out = Arc::new(Mutex::new(Vec::new()));
        let mut stdout = child.stdout.take().unwrap();
        let sink = out.clone();
        let reader = std::thread::spawn(move || {
            let mut b = [0u8; 65536];
            while let Ok(n) = stdout.read(&mut b) {
                if n == 0 {
                    break;
                }
                sink.lock().unwrap().extend_from_slice(&b[..n]);
            }
        });
        Game { child, out, seen: 0, dir, home, reader: Some(reader) }
    }

    fn wait_for(&mut self, texts: &[&str]) -> usize {
        let t = Instant::now();
        loop {
            let ended = self.ended();
            let s = String::from_utf8_lossy(&self.out.lock().unwrap()).into_owned();
            let rest = s.get(self.seen..).unwrap_or("");
            if let Some((k, at)) = texts.iter().enumerate().filter_map(|(k, t)| rest.find(t).map(|at| (k, at + t.len()))).min_by_key(|x| x.1) {
                self.seen += at;
                return k;
            }
            if let Some(status) = ended {
                panic!("smoke: the game ended ({status}) before any of {texts:?} was drawn; its output ended with {:?}", self.last(400));
            }
            assert!(t.elapsed() < HANG_GUARD, "smoke: none of {texts:?} was drawn and the game still runs after {} s; its output ended with {:?}", HANG_GUARD.as_secs(), self.last(400));
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn ended(&mut self) -> Option<std::process::ExitStatus> {
        let status = self.child.try_wait().unwrap()?;
        if let Some(reader) = self.reader.take() {
            reader.join().unwrap();
        }
        Some(status)
    }

    fn last(&self, n: usize) -> String {
        let s = String::from_utf8_lossy(&self.out.lock().unwrap()).into_owned();
        s[s.floor_char_boundary(s.len().saturating_sub(n))..].to_string()
    }

    fn game_pid(&self) -> Option<String> {
        let out = Command::new("pgrep").args(["-P", &self.child.id().to_string()]).output().ok()?;
        let pid = String::from_utf8(out.stdout).ok()?.trim().to_string();
        (!pid.is_empty() && !pid.contains('\n')).then_some(pid)
    }

    fn wait_exit(&mut self) -> std::process::ExitStatus {
        let t = Instant::now();
        loop {
            if let Some(s) = self.ended() {
                return s;
            }
            assert!(t.elapsed() < HANG_GUARD, "smoke: the game still runs after {} s; its output ended with {:?}", HANG_GUARD.as_secs(), self.last(400));
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn output_from(&self, from: usize) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()[from..]).into_owned()
    }

    fn dates_during(&mut self, secs: u64) -> usize {
        let from = self.out.lock().unwrap().len();
        std::thread::sleep(Duration::from_secs(secs));
        let shown = self.output_from(from);
        let dates: std::collections::HashSet<String> =
            shown.split("Сьогодні:").skip(1).map(|rest| rest.chars().take(11).collect()).collect();
        dates.len()
    }

    fn tail(&self) -> String {
        tail_of(&String::from_utf8_lossy(&self.out.lock().unwrap()))
    }

    fn key(&mut self, bytes: &[u8]) {
        std::thread::sleep(Duration::from_millis(200));
        let stdin = self.child.stdin.as_mut().unwrap();
        stdin.write_all(bytes).unwrap();
        stdin.flush().unwrap();
    }

    fn logs(&self) -> Vec<std::path::PathBuf> {
        let names = std::fs::read_dir(&self.dir).unwrap().map(|e| e.unwrap().path());
        names.filter(|p| p.file_name().unwrap().to_string_lossy().starts_with("komersant-debug-")).collect()
    }
}


const SOUND_UNAVAILABLE: &str = "Звук недоступний.";

fn tail_of(out: &str) -> String {
    let out = out.rfind("komersant: debug log ").map_or(out, |at| &out[..at]);
    let line = format!("{SOUND_UNAVAILABLE}\r\n");
    let out = match out.strip_suffix(&line) {
        Some(before) if !before.ends_with(&line) => before,
        _ => out,
    };
    out[out.floor_char_boundary(out.len().saturating_sub(64))..].to_string()
}

#[test]
fn only_one_plain_sound_line_after_the_restore_is_set_aside() {
    let restore = "\u{1b}[?25h\u{1b}[?1049l";
    let line = format!("{SOUND_UNAVAILABLE}\r\n");
    let screen = "x".repeat(200);
    assert!(restored(&tail_of(&format!("{screen}{restore}{line}"))));
    assert!(restored(&tail_of(&format!("{screen}{restore}{line}komersant: debug log komersant-debug-1.log\r\n"))));
    assert!(!restored(&tail_of(&format!("{screen}{restore}{line}{screen}"))), "screen output after the line");
    assert!(!restored(&tail_of(&format!("{screen}{line}{screen}{restore}{screen}"))), "the line before the restore");
    assert!(!restored(&tail_of(&format!("{screen}{restore}{line}{line}"))), "two lines");
    assert!(!restored(&tail_of(&format!("{screen}{restore}{line}more\r\n"))), "another line after it");
    assert!(!restored(&tail_of(&format!("{screen}{restore}{SOUND_UNAVAILABLE}x\u{1b}[2J{}\r\n", "y".repeat(80)))), "an escape in it");
    assert!(!restored(&tail_of(&format!("{screen}{restore}{SOUND_UNAVAILABLE} the device is gone\r\n"))), "a reason after it");
}

fn restored(tail: &str) -> bool {
    tail.contains("\u{1b}[?25h") && tail.ends_with("\u{1b}[?1049l")
}

#[test]
fn the_game_starts_and_quits_in_a_terminal() {
    let mut g = Game::start();
    play_and_quit(&mut g);
    assert_eq!(g.logs(), Vec::<std::path::PathBuf>::new(), "without the debug mode no log is written");
}

#[test]
fn a_debug_game_writes_a_log_that_replays() {
    let mut g = Game::start_with(80, Some("1"));
    play_and_quit(&mut g);
    let logs = g.logs();
    assert_eq!(logs.len(), 1, "{logs:?}");
    let name = logs[0].file_name().unwrap().to_string_lossy().into_owned();
    assert!(name.len() == "komersant-debug-20261130-211405.log".len() && name.ends_with(".log"), "{name}");
    let text = std::fs::read_to_string(&logs[0]).unwrap();
    assert!(text.starts_with("# komersant debug log 1\n# build "), "{text:.200}");
    assert!(text.contains(&format!(" seed {}\n", SEED.to_uppercase())), "the KOMERSANT_SEED seed");
    assert!(text.contains(" p0 line \"a\"\n") || text.contains(" key other Char('a')\n"), "the name typed");
    assert!(text.ends_with(" end quit\n") || text.contains(" end quit\n"), "the quit");
    let mut replay = Command::new(env!("CARGO_BIN_EXE_komersant"));
    let replay = replay.args(["--replay", &name]).current_dir(&g.dir).env("HOME", &g.home).env_remove("XDG_DATA_HOME").env("KOMERSANT_DATA_DIR", &g.dir).output();
    let out = replay.unwrap();
    let said = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && said.starts_with("komersant: replay matched "), "{said}");
}

fn play_and_quit(g: &mut Game) {
    g.wait_for(&[PICTURE]);
    g.key(b"\r");
    g.wait_for(&["КОМЕРСАНТ"]);
    g.key(b"\x1b[3~");
    g.wait_for(&["БІЗНЕС"]);
    g.key(b"1");
    while g.wait_for(&["Кількість гравців", "БІЗНЕС"]) == 1 {
        g.key(b"1");
    }
    g.key(b"1");
    g.wait_for(&["Ім'я, 10 літер:"]);
    g.key(b"a\r");
    for _ in 0..2 {
        g.wait_for(&["Біржові відомості"]);
        g.key(b"\r");
    }
    g.wait_for(&["Вперед"]);
    g.key(b"\r");
    g.wait_for(&["Сьогодні"]);
    g.key(b"\x1bOP");
    g.wait_for(&["Шевченко"]);
    g.key(b"\x1b");
    g.wait_for(&["Сьогодні"]);
    let slow = g.dates_during(6);
    g.key(b"\x1b[H");
    let fast = g.dates_during(6);
    assert!(slow <= 4 && fast >= slow + 2, "dates in 6 s: {slow} before Home, {fast} after");
    g.key(b"\x1b");
    g.wait_for(&["справді"]);
    g.key(b"1");
    g.wait_for(&["Найкращі комерсанти 2000 року"]);
    g.key(b"\x1b");
    g.wait_for(&["Rada Ltd. Пропонує..."]);
    g.key(b"\r");
    g.wait_for(&["КРІМ ТОГО"]);
    g.key(b"\r");
    let status = g.wait_exit();
    assert!(status.success(), "{status:?}");
    assert!(restored(&g.tail()), "the terminal was not put back: {:?}", g.tail());
}

#[test]
fn sigterm_restores_the_terminal() {
    let mut g = Game::start();
    g.wait_for(&[PICTURE]);
    std::thread::sleep(Duration::from_secs(6));
    let pid = g.game_pid().expect("smoke: the game's pid");
    assert!(Command::new("kill").args(["-TERM", &pid]).status().unwrap().success());
    assert_eq!(g.wait_exit().code(), Some(143));
    assert!(restored(&g.tail()), "the terminal was not put back: {:?}", g.tail());
}

#[test]
fn ctrl_c_before_a_box_ends_the_game() {
    let mut g = Game::start();
    g.wait_for(&[PICTURE]);
    g.key(b"\r");
    g.wait_for(&["КОМЕРСАНТ"]);
    g.key(b"\x1b[3~\x03");
    assert_eq!(g.wait_exit().code(), Some(130));
    assert!(restored(&g.tail()), "the terminal was not put back: {:?}", g.tail());
}

#[test]
fn a_game_that_ends_before_its_screen_fails_at_once() {
    let mut g = Game::start_sized(60, 25, None, true, |_| {});
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| g.wait_for(&[PICTURE]))).expect_err("the wait passed a game that drew nothing");
    let message = failed.downcast_ref::<String>().cloned().unwrap_or_default();
    assert!(message.starts_with("smoke: the game ended (exit status: 1) before any of [\"ONTRACT\"]"), "{message}");
    assert!(message.contains("Замалий термінал"), "the output is not in the message: {message}");
}

#[test]
fn a_small_terminal_is_refused_untouched() {
    for (cols, rows) in [(60, 25), (80, 24)] {
        let mut g = Game::start_sized(cols, rows, None, true, |_| {});
        let status = g.wait_exit();
        let text = g.output_from(0);
        assert_eq!(status.code(), Some(1));
        assert!(text.contains(&format!("Замалий термінал: потрібно щонайменше 80 × 25, а зараз {cols} × {rows}.\r\n")), "{text:?}");
        assert!(!text.contains("komersant:"), "an English line: {text:?}");
        assert!(!text.contains("\u{1b}[?1049h"), "the alternate screen was entered");
    }
}

#[test]
fn a_debug_log_that_cannot_be_created_is_refused_in_ukrainian() {
    use std::os::unix::fs::PermissionsExt;
    let mut g = Game::start_sized(80, 25, Some("1"), true, |dir| std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o555)).unwrap());
    let status = g.wait_exit();
    let text = g.output_from(0);
    std::fs::set_permissions(&g.dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(status.code(), Some(1));
    assert!(text.contains("Не вдалося створити журнал налагодження komersant-debug-") && text.contains(".log.\r\n"), "{text:?}");
    assert!(!text.contains("komersant:") && !text.contains("denied"), "an English line: {text:?}");
    assert!(!text.contains("\u{1b}[?1049h"), "the alternate screen was entered");
}

fn quit_and_read_the_table(g: &mut Game) -> String {
    g.wait_for(&[PICTURE]);
    g.key(b"\r");
    g.wait_for(&["КОМЕРСАНТ"]);
    g.key(b"\x1b[3~");
    g.wait_for(&["БІЗНЕС"]);
    g.key(b"1");
    while g.wait_for(&["Кількість гравців", "БІЗНЕС"]) == 1 {
        g.key(b"1");
    }
    g.key(b"1");
    g.wait_for(&["Ім'я, 10 літер:"]);
    g.key(b"a\r");
    for _ in 0..2 {
        g.wait_for(&["Біржові відомості"]);
        g.key(b"\r");
    }
    g.wait_for(&["Вперед"]);
    g.key(b"\r");
    g.wait_for(&["Сьогодні"]);
    g.key(b"\x1b");
    g.wait_for(&["справді"]);
    g.key(b"1");
    g.wait_for(&["Найкращі комерсанти 2000 року"]);
    let at = g.seen;
    g.key(b"\x1b");
    g.wait_for(&["Rada Ltd. Пропонує..."]);
    let table = String::from_utf8_lossy(&g.out.lock().unwrap()[at..g.seen]).into_owned();
    g.key(b"\r");
    g.wait_for(&["КРІМ ТОГО"]);
    g.key(b"\r");
    assert!(g.wait_exit().success());
    table
}

#[test]
fn a_run_from_an_empty_folder_shows_the_shipped_tables() {
    let empty = |dir: &std::path::Path| assert_eq!(std::fs::read_dir(dir).unwrap().count(), 0, "the game folder is not empty");
    let mut g = Game::start_sized(80, 25, None, false, empty);
    let table = quit_and_read_the_table(&mut g);
    assert!(table.contains("Борис"), "the shipped table 2000 is not shown: no «Борис» between its title and the advert");
    assert!(!table.contains("BORIS"), "the shipped row shows its player's full name, not the stored «BORIS»");
    assert!(!g.dir.join("data").exists(), "the game made a data folder");
    assert_eq!(std::fs::read_dir(&g.home).unwrap().count(), 0, "a run that saves nothing made a folder in HOME");
    assert_eq!(std::fs::read_dir(&g.dir).unwrap().count(), 0, "the game wrote in its folder");
}

fn plant_table(dir: &std::path::Path, name: &str) {
    use adapter_highscores::HighScoreFiles;
    use app::ports::HighScoreRepository;
    let mut table = HighScoreFiles::with_shipped(dir.join("no-such-folder")).load(0).unwrap();
    table.rows[0].name = name.into();
    table.rows[0].shipped = None;
    std::fs::create_dir_all(dir).unwrap();
    HighScoreFiles::new(dir).save(0, &table).unwrap();
}

#[test]
fn the_scores_come_from_the_per_user_data_folder() {
    let below = if cfg!(target_os = "macos") { "Library/Application Support/komersant" } else { ".local/share/komersant" };
    let plant = |dir: &std::path::Path| {
        plant_table(&dir.with_extension("home").join(below), "HOMEROW");
        plant_table(dir, "CWDROW");
    };
    let mut g = Game::start_sized(80, 25, None, false, plant);
    let table = quit_and_read_the_table(&mut g);
    assert!(table.contains("HOMEROW"), "the per-user folder's table 2000 is not shown");
    assert!(!table.contains("CWDROW"), "the game folder's table 2000 is shown");
}
