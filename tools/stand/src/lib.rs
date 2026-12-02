//! Reference stand driver: copy `original/`, start DOSBox-X under a pty, type a script or feed it through VCLOCK, dump screens, kill.
mod script;
pub use script::{parse, Script};

use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::process::CommandExt;
use std::path::{Component, Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

const DOSBOX: &str = "/opt/homebrew/bin/dosbox-x";

/// The emulator to start. Only a debug build (the tests) honours `STAND_DOSBOX`; a release build ignores it.
fn dosbox() -> String {
    #[cfg(debug_assertions)]
    if let Ok(p) = std::env::var("STAND_DOSBOX") {
        return p;
    }
    DOSBOX.to_string()
}
/// Seconds of silence from the emulator that fail the run. A debug build (the tests) honours `STAND_SILENCE_SECS`.
fn silence() -> u64 {
    #[cfg(debug_assertions)]
    if let Some(n) = std::env::var("STAND_SILENCE_SECS").ok().and_then(|v| v.parse().ok()).filter(|&n| n > 0) {
        return n;
    }
    20
}
/// Seconds the run may take beyond its dumps (typed runs, 60) or between two key reads (feed runs, 300: the game's longest
/// waits, the restaurant music and a race, are under 2 minutes). A debug build honours `STAND_SLACK_SECS` for both.
fn slack(default: f64) -> f64 {
    #[cfg(debug_assertions)]
    if let Some(n) = std::env::var("STAND_SLACK_SECS").ok().and_then(|v| v.parse().ok()).filter(|&n: &f64| n > 0.0) {
        return n;
    }
    default
}
/// A reply line longer than this is refused (KOM-74: no cap before).
const MAX_LINE: u64 = 64 * 1024;
/// A debugger stop longer than this is where ST0 saw keys go missing (stops of 3 to 4.5 s were fine).
const MAX_STOP: Duration = Duration::from_secs(5);
/// The Randomize `retf` is at 1462:0EE2 (lin 15502), see re/decomp/rtl.md:86; the `Random` seed is DS:1D08.
const RANDOMIZE_RET: &str = "0EE2";
/// Crt (1400) is 0062 paragraphs below System (1462), whose segment the Randomize stop gives.
const CRT_BELOW_SYSTEM: u16 = 0x1462 - 0x1400;
/// `BPINT 16 00` stops at `Crt.ReadKey`'s `int 16h` (1400:031A), before VCLOCK hands a key out.
const READKEY_INT: &str = "31a";
/// The AH=00h `int 16h` of Crt's Ctrl-Break drain (1400:015A); never reached unless Ctrl-Break was pressed.
const BREAK_DRAIN_INT: &str = "15a";

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn plain_name(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)) && s != "." && s != ".."
}

/// Absolute OUTDIR made only of `[A-Za-z0-9._-]` and `/`: it is written into dosbox.conf, whose autoexec runs DOS commands.
/// It must also be neither `original` nor under it, after resolving symlinks in its parent: `original/` is never written.
fn check_outdir(s: &str, original: &Path) -> Result<PathBuf, String> {
    let p = std::path::absolute(s).map_err(|e| format!("{s}: {e}"))?;
    let text = p.to_str().ok_or("OUTDIR is not UTF-8")?;
    if !text.bytes().all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b)) || p.components().any(|c| c == Component::ParentDir) {
        return Err(format!("OUTDIR {text}: only A-Z a-z 0-9 . _ - / allowed, no .."));
    }
    let real = |q: &Path| q.canonicalize().map_err(|e| format!("{}: {e}", q.display()));
    let (orig, parent) = (real(original)?, real(p.parent().unwrap_or(Path::new("/")))?);
    let resolved = p.canonicalize().unwrap_or_else(|_| parent.join(p.file_name().unwrap_or_default()));
    if resolved.starts_with(&orig) {
        return Err(format!("OUTDIR {text} is the original directory or inside it"));
    }
    Ok(p)
}

fn original_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../original")
}

