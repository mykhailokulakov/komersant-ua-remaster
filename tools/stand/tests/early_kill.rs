#![cfg(unix)]
mod common;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

const PLAIN: &str = "#!/bin/sh\n[ \"$1\" = --version ] && exit 0\nexec perl -e 'sleep 300' -- \"$@\"\n";
const IGNORING: &str = "#!/bin/sh\n[ \"$1\" = --version ] && exit 0\ntrap '' HUP TERM\nexec perl -e 'sleep 300' -- \"$@\"\n";

fn pgrep(args: &[&str]) -> Vec<String> {
    let o = Command::new("/usr/bin/pgrep").args(args).output().unwrap();
    assert!(matches!(o.status.code(), Some(0 | 1)), "pgrep {args:?}: {}", o.status);
    String::from_utf8_lossy(&o.stdout).split_whitespace().map(String::from).collect()
}

struct Case { out: PathBuf, _g: common::Scratch }

impl Case {
    fn start(tag: &str, stub_text: &str) -> (Case, Child) {
        let d = std::env::temp_dir().join(format!("stand-early-{}-{tag}", std::process::id()));
        fs::create_dir(&d).unwrap();
        let stub = d.join("stub.sh");
        fs::write(&stub, stub_text).unwrap();
        Command::new("/bin/chmod").arg("+x").arg(&stub).status().unwrap();
        let run_in = d.join("run.in");
        fs::write(&run_in, "seed none\nclock vclock\nwait 5\npace 10\nkeys enter\ndump start 18 every 6 count 1\n").unwrap();
        let out = d.join("out");
        let child = Command::new(env!("CARGO_BIN_EXE_stand")).env("STAND_DOSBOX", &stub).env("STAND_ORIGINAL", common::placeholder_original(&d)).args(["run"]).arg(&run_in).arg(&out)
            .stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        (Case { _g: common::Scratch(d.clone()), out }, child)
    }

    fn kill_and_check(self, mut stand: Child, what: &str) -> bool {
        stand.kill().unwrap();
        stand.wait().unwrap();
        let conf = self.out.join("dosbox.conf");
        let after_conf = conf.exists();
        let (watcher, left_look) = looks(&conf);
        let t = Instant::now();
        while !pgrep(&["-f", &watcher]).is_empty() {
            assert!(t.elapsed() < HANG_GUARD, "{what}: the watcher never ended");
            sleep(Duration::from_millis(50));
        }
        let left = pgrep(&["-f", &left_look]);
        for p in &left {
            let _ = Command::new("/bin/kill").args(["-KILL", p]).status();
        }
        assert!(left.is_empty() || what == "probe", "{what}: processes left {left:?}");
        after_conf
    }
}

fn looks(conf: &Path) -> (String, String) {
    let p = conf.display().to_string().replacen('/', "[/]", 1);
    (format!("watch {p}"), p)
}

const HANG_GUARD: Duration = Duration::from_secs(60);

fn wait_until(what: &str, stand: &mut Child, mut f: impl FnMut() -> bool) -> Duration {
    let t = Instant::now();
    while !f() {
        assert!(stand.try_wait().unwrap().is_none(), "stand exited before {what}");
        assert!(t.elapsed() < HANG_GUARD, "{what} never happened");
        sleep(Duration::from_millis(5));
    }
    t.elapsed()
}

fn stub_runs(stand: u32) -> bool {
    pgrep(&["-P", &stand.to_string()]).iter().any(|script| !pgrep(&["-P", script]).is_empty())
}

#[test]
fn sigkill_of_stand_in_the_first_moments_leaves_nothing() {
    let _l = common::lock();
    let (probe, mut child) = Case::start("probe", PLAIN);
    let conf_at = wait_until("conf", &mut child, || probe.out.join("dosbox.conf").exists());
    let pids_at = wait_until("pids file", &mut child, || probe.out.join("pids").exists());
    assert!(probe.kill_and_check(child, "probe"), "probe: stand died before writing its conf");
    let window = (pids_at.as_millis() as u64 + 150).max(600);
    eprintln!("conf written at {} ms, emulator start measured at {} ms; sweep 0..={window} ms", conf_at.as_millis(), pids_at.as_millis());
    for (name, stub) in [("ignoring", IGNORING), ("plain", PLAIN)] {
        let (c, mut child) = Case::start(&format!("{name}-pty"), stub);
        wait_until("pty.log", &mut child, || c.out.join("pty.log").exists());
        assert!(c.kill_and_check(child, &format!("{name}: at pty.log")), "{name}: no conf at pty.log");
        let (c, mut child) = Case::start(&format!("{name}-stub"), stub);
        let pid = child.id();
        wait_until("stub process", &mut child, || stub_runs(pid));
        assert!(c.kill_and_check(child, &format!("{name}: at the stub")), "{name}: no conf at the stub");
        let (mut delay, mut after_conf, mut past_window) = (0, false, None);
        while delay <= window || !after_conf {
            if delay > window {
                let since = *past_window.get_or_insert_with(Instant::now);
                assert!(since.elapsed() < HANG_GUARD, "{name}: no sweep kill came after the conf (vacuous sweep)");
            }
            let (c, child) = Case::start(&format!("{name}-{delay}"), stub);
            sleep(Duration::from_millis(delay));
            after_conf |= c.kill_and_check(child, &format!("{name}: delay {delay} ms"));
            delay += 100;
        }
    }
}

#[test]
fn report_shows_control_bytes_instead_of_sending_them() {
    let text = stand::report("RUN: \x1b]0;pwned\x07\x1b[2J");
    assert_eq!(text, "stand: RUN: \\x1b]0;pwned\\x07\\x1b[2J");
}

#[test]
fn the_looks_carry_no_conf_path_word() {
    let conf = std::env::temp_dir().join(format!("stand-early-{}-words/out/dosbox.conf", std::process::id()));
    let mut decoy = Command::new("/usr/bin/perl").args(["-e", "sleep 30", "--"]).arg(&conf).spawn().unwrap();
    let (watcher, left_look) = looks(&conf);
    let found = pgrep(&["-f", &left_look]);
    let _ = decoy.kill();
    let _ = decoy.wait();
    assert_eq!(found, [decoy.id().to_string()]);
    for look in [&watcher, &left_look] {
        assert!(!format!("pgrep -f {look}").split_whitespace().any(|w| Path::new(w) == conf), "{look} carries the conf path");
    }
}
