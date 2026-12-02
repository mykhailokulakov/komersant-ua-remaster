//! `stand run` killed in its first moments must leave no emulator behind (KOM-80 F1, KOM-89 F1). The emulator is a stub that
//! keeps `OUTDIR/dosbox.conf` in its command line (so `leftovers` sees a survivor); the signal-ignoring one also survives
//! the pty hangup and SIGTERM, like `stand_in` of lib.rs. Kills are state-based (a file, a process) and a delay sweep that
//! covers the emulator's start, measured on this host.
mod common;
use std::fs;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

const PLAIN: &str = "#!/bin/sh\n[ \"$1\" = --version ] && exit 0\nexec perl -e 'sleep 300' -- \"$@\"\n";
const IGNORING: &str = "#!/bin/sh\n[ \"$1\" = --version ] && exit 0\ntrap '' HUP TERM\nexec perl -e 'sleep 300' -- \"$@\"\n";

fn pgrep(args: &[&str]) -> Vec<String> {
    let o = Command::new("/usr/bin/pgrep").args(args).output().unwrap();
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
        let child = Command::new(env!("CARGO_BIN_EXE_stand")).env("STAND_DOSBOX", &stub).args(["run"]).arg(&run_in).arg(&out)
            .stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        (Case { _g: common::Scratch(d.clone()), out }, child)
    }

    /// SIGKILL (no Drop runs), wait for the watcher, assert nothing carrying the conf path is left.
    fn kill_and_check(self, mut stand: Child, what: &str, conf_must_exist: bool) {
        stand.kill().unwrap();
        stand.wait().unwrap();
        let conf = self.out.join("dosbox.conf");
        assert!(!conf_must_exist || conf.exists(), "{what}: stand died before writing its conf (vacuous run)");
        let end = Instant::now() + Duration::from_secs(5); // watcher: SIGTERM, 2 s grace, SIGKILL
        let mut left = pgrep(&["-f", conf.to_str().unwrap()]);
        while !left.is_empty() && conf.exists() && Instant::now() < end {
            sleep(Duration::from_millis(200));
            left = pgrep(&["-f", conf.to_str().unwrap()]);
        }
        for p in &left {
            let _ = Command::new("/bin/kill").args(["-KILL", p]).status();
        }
        assert!(left.is_empty() || what == "probe", "{what}: processes left {left:?}"); // the probe only times the start
    }
}

fn wait_until(what: &str, mut f: impl FnMut() -> bool) -> Duration {
    let t = Instant::now();
    while !f() {
        assert!(t.elapsed() < Duration::from_secs(10), "{what} never happened");
        sleep(Duration::from_millis(5));
    }
    t.elapsed()
}

fn stub_runs(stand: &Child) -> bool {
    pgrep(&["-P", &stand.id().to_string()]).iter().any(|script| !pgrep(&["-P", script]).is_empty())
}

#[test]
fn sigkill_of_stand_in_the_first_moments_leaves_nothing() {
    let _l = common::lock();
    // measured on this host: from spawn to the first pids file (the end of the window the old guard swept)
    let (probe, child) = Case::start("probe", PLAIN);
    let conf_at = wait_until("conf", || probe.out.join("dosbox.conf").exists());
    let pids_at = wait_until("pids file", || probe.out.join("pids").exists());
    probe.kill_and_check(child, "probe", true);
    let window = (pids_at.as_millis() as u64 + 150).max(600);
    eprintln!("conf written at {} ms, emulator start measured at {} ms; sweep 0..={window} ms", conf_at.as_millis(), pids_at.as_millis());
    for (name, stub) in [("ignoring", IGNORING), ("plain", PLAIN)] {
        // state-based kills
        let (c, child) = Case::start(&format!("{name}-pty"), stub);
        wait_until("pty.log", || c.out.join("pty.log").exists());
        c.kill_and_check(child, &format!("{name}: at pty.log"), true);
        let (c, child) = Case::start(&format!("{name}-stub"), stub);
        wait_until("stub process", || stub_runs(&child));
        c.kill_and_check(child, &format!("{name}: at the stub"), true);
        // a sweep over the whole window
        for (i, delay) in (0..=window).step_by(100).enumerate() {
            let (c, child) = Case::start(&format!("{name}-{i}"), stub);
            sleep(Duration::from_millis(delay));
            c.kill_and_check(child, &format!("{name}: delay {delay} ms"), delay as u128 > conf_at.as_millis() + 100);
        }
    }
}

#[test]
fn report_shows_control_bytes_instead_of_sending_them() {
    let text = stand::report("RUN: \x1b]0;pwned\x07\x1b[2J");
    assert_eq!(text, "stand: RUN: \\x1b]0;pwned\\x07\\x1b[2J");
}