fn create_new(path: &Path) -> Result<File, String> {
    OpenOptions::new().write(true).create_new(true).open(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn write_new(path: &Path, data: &[u8]) -> Result<(), String> {
    create_new(path)?.write_all(data).map_err(|e| format!("{}: {e}", path.display()))
}

fn mkdir(path: &Path) -> Result<(), String> {
    fs::create_dir(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Copies regular files only; a symlink, a directory or an odd name is an error.
fn copy_original(src: &Path, dst: &Path) -> Result<(), String> {
    for entry in fs::read_dir(src).map_err(|e| format!("{}: {e}", src.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().into_string().map_err(|_| "non-UTF-8 name in original/")?;
        let meta = fs::symlink_metadata(entry.path()).map_err(|e| e.to_string())?;
        if !meta.file_type().is_file() || !plain_name(&name) {
            return Err(format!("original/{name}: not a regular file with a plain name"));
        }
        write_new(&dst.join(&name), &fs::read(entry.path()).map_err(|e| e.to_string())?)?;
    }
    Ok(())
}

fn conf(out: &Path, port: u16, s: &Script) -> String {
    // a feed run types nothing: VCLOCK.COM holds the keys
    let typed = if s.feed { String::new() } else { format!("autotype -w {} -p {} {}\n", s.wait, s.pace, s.keys.join(" ")) };
    format!(
        "[sdl]\noutput=surface\n[dosbox]\nmcp_server={port}\n[cpu]\ncore=normal\ncycles=fixed 20000\n[autoexec]\nmount c {}/game\nc:\nvclock\n{typed}comersnt.exe\n",
        out.display()
    )
}

fn sha256(path: &Path) -> String {
    let o = Command::new("/usr/bin/shasum").args(["-a", "256"]).arg(path).output();
    o.ok().and_then(|o| String::from_utf8(o.stdout).ok()).and_then(|t| t.split_whitespace().next().map(str::to_string)).unwrap_or_else(|| "unknown".into())
}

fn signal(sig: &str, pid: u32) {
    let _ = Command::new("/bin/kill").arg(sig).arg("--").arg(pid.to_string()).status();
}

fn alive(pid: u32) -> bool {
    Command::new("/bin/kill").args(["-0", "--"]).arg(pid.to_string()).status().is_ok_and(|s| s.success())
}

/// SIGTERM, a grace period, then SIGKILL. Used on DOSBox-X itself: `script` puts it in a new session,
/// so killing the process group of `script` does not reach it.
fn kill_pids(all: &[u32]) {
    let pids: Vec<u32> = all.iter().copied().filter(|&p| alive(p)).collect();
    for &p in &pids {
        signal("-TERM", p);
    }
    let end = Instant::now() + Duration::from_secs(2);
    while pids.iter().any(|&p| alive(p)) && Instant::now() < end {
        sleep(ms(100));
    }
    for &p in &pids {
        if alive(p) {
            signal("-KILL", p);
        }
    }
}

fn children_of(pid: u32) -> Vec<u32> {
    let o = Command::new("/usr/bin/pgrep").args(["-P", &pid.to_string()]).output();
    o.map(|o| String::from_utf8_lossy(&o.stdout).split_whitespace().filter_map(|w| w.parse().ok()).collect()).unwrap_or_default()
}

/// `script` and what it runs. Dropping it kills both; `watch` covers the cases where Drop does not run (a kill of `stand`).
struct Running {
    child: Child,
    emulator: Vec<u32>,
    pids_file: Option<PathBuf>,
}

impl Running {
    /// Runs `program args` under `script -q /dev/null` (the pty the macOS debugger needs).
    fn start(program: &str, args: &[&Path], cwd: &Path, log: File) -> Result<Running, String> {
        let mut cmd = Command::new("/usr/bin/script");
        cmd.args(["-q", "/dev/null", program]).args(args);
        // stdin stays open so the pty has an input; `script` does not end on EOF, the watcher and Drop end it
        cmd.current_dir(cwd).stdin(Stdio::piped()).stdout(log.try_clone().map_err(|e| e.to_string())?).stderr(log);
        let child = cmd.spawn().map_err(|e| format!("script: {e}"))?;
        let mut r = Running { child, emulator: vec![], pids_file: None };
        let end = Instant::now() + Duration::from_secs(10);
        while r.emulator.is_empty() && Instant::now() < end {
            r.emulator = children_of(r.child.id());
            sleep(ms(100));
        }
        if r.emulator.is_empty() {
            return Err("script started no program".into());
        }
        Ok(r)
    }

    fn pids(&self) -> Vec<u32> {
        std::iter::once(self.child.id()).chain(self.emulator.iter().copied()).collect()
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        kill_pids(&self.emulator);
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(f) = &self.pids_file {
            let _ = fs::remove_file(f);
        }
    }
}

/// Starts `stand watch CONF` before the emulator, on a stdin pipe whose write end only this process holds. The pipe
/// reaches EOF when `stand run` is gone, by Ctrl-C, SIGTERM, SIGKILL or as a zombie, even before any pid is known.
fn spawn_watcher(conf: &Path) -> Result<std::process::ChildStdin, String> {
    let mut w = Command::new(std::env::current_exe().map_err(|e| e.to_string())?);
    w.arg("watch").arg(conf).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0);
    w.spawn().map_err(|e| format!("watcher: {e}"))?.stdin.take().ok_or_else(|| "watcher: no stdin".into())
}

/// Processes whose command line carries `conf` as one argument, except this one (a pid is never reused by mistake).
fn with_conf(conf: &Path) -> Vec<u32> {
    let o = Command::new("/usr/bin/pgrep").arg("-f").arg(conf).output();
    let me = std::process::id();
    let pids = o.map(|o| String::from_utf8_lossy(&o.stdout).split_whitespace().filter_map(|w| w.parse().ok()).collect::<Vec<u32>>());
    pids.unwrap_or_default().into_iter().filter(|&p| p != me && command_has_arg(p, conf)).collect()
}

/// Blocks until `stdin` ends, then kills what runs with `conf`. Leaves nothing after a kill of `stand run` at any moment.
pub fn watch(conf: &Path, mut stdin: impl std::io::Read) {
    let _ = std::io::copy(&mut stdin, &mut std::io::sink());
    kill_pids(&with_conf(conf));
}

struct Mcp {
    r: BufReader<TcpStream>,
    w: TcpStream,
    id: u32,
    silence: u64,
    /// The run deadline: checked on every line read, so a stream of lines that never ends a reply still fails.
    deadline: Instant,
}

impl Mcp {
    /// One reply line, read chunk by chunk: the run deadline is checked before every read and bounds its socket timeout, so a
    /// drip of bytes (with or without a newline) cannot outlive it.
    fn read_line(&mut self, cmd: &str) -> Result<String, String> {
        let mut line = Vec::new();
        loop {
            let left = self.deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(format!("timeout: the run deadline passed while waiting for the reply to {cmd}"));
            }
            self.w.set_read_timeout(Some(left.min(Duration::from_secs(self.silence)))).map_err(|e| e.to_string())?;
            let buf = self.r.fill_buf().map_err(|e| match e.kind() {
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut if Instant::now() >= self.deadline => format!("timeout: the run deadline passed while waiting for the reply to {cmd}"),
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut => format!("emulator silent for {} s", self.silence),
                _ => format!("{cmd}: {e}"),
            })?;
            if buf.is_empty() {
                return Err(format!("{cmd}: DOSBox-X closed the connection"));
            }
            let (n, done) = match buf.iter().position(|&b| b == b'\n') {
                Some(k) => (k + 1, true),
                None => (buf.len(), false),
            };
            line.extend_from_slice(&buf[..n]);
            self.r.consume(n);
            if line.len() as u64 > MAX_LINE {
                return Err(format!("{cmd}: reply line over {MAX_LINE} bytes"));
            }
            if done {
                return Ok(String::from_utf8_lossy(&line).into_owned());
            }
        }
    }

    /// Sends one debugger command and returns the reply lines between BEGIN and END.
    fn exec(&mut self, cmd: &str) -> Result<Vec<String>, String> {
        self.id += 1;
        let id = self.id;
        writeln!(self.w, "REQ {id} EXEC {cmd}").map_err(|e| e.to_string())?;
        let (mut body, mut failed) = (vec![], false);
        // One deadline: each read waits at most `silence` s (the socket read timeout); the outer run `deadline` bounds the rest.
        // A silent emulator fails the whole run: nothing is retried or re-sent (a re-sent RUN or SM is not idempotent).
        loop {
            let line = self.read_line(cmd)?;
            let line = line.trim_end();
            if line == format!("END {id}") {
                return if failed { Err(format!("{cmd}: {}", body.join(" "))) } else { Ok(body) };
            }
            if line.starts_with(&format!("BEGIN {id} ")) {
                failed = line.contains("ERR");
            } else if !line.is_empty() {
                body.push(line.to_string());
            }
        }
    }

    /// `EV DS` -> the segment in lowercase hex.
    fn ds(&mut self) -> Result<String, String> {
        let r = self.exec("EV DS")?;
        let v = r.last().map(|l| l.trim().to_lowercase()).filter(|v| !v.is_empty() && v.len() <= 4 && v.bytes().all(|b| b.is_ascii_hexdigit()));
        v.ok_or_else(|| format!("EV DS: no segment in {r:?}"))
    }

    /// `EV CS IP` -> (cs, ip) in lowercase hex.
    fn cs_ip(&mut self) -> Result<Option<(String, String)>, String> {
        let b = self.exec("EV CS IP")?;
        Ok(b.last().and_then(|l| {
            let mut w = l.split_whitespace();
            let (cs, ip) = (w.next()?, w.next()?);
            (w.next().is_none() && cs.bytes().chain(ip.bytes()).all(|c| c.is_ascii_hexdigit())).then(|| (cs.to_lowercase(), ip.to_lowercase()))
        }))
    }
}

/// The pid that owns the client end of the connection `127.0.0.1:peer -> 127.0.0.1:listener` in `lsof -F pn` output.
/// Fails closed: no match, or entries of more than one pid (another process bound the same port), is an error.
fn parse_lsof(out: &str, peer: u16, listener: u16) -> Result<u32, String> {
    let want = format!("127.0.0.1:{peer}->127.0.0.1:{listener}");
    let (mut pid, mut found) = (0u32, vec![]);
    for l in out.lines() {
        if let Some(n) = l.strip_prefix('p') {
            pid = n.parse().unwrap_or(0);
        } else if l.strip_prefix('n') == Some(want.as_str()) && !found.contains(&pid) {
            found.push(pid);
        }
    }
    match found.as_slice() {
        [p] if *p > 1 => Ok(*p),
        other => Err(format!("cannot tell which process owns the client on port {peer}: lsof named {} (none, several, or an unusable pid)", if other.is_empty() { "none".to_string() } else { format!("{other:?}") })),
    }
}

/// Pid of the process that owns the client end of a loopback connection. `getsockopt(SOL_LOCAL, LOCAL_PEERPID)` was tried
/// first and does not work here: sys/un.h defines it for AF_UNIX only, and on this TCP socket it fails with ENOPROTOOPT
/// (ST2 note, KOM-91; ratified by the coordinator). So `lsof` lists the sockets on the peer's source port, of `pids` only
/// (the emulator and its descendants): a client outside them is not found and so refused. Listing every process took
/// about 0.9 s, which let the game pass its first Randomize before the breakpoint (KOM-123).
fn peer_pid(lsof: &str, s: &TcpStream, listener_port: u16, pids: &[u32]) -> Result<u32, String> {
    let port = s.peer_addr().map_err(|e| e.to_string())?.port();
    let list = pids.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
    let o = Command::new(lsof).args(["-n", "-P", "-w", "-a", "-p", &list, &format!("-iTCP:{port}"), "-F", "pn"]).output().map_err(|e| format!("lsof: {e}"))?;
    parse_lsof(&String::from_utf8_lossy(&o.stdout), port, listener_port).map_err(|e| {
        // refused either way; the slow full listing only names the stranger in the message
        let all = Command::new(lsof).args(["-nP", "-w", "-F", "pn", &format!("-iTCP@127.0.0.1:{port}")]).output();
        match all.map(|o| parse_lsof(&String::from_utf8_lossy(&o.stdout), port, listener_port)) {
            Ok(Ok(p)) => format!("refused MCP client pid {p}: not the emulator or its child; the run can no longer be trusted"),
            _ => e,
        }
    })
}

fn parent_of(pid: u32) -> Option<u32> {
    let o = Command::new("/bin/ps").args(["-o", "ppid=", "-p", &pid.to_string()]).output().ok()?;
    String::from_utf8_lossy(&o.stdout).trim().parse().ok()
}

/// True if `pid` is one of `emulator` or a descendant of one (at most 8 levels). Fails closed when `ps` fails.
fn is_emulator_or_child(mut pid: u32, emulator: &[u32]) -> bool {
    for _ in 0..8 {
        if emulator.contains(&pid) {
            return true;
        }
        match parent_of(pid) {
            Some(p) if p > 1 => pid = p,
            _ => return false,
        }
    }
    false
}

/// `roots` and all their descendants.
fn with_descendants(roots: &[u32]) -> Vec<u32> {
    let mut all = roots.to_vec();
    let mut i = 0;
    while i < all.len() {
        all.extend(children_of(all[i]));
        i += 1;
    }
    all
}

/// The first connection decides: from the emulator or its child it is the channel, from anyone else the run fails.
/// Also returns how long the peer check took, for the record.
fn accept(l: &TcpListener, child: &mut Child, emulator: &[u32]) -> Result<(TcpStream, f64), String> {
    l.set_nonblocking(true).map_err(|e| e.to_string())?;
    let end = Instant::now() + Duration::from_secs(60);
    while Instant::now() < end {
        if let Ok((s, _)) = l.accept() {
            s.set_nonblocking(false).map_err(|e| e.to_string())?;
            let check = Instant::now();
            let pid = peer_pid("/usr/sbin/lsof", &s, l.local_addr().map_err(|e| e.to_string())?.port(), &with_descendants(emulator))?;
            if !is_emulator_or_child(pid, emulator) {
                return Err(format!("refused MCP client pid {pid}: not the emulator or its child; the run can no longer be trusted"));
            }
            return Ok((s, check.elapsed().as_secs_f64()));
        }
        if child.try_wait().map_err(|e| e.to_string())?.is_some() {
            return Err("DOSBox-X exited before connecting (see pty.log in OUTDIR)".into());
        }
        sleep(ms(100));
    }
    Err("DOSBox-X did not connect within 60 s".into())
}

pub fn run(script_path: &str, outdir: &str) -> Result<(), String> {
    let sp = Path::new(script_path);
    if !fs::symlink_metadata(sp).map_err(|e| format!("{script_path}: {e}"))?.file_type().is_file() {
        return Err(format!("{script_path}: not a regular file"));
    }
    let text = fs::read_to_string(sp).map_err(|e| format!("{script_path}: {e}"))?;
    let s = parse(&text)?;
    let out = check_outdir(outdir, &original_dir())?;
    if Command::new("/usr/bin/pgrep").args(["-x", "dosbox-x"]).status().is_ok_and(|s| s.success()) {
        return Err("a dosbox-x is already running; a stand run needs a quiet host (one run at a time)".into());
    }
    let expected = match &s.final_screen {
        Some(rel) => {
            let f = sp.parent().unwrap_or(Path::new(".")).join(rel);
            if !fs::symlink_metadata(&f).map_err(|e| format!("{}: {e}", f.display()))?.file_type().is_file() {
                return Err(format!("{}: not a regular file", f.display()));
            }
            Some(fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?)
        }
        None => None,
    };
    let original = original_dir();

    mkdir(&out)?; // fails if it exists, so a planted directory or symlink is never reused
    let game = out.join("game");
    for d in [&game, &out.join("work"), &out.join("record"), &out.join("record/dumps"), &out.join("record/screens")] {
        mkdir(d)?;
    }
    copy_original(&original, &game)?;
    let words: Vec<u16> = if s.feed { s.keys.iter().filter_map(|k| script::key_word(k)).collect() } else { vec![] };
    write_new(&game.join("VCLOCK.COM"), &vclock::build(&words))?;

    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    write_new(&out.join("dosbox.conf"), conf(&out, port, &s).as_bytes())?;
    let version = version_text();

    let pty_log = create_new(&out.join("pty.log"))?;
    let _watcher_pipe = spawn_watcher(&out.join("dosbox.conf"))?; // before the emulator; dropped last, so EOF comes after Drop
    let mut run = Running::start(&dosbox(), &[Path::new("-conf"), &out.join("dosbox.conf")], &out.join("work"), pty_log)?;
    let pids = run.pids();
    let pids_file = out.join("pids");
    write_new(&pids_file, format!("{}\n", pids.iter().map(u32::to_string).collect::<Vec<_>>().join(" ")).as_bytes())?;
    run.pids_file = Some(pids_file);

    let (stream, check) = accept(&listener, &mut run.child, &run.emulator)?;
    drop(listener); // one connection only
    let silence = silence();
    stream.set_read_timeout(Some(Duration::from_secs(silence))).map_err(|e| e.to_string())?;
    let t0 = Instant::now();
    // typed: the dumps' time plus slack; feed: a gap limit, moved on at every key stop
    let mut deadline = if s.feed { t0 + Duration::from_secs_f64(slack(300.0)) } else { t0 + Duration::from_secs_f64(s.dump_start + s.dump_every * s.dump_count as f64 + slack(60.0)) };
    let mut mcp = Mcp { r: BufReader::new(stream.try_clone().map_err(|e| e.to_string())?), w: stream, id: 0, silence, deadline };
    let mut notes = vec![format!("peer check {check:.2} s")];
    if s.seed.is_some() {
        // first, before anything slow: the intro's Randomize (0AB6:0861) comes soon after the game starts (KOM-123)
        mcp.exec("BPINT 21 2C")?;
        mcp.exec("RUN")?;
        notes.push(format!("BPINT 21 2C sent {:.2} s after the peer check", t0.elapsed().as_secs_f64()));
    }
    let started = stamp();
    sleep(ms(500));

    if let Some(seed) = s.seed {
        // The stop at Randomize's INT 21h (1462:0ED8) gives the code segment. It is the game's first GetTime; any other
        // reading is the running game (two equal ones are, too: Crt.Delay's loop), so no RUN is ever sent on a guess.
        let seg = loop {
            sleep(ms(200));
            if t0.elapsed().as_secs_f64() > s.wait {
                return Err(format!("the intro's Randomize stop was not seen within wait ({} s): the breakpoint came too late", s.wait));
            }
            if let Some((cs, ip)) = mcp.cs_ip()? {
                if ip == "ed8" && mcp.cs_ip()? == Some((cs.clone(), ip)) {
                    notes.push(format!("intro Randomize stop seen {:.2} s after the peer check", t0.elapsed().as_secs_f64()));
                    break cs;
                }
            }
        };
        mcp.exec("BPDEL *")?; // later GetTime calls (the key-wait loop) must not stop the game
        mcp.exec(&format!("BP {seg}:{RANDOMIZE_RET}"))?;
        if s.feed {
            mcp.exec("BPINT 16 00")?; // a stop before every key VCLOCK hands out
        }
        mcp.exec("RUN")?;
        notes.push(format!("code segment {seg}"));
        let crt = u16::from_str_radix(&seg, 16).ok().and_then(|v| v.checked_sub(CRT_BELOW_SYSTEM)).map(|v| format!("{v:x}")).ok_or(format!("code segment {seg}: no Crt below it"))?;
        let (mut vseg, mut longest) = (None, 0.0f64);
        let hex: Vec<String> = seed.iter().map(|b| format!("{b:02x}")).collect();
        let work = out.join("work");
        let (mut last, mut next, mut n) = (None, 0u32, 0u32);
        let mut ds: Option<String> = None;
        let mut hits = 0;
        while n < s.dump_count {
            sleep(ms(200));
            if Instant::now() > deadline {
                return Err("timeout".into());
            }
            let cur = mcp.cs_ip()?;
            if cur.is_some() && cur == last && cur.as_ref().is_some_and(|c| c.0 == seg && c.1 == "ee2") {
                let stop = Instant::now();
                if ds.is_none() {
                    // the game's data segment, read once at the first stop (the debugger's DS is not the game's elsewhere)
                    let v = mcp.ds()?;
                    notes.push(format!("DS {v}"));
                    ds = Some(v);
                }
                mcp.exec("MEMDUMPBIN DS:1D08 4 sb.bin")?;
                let before = fs::read(work.join("SB.BIN")).map_err(|e| e.to_string())?;
                mcp.exec(&format!("SM DS:1D08 {}", hex.join(" ")))?;
                mcp.exec("MEMDUMPBIN DS:1D08 4 sa.bin")?;
                let after = fs::read(work.join("SA.BIN")).map_err(|e| e.to_string())?;
                if after != seed {
                    return Err(format!("seed write failed: read back {after:02x?}"));
                }
                mcp.exec("RUN")?;
                hits += 1;
                notes.push(format!("randomize hit {hits} at {:.1} s: seed read before {}, set {}, stop {:.1} s", t0.elapsed().as_secs_f64(), before.iter().map(|b| format!("{b:02x}")).collect::<String>(), hex.join(""), stop.elapsed().as_secs_f64()));
                if stop.elapsed() > MAX_STOP {
                    return Err("debugger stop longer than 5 s, run discarded (long stops came with lost typed keys, build-process § Stand)".into());
                }
                last = None;
                continue;
            }
            if s.feed && cur.is_some() && cur == last && cur.as_ref().is_some_and(|c| c.0 == crt) {
                let ip = cur.as_ref().map(|c| c.1.as_str()).unwrap_or_default();
                if ip == BREAK_DRAIN_INT {
                    return Err("stop at Crt's Ctrl-Break drain (1400:015A): a key read nobody scripted, run discarded".into());
                }
                if ip == READKEY_INT {
                    let stop = Instant::now();
                    key_stop(&mut mcp, &s, ds.as_deref(), &mut vseg, n, &out)?;
                    n += 1;
                    if n < s.dump_count {
                        mcp.exec("RUN")?;
                        deadline = Instant::now() + Duration::from_secs_f64(slack(300.0));
                        mcp.deadline = deadline;
                    }
                    longest = longest.max(stop.elapsed().as_secs_f64());
                    if stop.elapsed() > MAX_STOP {
                        return Err("debugger stop longer than 5 s, run discarded (build-process § Stand)".into());
                    }
                    last = None;
                    continue;
                }
            }
            last = cur;
            if !s.feed {
                dump_if_due(&mut mcp, &s, ds.as_deref(), t0, &mut next, &mut n, &out)?;
            }
        }
        if s.feed {
            notes.push(format!("feed: {} keys from VCLOCK.COM, a stop at every key read (BPINT 16 00), dump k after k keys; longest stop {longest:.1} s", s.keys.len()));
        }
        if hits < 2 {
            return Err(format!("{hits} Randomize hits, 2 expected (0AB6:0861 and 0AB6:0C42): the seed was not set at both"));
        }
    } else {
        let ds: Option<String> = None;
        while n_done(&out) < s.dump_count {
            sleep(ms(200));
            if Instant::now() > deadline {
                return Err("timeout".into());
            }
            let (mut next, mut n) = (n_done(&out), n_done(&out));
            dump_if_due(&mut mcp, &s, ds.as_deref(), t0, &mut next, &mut n, &out)?;
        }
    }
    if !s.feed {
        notes.insert(0, format!("dump times: first at {} s, every {} s", s.dump_start, s.dump_every));
    }
    record(&out, &text, &s, &version, &original, &game, &notes, &started)?;
    let last = fs::read_to_string(out.join(format!("record/screens/{:02}.txt", s.dump_count - 1))).map_err(|e| e.to_string())?;
    match expected {
        Some(e) if e.trim_end() != last.trim_end() => Err(format!(
            "last screen differs from the expected final screen ({}): re-run alone on a quiet host before filing it; the record is in {}/record",
            s.final_screen.as_deref().unwrap_or(""), out.display()
        )),
        Some(_) => Ok(println!("final screen matches")),
        None => Ok(println!("no `final` in the script: the run is not checked")),
    }
}

/// `dosbox-x --version`, given 10 s: a hung emulator must not hang the run before it starts.
fn version_text() -> String {
    let Ok(mut c) = Command::new(dosbox()).arg("--version").stdout(Stdio::piped()).stderr(Stdio::piped()).spawn() else { return String::new() };
    let (mut out, mut err) = (c.stdout.take().unwrap(), c.stderr.take().unwrap());
    let reader = std::thread::spawn(move || {
        let (mut a, mut b) = (String::new(), String::new());
        let _ = out.read_to_string(&mut a);
        let _ = err.read_to_string(&mut b);
        a + &b
    });
    let end = Instant::now() + Duration::from_secs(10);
    while c.try_wait().ok().flatten().is_none() && Instant::now() < end {
        sleep(ms(20));
    }
    let _ = c.kill(); // no-op when it has ended
    let _ = c.wait();
    reader.join().unwrap_or_default()
}

fn n_done(out: &Path) -> u32 {
    // screen dumps only: memdump files (`NN.FILE`) share the directory
    fs::read_dir(out.join("record/dumps")).map(|d| d.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "bin")).count() as u32).unwrap_or(0)
}

/// A feed run's stop at `Crt.ReadKey`'s INT 16h: reads `fed`, VCLOCK's count of keys handed out, which must be `n` (every
/// earlier read stopped), and takes dump `n` with it, kept as `dumps/NN.keys`.
fn key_stop(mcp: &mut Mcp, s: &Script, ds: Option<&str>, vseg: &mut Option<String>, n: u32, out: &Path) -> Result<(), String> {
    let work = out.join("work");
    if vseg.is_none() {
        // VCLOCK's segment is the segment of the INT 16h vector (0000:0058) it set
        mcp.exec("MEMDUMPBIN 0000:0058 4 vec.bin")?;
        let v = fs::read(work.join("VEC.BIN")).map_err(|e| e.to_string())?;
        let [_, _, lo, hi] = v[..] else { return Err(format!("INT 16h vector: {} bytes came back, 4 were requested", v.len())) };
        *vseg = Some(format!("{:04X}", u16::from_le_bytes([lo, hi])));
    }
    let file = format!("f{n:02}.bin");
    mcp.exec(&format!("MEMDUMPBIN {}:{:04X} 2 {file}", vseg.as_deref().unwrap_or_default(), vclock::FED))?;
    let fed = fs::read(work.join(file.to_uppercase())).map_err(|e| e.to_string())?;
    let [lo, hi] = fed[..] else { return Err(format!("fed: {} bytes came back, 2 were requested", fed.len())) };
    let count = u16::from_le_bytes([lo, hi]);
    if u32::from(count) != n {
        return Err(format!("key stop missed: VCLOCK has handed out {count} keys at the stop for key {}", n + 1));
    }
    take_dump(mcp, s, ds, n, out)?;
    write_new(&out.join(format!("record/dumps/{n:02}.keys")), &fed)
}

/// Takes dump `n` when `start + n * every` seconds have passed.
fn dump_if_due(mcp: &mut Mcp, s: &Script, ds: Option<&str>, t0: Instant, next: &mut u32, n: &mut u32, out: &Path) -> Result<(), String> {
    if t0.elapsed().as_secs_f64() < s.dump_start + s.dump_every * *next as f64 {
        return Ok(());
    }
    take_dump(mcp, s, ds, *n, out)?;
    *next += 1;
    *n += 1;
    Ok(())
}

/// Dump `n`: the screen and every `memdump`.
fn take_dump(mcp: &mut Mcp, s: &Script, ds: Option<&str>, n: u32, out: &Path) -> Result<(), String> {
    let name = format!("d{n:02}.bin");
    mcp.exec(&format!("MEMDUMPBIN B800:0000 4000 {name}"))?;
    let raw = fs::read(out.join("work").join(name.to_uppercase())).map_err(|e| e.to_string())?;
    let sc = screen::decode(&raw).map_err(|e| format!("dump has {} bytes", e.0))?;
    let stem = format!("{n:02}");
    // the first 4000 bytes are the page; the rest of the 16 KiB dump is not kept
    write_new(&out.join(format!("record/dumps/{stem}.bin")), &raw[..screen::SCREEN_BYTES])?;
    write_new(&out.join(format!("record/screens/{stem}.txt")), sc.text_block().as_bytes())?;
    write_new(&out.join(format!("record/screens/{stem}.attrs")), sc.attr_block().as_bytes())?;
    for m in &s.memdumps {
        let seg = m.seg.map(|v| format!("{v:04X}")).or_else(|| ds.map(str::to_string)).ok_or("memdump DS: DS was not read")?;
        let file = format!("{stem}{}.bin", m.name);
        mcp.exec(&format!("MEMDUMPBIN {seg}:{:04X} {:X} {file}", m.off, m.len))?; // the debugger reads LEN as hex
        let bytes = fs::read(out.join("work").join(file.to_uppercase())).map_err(|e| e.to_string())?;
        if bytes.len() != m.len {
            return Err(format!("memdump {}: {} bytes came back, {} were requested", m.name, bytes.len(), m.len));
        }
        write_new(&out.join(format!("record/dumps/{stem}.{}", m.name)), &bytes)?;
    }
    Ok(())
}

fn record(out: &Path, script_text: &str, s: &Script, version: &str, original: &Path, game: &Path, notes: &[String], started: &str) -> Result<(), String> {
    let seed = s.seed.map(|b| b.iter().map(|x| format!("{x:02x}")).collect::<String>());
    let meta = format!(
        "dosbox-x: {}\nCOMERSNT.EXE sha256: {}\nVCLOCK.COM sha256: {}\nclock: VCLOCK, starts 12:00:00.00, date 1991-09-27, +37 hundredths per INT 16h AH=00h key read\nseed: {} (4 bytes written in this order to DS:1D08 at every Randomize return)\n{}\n{}\n{}\n",
        version.lines().map(str::trim).find(|l| l.contains("DOSBox-X version")).unwrap_or("unknown"),
        sha256(&original.join("COMERSNT.EXE")),
        sha256(&game.join("VCLOCK.COM")),
        seed.as_deref().unwrap_or("unknown (host clock)"),
        if s.feed { "keys: fed by VCLOCK (no typing)".to_string() } else { format!("wait {} s, pace {} s", s.wait, s.pace) },
        notes.join("\n"),
        host_line(started),
    );
    write_new(&out.join("record/meta.txt"), meta.as_bytes())?;
    write_new(&out.join("record/run.in"), script_text.as_bytes())
}

fn cmd_out(program: &str, args: &[&str]) -> String {
    let o = Command::new(program).args(args).output();
    let t = o.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    if t.is_empty() { "unknown".into() } else { t }
}

/// Time of day and load averages on the host, for the record (a busy host is why a replay diverges).
fn stamp() -> String {
    format!("{} load {}", cmd_out("/bin/date", &["+%Y-%m-%d %H:%M:%S"]), cmd_out("/usr/sbin/sysctl", &["-n", "vm.loadavg"]))
}

/// The meta.txt line naming the host and the load at the start and end of the run.
fn host_line(started: &str) -> String {
    let end = format!("{} load {}", cmd_out("/bin/date", &["+%H:%M:%S"]), cmd_out("/usr/sbin/sysctl", &["-n", "vm.loadavg"]));
    format!(
        "host: {}, macOS {}; start {started}; end {end} (load averages 1/5/15 min)",
        cmd_out("/usr/sbin/sysctl", &["-n", "hw.model"]), cmd_out("/usr/bin/sw_vers", &["-productVersion"])
    )
}

/// Kills the processes recorded in OUTDIR/pids, each only if its command line carries OUTDIR/dosbox.conf as one argument.
pub fn cleanup(outdir: &str) -> Result<(), String> {
    let out = check_outdir(outdir, &original_dir())?;
    let file = out.join("pids");
    if !fs::symlink_metadata(&file).map_err(|e| format!("{}: {e}", file.display()))?.file_type().is_file() {
        return Err("pids is not a regular file".into());
    }
    let text = fs::read_to_string(&file).map_err(|e| e.to_string())?;
    let pids: Vec<u32> = text.split_whitespace().map(|w| w.parse().map_err(|_| "pids file holds a non-number")).collect::<Result<_, _>>()?;
    let conf = out.join("dosbox.conf");
    let ours: Vec<u32> = pids.into_iter().filter(|&p| p > 1 && command_has_arg(p, &conf)).collect();
    kill_pids(&ours);
    println!("killed {ours:?}");
    fs::remove_file(&file).map_err(|e| e.to_string())
}

fn command_has_arg(pid: u32, arg: &Path) -> bool {
    let o = Command::new("/bin/ps").args(["-o", "command=", "-p", &pid.to_string()]).output();
    o.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).split_whitespace().any(|w| Path::new(w) == arg))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The stand tests take one lock, shared with the tests under tests/, so stubs of two `cargo test` runs never overlap.
    fn lock() -> File {
        let p = Path::new(&std::env::var("HOME").unwrap_or_default()).join("work/agent-tmp/.stand-test.lock");
        let p = if p.parent().is_some_and(Path::is_dir) { p } else { std::env::temp_dir().join(".stand-test.lock") };
        let f = OpenOptions::new().write(true).create(true).truncate(false).open(&p).unwrap();
        f.lock().unwrap();
        f
    }

    fn stand_in(tag: &str) -> (Running, PathBuf) {
        let d = std::env::temp_dir().join(format!("stand-kill-{tag}-{}", std::process::id()));
        fs::create_dir(&d).unwrap();
        let log = create_new(&d.join("log")).unwrap();
        // ignores SIGHUP and SIGTERM, like an emulator that survives the pty hangup
        let r = Running::start("/bin/sh", &[Path::new("-c"), Path::new("trap '' HUP TERM; exec /usr/bin/perl -e 'sleep 300' \"$0\""), &d.join("dosbox.conf")], &d, log).unwrap();
        (r, d)
    }

    #[test]
    fn peer_pid_of_a_loopback_client_is_this_process() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let c = TcpStream::connect(l.local_addr().unwrap()).unwrap();
        let (a, _) = l.accept().unwrap();
        let lport = l.local_addr().unwrap().port();
        assert_eq!(peer_pid("/usr/sbin/lsof", &a, lport, &[std::process::id()]).unwrap(), std::process::id());
        // a client outside the listed pids is refused, and the full listing names it
        let e = peer_pid("/usr/sbin/lsof", &a, lport, &[1]).unwrap_err();
        assert!(e.contains(&format!("refused MCP client pid {}", std::process::id())), "{e}");
        // a fake lsof that names two pids for the pair is refused, whichever comes first
        let d = std::env::temp_dir().join(format!("stand-lsof-{}", std::process::id()));
        fs::create_dir(&d).unwrap();
        let (cport, lport) = (c.local_addr().unwrap().port(), lport);
        for (i, order) in [[5, 900], [900, 5]].iter().enumerate() {
            let fake = d.join(format!("lsof{i}"));
            let body: String = order.iter().map(|p| format!("p{p}\nn127.0.0.1:{cport}->127.0.0.1:{lport}\n")).collect();
            fs::write(&fake, format!("#!/bin/sh\ncat <<'EOF'\n{body}EOF\n")).unwrap();
            Command::new("/bin/chmod").arg("+x").arg(&fake).status().unwrap();
            let e = peer_pid(fake.to_str().unwrap(), &a, lport, &[5, 900]).unwrap_err();
            assert!(e.contains("cannot tell which process"), "{e}");
        }
        fs::remove_dir_all(&d).unwrap();
        drop(c);
    }

    #[test]
    fn lsof_output_is_matched_on_the_full_pair_and_odd_lines_do_not_panic() {
        let line = |p: u32, a: u16, b: u16| format!("p{p}\nn127.0.0.1:{a}->127.0.0.1:{b}\n");
        assert_eq!(parse_lsof(&line(7, 5000, 6000), 5000, 6000), Ok(7));
        // the server's own entry (ends reversed), a lookalike port and another listener are not the client
        let mixed = format!("{}{}{}{}", line(1, 6000, 5000), line(8, 50001, 6000), line(9, 5000, 6001), line(7, 5000, 6000));
        assert_eq!(parse_lsof(&mixed, 5000, 6000), Ok(7));
        // a foreign process holding the same pair, with a lower or a higher pid: refused in both orders
        for both in [format!("{}{}", line(3, 5000, 6000), line(7, 5000, 6000)), format!("{}{}", line(7, 5000, 6000), line(3, 5000, 6000))] {
            assert!(parse_lsof(&both, 5000, 6000).unwrap_err().contains("cannot tell which process"));
        }
        assert!(parse_lsof("", 5000, 6000).is_err() && parse_lsof("\n\u{e9}\npx\nn\n", 5000, 6000).is_err());
    }

    #[test]
    fn descendants_are_found_and_strangers_are_not() {
        let me = std::process::id();
        let mut sleeper = Command::new("/bin/sleep").arg("5").spawn().unwrap();
        assert!(is_emulator_or_child(sleeper.id(), &[me]));
        assert!(!is_emulator_or_child(sleeper.id(), &[me + 100000]));
        sleeper.kill().unwrap();
        let _ = sleeper.wait();
    }

    #[test]
    fn drop_kills_an_emulator_that_ignores_hangup_and_term() {
        let _l = lock();
        let (r, d) = stand_in("drop");
        let emu = r.emulator.clone();
        assert!(emu.iter().all(|&p| alive(p)));
        drop(r);
        assert!(emu.iter().all(|&p| !alive(p)), "emulator survived");
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn watch_kills_the_emulator_when_its_stdin_ends() {
        let _l = lock();
        let (r, d) = stand_in("watch");
        assert!(r.emulator.iter().all(|&p| alive(p)));
        watch(&d.join("dosbox.conf"), std::io::empty()); // EOF at once: `stand` is gone
        assert!(r.emulator.iter().all(|&p| !alive(p)), "emulator survived the watcher");
        drop(r);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn outdir_rejects_conf_injection_and_parent_dirs() {
        let o = Path::new("/usr");
        assert!(check_outdir("/tmp/run-1", o).is_ok());
        for bad in ["/tmp/a b", "/tmp/a\nvclock", "/tmp/x;rm", "/tmp/../etc", "/tmp/a\"b"] {
            assert!(check_outdir(bad, o).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn outdir_refuses_original_and_anything_under_it_even_through_a_symlink() {
        let d = std::env::temp_dir().join(format!("stand-orig-{}", std::process::id()));
        let (orig, other) = (d.join("original"), d.join("other"));
        for p in [&d, &orig, &other, &orig.join("sub")] {
            fs::create_dir(p).unwrap();
        }
        std::os::unix::fs::symlink(&orig, d.join("link")).unwrap();
        std::os::unix::fs::symlink(orig.join("sub"), d.join("link2")).unwrap();
        let t = |p: PathBuf| check_outdir(p.to_str().unwrap(), &orig);
        for bad in [orig.join("x1"), orig.clone(), orig.join("sub/x"), d.join("link/x1"), d.join("link2/x"), d.join("link")] {
            assert!(t(bad.clone()).is_err(), "{bad:?}");
        }
        for ok in [other.join("run"), d.join("run"), d.join("original2")] {
            assert!(t(ok.clone()).is_ok(), "{ok:?}");
        }
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn copy_refuses_symlinks_and_subdirs() {
        let d = std::env::temp_dir().join(format!("stand-test-{}", std::process::id()));
        let (src, dst) = (d.join("src"), d.join("dst"));
        for p in [&d, &src, &dst] {
            fs::create_dir(p).unwrap();
        }
        fs::write(src.join("A.TXT"), b"x").unwrap();
        assert!(copy_original(&src, &dst).is_ok());
        std::os::unix::fs::symlink("/etc/passwd", src.join("LINK")).unwrap();
        let dst2 = d.join("dst2");
        fs::create_dir(&dst2).unwrap();
        assert!(copy_original(&src, &dst2).unwrap_err().contains("LINK"));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn conf_has_the_script_and_no_extra_lines() {
        let s = parse("seed none\nclock vclock\nwait 5\npace 7\nkeys enter f1\ndump start 1 every 1 count 1").unwrap();
        let c = conf(Path::new("/tmp/o"), 1234, &s);
        assert!(c.contains("mcp_server=1234\n") && c.contains("mount c /tmp/o/game\n") && c.contains("autotype -w 5 -p 7 enter f1\n"));
        assert_eq!(c.lines().filter(|l| l.starts_with("mount")).count(), 1);
        let f = conf(Path::new("/tmp/o"), 1234, &parse("seed 78563412\nclock vclock\nfeed\nkeys enter home").unwrap());
        assert!(!f.contains("autotype") && f.contains("vclock\ncomersnt.exe\n"), "a feed run types nothing: {f}");
    }
}

/// The line `main` prints for a failed run: the text may come from the emulator, so control bytes are shown, not sent.
pub fn report(error: &str) -> String {
    format!("stand: {}", printable::printable_lines(error))
}
