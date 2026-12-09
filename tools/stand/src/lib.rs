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
#[cfg(target_os = "linux")]
const LSOF: &str = "/usr/bin/lsof";
#[cfg(not(target_os = "linux"))]
const LSOF: &str = "/usr/sbin/lsof";

fn dosbox() -> String {
    #[cfg(debug_assertions)]
    if let Ok(p) = std::env::var("STAND_DOSBOX") {
        return p;
    }
    DOSBOX.to_string()
}
fn silence() -> u64 {
    #[cfg(debug_assertions)]
    if let Some(n) = std::env::var("STAND_SILENCE_SECS").ok().and_then(|v| v.parse().ok()).filter(|&n| n > 0) {
        return n;
    }
    20
}
fn slack(default: f64) -> f64 {
    #[cfg(debug_assertions)]
    if let Some(n) = std::env::var("STAND_SLACK_SECS").ok().and_then(|v| v.parse().ok()).filter(|&n: &f64| n > 0.0) {
        return n;
    }
    default
}
const MAX_LINE: u64 = 64 * 1024;
const MAX_STOP: Duration = Duration::from_secs(5);
const RANDOMIZE_RET: &str = "0EE2";
const CRT_BELOW_SYSTEM: u16 = 0x1462 - 0x1400;
const READKEY_INT: &str = "31a";
const BREAK_DRAIN_INT: &str = "15a";

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn plain_name(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)) && s != "." && s != ".."
}

fn check_outdir(s: &str, protected: &[PathBuf]) -> Result<PathBuf, String> {
    let p = std::path::absolute(s).map_err(|e| format!("{s}: {e}"))?;
    let text = p.to_str().ok_or("OUTDIR is not UTF-8")?;
    if !text.bytes().all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b)) || p.components().any(|c| c == Component::ParentDir) {
        return Err(format!("OUTDIR {text}: only A-Z a-z 0-9 . _ - / allowed, no .."));
    }
    let real = |q: &Path| q.canonicalize().map_err(|e| format!("{}: {e}", q.display()));
    let parent = real(p.parent().unwrap_or(Path::new("/")))?;
    let resolved = p.canonicalize().unwrap_or_else(|_| parent.join(p.file_name().unwrap_or_default()));
    for dir in protected.iter().filter(|d| d.exists()) {
        if resolved.starts_with(real(dir)?) {
            return Err(format!("OUTDIR {text} is {} or inside it", dir.display()));
        }
    }
    Ok(p)
}

fn original_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../original")
}

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/rada-1991")
}

fn executable_dir() -> PathBuf {
    executable_dir_in(cfg!(debug_assertions), || std::env::var_os("STAND_ORIGINAL"))
}

fn executable_dir_in(debug: bool, var: impl FnOnce() -> Option<std::ffi::OsString>) -> PathBuf {
    debug.then(var).flatten().map_or_else(original_dir, PathBuf::from)
}

fn protected_dirs() -> [PathBuf; 2] {
    [original_dir(), data_dir()]
}

const EXECUTABLE: &str = "COMERSNT.EXE";
const NO_EXECUTABLE: &str =
    "original/COMERSNT.EXE not found: the stand needs the original game's executable there (a regular file); the rest of the game is taken from data/rada-1991/";

fn game_executable(original: &Path) -> Result<PathBuf, String> {
    let exe = original.join(EXECUTABLE);
    let regular = fs::symlink_metadata(&exe).is_ok_and(|m| m.file_type().is_file());
    regular.then_some(exe).ok_or_else(|| NO_EXECUTABLE.to_string())
}

