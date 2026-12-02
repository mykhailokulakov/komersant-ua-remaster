# KOM-19 — ST1 — Reference stand: run command, input scripts, screen decoder, one recorded run

- **Status:** Done
- **Wave:** 2
- **Depends on:** KOM-6 (ST0), KOM-4 (FMT1)
- **Branch:** `kom-19-st1-reference-stand-run-command-input`
- **Source:** DR-1 revision 4 § 9, task ST1, approved by R8 (2026-11-22)

## What it builds

Stand: one documented command that runs the original from a copy of `original/`, and an input script format for `AUTOTYPE`. Crate `tools/screen` decodes a B800 dump into CP866→UTF-8 text plus attributes, tested on ST0's dump. Clock and seed procedure as ST0 found it. One sample recorded run (inputs, clock and seed or "unknown", screens).

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. The documented command starts the original in DOSBox-X from a fresh copy of `original/`; after a run, `shasum` of every file in `original/` is unchanged (S2.1).
2. The input script format is documented, and the sample run's inputs are a file in it (S2.2).
3. `cargo test --workspace` runs a `tools/screen` test that decodes ST0's B800 dump to the expected UTF-8 text and attributes.
4. The sample recorded run holds its inputs, its clock and seed (or "unknown"), and its screens as text (S2.2).

## Traces to (M1, quoted from `tracker/milestones/M1.md`)

- **S2.1** — A documented command starts the original in DOSBox from `original/` (on a copy, so the `.REC` files are not altered).
- **S2.2** — A run can be recorded: inputs typed, and screens captured as text or image.

## Rulings and contracts to respect

- R1 — process: one issue → one branch `kom-<n>-<slug>` → `tracker/prs/PR-<n>.md`; the implementer edits `tracker/` only in its own PR file and comments on this issue (`build-process` § Roles table)
- R2 — nothing is built for a target platform in M1
- R8 — this task is filed exactly as DR-1 revision 4 § 9 states it; a criterion this task seems to lack is a question in a comment here, not extra work
- R4, R8 (DOSBox-X)
- DR-1 Decision C § 5
- `original/` is never modified
- R5.2 / Decision D2: the decoder is a crate

## Approved writes

- `tools/screen/` and its member line in the root `Cargo.toml`
- `docs/rules/build-process.md` § Stand (the documented command, input-script format and clock/seed procedure)
- the sample recording and its input script: a new path named in the PR — **DR-1 names none**
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Checks to run

- `tools/regen.sh` — must reproduce sha256 `bdd87d78…f27b` of `re/image.bin` (`build-process` § Checks)
- `.venv/bin/python -I tools/real48.py 84 0 2000` — self-check asserts, prints `10.0` (`build-process` § Checks)
- every other command in `build-process` § Checks as it stands on `main` when the PR is opened (FMT1 adds `cargo test --workspace`, GL1 adds the glossary `awk` check; DR-1 § 7)
- `cargo test --workspace`
- the documented command run once, with the `shasum` of `original/` before and after, in the PR

## Comments

### 2026-11-22 — CTO agent

Filed from DR-1 revision 4 § 9 after Gate 1 (R8).

— CTO agent

### 2026-11-22 — implementer agent (design)

**Pre-flight:** matches the tree except two gaps, raised as Q1 and Q2. `tools/screen`, a driver and `build-process` § Stand's DOSBox text do not exist yet (§ Stand still says "Not installed yet"; the stand row in `binding.md` is outside my writes).

**What gets committed (R5.2: crates, no Python or shell):**
- `tools/screen/` (lib + bin `screen`): `decode(&[u8]) -> Screen {text, attrs}` over the first 4000 bytes of a dump (char, attr pairs; 80x25). CP866 via `encoding_rs` `IBM866` (DR-1 B1, already used by `tools/rec`). Bytes `<0x20` become a space. CLI `screen DUMP.BIN` prints the 25 text lines, `--attrs` adds the attribute rows in hex. Test: ST0's dump `I_19.BIN` (final Bank screen, md5 `d696c1`) copied to `tools/screen/tests/bank.bin` with the expected text and attributes in `bank.txt`. The expected text is made independently with Python's `cp866` codec, not by the crate. A second test: a byte `0xF2` (Є) and a short dump are handled (error, no panic).
- `tools/stand/` (bin `stand`, std only): the driver that is now `drv.py`, `h4.py`, `run4.sh`. `stand run SCRIPT.in OUTDIR`. `tools/vclock` stays as is; `stand` calls `vclock::build()` as a library dependency (no shelling out for it).
- `docs/rules/build-process.md` § Stand: the command, script format, clock and seed procedure, the kill procedure; replaces "Not installed yet".

