//! The binary in a real terminal (KOM-110 PR-110b): `script` gives it a pseudo-terminal of 80 × 25, and the test types keys as
//! a player would, each after the screen it answers has been drawn: the intro, one player «a», the year-end charts and the 1999
//! box, the main screen, F1 and Esc at the bank, Home (the days then pass twice as fast), then Esc and `1`. It checks the exit
//! status and that the terminal was put back (cursor shown, main screen). Every wait has a deadline, and `Drop` ends the game.
//!
//! The game's seed is fixed (`KOMERSANT_SEED`, `SEED` below): with the clock's seed a daily event could open a box that waits
//! for a key while the dates are counted (a birthday or the restaurant invitation, KOM-171 review TL 1).
use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Game {
    child: Child,
    out: Arc<Mutex<Vec<u8>>>,
    /// how far the screen output has been matched
    seen: usize,
    /// the game's working directory, with no score files, so every table loads empty
    dir: std::path::PathBuf,
}

/// Ends what the test started, whatever happened: the game gets SIGTERM, then SIGKILL after a 2 s grace, then `script` is killed.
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
    }
}

/// A seed whose game, with one player, opens no box from 1 to 31 January whatever day the bank is visited on, nor on no visit:
/// `smoke_seed.rs` steps the real use cases for it and fails on the first box (KOM-170). KOM-172 took 2e5aa50d, as with E34's
/// racetrack draw 2e5aa50b met E12 on 6 January and 2e5aa50c E22 on 10 January. With the casino's weekend draws (KOM-173)
/// 2e5aa50b meets E11 on 6 January and 2e5aa50c opens no box; 2e5aa50d still opens none, so it stays.
const SEED: &str = "2e5aa50d";

/// The opening picture's row «CONTRACT HOUSE» has its initials in yellow and the rest in light cyan, so the terminal gets a
/// colour change inside each word; «ONTRACT» is one colour run (KOM-232).
const PICTURE: &str = "ONTRACT";

static GAMES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

impl Game {
    fn start() -> Game {
        Game::start_in(80)
    }

    /// The game in a pseudo-terminal of `cols` × 25, without the debug mode whatever the caller's environment says (KOM-263).
    fn start_in(cols: u16) -> Game {
        Game::start_with(cols, None)
    }

