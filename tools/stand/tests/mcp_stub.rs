#![cfg(unix)]
mod common;
use common::{lock, placeholder_original, Scratch};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

const STUB: &str = r#"#!/usr/bin/perl
use IO::Socket::INET;
exit 0 if $ARGV[0] eq '--version';
open(F, $ARGV[1]) or die; my $port; while (<F>) { $port = $1 if /^mcp_server=(\d+)/ }
sleep($ENV{STUB_DELAY} || 0);
if ($ENV{STUB_FORK}) { if (fork) { sleep 300; exit } }
my $s = IO::Socket::INET->new(PeerAddr => "127.0.0.1:$port") or die;
$s->autoflush(1);
my ($spun, $next, $stopped, $bad, $bpint, $bpint16, %bp) = (0, 0, 0, undef, 0, 0);
my @spin = split /,/, ($ENV{STUB_SPIN} // 3), -1;
$bad = "bad STUB_SPIN $ENV{STUB_SPIN}" if !@spin || grep { !/^\d{1,4}$/ } @spin;
my (@stops, $lastk);
for my $e (grep { length } split /,/, ($ENV{STUB_STOPS} || '')) {
  # CS:IP:DS hex, then an optional 8-digit SEED, then an optional :kFED (decimal); anything else makes every reply ERR
  # (a fake refuses what the stand never sends: no hex("zz") = 0, no empty DS)
  unless ($e =~ /^([0-9a-f]{1,4}):([0-9a-f]{1,4}):([0-9a-f]{1,4})(?::([0-9a-f]{8}))?(?::k(\d{1,5}))?$/i) { $bad = "bad STUB_STOPS entry $e"; last }
  # FED is VCLOCK's 16-bit word, read only at a ReadKey stop (IP 31a): no wrap above 65535, no FED on another stop
  if (defined $5 && ($5 > 65535 || sprintf('%x', hex $2) ne '31a')) { $bad = "bad STUB_STOPS entry $e"; last }
  # VCLOCK's count only rises: each key stop's FED is above the previous key stop's
  if (defined $5 && defined $lastk && $5 <= $lastk) { $bad = "bad STUB_STOPS entry $e"; last }
  $lastk = $5 if defined $5;
  push @stops, [(map { sprintf('%x', hex) } $1, $2, $3), $4, $5];
}
# every scripted stop must be reached: the count of the others goes to STUB_REQS when the stand is gone
my $reported;
sub report_unused {
  return if $reported++ || !$ENV{STUB_REQS} || !defined $ENV{STUB_STOPS};
  open(R, ">>$ENV{STUB_REQS}"); print R "unused stops: ", @stops - $next - ($stopped ? 1 : 0), "\n"; close R;
}
$SIG{TERM} = sub { report_unused(); exit 0 };
my $mem = "\0" x 4;
while (my $l = <$s>) {
  next unless $l =~ /^REQ (\d+) EXEC (.*)/;
  my ($id, $cmd) = ($1, $2);
  if ($ENV{STUB_REQS}) { open(R, ">>$ENV{STUB_REQS}"); print R $l; close R }
  next if $ENV{STUB_MODE} eq 'silent';
  if ($ENV{STUB_MODE} eq 'drip') { print $s "BEGIN $id OK\n"; while (1) { print $s "x"; sleep 1 } }
  if ($ENV{STUB_MODE} eq 'chatter') { print $s "BEGIN $id OK\n"; while (1) { print $s "x\n"; sleep 1 } }
  my ($err, @body) = answer($cmd);
  if ($err) { print $s "BEGIN $id ERR\n$err\nEND $id\n" } else { print $s "BEGIN $id OK\n", (map { "$_\n" } @body), "END $id\n" }
}
report_unused();
sleep 300;
sub answer {
  my ($cmd) = @_;
  return ($bad) if $bad;
  my $h = qr/[0-9A-Fa-f]{1,4}/;
  if ($cmd =~ /^MEMDUMPBIN B800:0000 4000 (\S+)$/) { open(D, ">" . uc($1)); print D "X\x07" x 8192; close D; return }
  if ($cmd =~ /^MEMDUMPBIN /) {
    # a memory dump: SEG:OFF hex (SEG may be DS), LEN hex and above zero, a name; LEN bytes come back
    return ('bad MEMDUMPBIN') unless $cmd =~ /^MEMDUMPBIN ($h|DS):($h) ([0-9A-Fa-f]+) (\S+)$/ && hex($3) > 0;
    my ($len, $name, $seg, $off) = (hex($3), $4, $1, hex($2));
    my $data = ("$seg:$off" eq 'DS:' . 0x1D08 && $len == 4) ? $mem : "Y" x ($ENV{STUB_MEMLEN} || $len);
    $data = pack('v2', 0x134, 0x2000) if $seg ne 'DS' && hex($seg) == 0 && $off == 0x58 && $len == 4;
    if ($seg ne 'DS' && hex($seg) == 0x2000 && $off == 0x10F && $len == 2) {
      return ('fed read with no key stop') unless $stopped && defined $stops[$next][4];
      $data = pack('v', $stops[$next][4]);
    }
    open(D, ">" . uc($name)); print D $data; close D; return;
  }
  if ($cmd =~ /^SM /) {
    return ('bad SM') unless $cmd =~ /^SM ($h|DS):($h)((?: [0-9A-Fa-f]{1,2})+)$/;
    $mem = pack('C*', map { hex } split ' ', $3) if "$1:" . hex($2) eq 'DS:' . 0x1D08;
    return;
  }
  if ($cmd =~ /^BP /) { return ('bad BP') unless $cmd =~ /^BP ($h):($h)$/; $bp{sprintf('%x:%x', hex $1, hex $2)} = 1; return }
  if ($cmd eq 'BPINT 21 2C') { $bpint = 1; return }
  if ($cmd eq 'BPINT 16 00') { $bpint16 = 1; return }
  if ($cmd eq 'BPDEL *') { ($bpint, $bpint16, %bp) = (0, 0); return }
  if ($cmd eq 'RUN') { if ($stopped) { ($stopped, $spun) = (0, 0); $next++ } return }
  if ($cmd eq 'EV DS') { return (undef, $stopped ? $stops[$next][2] : '1eaf') }
  if ($cmd eq 'EV CS IP') {
    if (!$stopped && $spun++ >= ($spin[$next] // $spin[-1]) && $next < @stops) {
      my ($cs, $ip) = @{$stops[$next]};
      return ($bad = "stop $cs:$ip is at no breakpoint the stand set") unless $ip eq 'ed8' ? $bpint : ($ip eq '31a' || $ip eq '15a') ? $bpint16 : $bp{"$cs:$ip"};
      $stopped = 1;
      $mem = pack('H8', $stops[$next][3]) if defined $stops[$next][3];
    }
    return (undef, $stopped ? "$stops[$next][0] $stops[$next][1]" : '1c86 2c3');
  }
  return ('unknown command');
}
"#;
const SCRIPT: &str = "seed none\nclock vclock\nwait 5\npace 10\nkeys enter\ndump start 0 every 1 count 1\n";

struct Env { dir: PathBuf, stub: PathBuf, run_in: PathBuf, original: PathBuf, _g: Scratch }

fn setup(tag: &str) -> Env {
    let dir = std::env::temp_dir().join(format!("stand-mcp-{tag}-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let (stub, run_in) = (dir.join("stub.pl"), dir.join("run.in"));
    fs::write(&stub, STUB).unwrap();
    fs::write(&run_in, SCRIPT).unwrap();
    Command::new("/bin/chmod").arg("+x").arg(&stub).status().unwrap();
    let original = placeholder_original(&dir);
    Env { _g: Scratch(dir.clone()), dir, stub, run_in, original }
}

fn stand(e: &Env, script: &Path, vars: &[(&str, &str)]) -> std::process::Child {
    let mut c = Command::new(env!("CARGO_BIN_EXE_stand"));
    c.env("STAND_DOSBOX", &e.stub).env("STAND_ORIGINAL", &e.original).args(["run"]).arg(script).arg(e.dir.join("out")).stdout(Stdio::piped()).stderr(Stdio::piped());
    for (k, v) in vars {
        c.env(k, v);
    }
    c.spawn().unwrap()
}

fn text(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

fn pgrep(args: &[&std::ffi::OsStr]) -> Vec<String> {
    let o = Command::new("/usr/bin/pgrep").args(args).output().unwrap();
    assert!(matches!(o.status.code(), Some(0 | 1)), "pgrep {args:?}: {}", o.status);
    String::from_utf8_lossy(&o.stdout).split_whitespace().map(String::from).collect()
}

fn command_lines(pids: &[String]) -> String {
    let o = Command::new("/bin/ps").args(["-o", "pid=,command=", "-p", &pids.join(",")]).output().unwrap();
    String::from_utf8_lossy(&o.stdout).into_owned()
}

const HANG_GUARD: Duration = Duration::from_secs(60);

fn path_pattern(p: &Path) -> String {
    p.display().to_string().replacen('/', "[/]", 1)
}

fn nothing_left(e: &Env) {
    let conf = e.dir.join("out/dosbox.conf");
    let watcher = format!("watch {}", path_pattern(&conf));
    let t = Instant::now();
    loop {
        let w = pgrep(&["-f".as_ref(), watcher.as_ref()]);
        if w.is_empty() {
            break;
        }
        assert!(t.elapsed() < HANG_GUARD, "the watcher never ended:\n{}", command_lines(&w));
        sleep(Duration::from_millis(50));
    }
    let left = pgrep(&["-f".as_ref(), path_pattern(&conf).as_ref()]);
    if left.is_empty() {
        return;
    }
    let lines = command_lines(&left);
    for p in &left {
        let _ = Command::new("/bin/kill").args(["-KILL", p]).status();
    }
    panic!("processes left:\n{lines}");
}

#[test]
fn a_child_of_the_emulator_is_accepted_and_so_is_its_own_child() {
    let _l = lock();
    for (tag, fork) in [("own", "0"), ("child", "1")] {
        let e = setup(tag);
        let vars: &[(&str, &str)] = if fork == "1" { &[("STUB_FORK", "1")] } else { &[] };
        let o = stand(&e, &e.run_in, vars).wait_with_output().unwrap();
        assert!(o.status.success(), "{tag}: {}", text(&o));
        assert!(text(&o).contains("no `final`"), "{tag}: {}", text(&o));
        nothing_left(&e);
    }
}

#[test]
fn a_foreign_client_that_connects_first_is_refused() {
    let _l = lock();
    let e = setup("foreign");
    let child = stand(&e, &e.run_in, &[("STUB_DELAY", "4")]);
    let out = e.dir.join("out");
    let end = Instant::now() + Duration::from_secs(20);
    let conf = loop {
        if let Ok(t) = fs::read_to_string(out.join("dosbox.conf")) {
            break t;
        }
        assert!(Instant::now() < end, "no conf");
        sleep(Duration::from_millis(20));
    };
    let port: u16 = conf.lines().find_map(|l| l.strip_prefix("mcp_server=")).unwrap().parse().unwrap();
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let mut r = BufReader::new(s.try_clone().unwrap());
    let _ = s.set_read_timeout(Some(Duration::from_secs(15)));
    let mut line = String::new();
    while r.read_line(&mut line).is_ok_and(|n| n > 0) {
        if let Some(id) = line.strip_prefix("REQ ").and_then(|l| l.split(' ').next()) {
            let _ = fs::write(out.join("work/D00.BIN"), "Z\x07".repeat(8192));
            if write!(s, "BEGIN {id} OK\nEND {id}\n").is_err() {
                break;
            }
        }
        line.clear();
    }
    let o = child.wait_with_output().unwrap();
    let t = text(&o);
    assert!(!o.status.success() && t.contains("refused MCP client pid") && t.contains(&std::process::id().to_string()), "{t}");
    assert!(!t.contains("final screen matches") && !out.join("record/screens/00.txt").exists(), "forged dump recorded: {t}");
    nothing_left(&e);
}

#[test]
fn a_silent_emulator_fails_the_run_and_nothing_is_resent() {
    let _l = lock();
    let e = setup("silent");
    let reqs = e.dir.join("reqs");
    let start = Instant::now();
    let o = stand(&e, &e.run_in, &[("STUB_MODE", "silent"), ("STUB_REQS", reqs.to_str().unwrap()), ("STAND_SILENCE_SECS", "2")]).wait_with_output().unwrap();
    assert!(!o.status.success() && text(&o).contains("emulator silent for 2 s"), "{}", text(&o));
    assert!(start.elapsed() < Duration::from_secs(15));
    sleep(Duration::from_millis(500));
    assert_eq!(fs::read_to_string(&reqs).unwrap().lines().count(), 1, "a command was re-sent");
    nothing_left(&e);
}

#[test]
fn a_reply_that_never_ends_fails_at_the_run_deadline() {
    for mode in ["chatter", "drip"] {
        never_ends(mode);
    }
}

fn never_ends(mode: &str) {
    let _l = lock();
    let e = setup(mode);
    let mut child = stand(&e, &e.run_in, &[("STUB_MODE", mode), ("STAND_SLACK_SECS", "3"), ("STAND_SILENCE_SECS", "2")]);
    let end = Instant::now() + Duration::from_secs(15);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() > end {
            child.kill().unwrap();
            let _ = child.wait();
            panic!("{mode}: stand was still running after 15 s: no run deadline inside exec");
        }
        sleep(Duration::from_millis(100));
    }
    let o = child.wait_with_output().unwrap();
    assert!(!o.status.success() && text(&o).contains("run deadline"), "{mode}: {}", text(&o));
    nothing_left(&e);
}

#[test]
fn memdump_is_kept_beside_the_screen_and_a_dump_of_the_wrong_size_fails_the_run() {
    let _l = lock();
    let e = setup("mem");
    let script = e.dir.join("mem.in");
    fs::write(&script, SCRIPT.to_string() + "memdump 1CE8:44DA 6 bc\n").unwrap();
    let o = stand(&e, &script, &[]).wait_with_output().unwrap();
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(fs::read(e.dir.join("out/record/dumps/00.bc")).unwrap(), b"YYYYYY");
    nothing_left(&e);
    let _ = fs::remove_dir_all(e.dir.join("out"));
    let o = stand(&e, &script, &[("STUB_MEMLEN", "7")]).wait_with_output().unwrap();
    assert!(!o.status.success() && text(&o).contains("7 bytes came back, 6 were requested"), "{}", text(&o));
    assert!(!e.dir.join("out/record/dumps/00.bc").exists());
    nothing_left(&e);
}

fn ask(e: &Env, cmds: &[&str]) -> Vec<String> {
    ask_with(e, &[], cmds)
}

fn ask_with(e: &Env, vars: &[(&str, &str)], cmds: &[&str]) -> Vec<String> {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    fs::write(e.dir.join("c.conf"), format!("mcp_server={}\n", l.local_addr().unwrap().port())).unwrap();
    let mut child = Command::new(&e.stub).args(["-conf"]).arg(e.dir.join("c.conf")).current_dir(&e.dir).envs(vars.iter().copied()).spawn().unwrap();
    let (s, _) = l.accept().unwrap();
    let (mut r, mut w) = (BufReader::new(s.try_clone().unwrap()), s);
    let mut begins = vec![];
    for (i, c) in cmds.iter().enumerate() {
        writeln!(w, "REQ {} EXEC {c}", i + 1).unwrap();
        loop {
            let mut line = String::new();
            r.read_line(&mut line).unwrap();
            if line.starts_with("BEGIN") {
                begins.push(line.trim().to_string());
            }
            if line.starts_with("END") {
                break;
            }
        }
    }
    child.kill().unwrap();
    child.wait().unwrap();
    begins
}

#[test]
fn the_stub_reads_len_as_hex_and_rejects_a_bad_memdump() {
    let _l = lock();
    let e = setup("stubmem");
    let ok = ask(&e, &["MEMDUMPBIN DS:44DA 10 x.bin", "MEMDUMPBIN 1CE8:44DA 0 z.bin"]);
    assert!(ok[0].ends_with("OK"), "{ok:?}");
    assert_eq!(fs::read(e.dir.join("X.BIN")).unwrap().len(), 16, "LEN 10 is sixteen bytes");
    for (what, cmd) in [
        ("zero length", "MEMDUMPBIN 1CE8:44DA 0 z.bin"),
        ("zero length in hex", "MEMDUMPBIN 1CE8:44DA 000 z.bin"),
        ("no colon in the address", "MEMDUMPBIN 1CE844DA 6 z.bin"),
        ("non-hex address", "MEMDUMPBIN 1CE8:44DG 6 z.bin"),
        ("address too long", "MEMDUMPBIN 1CE8:144DA 6 z.bin"),
        ("non-hex length", "MEMDUMPBIN 1CE8:44DA 1x z.bin"),
        ("no length", "MEMDUMPBIN 1CE8:44DA z.bin"),
        ("no name", "MEMDUMPBIN 1CE8:44DA 6"),
        ("segment of five digits", "MEMDUMPBIN 11CE8:44DA 6 z.bin"),
        ("non-hex segment", "MEMDUMPBIN 1CEG:44DA 6 z.bin"),
        ("segment register other than DS", "MEMDUMPBIN ES:44DA 6 z.bin"),
    ] {
        let b = ask(&e, &[cmd]);
        assert!(b[0].contains("ERR"), "{what}: {b:?}");
    }
    assert!(!e.dir.join("Z.BIN").exists());
}

#[test]
fn a_memdump_of_sixteen_bytes_comes_back_as_sixteen_through_the_stand() {
    let _l = lock();
    let e = setup("len16");
    let script = e.dir.join("m.in");
    fs::write(&script, SCRIPT.to_string() + "memdump 1CE8:44D4 16 x\n").unwrap();
    let o = stand(&e, &script, &[]).wait_with_output().unwrap();
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(fs::read(e.dir.join("out/record/dumps/00.x")).unwrap().len(), 16);
    nothing_left(&e);
}

#[test]
fn without_a_seed_the_memdump_files_are_not_counted_as_screen_dumps() {
    let _l = lock();
    let e = setup("count3");
    let script = e.dir.join("c.in");
    fs::write(&script, "seed none\nclock vclock\nwait 5\npace 10\nkeys enter\ndump start 0 every 1 count 3\nmemdump 1CE8:0000 4 x\n").unwrap();
    let o = stand(&e, &script, &[]).wait_with_output().unwrap();
    assert!(o.status.success(), "{}", text(&o));
    for n in 0..3 {
        assert!(e.dir.join(format!("out/record/screens/{n:02}.txt")).exists(), "screen {n}");
        assert!(e.dir.join(format!("out/record/dumps/{n:02}.x")).exists(), "memdump {n}");
    }
    nothing_left(&e);
}

const SEEDED: &str = "seed 78563412\nclock vclock\nwait 5\npace 10\nkeys enter\ndump start 6 every 1 count 1\n";
const CALL: &str = "1ce8:ed8:1eaf";
const INTRO: &str = "1ce8:ee2:1eaf:000c0000";
const OUTRO: &str = "1ce8:ee2:1eaf:000c4a00";

fn seeded(tag: &str, stops: &str, spin: &str, unused: usize) -> (String, bool, String, String) {
    seeded_until(tag, stops, spin, "6", unused)
}

fn seeded_until(tag: &str, stops: &str, spin: &str, dump: &str, unused: usize) -> (String, bool, String, String) {
    let e = setup(tag);
    let script = e.dir.join("seeded.in");
    fs::write(&script, SEEDED.replace("dump start 6 ", &format!("dump start {dump} "))).unwrap();
    let reqs = e.dir.join("reqs");
    let o = stand(&e, &script, &[("STUB_STOPS", stops), ("STUB_SPIN", spin), ("STUB_REQS", reqs.to_str().unwrap())]).wait_with_output().unwrap();
    nothing_left(&e);
    let r = (text(&o), o.status.success(), fs::read_to_string(&reqs).unwrap_or_default(), fs::read_to_string(e.dir.join("out/record/meta.txt")).unwrap_or_default());
    assert!(r.2.ends_with(&format!("unused stops: {unused}\n")), "{tag}: {} unused stops expected: {}", unused, r.2);
    r
}

#[test]
fn a_seeded_run_sets_the_seed_at_both_randomize_returns() {
    let _l = lock();
    let (t, ok, reqs, meta) = seeded("both", &format!("{CALL},{INTRO},{OUTRO}"), "3", 0);
    assert!(ok, "{t}");
    assert!(reqs.starts_with("REQ 1 EXEC BPINT 21 2C\nREQ 2 EXEC RUN\n"), "the breakpoint is the first command: {reqs}");
    assert_eq!(reqs.matches("EXEC SM DS:1D08 78 56 34 12\n").count(), 2, "{reqs}");
    assert!(meta.contains("code segment 1ce8\n") && meta.contains("randomize hit 1 at") && meta.contains("randomize hit 2 at"), "{meta}");
    assert!(meta.contains("seed read before 000c0000") && meta.contains("seed read before 000c4a00"), "{meta}");
    assert!(meta.contains("peer check ") && meta.contains("BPINT 21 2C sent ") && meta.contains("intro Randomize stop seen "), "{meta}");
    assert!(meta.contains("COMERSNT.EXE sha256: ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad\n"), "{meta}");
}

#[test]
fn a_seeded_run_that_misses_either_randomize_return_fails() {
    let _l = lock();
    for (tag, stops, hits) in [("intro", format!("{CALL},{INTRO}"), 1), ("outro", format!("{CALL},{OUTRO}"), 1), ("none", CALL.to_string(), 0)] {
        let (t, ok, _, _) = seeded(tag, &stops, "3", 0);
        assert!(!ok && t.contains(&format!("{hits} Randomize hits, 2 expected")), "{tag}: {t}");
    }
    let (t, ok, _, _) = seeded("late", &format!("{CALL},{INTRO},{OUTRO}"), "40", 3);
    assert!(!ok && t.contains("intro's Randomize stop was not seen within wait (5 s)"), "late: {t}");
}

#[test]
fn two_equal_readings_of_a_running_loop_are_not_taken_for_a_stop() {
    let _l = lock();
    let (t, ok, reqs, _) = seeded("loop", "", "3", 0);
    assert!(!ok && t.contains("intro's Randomize stop was not seen"), "{t}");
    assert!(reqs.matches("EXEC EV CS IP\n").count() >= 10, "{reqs}");
    assert_eq!(reqs.matches("EXEC RUN\n").count(), 1, "a running loop was taken for a stop: {reqs}");
    let (t, ok, reqs, _) = seeded_until("loop-stop", &format!("{CALL},{INTRO},{OUTRO}"), "6", "12", 0);
    assert!(ok, "{t}");
    let second_run = reqs.match_indices("EXEC RUN\n").nth(1).unwrap().0;
    assert!(reqs.find("EXEC BP 1ce8:0EE2").unwrap() < second_run, "{reqs}");
}

#[test]
fn a_stop_the_emulator_cannot_make_is_refused_and_the_run_fails_on_the_err() {
    let _l = lock();
    let (t, ok, _, _) = seeded("nobp", &format!("{CALL},1ce9:ee2:1eaf"), "3", 1);
    assert!(!ok && t.contains("at no breakpoint the stand set"), "{t}");
}

#[test]
fn the_stub_refuses_commands_the_stand_never_sends_and_malformed_ones() {
    let _l = lock();
    let e = setup("stubcmd");
    for (what, cmd) in [
        ("unknown command", "NOSUCHCOMMAND"),
        ("BPINT on another call", "BPINT 21 2A"),
        ("BPDEL of one breakpoint", "BPDEL 0"),
        ("zero-length screen dump", "MEMDUMPBIN B800:0000 0 zz.bin"),
        ("non-hex SM bytes", "SM DS:1D08 zz"),
        ("SM with no bytes", "SM DS:1D08"),
        ("SM byte of three digits", "SM DS:1D08 123"),
        ("BP without offset", "BP 1ce8"),
        ("BP with a non-hex offset", "BP 1ce8:0EEG"),
        ("SM at a segment register other than DS", "SM ES:1D08 12"),
        ("SM at a non-hex segment", "SM 1CEG:1D08 12"),
        ("SM at a segment of five digits", "SM 11CE8:1D08 12"),
        ("BP at a non-hex segment", "BP 1CEG:0EE2"),
        ("BP at a segment of five digits", "BP 11CE8:0EE2"),
    ] {
        let b = ask(&e, &[cmd]);
        assert!(b[0].contains("ERR"), "{what}: {b:?}");
    }
    assert!(!e.dir.join("ZZ.BIN").exists());
    let ok = ask(&e, &["BPINT 21 2C", "RUN", "SM DS:1D08 78 56 34 12", "BPDEL *", "BP 1ce8:0EE2", "EV CS IP", "EV DS"]);
    assert!(ok.iter().all(|b| b.ends_with("OK")), "{ok:?}");
    for spin in ["3,x", "", "3,,3", "-1"] {
        let b = ask_with(&e, &[("STUB_SPIN", spin)], &["EV CS IP"]);
        assert!(b[0].contains("ERR"), "STUB_SPIN {spin:?}: {b:?}");
    }
}

#[test]
fn a_randomize_call_stop_after_the_breakpoint_was_deleted_is_refused() {
    let _l = lock();
    let (t, ok, reqs, _) = seeded("ed8-again", &format!("{CALL},{INTRO},{CALL}"), "3", 1);
    assert!(!ok && t.contains("stop 1ce8:ed8 is at no breakpoint the stand set"), "{t}");
    assert!(reqs.contains("EXEC BPDEL *\n"), "{reqs}");
}

#[test]
fn a_malformed_stop_script_is_refused() {
    let _l = lock();
    for (tag, stop) in [
        ("nonhex", "1ce8:ezz:1eaf"), ("nods", "1ce8:ed8"), ("badseed", "1ce8:ee2:1eaf:000c00"), ("bigfed", "1c86:31a:1eaf:k65536"),
        ("fedoff31a", "1ce8:ee2:1eaf:000c0000:k1"), ("fedon15a", "1c86:15a:1eaf:k0"), ("fedback", "1c86:31a:1eaf:k2,1c86:31a:1eaf:k2"),
    ] {
        let bad = stop.rsplit(',').next().unwrap();
        let e = setup(tag);
        let script = e.dir.join("seeded.in");
        fs::write(&script, SEEDED).unwrap();
        let o = stand(&e, &script, &[("STUB_STOPS", stop)]).wait_with_output().unwrap();
        assert!(!o.status.success() && text(&o).contains(&format!("bad STUB_STOPS entry {bad}")), "{tag}: {}", text(&o));
        nothing_left(&e);
    }
}

#[test]
fn a_scripted_stop_that_is_never_reached_is_reported() {
    let _l = lock();
    let (t, ok, _, meta) = seeded_until("extra", &format!("{CALL},{INTRO},{OUTRO},{OUTRO}"), "3,3,3,1000", "8.5", 1);
    assert!(ok && meta.contains("randomize hit 2 at") && !meta.contains("randomize hit 3"), "{t}\n{meta}");
}

const FEED: &str = "seed 78563412\nclock vclock\nfeed\nkeys enter home\nmemdump DS:44DA 6 bc\n";
fn key(fed: u32) -> String {
    format!("1c86:31a:1eaf:k{fed}")
}

fn fed(tag: &str, stops: &str, vars: &[(&str, &str)], unused: usize) -> (String, bool, String, PathBuf) {
    let e = setup(tag);
    let script = e.dir.join("feed.in");
    fs::write(&script, FEED).unwrap();
    let reqs = e.dir.join("reqs");
    let mut all = vec![("STUB_STOPS", stops), ("STUB_REQS", reqs.to_str().unwrap())];
    all.extend_from_slice(vars);
    let o = stand(&e, &script, &all).wait_with_output().unwrap();
    nothing_left(&e);
    let r = fs::read_to_string(&reqs).unwrap_or_default();
    assert!(r.ends_with(&format!("unused stops: {unused}\n")), "{tag}: {unused} unused stops expected: {r}");
    let out = std::env::temp_dir().join(format!("stand-feed-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&out);
    if e.dir.join("out").exists() {
        fs::rename(e.dir.join("out"), &out).unwrap();
    }
    (text(&o), o.status.success(), r, out)
}

#[test]
fn a_feed_run_dumps_at_every_key_read_and_ends_at_the_read_past_the_last_key() {
    let _l = lock();
    let (t, ok, reqs, out) = fed("ok", &format!("{CALL},{INTRO},{},{},{OUTRO},{}", key(0), key(1), key(2)), &[], 0);
    let _g = Scratch(out.clone());
    assert!(ok, "{t}");
    assert!(!fs::read_to_string(out.join("dosbox.conf")).unwrap().contains("autotype"));
    let cmds: Vec<&str> = reqs.lines().filter_map(|l| l.split_once(" EXEC ").map(|c| c.1)).collect();
    let bp = cmds.iter().position(|c| *c == "BP 1ce8:0EE2").unwrap();
    assert_eq!(cmds[bp + 1..bp + 3], ["BPINT 16 00", "RUN"], "the key stops are set with the Randomize return's: {reqs}");
    for n in 0..3u16 {
        assert_eq!(fs::read(out.join(format!("record/dumps/{n:02}.keys"))).unwrap(), n.to_le_bytes(), "dump {n} is after {n} keys");
        assert!(out.join(format!("record/screens/{n:02}.txt")).exists() && out.join(format!("record/dumps/{n:02}.bc")).exists());
    }
    assert!(!out.join("record/dumps/03.keys").exists());
    let last_fed = reqs.rfind("EXEC MEMDUMPBIN 2000:010F 2 f02.bin").unwrap();
    assert!(!reqs[last_fed..].contains("EXEC RUN"), "{reqs}");
    let meta = fs::read_to_string(out.join("record/meta.txt")).unwrap();
    assert!(meta.contains("keys: fed by VCLOCK") && meta.contains("feed: 2 keys") && meta.contains("randomize hit 2"), "{meta}");
}

#[test]
fn a_feed_run_fails_on_a_missed_key_stop_a_read_past_the_last_key_or_the_ctrl_break_drain() {
    let _l = lock();
    let (t, ok, _, out) = fed("skip", &format!("{CALL},{INTRO},{},{},{OUTRO}", key(0), key(2)), &[], 1);
    let _g = Scratch(out);
    assert!(!ok && t.contains("key stop missed: VCLOCK has handed out 2 keys at the stop for key 2"), "{t}");
    let (t, ok, _, out) = fed("parked", &format!("{CALL},{INTRO},{},{},{OUTRO}", key(0), key(1)), &[("STAND_SLACK_SECS", "8")], 0);
    let _g = Scratch(out);
    assert!(!ok && (t.contains("timeout") || t.contains("run deadline")), "{t}");
    let (t, ok, _, out) = fed("break", &format!("{CALL},{INTRO},{},1c86:15a:1eaf,{OUTRO}", key(0)), &[], 1);
    let _g = Scratch(out);
    assert!(!ok && t.contains("Ctrl-Break drain (1400:015A)"), "{t}");
}

#[test]
fn a_key_stop_without_bpint_16_is_refused() {
    let _l = lock();
    for (tag, ip) in [("nobp31a", "31a"), ("nobp15a", "15a")] {
        let stop = if ip == "31a" { key(0) } else { "1c86:15a:1eaf".to_string() };
        let (t, ok, _, _) = seeded(tag, &format!("{CALL},{INTRO},{stop},{OUTRO}"), "3", 2);
        assert!(!ok && t.contains(&format!("stop 1c86:{ip} is at no breakpoint the stand set")), "{tag}: {t}");
    }
}

#[test]
fn the_stub_refuses_a_fed_read_with_no_key_stop() {
    let _l = lock();
    let e = setup("fednostop");
    let b = ask(&e, &["MEMDUMPBIN 0000:0058 4 v.bin", "MEMDUMPBIN 2000:010F 2 f.bin"]);
    assert!(b[0].ends_with("OK") && b[1].contains("ERR"), "{b:?}");
    assert!(!e.dir.join("F.BIN").exists());
    let b = ask_with(&e, &[("STUB_STOPS", "1c86:31a:1eaf:k5")], &["BPINT 16 00", "MEMDUMPBIN 2000:010F 2 f.bin"]);
    assert!(b[0].ends_with("OK") && b[1].contains("ERR"), "{b:?}");
    assert!(!e.dir.join("F.BIN").exists());
}

#[test]
fn the_gap_limit_restarts_at_every_key_stop() {
    let _l = lock();
    let e = setup("gap");
    let script = e.dir.join("gap.in");
    fs::write(&script, "seed 78563412\nclock vclock\nfeed\nkeys space space space space space space space space space space space space\n").unwrap();
    let stops: Vec<String> = [CALL.to_string(), INTRO.to_string(), key(0), OUTRO.to_string()].into_iter().chain((1..=12).map(key)).collect();
    let start = Instant::now();
    let o = stand(&e, &script, &[("STUB_STOPS", &stops.join(",")), ("STAND_SLACK_SECS", "8")]).wait_with_output().unwrap();
    let took = start.elapsed();
    assert!(o.status.success(), "{}", text(&o));
    assert!(took > Duration::from_secs(11), "the run took {took:?}: too short to show the restart");
    assert!(e.dir.join("out/record/dumps/12.keys").exists());
    nothing_left(&e);
}

struct Decoy(std::process::Child);

impl Drop for Decoy {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn a_process_left_with_the_conf_fails_the_sweep_and_is_named() {
    use std::os::unix::process::ExitStatusExt;
    let _l = lock();
    let e = setup("decoy");
    let conf = e.dir.join("out/dosbox.conf");
    let mut decoy = Decoy(Command::new("/usr/bin/perl").args(["-e", "sleep 30", "--"]).arg(&conf).spawn().unwrap());
    let err = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| nothing_left(&e))).expect_err("a leak passed the sweep");
    let msg = err.downcast_ref::<String>().cloned().unwrap_or_default();
    let line = format!("{} /usr/bin/perl -e sleep 30 -- {}", decoy.0.id(), conf.display());
    assert!(msg.contains("processes left") && msg.contains(&line), "{msg}");
    let status = decoy.0.wait().unwrap();
    assert_eq!(status.signal(), Some(9), "the sweep did not kill the decoy: {status}");
}

#[test]
fn the_sweeps_own_looks_carry_no_conf_path_word() {
    let _l = lock();
    let e = setup("words");
    let conf = e.dir.join("out/dosbox.conf");
    let decoy = Decoy(Command::new("/usr/bin/perl").args(["-e", "sleep 30", "--"]).arg(&conf).spawn().unwrap());
    let look = path_pattern(&conf);
    assert_eq!(pgrep(&["-f".as_ref(), look.as_ref()]), [decoy.0.id().to_string()]);
    for args in [format!("pgrep -f watch {look}"), format!("pgrep -f {look}")] {
        assert!(!args.split_whitespace().any(|w| Path::new(w) == conf), "{args} carries the conf path");
    }
}