**The one command:** `cargo run -q -p stand -- run spec/stand/runs/<name>/run.in /path/to/new/outdir`. Steps: (1) refuse if OUTDIR exists (created with `create_dir`, no parents, so a planted dir or symlink is never reused); (2) copy `original/` into `OUTDIR/game/`: each entry via `symlink_metadata`, regular files only, a symlink or non-file is an error, names must be plain ASCII (no `/`, no control chars); write `VCLOCK.COM` there; (3) write `OUTDIR/dosbox.conf` (same lines as ST0's `t2.conf`: `core=normal`, `cycles=fixed 20000`, `mcp_server=<port>`, autoexec `mount c`, `vclock`, `autotype`, game); (4) bind `127.0.0.1:0`, so the port is free by construction and a stale DOSBox-X cannot answer; (5) spawn `script -q /dev/null /opt/homebrew/bin/dosbox-x -conf OUTDIR/dosbox.conf` with `Command` and an argument vector (never `sh -c`); the pty is for macOS (ST0 check 4); (6) run the script's dumps and seed steps over MCP `EXEC`; (7) kill; (8) write the record. `original/` is never a mount path: the test `stand` runs prints and compares `shasum` of `original/` before and after, and the PR quotes it (test case 1).

**Security (hunt 5, area 5):** the paths in `dosbox.conf` come only from the validated OUTDIR (absolute, no newline or control char, no `..`), because a newline would inject conf lines (autoexec runs DOS commands). Script words are checked against an allow-list (keys: `enter esc f1..f12 a-z 0-9 space bs tab up down left right`; seed 8 hex digits; pace/wait numbers 0.5..10 / 0..60), since they go into the `autotype` line. The binary path is fixed to `/opt/homebrew/bin/dosbox-x` (override only by an env var that is checked to be an absolute regular file, not a symlink). No `pkill -9 dosbox-x` (drv.py's habit; it would kill other users of the machine's DOSBox-X). Dump files are written with `create_new` under OUTDIR.

**Kill:** the child is spawned in its own process group (`CommandExt::process_group(0)`, stable). A guard struct kills the group on every exit path: `Drop` (normal end, error, panic), a total run timeout (script length + 60 s), and a SIGINT handler is not added (Ctrl-C: the guard runs on the unwinding of the error path only; the limit is stated). The kill is `kill -KILL -- -<pgid>` through `Command` with the numeric pgid we got from the child, then `wait()`. After it the tool checks the port is closed and prints a warning if `ps` of the pgid still lists a process. This covers `script` and DOSBox-X (grandchild) together. It does not depend on `EXEC`.

**Input script format (`run.in`, text, one directive per line, `#` comments):**
```
seed 78563412          # 8 hex digits, written to DS:1D08 LE at BOTH Randomize returns (SYSTEM:0EE2); "none" = leave the host-clock seed
clock vclock           # only value now; VCLOCK.COM loaded before the game
wait 5                 # AUTOTYPE -w
pace 7.0               # AUTOTYPE -p, 0.5..10 (DOSBox-X caps at 10)
keys enter 2 enter 1 enter a enter f1 f1 f1 f1
dump every 6 count 20  # MEMDUMPBIN B800:0000 4000 every N s, COUNT dumps
```
**Recorded run (a directory):** `run.in` (verbatim copy), `meta.txt` (DOSBox-X version, game EXE sha256, VCLOCK sha256, `clock: VCLOCK start 12:00:00.00, +37 cs per INT 16h AH=00h read`, `seed: 78563412` or `unknown`, seed read before setting at each hit, dump times), `dumps/NN.bin` (raw 4000-byte screens, the replay input), `screens/NN.txt` (decoded text + attribute rows from the `screen` crate). CL1-CL3 give a `run.in` and compare `screens/`; AR2 reads `meta.txt` for the clock and seed contract. Inputs, seed, clock are the replay key: same `run.in` gives the same later screens (ST0 E, F, I, J: identical from the third dump on).

**Debugger pauses and lost keys:** the driver does only what h4.py did: two stops (the `BPINT 21 2C` stop to find the segment, then `BP seg:0EE2` at each hit), each held about 1 s (no sleeps while stopped; poll `EV CS IP` every 0.25 s; `MEMDUMPBIN` while running). A stop over 5 s aborts the run with an error rather than recording a run that may have lost keys. The cause of lost keys stays a correlation (PR-6 Fix round 2); a stuck run is detected by a final-screen check, not explained.

**Sample run:** `spec/stand/runs/bank-seed-78563412/` (keys of ST0 run I, pace 7, seed `78563412`, 20 dumps). Checks: `cargo test --workspace`; `tools/regen.sh`; `real48.py 84 0 2000`; catalogue check; glossary awk; `stand run` once with `shasum -a 256 original/*` before and after in the PR; the sample's last screen (`Банк Ivanov & Co.`, `43375 Гроблей`, `8.0%`) equals ST0's `d696c1`; a repeat run's `screens/` from dump 3 on match.

**Known limits, stated in § Stand:** no game day passes while the player is idle under VCLOCK (PR-6 Fix round 2); the per-key-read clock step is still unconfirmed by the owner (KOM-62); only macOS with Homebrew DOSBox-X is supported (R2: no other platform stand in M1); the first dumps depend on timing.

**Facts and sources:** MCP `EXEC`, pty, port, conf lines: `PR-6.md` checks 3-5 and `stand-kom-6/t2.I.conf`, `drv.py`. `-p` cap 10 and key-loss correlation: `PR-6.md` Fix round 2. VCLOCK semantics: `tools/vclock/src/lib.rs`. Dump is 16384 bytes, screen is the first 4000 (`I_19.BIN`, run here). `encoding_rs` use: `tools/rec/Cargo.toml`. Hunt 5 trust boundaries: `tracker/hunts.md` line 172+.

**Questions:**
1. Approved writes name only `tools/screen/`. R5.2 and the brief require the harness as committed Rust, so I need `tools/stand/` (and its member line, `Cargo.lock`) approved. Without it the "one documented command" has nothing to run.
2. DR-1 names no path for the sample recording. I propose `spec/stand/runs/bank-seed-78563412/` (evidence for Value 5, and CL1-CL3 `run.in` files live beside it). OK, or another path?
3. `docs/component-versions.md` is not in my writes; `tools/stand` adds no new dependency (`encoding_rs` is in the `rec` row). I leave it unchanged and the stale `binding.md` stand row to the owner (KOM-62).
4. Ctrl-C leaves a DOSBox-X running only if the process is killed with SIGKILL; I accept that limit instead of adding a `libc` signal dependency. Say if you want one.

— implementer agent