    /// The game in a pseudo-terminal of `cols` × 25, with `KOMERSANT_DEBUG` set to `debug` or unset.
    fn start_with(cols: u16, debug: Option<&str>) -> Game {
        let n = GAMES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("kom-smoke-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut child = Command::new("script")
            .args(["-q", "/dev/null", "sh", "-c", &format!("stty cols {cols} rows 25; exec \"$0\""), env!("CARGO_BIN_EXE_komersant")])
            .current_dir(&dir)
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
        std::thread::spawn(move || {
            let mut b = [0u8; 65536];
            while let Ok(n) = stdout.read(&mut b) {
                if n == 0 {
                    break;
                }
                sink.lock().unwrap().extend_from_slice(&b[..n]);
            }
        });
        Game { child, out, seen: 0, dir }
    }

    /// Waits until one of `texts` is drawn after what was matched so far; returns which.
    fn wait_for(&mut self, texts: &[&str]) -> usize {
        let end = Instant::now() + Duration::from_secs(20);
        while Instant::now() < end {
            let s = String::from_utf8_lossy(&self.out.lock().unwrap()).into_owned();
            let rest = s.get(self.seen..).unwrap_or("");
            if let Some((k, at)) = texts.iter().enumerate().filter_map(|(k, t)| rest.find(t).map(|at| (k, at + t.len()))).min_by_key(|x| x.1) {
                self.seen += at;
                return k;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        panic!("smoke: none of {texts:?} was drawn within 20 s");
    }

    /// The game's pid: `script`'s one child, the `sh` that exec'd the game.
    fn game_pid(&self) -> Option<String> {
        let out = Command::new("pgrep").args(["-P", &self.child.id().to_string()]).output().ok()?;
        let pid = String::from_utf8(out.stdout).ok()?.trim().to_string();
        (!pid.is_empty() && !pid.contains('\n')).then_some(pid)
    }

    /// Waits at most `secs` for the game to end; the test fails, and `Drop` ends the game, if it does not.
    fn wait_exit(&mut self, secs: u64) -> std::process::ExitStatus {
        let end = Instant::now() + Duration::from_secs(secs);
        loop {
            if let Some(s) = self.child.try_wait().unwrap() {
                return s;
            }
            assert!(Instant::now() < end, "smoke: the game did not end within {secs} s");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// The output so far, from byte `from`.
    fn output_from(&self, from: usize) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()[from..]).into_owned()
    }

    /// How many different dates the panel shows during the next `secs` seconds.
    fn dates_during(&mut self, secs: u64) -> usize {
        let from = self.out.lock().unwrap().len();
        std::thread::sleep(Duration::from_secs(secs));
        let shown = self.output_from(from);
        let dates: std::collections::HashSet<String> =
            shown.split("Сьогодні:").skip(1).map(|rest| rest.chars().take(11).collect()).collect();
        dates.len()
    }

    /// The last 64 bytes of the output, where the restore must be, before the debug log's path that a debug game prints after
    /// it (KOM-263).
    fn tail(&self) -> String {
        std::thread::sleep(Duration::from_millis(200));
        let out = String::from_utf8_lossy(&self.out.lock().unwrap()).into_owned();
        let out = out.rfind("komersant: debug log ").map_or(out.as_str(), |at| &out[..at]);
        out[out.floor_char_boundary(out.len().saturating_sub(64))..].to_string()
    }

    fn key(&mut self, bytes: &[u8]) {
        std::thread::sleep(Duration::from_millis(200));
        let stdin = self.child.stdin.as_mut().unwrap();
        stdin.write_all(bytes).unwrap();
        stdin.flush().unwrap();
    }

    /// The debug logs the game wrote in its folder.
    fn logs(&self) -> Vec<std::path::PathBuf> {
        let names = std::fs::read_dir(&self.dir).unwrap().map(|e| e.unwrap().path());
        names.filter(|p| p.file_name().unwrap().to_string_lossy().starts_with("komersant-debug-")).collect()
    }
}


/// The restore sequences crossterm writes: cursor shown, main screen back.
fn restored(tail: &str) -> bool {
    tail.contains("\u{1b}[?25h") && tail.contains("\u{1b}[?1049l")
}

#[test]
fn the_game_starts_and_quits_in_a_terminal() {
    let mut g = Game::start();
    play_and_quit(&mut g);
    assert_eq!(g.logs(), Vec::<std::path::PathBuf>::new(), "without the debug mode no log is written (KOM-263)");
}

/// KOM-263: the same game with `KOMERSANT_DEBUG=1` writes one log in its folder, on the real clock, and `--replay` plays it to
/// a match from that folder.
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
    let out = Command::new(env!("CARGO_BIN_EXE_komersant")).args(["--replay", &name]).current_dir(&g.dir).output().unwrap();
    let said = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && said.starts_with("komersant: replay matched "), "{said}");
}

/// The smoke's game: the intro, one player «a», the charts and the 1999 box, the bank, Home, then Esc, `1` and the tables.
fn play_and_quit(g: &mut Game) {
    g.wait_for(&[PICTURE]);
    g.key(b"\r"); // the picture's key (rule 2)
    g.wait_for(&["КОМЕРСАНТ"]);
    g.key(b"\x1b[3~"); // Del at the animation: sound off (rule 6)
    g.wait_for(&["БІЗНЕС"]);
    g.key(b"1"); // the welcome box; a second one comes when RandomReal < 0.05 (rule 9)
    while g.wait_for(&["Кількість гравців", "БІЗНЕС"]) == 1 {
        g.key(b"1");
    }
    g.key(b"1");
    g.wait_for(&["Ім'я, 10 літер:"]);
    g.key(b"a\r");
    for _ in 0..2 {
        g.wait_for(&["Біржові відомості"]);
        g.key(b"\r"); // each chart's key (exchange.md rule 30)
    }
    g.wait_for(&["Вперед"]);
    g.key(b"\r"); // the 1999 box
    g.wait_for(&["Сьогодні"]);
    g.key(b"\x1bOP"); // F1: the bank (rule 12)
    g.wait_for(&["Шевченко"]);
    g.key(b"\x1b"); // Esc at the table leaves the bank (bank.md rule 1)
    g.wait_for(&["Сьогодні"]);
    // Home toggles the divisor 2 to 1 (turn-calendar rule 3): a day on every new second instead of every even one
    let slow = g.dates_during(6);
    g.key(b"\x1b[H");
    let fast = g.dates_during(6);
    assert!(slow <= 4 && fast >= slow + 2, "dates in 6 s: {slow} before Home, {fast} after");
    g.key(b"\x1b");
    g.wait_for(&["справді"]);
    g.key(b"1");
    // the last quit shows every year's table from 2000 (high-scores.md rule 21, KOM-175); Esc ends the loop
    g.wait_for(&["Найкращі комерсанти 2000 року"]);
    g.key(b"\x1b");
    // then the toolkit advert's two screens, a key each (intro-credits rule 18, KOM-248)
    g.wait_for(&["Rada Ltd. Пропонує..."]);
    g.key(b"\r");
    g.wait_for(&["КРІМ ТОГО"]);
    g.key(b"\r");
    let status = g.wait_exit(10);
    assert!(status.success(), "{status:?}");
    assert!(restored(&g.tail()), "the terminal was not put back: {:?}", g.tail());
}

/// SIGTERM while the intro waits: the signal thread puts the terminal back and the game exits with 128 + 15, as a shell reports a
/// terminated program (`script` passes the status on).
#[test]
fn sigterm_restores_the_terminal() {
    let mut g = Game::start();
    g.wait_for(&[PICTURE]);
    // the transition draws for up to 80 steps of 50 ms; the intro waits for the key only after it
    std::thread::sleep(Duration::from_secs(6));
    let pid = g.game_pid().expect("smoke: the game's pid");
    assert!(Command::new("kill").args(["-TERM", &pid]).status().unwrap().success());
    assert_eq!(g.wait_exit(10).code(), Some(143));
    assert!(restored(&g.tail()), "the terminal was not put back: {:?}", g.tail());
}

/// KOM-148 item 5 (KOM-141 B1): a Ctrl-C typed before a box is not swallowed by the box's key flush (0DB6:0940-0950). Del and
/// Ctrl-C arrive together at the animation: the game reads Del, shows the notice, and the welcome box's flush finds the Ctrl-C,
/// which ends the game with 130 as it does anywhere else.
#[test]
fn ctrl_c_before_a_box_ends_the_game() {
    let mut g = Game::start();
    g.wait_for(&[PICTURE]);
    g.key(b"\r");
    g.wait_for(&["КОМЕРСАНТ"]);
    g.key(b"\x1b[3~\x03");
    assert_eq!(g.wait_exit(10).code(), Some(130));
    assert!(restored(&g.tail()), "the terminal was not put back: {:?}", g.tail());
}

/// A terminal under 80 × 25 is refused before raw mode or the alternate screen is touched.
#[test]
fn a_small_terminal_is_refused_untouched() {
    let mut g = Game::start_in(60);
    let status = g.wait_exit(10);
    let text = g.output_from(0);
    assert_eq!(status.code(), Some(1));
    assert!(text.contains("the terminal is 60 x 25; Komersant needs at least 80 x 25"), "{text:?}");
    assert!(!text.contains("\u{1b}[?1049h"), "the alternate screen was entered");
}