fn assemble_game(exe: &Path, data: &Path, game: &Path) -> Result<(), String> {
    copy_regular_files(data, game)?;
    write_new(&game.join(EXECUTABLE), &fs::read(exe).map_err(|e| format!("{}: {e}", exe.display()))?)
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

fn copy_regular_files(src: &Path, dst: &Path) -> Result<(), String> {
    for entry in fs::read_dir(src).map_err(|e| format!("{}: {e}", src.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().into_string().map_err(|_| format!("non-UTF-8 name in {}", src.display()))?;
        let meta = fs::symlink_metadata(entry.path()).map_err(|e| e.to_string())?;
        if !meta.file_type().is_file() || !plain_name(&name) {
            return Err(format!("{}: not a regular file with a plain name", entry.path().display()));
        }
        write_new(&dst.join(&name), &fs::read(entry.path()).map_err(|e| e.to_string())?)?;
    }
    Ok(())
}

fn conf(out: &Path, port: u16, s: &Script) -> String {
    let typed = if s.feed { String::new() } else { format!("autotype -w {} -p {} {}\n", s.wait, s.pace, s.keys.join(" ")) };
    format!(
        "[sdl]\noutput=surface\n[dosbox]\nmcp_server={port}\n[cpu]\ncore=normal\ncycles=fixed 20000\n[autoexec]\nmount c {}/game\nc:\nvclock\n{typed}comersnt.exe\n",
        out.display()
    )
}

pub fn sha256(path: &Path) -> String {
    fs::read(path).map(|bytes| sha256::hex(&bytes)).unwrap_or_else(|_| "unknown".into())
}

fn signal(sig: &str, pid: u32) {
    let _ = Command::new("/bin/kill").arg(sig).arg("--").arg(pid.to_string()).status();
}

fn alive(pid: u32) -> bool {
    Command::new("/bin/kill").args(["-0", "--"]).arg(pid.to_string()).status().is_ok_and(|s| s.success())
}

#[cfg(not(target_os = "linux"))]
fn pty_args(cmd: &mut Command, program: &str, args: &[&Path]) {
    cmd.args(["-q", "/dev/null", program]).args(args);
}

#[cfg(target_os = "linux")]
fn pty_args(cmd: &mut Command, program: &str, args: &[&Path]) {
    let words: Vec<String> = std::iter::once(program.into()).chain(args.iter().map(|a| a.to_string_lossy().into_owned())).collect();
    let line = format!("exec {}", words.iter().map(|w| sh_word(w)).collect::<Vec<_>>().join(" "));
    cmd.env("SHELL", "/bin/sh").args(["-q", "-c", &line, "/dev/null"]);
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn sh_word(w: &str) -> String {
    if !w.is_empty() && w.bytes().all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b)) {
        w.into()
    } else {
        format!("'{}'", w.replace('\'', "'\\''"))
    }
}

fn kill_pids(all: &[u32]) {
    let pids: Vec<u32> = all.iter().copied().filter(|&p| alive(p)).collect();
    for &p in &pids {
        signal("-TERM", p);
    }
    let end = Instant::now() + Duration::from_secs(2);
    while pids.iter().any(|&p| alive(p)) && Instant::now() < end {
        sleep(ms(100));
    }
    kill_at_once(&pids);
}

fn kill_at_once(pids: &[u32]) {
    for &p in pids {
        if alive(p) {
            signal("-KILL", p);
        }
    }
    let end = Instant::now() + Duration::from_secs(5);
    while pids.iter().any(|&p| alive(p)) && Instant::now() < end {
        sleep(ms(50));
    }
}

fn pgrep(args: &[&std::ffi::OsStr]) -> Result<Vec<u32>, String> {
    let o = Command::new("/usr/bin/pgrep").args(args).output().map_err(|e| format!("pgrep: {e}"))?;
    match o.status.code() {
        Some(0 | 1) => Ok(String::from_utf8_lossy(&o.stdout).split_whitespace().filter_map(|w| w.parse().ok()).collect()),
        _ => Err(format!("pgrep: {}", o.status)),
    }
}

fn children_of(pid: u32) -> Result<Vec<u32>, String> {
    pgrep(&["-P".as_ref(), pid.to_string().as_ref()])
}

const HANG_GUARD: Duration = Duration::from_secs(60);

const PEER_LOOK_GUARD: Duration = Duration::from_secs(10);

struct Running {
    child: Child,
    emulator: Vec<u32>,
    pids_file: Option<PathBuf>,
}

impl Running {
    fn start(program: &str, args: &[&Path], cwd: &Path, log: File) -> Result<Running, String> {
        let mut cmd = Command::new("/usr/bin/script");
        pty_args(&mut cmd, program, args);
        cmd.current_dir(cwd).stdin(Stdio::piped()).stdout(log.try_clone().map_err(|e| e.to_string())?).stderr(log);
        let child = cmd.spawn().map_err(|e| format!("script: {e}"))?;
        let mut r = Running { child, emulator: vec![], pids_file: None };
        let end = Instant::now() + HANG_GUARD;
        loop {
            r.emulator = children_of(r.child.id()).unwrap_or_default();
            if !r.emulator.is_empty() {
                return Ok(r);
            }
            if r.child.try_wait().map_err(|e| e.to_string())?.is_some() {
                return Err("script started no program".into());
            }
            if Instant::now() >= end {
                return Err(format!("script started no program within {} s", HANG_GUARD.as_secs()));
            }
            sleep(ms(100));
        }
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

fn spawn_watcher(conf: &Path) -> Result<std::process::ChildStdin, String> {
    let mut w = Command::new(std::env::current_exe().map_err(|e| e.to_string())?);
    w.arg("watch").arg(conf).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0);
    w.spawn().map_err(|e| format!("watcher: {e}"))?.stdin.take().ok_or_else(|| "watcher: no stdin".into())
}

fn with_conf(conf: &Path) -> Result<Vec<u32>, String> {
    let me = std::process::id();
    let mut ours = vec![];
    for p in pgrep(&["-f".as_ref(), conf_pattern(conf).as_ref()])? {
        if p != me && command_has_arg(p, conf)? {
            ours.push(p);
        }
    }
    Ok(ours)
}

fn conf_pattern(conf: &Path) -> String {
    conf.display().to_string().replacen('/', "[/]", 1)
}

pub fn watch(conf: &Path, stdin: impl std::io::Read) {
    watch_with(stdin, || with_conf(conf), HANG_GUARD);
}

fn watch_with(mut stdin: impl std::io::Read, mut look: impl FnMut() -> Result<Vec<u32>, String>, give_up: Duration) {
    let _ = std::io::copy(&mut stdin, &mut std::io::sink());
    let Ok(mut seen) = look_until_ok(&mut look, give_up) else { return };
    kill_pids(&seen);
    while let Ok(found) = look_until_ok(&mut look, give_up) {
        let new: Vec<u32> = found.into_iter().filter(|p| !seen.contains(p)).collect();
        if new.is_empty() {
            break;
        }
        kill_at_once(&new);
        seen.extend(new);
    }
}

fn look_until_ok<T>(look: &mut impl FnMut() -> Result<T, String>, give_up: Duration) -> Result<T, String> {
    let end = Instant::now() + give_up;
    loop {
        match look() {
            Ok(answer) => return Ok(answer),
            Err(_) if Instant::now() < end => sleep(ms(100)),
            Err(e) => return Err(e),
        }
    }
}

struct Mcp {
    r: BufReader<TcpStream>,
    w: TcpStream,
    id: u32,
    silence: u64,
    deadline: Instant,
}

impl Mcp {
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

    fn exec(&mut self, cmd: &str) -> Result<Vec<String>, String> {
        self.id += 1;
        let id = self.id;
        writeln!(self.w, "REQ {id} EXEC {cmd}").map_err(|e| e.to_string())?;
        let (mut body, mut failed) = (vec![], false);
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

    fn ds(&mut self) -> Result<String, String> {
        let r = self.exec("EV DS")?;
        let v = r.last().map(|l| l.trim().to_lowercase()).filter(|v| !v.is_empty() && v.len() <= 4 && v.bytes().all(|b| b.is_ascii_hexdigit()));
        v.ok_or_else(|| format!("EV DS: no segment in {r:?}"))
    }

    fn cs_ip(&mut self) -> Result<Option<(String, String)>, String> {
        let b = self.exec("EV CS IP")?;
        Ok(b.last().and_then(|l| {
            let mut w = l.split_whitespace();
            let (cs, ip) = (w.next()?, w.next()?);
            (w.next().is_none() && cs.bytes().chain(ip.bytes()).all(|c| c.is_ascii_hexdigit())).then(|| (cs.to_lowercase(), ip.to_lowercase()))
        }))
    }
}

fn parse_lsof(out: &str, peer: u16, listener: u16) -> Result<u32, String> {
    match pids_on_pair(out, peer, listener).as_slice() {
        [p] if *p > 1 => Ok(*p),
        other => Err(format!("cannot tell which process owns the client on port {peer}: lsof named {} (none, several, or an unusable pid)", if other.is_empty() { "none".to_string() } else { format!("{other:?}") })),
    }
}

fn pids_on_pair(out: &str, peer: u16, listener: u16) -> Vec<u32> {
    let want = format!("127.0.0.1:{peer}->127.0.0.1:{listener}");
    let (mut pid, mut found) = (0u32, vec![]);
    for l in out.lines() {
        if let Some(n) = l.strip_prefix('p') {
            pid = n.parse().unwrap_or(0);
        } else if l.strip_prefix('n') == Some(want.as_str()) && !found.contains(&pid) {
            found.push(pid);
        }
    }
    found
}

fn peer_pid(lsof: &str, s: &TcpStream, listener_port: u16, mut pids: impl FnMut() -> Result<Vec<u32>, String>, give_up: Duration) -> Result<u32, String> {
    let port = s.peer_addr().map_err(|e| e.to_string())?.port();
    let mut look = || {
        let pids = pids()?;
        let list = pids.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
        peer_look(lsof, port, listener_port, &list, &pids)
    };
    look_until_ok(&mut look, give_up)?
}

fn peer_look(lsof: &str, port: u16, listener: u16, list: &str, pids: &[u32]) -> Result<Result<u32, String>, String> {
    let run = |args: &[&str]| Command::new(lsof).args(args).output().map_err(|e| format!("lsof: {e}"));
    let ours = run(&["-n", "-P", "-w", "-a", "-p", list, &format!("-iTCP:{port}"), "-F", "pn"])?;
    let ours_out = String::from_utf8_lossy(&ours.stdout);
    if !pids_on_pair(&ours_out, port, listener).is_empty() {
        return Ok(parse_lsof(&ours_out, port, listener));
    }
    let all = run(&["-nP", "-w", "-F", "pn", &format!("-iTCP@127.0.0.1:{port}")])?;
    let all_out = String::from_utf8_lossy(&all.stdout);
    match pids_on_pair(&all_out, port, listener).as_slice() {
        [] => Err(format!("cannot tell which process owns the client on port {port}: lsof named none ({}; the full listing: {})", outcome(&ours), outcome(&all))),
        [p] if pids.contains(p) => Err(format!("cannot tell which process owns the client on port {port}: the full listing named pid {p}, which the filtered look missed ({})", outcome(&ours))),
        _ => Ok(parse_lsof(&all_out, port, listener).and_then(|p| Err(format!("refused MCP client pid {p}: not the emulator or its child; the run can no longer be trusted")))),
    }
}

fn outcome(o: &std::process::Output) -> String {
    format!("{}, stderr {:?}", o.status, String::from_utf8_lossy(&o.stderr).trim())
}

fn parent_of(pid: u32) -> Option<u32> {
    let o = Command::new("/bin/ps").args(["-o", "ppid=", "-p", &pid.to_string()]).output().ok()?;
    String::from_utf8_lossy(&o.stdout).trim().parse().ok()
}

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

fn with_descendants(roots: &[u32], children: impl Fn(u32) -> Result<Vec<u32>, String>) -> Result<Vec<u32>, String> {
    let mut all = roots.to_vec();
    let mut i = 0;
    while i < all.len() {
        all.extend(children(all[i])?);
        i += 1;
    }
    Ok(all)
}

fn accept(l: &TcpListener, child: &mut Child, emulator: &[u32]) -> Result<(TcpStream, f64), String> {
    l.set_nonblocking(true).map_err(|e| e.to_string())?;
    let end = Instant::now() + Duration::from_secs(60);
    while Instant::now() < end {
        if let Ok((s, _)) = l.accept() {
            s.set_nonblocking(false).map_err(|e| e.to_string())?;
            let check = Instant::now();
            let pid = peer_pid(LSOF, &s, l.local_addr().map_err(|e| e.to_string())?.port(), || with_descendants(emulator, children_of), PEER_LOOK_GUARD)?;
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
    let out = check_outdir(outdir, &protected_dirs())?;
    let original = executable_dir();
    let exe = game_executable(&original)?;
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

    mkdir(&out)?;
    let game = out.join("game");
    for d in [&game, &out.join("work"), &out.join("record"), &out.join("record/dumps"), &out.join("record/screens")] {
        mkdir(d)?;
    }
    assemble_game(&exe, &data_dir(), &game)?;
    let words: Vec<u16> = if s.feed { s.keys.iter().filter_map(|k| script::key_word(k)).collect() } else { vec![] };
    write_new(&game.join("VCLOCK.COM"), &vclock::build(&words))?;

    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    write_new(&out.join("dosbox.conf"), conf(&out, port, &s).as_bytes())?;
    let version = version_text();

    let pty_log = create_new(&out.join("pty.log"))?;
    let _watcher_pipe = spawn_watcher(&out.join("dosbox.conf"))?;
    let mut run = Running::start(&dosbox(), &[Path::new("-conf"), &out.join("dosbox.conf")], &out.join("work"), pty_log)?;
    let pids = run.pids();
    let pids_file = out.join("pids");
    write_new(&pids_file, format!("{}\n", pids.iter().map(u32::to_string).collect::<Vec<_>>().join(" ")).as_bytes())?;
    run.pids_file = Some(pids_file);

    let (stream, check) = accept(&listener, &mut run.child, &run.emulator)?;
    drop(listener);
    let silence = silence();
    stream.set_read_timeout(Some(Duration::from_secs(silence))).map_err(|e| e.to_string())?;
    let t0 = Instant::now();
    let mut deadline = if s.feed { t0 + Duration::from_secs_f64(slack(300.0)) } else { t0 + Duration::from_secs_f64(s.dump_start + s.dump_every * s.dump_count as f64 + slack(60.0)) };
    let mut mcp = Mcp { r: BufReader::new(stream.try_clone().map_err(|e| e.to_string())?), w: stream, id: 0, silence, deadline };
    let mut notes = vec![format!("peer check {check:.2} s")];
    if s.seed.is_some() {
        mcp.exec("BPINT 21 2C")?;
        mcp.exec("RUN")?;
        notes.push(format!("BPINT 21 2C sent {:.2} s after the peer check", t0.elapsed().as_secs_f64()));
    }
    let started = stamp();
    sleep(ms(500));

    if let Some(seed) = s.seed {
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
        mcp.exec("BPDEL *")?;
        mcp.exec(&format!("BP {seg}:{RANDOMIZE_RET}"))?;
        if s.feed {
            mcp.exec("BPINT 16 00")?;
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
    let _ = c.kill();
    let _ = c.wait();
    reader.join().unwrap_or_default()
}

fn n_done(out: &Path) -> u32 {
    fs::read_dir(out.join("record/dumps")).map(|d| d.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "bin")).count() as u32).unwrap_or(0)
}

fn key_stop(mcp: &mut Mcp, s: &Script, ds: Option<&str>, vseg: &mut Option<String>, n: u32, out: &Path) -> Result<(), String> {
    let work = out.join("work");
    if vseg.is_none() {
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

fn dump_if_due(mcp: &mut Mcp, s: &Script, ds: Option<&str>, t0: Instant, next: &mut u32, n: &mut u32, out: &Path) -> Result<(), String> {
    if t0.elapsed().as_secs_f64() < s.dump_start + s.dump_every * *next as f64 {
        return Ok(());
    }
    take_dump(mcp, s, ds, *n, out)?;
    *next += 1;
    *n += 1;
    Ok(())
}

fn take_dump(mcp: &mut Mcp, s: &Script, ds: Option<&str>, n: u32, out: &Path) -> Result<(), String> {
    let name = format!("d{n:02}.bin");
    mcp.exec(&format!("MEMDUMPBIN B800:0000 4000 {name}"))?;
    let raw = fs::read(out.join("work").join(name.to_uppercase())).map_err(|e| e.to_string())?;
    let sc = screen::decode(&raw).map_err(|e| format!("dump has {} bytes", e.0))?;
    let stem = format!("{n:02}");
    write_new(&out.join(format!("record/dumps/{stem}.bin")), &raw[..screen::SCREEN_BYTES])?;
    write_new(&out.join(format!("record/screens/{stem}.txt")), sc.text_block().as_bytes())?;
    write_new(&out.join(format!("record/screens/{stem}.attrs")), sc.attr_block().as_bytes())?;
    for m in &s.memdumps {
        let seg = m.seg.map(|v| format!("{v:04X}")).or_else(|| ds.map(str::to_string)).ok_or("memdump DS: DS was not read")?;
        let file = format!("{stem}{}.bin", m.name);
        mcp.exec(&format!("MEMDUMPBIN {seg}:{:04X} {:X} {file}", m.off, m.len))?;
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

fn stamp() -> String {
    format!("{} load {}", cmd_out("/bin/date", &["+%Y-%m-%d %H:%M:%S"]), load())
}

fn host_line(started: &str) -> String {
    let end = format!("{} load {}", cmd_out("/bin/date", &["+%H:%M:%S"]), load());
    format!("host: {}; start {started}; end {end} (load averages 1/5/15 min)", host())
}

#[cfg(not(target_os = "linux"))]
fn load() -> String {
    cmd_out("/usr/sbin/sysctl", &["-n", "vm.loadavg"])
}

#[cfg(not(target_os = "linux"))]
fn host() -> String {
    format!("{}, macOS {}", cmd_out("/usr/sbin/sysctl", &["-n", "hw.model"]), cmd_out("/usr/bin/sw_vers", &["-productVersion"]))
}

#[cfg(target_os = "linux")]
fn load() -> String {
    let avg = fs::read_to_string("/proc/loadavg").unwrap_or_default();
    let three = avg.split_whitespace().take(3).collect::<Vec<_>>().join(" ");
    if three.is_empty() { "unknown".into() } else { three }
}

#[cfg(target_os = "linux")]
fn host() -> String {
    let model = fs::read_to_string("/sys/devices/virtual/dmi/id/product_name").map(|m| m.trim().to_string()).unwrap_or_default();
    let os = fs::read_to_string("/etc/os-release").unwrap_or_default();
    let name = os.lines().find_map(|l| l.strip_prefix("PRETTY_NAME=")).map(|v| v.trim_matches('"').to_string()).unwrap_or_default();
    let or_unknown = |s: String| if s.is_empty() { "unknown".to_string() } else { s };
    format!("{}, {}", or_unknown(model), or_unknown(name))
}

pub fn cleanup(outdir: &str) -> Result<(), String> {
    let out = check_outdir(outdir, &protected_dirs())?;
    let file = out.join("pids");
    if !fs::symlink_metadata(&file).map_err(|e| format!("{}: {e}", file.display()))?.file_type().is_file() {
        return Err("pids is not a regular file".into());
    }
    let text = fs::read_to_string(&file).map_err(|e| e.to_string())?;
    let pids: Vec<u32> = text.split_whitespace().map(|w| w.parse().map_err(|_| "pids file holds a non-number")).collect::<Result<_, _>>()?;
    let conf = out.join("dosbox.conf");
    let mut ours = vec![];
    for p in pids.into_iter().filter(|&p| p > 1) {
        if command_has_arg(p, &conf)? {
            ours.push(p);
        }
    }
    kill_pids(&ours);
    println!("killed {ours:?}");
    fs::remove_file(&file).map_err(|e| e.to_string())
}

fn command_has_arg(pid: u32, arg: &Path) -> Result<bool, String> {
    let o = Command::new("/bin/ps").args(["-o", "command=", "-p", &pid.to_string()]).output().map_err(|e| format!("ps: {e}"))?;
    Ok(String::from_utf8_lossy(&o.stdout).split_whitespace().any(|w| Path::new(w) == arg))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_of_a_file_is_its_bytes_hash() {
        let d = std::env::temp_dir().join(format!("stand-sha-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir(&d).unwrap();
        fs::write(d.join("ABC.BIN"), b"abc").unwrap();
        assert_eq!(sha256(&d.join("ABC.BIN")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha256(&d.join("NOFILE.EXE")), "unknown");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn only_a_debug_build_reads_the_executable_folder_variable() {
        let set = || Some(std::ffi::OsString::from("/tmp/placeholder"));
        assert_eq!(executable_dir_in(true, set), PathBuf::from("/tmp/placeholder"));
        assert_eq!(executable_dir_in(true, || None), original_dir());
        assert_eq!(executable_dir_in(false, || -> Option<std::ffi::OsString> { panic!("a release build read the variable") }), original_dir());
    }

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
        let r = Running::start("/bin/sh", &[Path::new("-c"), Path::new("trap '' HUP TERM; exec /usr/bin/perl -e 'sleep 300' \"$0\""), &d.join("dosbox.conf")], &d, log).unwrap();
        (r, d)
    }

    #[test]
    fn peer_pid_of_a_loopback_client_is_this_process() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let c = TcpStream::connect(l.local_addr().unwrap()).unwrap();
        let (a, _) = l.accept().unwrap();
        let lport = l.local_addr().unwrap().port();
        assert_eq!(peer_pid(LSOF, &a, lport, || Ok(vec![std::process::id()]), PEER_LOOK_GUARD).unwrap(), std::process::id());
        let e = peer_pid(LSOF, &a, lport, || Ok(vec![1]), PEER_LOOK_GUARD).unwrap_err();
        assert!(e.contains(&format!("refused MCP client pid {}", std::process::id())), "{e}");
        let d = std::env::temp_dir().join(format!("stand-lsof-{}", std::process::id()));
        fs::create_dir(&d).unwrap();
        let (cport, lport) = (c.local_addr().unwrap().port(), lport);
        for (i, order) in [[5, 900], [900, 5]].iter().enumerate() {
            let fake = d.join(format!("lsof{i}"));
            let body: String = order.iter().map(|p| format!("p{p}\nn127.0.0.1:{cport}->127.0.0.1:{lport}\n")).collect();
            fs::write(&fake, format!("#!/bin/sh\ncat <<'EOF'\n{body}EOF\n")).unwrap();
            Command::new("/bin/chmod").arg("+x").arg(&fake).status().unwrap();
            let e = peer_pid(fake.to_str().unwrap(), &a, lport, || Ok(vec![5, 900]), PEER_LOOK_GUARD).unwrap_err();
            assert!(e.contains("cannot tell which process"), "{e}");
        }
        fs::remove_dir_all(&d).unwrap();
        drop(c);
    }

    fn fake_lsof(d: &Path, name: &str, pair: &str, body: &str) -> String {
        let fake = d.join(name);
        let script = format!(
            "#!/bin/sh\ncase \"$*\" in\n\
             \"-n -P -w -a -p \"*\" -iTCP:\"*\" -F pn\") kind=ours ;;\n\
             \"-nP -w -F pn -iTCP@127.0.0.1:\"*) kind=all ;;\n\
             *) echo \"fake lsof: unexpected args $*\" >&2; exit 99 ;;\n\
             esac\n\
             n=$(( $(cat \"$0.$kind\" 2>/dev/null || echo 0) + 1 )); echo $n > \"$0.$kind\"\n\
             pair='{pair}'\n{body}\n"
        );
        fs::write(&fake, script).unwrap();
        Command::new("/bin/chmod").arg("+x").arg(&fake).status().unwrap();
        fake.to_str().unwrap().to_string()
    }

    fn loopback() -> (u16, TcpStream, TcpStream, String) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let c = TcpStream::connect(l.local_addr().unwrap()).unwrap();
        let (a, _) = l.accept().unwrap();
        let lport = l.local_addr().unwrap().port();
        let pair = format!("n127.0.0.1:{}->127.0.0.1:{lport}", c.local_addr().unwrap().port());
        (lport, a, c, pair)
    }

    fn fake_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("stand-lsof-{tag}-{}", std::process::id()));
        fs::create_dir(&d).unwrap();
        d
    }

    #[test]
    fn peer_pid_looks_again_when_the_full_listing_names_none() {
        let (lport, a, _c, pair) = loopback();
        let d = fake_dir("none");
        let fake = fake_lsof(&d, "lsof", &pair, "[ $kind = ours ] && exit 1\n[ $n -lt 2 ] && exit 1\nprintf 'p7\\n%s\\n' \"$pair\"");
        let e = peer_pid(&fake, &a, lport, || Ok(vec![5]), Duration::from_secs(30)).unwrap_err();
        assert!(e.starts_with("refused MCP client pid 7"), "{e}");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn peer_pid_looks_again_after_a_failed_lsof() {
        let (lport, a, _c, pair) = loopback();
        let d = fake_dir("failed");
        let fake = fake_lsof(&d, "lsof", &pair, "if [ $kind = ours ] && [ $n -ge 3 ]; then printf 'p5\\n%s\\n' \"$pair\"; exit 0; fi\necho 'planted failure' >&2; exit 1");
        assert_eq!(peer_pid(&fake, &a, lport, || Ok(vec![5]), Duration::from_secs(30)), Ok(5));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn peer_pid_names_lsof_status_and_stderr_when_it_keeps_failing() {
        let (lport, a, _c, pair) = loopback();
        let d = fake_dir("fails");
        let fake = fake_lsof(&d, "lsof", &pair, "echo 'planted failure' >&2; exit 1");
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || tx.send(peer_pid(&fake, &a, lport, || Ok(vec![5]), ms(300))));
        let e = rx.recv_timeout(HANG_GUARD).expect("peer_pid never gave up").unwrap_err();
        assert!(e.contains("cannot tell which process") && e.contains("exit status: 1") && e.contains("planted failure"), "{e}");
        let o = Command::new(d.join("lsof")).arg("-x").output().unwrap();
        assert_eq!(o.status.code(), Some(99));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn peer_pid_looks_again_when_the_full_listing_names_one_of_its_own() {
        let (lport, a, _c, pair) = loopback();
        let d = fake_dir("own");
        let fake = fake_lsof(&d, "lsof", &pair, "[ $kind = ours ] && [ $n -lt 2 ] && exit 1\nprintf 'p5\\n%s\\n' \"$pair\"");
        assert_eq!(peer_pid(&fake, &a, lport, || Ok(vec![5]), Duration::from_secs(30)), Ok(5));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn peer_pid_looks_again_when_a_look_for_children_fails() {
        let (lport, a, _c, pair) = loopback();
        let d = fake_dir("children");
        let fake = fake_lsof(&d, "lsof", &pair, "case \"$kind $*\" in all*|*\" -p 5,7 \"*) printf 'p7\\n%s\\n' \"$pair\" ;; *) exit 1 ;; esac");
        let fails = std::cell::Cell::new(1);
        let children = |p| match p {
            5 if fails.replace(0) > 0 => Err("pgrep: fork failed".to_string()),
            5 => Ok(vec![7]),
            _ => Ok(vec![]),
        };
        let r = peer_pid(&fake, &a, lport, || with_descendants(&[5], children), Duration::from_secs(30));
        fs::remove_dir_all(&d).unwrap();
        assert_eq!(r, Ok(7));
        assert_eq!(fails.get(), 0, "the planted failure was never met (vacuous run)");
    }

    #[test]
    fn lsof_output_is_matched_on_the_full_pair_and_odd_lines_do_not_panic() {
        let line = |p: u32, a: u16, b: u16| format!("p{p}\nn127.0.0.1:{a}->127.0.0.1:{b}\n");
        assert_eq!(parse_lsof(&line(7, 5000, 6000), 5000, 6000), Ok(7));
        let mixed = format!("{}{}{}{}", line(1, 6000, 5000), line(8, 50001, 6000), line(9, 5000, 6001), line(7, 5000, 6000));
        assert_eq!(parse_lsof(&mixed, 5000, 6000), Ok(7));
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
        watch(&d.join("dosbox.conf"), std::io::empty());
        assert!(r.emulator.iter().all(|&p| !alive(p)), "emulator survived the watcher");
        drop(r);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn watch_looks_again_after_a_failed_look() {
        let _l = lock();
        let (r, d) = stand_in("failed-look");
        let conf = d.join("dosbox.conf");
        let mut fails = 3;
        let look = || if fails > 0 { fails -= 1; Err("pgrep: fork failed".to_string()) } else { with_conf(&conf) };
        watch_with(std::io::empty(), look, HANG_GUARD);
        let survived = r.emulator.iter().any(|&p| alive(p));
        drop(r);
        fs::remove_dir_all(d).unwrap();
        assert!(!survived, "the emulator survived a watcher whose first looks failed");
    }

    #[test]
    fn watch_ends_when_its_looks_keep_failing() {
        let mut looks = 0;
        watch_with(std::io::empty(), || { looks += 1; Err("pgrep: fork failed".to_string()) }, ms(300));
        assert!(looks > 1, "looked {looks} times");
    }

    #[test]
    fn watch_kills_a_process_started_after_its_first_look() {
        let _l = lock();
        let d = std::env::temp_dir().join(format!("stand-late-{}", std::process::id()));
        fs::create_dir(&d).unwrap();
        let (conf, late, ready) = (d.join("dosbox.conf"), d.join("late"), d.join("ready"));
        let parent = "sleep 300 & s=$!
            trap '(trap \"\" TERM; exec /usr/bin/perl -e \"sleep 300\" -- \"$0\") & echo $! > \"$1\"; kill $s; exit 0' TERM
            : > \"$2\"; wait";
        let mut sh = Command::new("/bin/sh").args(["-c", parent]).arg(&conf).arg(&late).arg(&ready).spawn().unwrap();
        while !ready.exists() {
            sleep(ms(5));
        }
        std::thread::spawn(move || sh.wait());
        watch(&conf, std::io::empty());
        let pid: u32 = fs::read_to_string(&late).expect("the parent started no late child (vacuous run)").trim().parse().unwrap();
        let end = Instant::now() + Duration::from_secs(5);
        while alive(pid) && Instant::now() < end {
            sleep(ms(50));
        }
        let survived = alive(pid);
        signal("-KILL", pid);
        fs::remove_dir_all(d).unwrap();
        assert!(!survived, "late child {pid} survived the watcher");
    }

    #[test]
    fn kill_pids_returns_only_when_its_processes_are_gone() {
        let d = std::env::temp_dir().join(format!("stand-reap-{}", std::process::id()));
        fs::create_dir(&d).unwrap();
        let f = d.join("pid");
        let parent = "my $p = fork; if (!$p) { $SIG{TERM} = 'IGNORE'; sleep 300; exit }
            $SIG{CHLD} = sub { select(undef, undef, undef, 1); waitpid($p, 0) };
            open my $o, '>', \"$ARGV[0].tmp\"; print $o $p; close $o; rename \"$ARGV[0].tmp\", $ARGV[0]; sleep 300 while 1";
        let mut perl = Command::new("/usr/bin/perl").args(["-e", parent]).arg(&f).spawn().unwrap();
        while !f.exists() {
            sleep(ms(5));
        }
        let pid: u32 = fs::read_to_string(&f).unwrap().parse().unwrap();
        kill_pids(&[pid]);
        let survived = alive(pid);
        let _ = perl.kill();
        let _ = perl.wait();
        fs::remove_dir_all(d).unwrap();
        assert!(!survived, "kill_pids returned while {pid} still existed");
    }

    #[test]
    fn a_watcher_spares_the_look_of_with_conf() {
        let _l = lock();
        let d = std::env::temp_dir().join(format!("stand-look-{}", std::process::id()));
        fs::create_dir(&d).unwrap();
        let conf = d.join("dosbox.conf");
        let sleeper = |args: &[&std::ffi::OsStr]| Command::new("/usr/bin/perl").args(["-e", "sleep 300", "--"]).args(args).spawn().unwrap();
        let mut look = sleeper(&["-f".as_ref(), conf_pattern(&conf).as_ref()]);
        let mut decoy = sleeper(&[conf.as_os_str()]);
        let decoy_pid = decoy.id();
        std::thread::spawn(move || decoy.wait());
        watch(&conf, std::io::empty());
        let (spared, killed) = (look.try_wait().unwrap().is_none(), !alive(decoy_pid));
        let _ = look.kill();
        let _ = look.wait();
        if !killed {
            signal("-KILL", decoy_pid);
        }
        fs::remove_dir_all(d).unwrap();
        assert!(killed, "the decoy survived the watcher (vacuous run)");
        assert!(spared, "the watcher killed a process with with_conf's look arguments");
    }

    #[test]
    fn watch_ends_on_a_chain_of_successors() {
        let _l = lock();
        let d = std::env::temp_dir().join(format!("stand-chain-{}", std::process::id()));
        fs::create_dir(&d).unwrap();
        let (conf, chain, ready) = (d.join("dosbox.conf"), d.join("chain.sh"), d.join("ready"));
        fs::write(&chain, "trap '/bin/sh \"$0\" \"$1\" \"$2\" & exit 0' TERM\n: > \"$2\"\nwhile :; do sleep 1; done\n").unwrap();
        let mut sh = Command::new("/bin/sh").arg(&chain).arg(&conf).arg(&ready).spawn().unwrap();
        while !ready.exists() {
            sleep(ms(5));
        }
        std::thread::spawn(move || sh.wait());
        let (tx, rx) = std::sync::mpsc::channel();
        let c = conf.clone();
        std::thread::spawn(move || {
            watch(&c, std::io::empty());
            let _ = tx.send(());
        });
        let ended = rx.recv_timeout(Duration::from_secs(30)).is_ok();
        let left = with_conf(&conf).unwrap();
        for &p in &left {
            signal("-KILL", p);
        }
        fs::remove_dir_all(d).unwrap();
        assert!(ended, "the watcher was still looking after 30 s");
        assert!(left.is_empty(), "left {left:?}");
    }

    #[test]
    fn the_host_line_names_the_host_and_the_load() {
        let line = host_line(&stamp());
        assert!(!line.contains("unknown"), "{line}");
        assert!(cfg!(target_os = "linux") || line.contains(", macOS "), "{line}");
        assert_eq!(line.matches(" load ").count(), 2, "{line}");
    }

    #[test]
    fn sh_word_keeps_every_word_whole() {
        assert_eq!(sh_word("/tmp/run-1/dosbox.conf"), "/tmp/run-1/dosbox.conf");
        let words = ["a b", "it's", "$HOME", "", "x\\y", "-c"];
        let line = format!("printf '%s\\n' {}", words.iter().map(|w| sh_word(w)).collect::<Vec<_>>().join(" "));
        let o = Command::new("/bin/sh").args(["-c", &line]).output().unwrap();
        assert_eq!(String::from_utf8(o.stdout).unwrap(), words.iter().map(|w| format!("{w}\n")).collect::<String>());
    }

    #[test]
    fn outdir_rejects_conf_injection_and_parent_dirs() {
        let o = &[PathBuf::from("/usr")];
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
        let t = |p: PathBuf| check_outdir(p.to_str().unwrap(), std::slice::from_ref(&orig));
        for bad in [orig.join("x1"), orig.clone(), orig.join("sub/x"), d.join("link/x1"), d.join("link2/x"), d.join("link")] {
            assert!(t(bad.clone()).is_err(), "{bad:?}");
        }
        for ok in [other.join("run"), d.join("run"), d.join("original2")] {
            assert!(t(ok.clone()).is_ok(), "{ok:?}");
        }
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn game_folder_is_the_executable_and_the_data() {
        let d = std::env::temp_dir().join(format!("stand-game-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let (orig, data, game) = (d.join("original"), d.join("data"), d.join("game"));
        for p in [&d, &orig, &data, &game] {
            fs::create_dir(p).unwrap();
        }
        fs::write(orig.join("COMERSNT.EXE"), b"MZ exe").unwrap();
        fs::write(orig.join("STRAY.TXT"), b"not copied").unwrap();
        let files: Vec<String> = std::iter::once("COMCASE.CMR".to_string()).chain((0..10).map(|n| format!("COMERS{n:02}.REC"))).collect();
        for (i, f) in files.iter().enumerate() {
            fs::write(data.join(f), [i as u8; 3]).unwrap();
        }
        assemble_game(&game_executable(&orig).unwrap(), &data, &game).unwrap();
        let mut names: Vec<String> = fs::read_dir(&game).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        let mut want = files.clone();
        want.push("COMERSNT.EXE".into());
        want.sort();
        assert_eq!(names, want);
        assert_eq!(fs::read(game.join("COMERSNT.EXE")).unwrap(), b"MZ exe");
        for (i, f) in files.iter().enumerate() {
            assert_eq!(fs::read(game.join(f)).unwrap(), [i as u8; 3], "{f}");
        }
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn no_executable_is_refused() {
        let d = std::env::temp_dir().join(format!("stand-noexe-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("original")).unwrap();
        assert_eq!(game_executable(&d.join("original")), Err(NO_EXECUTABLE.to_string()), "missing");
        assert_eq!(game_executable(&d.join("no-such-folder")), Err(NO_EXECUTABLE.to_string()), "no folder");
        fs::write(d.join("real.exe"), b"MZ").unwrap();
        std::os::unix::fs::symlink(d.join("real.exe"), d.join("original/COMERSNT.EXE")).unwrap();
        assert_eq!(game_executable(&d.join("original")), Err(NO_EXECUTABLE.to_string()), "a symlink");
        assert!(NO_EXECUTABLE.starts_with("original/COMERSNT.EXE not found") && NO_EXECUTABLE.contains("data/rada-1991/"));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn outdir_refuses_the_data_folder_and_skips_a_missing_one() {
        let d = std::env::temp_dir().join(format!("stand-data-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        for p in ["original", "data"] {
            fs::create_dir_all(d.join(p)).unwrap();
        }
        let protected = [d.join("original"), d.join("data")];
        let t = |p: &str| check_outdir(d.join(p).to_str().unwrap(), &protected);
        assert!(t("data/run").unwrap_err().ends_with("data or inside it"), "{:?}", t("data/run"));
        fs::remove_dir(d.join("original")).unwrap();
        assert!(t("run").is_ok(), "original/ is missing: skipped");
        assert!(t("data/run").unwrap_err().ends_with("data or inside it"), "still refused without original/");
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
        assert!(copy_regular_files(&src, &dst).is_ok());
        std::os::unix::fs::symlink("/etc/passwd", src.join("LINK")).unwrap();
        let dst2 = d.join("dst2");
        fs::create_dir(&dst2).unwrap();
        assert!(copy_regular_files(&src, &dst2).unwrap_err().contains("LINK"));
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

pub fn report(error: &str) -> String {
    format!("stand: {}", printable::printable_lines(error))
}
