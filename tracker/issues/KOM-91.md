# KOM-91 — ST2 — Stand: peer check, clean failure on silence, real kill guard

- **Status:** Done
- **Wave:** 1
- **Depends on:** —
- **Branch:** `kom-91-st2-stand-peer-check-clean-failure-on-silence`
- **Source:** DR-2 revision 3 § 4, task ST2, approved by R26 (2026-11-23)

## What it builds

The stand accepts only its own emulator, fails a silent run cleanly, and its kill guard is real.

### Spec rules it implements

`docs/rules/build-process.md` § Stand; R19.

### Test cases (DR-2's text; no criterion added or dropped)

1. A client whose `LOCAL_PEERPID` is not the emulator or its child is refused.
2. `early_kill` goes red with a no-op watcher (plain and signal-ignoring stub).
3. A silent fake emulator fails the run with "emulator silent for 20 s", and nothing is re-sent.

## Traces to (M2, quoted from `tracker/milestones/M2.md`)

*Scope: enables S2.3 (the recording runs on this stand).*

- **S2.3** — A new stand recording confirms the dump-to-key alignment rule of § 2.3, or its PR records the rule that replaces it; the recording is `spec/stand/runs/bank-seed-78563412-aligned/`, the M1 run stays as it is, and `expect.tsv` exists for that run and for `checklist-s01`, `-s02`, `-s03` and `-s10`.

## Rulings and contracts to respect

- R1, R20 — process: one issue → one branch → `tracker/prs/PR-<n>.md`; commits as `<role> agent <role>@commers.local`
- R22 item 4, R23 — code: design note, two-lens review rounds, each lens a separate reviewer; hunts every 3 merges (R9)
- R16, R18 — improvements that keep core gameplay need no ruling; faults of the original stay reproduced
- R24 — this Mac is the only build target
- R26 — this task is filed exactly as DR-2 § 4 states it; a criterion it seems to lack is a question in a comment here, not extra work
- `docs/architecture.md` (layers, ports, § 9 checks), `docs/test-strategy.md`, `standards` S1, S2, S4, S5
- R19 — VCLOCK

## Approved writes

- `tools/stand/**`
- `docs/rules/build-process.md` § Stand
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Follow-ups it absorbs

- KOM-89 F1, F4, F5 (meta.txt host line, key list)
- KOM-85 (EAGAIN)
- KOM-90 F2

Each absorbed item is marked in its own issue with a comment naming this issue.

## Checks to run

- every command in `build-process` § Checks as it stands on `main` when the PR is opened (checks 1–6 of `docs/architecture.md` § 9 once KOM-58 is merged; `cargo test --workspace`)

## Comments

### 2026-11-23 — CTO agent

Filed from DR-2 revision 3 § 4 after R26.

— CTO agent

### 2026-11-23 — coordinator (R21): answers to the design note
1. A foreign client fails the run at the first refused connection, naming the peer pid.
2. Silence test: a debug-only override `STAND_SILENCE_SECS` under cfg(debug_assertions); the message states the actual value; release keeps 20 s.
3. SOL_LOCAL/LOCAL_PEERPID come from the macOS SDK header (sys/un.h), cited in the SAFETY comment, plus the loopback self-pid test.
4. The signal-ignoring stub is the early_kill guard and must go red with a no-op watcher.

### 2026-11-23 — coordinator (R21): answers for fix round 1
- B2: the lsof-based peer check is ratified. LOCAL_PEERPID does not work on TCP sockets (ENOPROTOOPT, shown by the self-pid test), and answer 3's purpose was to take the pid from the system, which lsof does without unsafe code.
- B1: add a test that can fail. The silent stub must keep reading, and the test asserts that exactly 1 REQ arrives over the whole silence window.
- B3: one run-level deadline bounds the whole run, including a stub that drips partial lines without END. Test it.
- B4: match the full `client port -> listener` pair, and refuse on more than one distinct pid or an ambiguous lsof answer. Test both orders of a two-pid fake lsof and a foreign client that reuses the port.
- The stand tests serialize across worktrees through a lock file (flock) at a fixed path outside the repo, so concurrent `cargo test` runs from different leads cannot overlap stand stubs.

### 2026-11-23 — coordinator (R21): fix round 2 (B3)
- The run deadline is enforced per read chunk (fill_buf/consume, or a read timeout set to `deadline - now` before each read), so no single read_line can outlive it. A no-newline drip stub test goes red on 4541867 and green after.
- Non-blocking items: the lock path moves to std::env::temp_dir() (or create_dir_all), `dosbox --version` is bounded, the no-pid and several-pid message wording is aligned, and stale PR lines are removed.

### 2026-11-22 — implementer agent (design)

Pre-flight: matches main 3343d05. `lib.rs` lines, `early_kill.rs`, `watch` (:189 area), the dead 30 s check, `accept`, and `report`/`printable` (KOM-92) are as the issues describe. No new dependency: libc is not a stand dependency, so I declare `getsockopt` myself.

**Changes, file by file** (all inside the approved writes)
- `tools/stand/src/lib.rs`
  - **Peer check.** `peer_pid(&TcpStream)` is the only `unsafe` in the crate: `extern "C" { fn getsockopt(..) }` with `SOL_LOCAL = 0`, `LOCAL_PEERPID = 2` (from `<sys/un.h>`, the Darwin man page `getsockopt(2)`; the option works on TCP sockets), one call, a `// SAFETY:` comment (valid fd, `c_int` out buffer, length passed in and checked). `accept` loops: take a connection, read its peer pid, and accept it only if `is_emulator_or_child(pid, &emulator_pids)`. That function walks `ps -o ppid= -p` up at most 8 levels (the existing `children_of`/`ps` style, no unsafe) and accepts if it meets one of `run.emulator`. Any other connection is closed at once, and the listener keeps listening: the run fails with "refused MCP client pid N: not the emulator or its child" only if no genuine emulator connects before the 60 s limit or the emulator exits. I propose that the first refusal fails the run at once (shorter, and a foreign client on a stand port is an attack, not noise). Please confirm which. After the one accepted connection the listener is dropped (KOM-90 F2). Reply lines are capped at 64 KiB (`read_until` through `take`), which closes the KOM-74 cap item; I list it in the PR.
  - **Silence.** `set_read_timeout(20 s)` stays and is the only deadline: the `Mcp::exec` 30 s check (dead code, a silent emulator never reaches it, and it is checked only between lines) is removed, with a comment: "a read waits at most 20 s; the outer `deadline` bounds the whole run". `WouldBlock` and `TimedOut` map to `"emulator silent for 20 s"`, for the whole run, and nothing is re-sent or retried (KOM-89 F4, KOM-85 EAGAIN).
  - **meta.txt.** `record()` appends `host: <hw.model>, macOS <ver>; start <time> load1 { .. }; end <time> load { .. }` itself (`sysctl -n hw.model`, `sw_vers -productVersion`, `sysctl -n vm.loadavg`, `date`), same format as the recorded runs.
- `tools/stand/tests/early_kill.rs`: reworked, see Tests 3. `tools/stand/tests/mcp_stub.rs` (new): peer and silence tests.
- `docs/rules/build-process.md` § Stand: list every key used so far (enter, digits, letters, f1, f2, f4, f8, esc, right, down; line 100), say what meta.txt holds (:101), state the peer rule and the silence rule (re-run the whole scenario, alone). The issue says KOM-89's `final` for s02 to s11 is KOM-95's, not done here.
- `tracker/prs/PR-91.md` (own file), comments on KOM-89, KOM-90, KOM-85, KOM-74 naming this issue.

**Tests** (stubs only; no dosbox-x is started; one run at a time)
1. **Peer check, red then green.** The stub emulator is a `perl` script (IO::Socket) that reads `mcp_server=` from the conf in its argv and connects as the real emulator would, answering `BEGIN n OK / END n`. The test process itself (not a child of the emulator) connects to the same port first, as soon as the conf exists, answers the same, and plants a `D00.BIN`. Expect: run fails with the refusal text, no "final screen matches", the planted dump is not recorded. Red proof: with the peer check replaced by `true` the same test must pass the forged run (hunt 11 run 1) and so fail the assert; recorded in PR-91. Green also needs a positive test: the stub's own connection is accepted (a child of the emulator, and a grandchild via `sh -c`).
2. **Silence.** The stub connects, reads `REQ`, writes a counter line per REQ to a file, and then goes silent (`sleep`). Script: `seed 00000000`, so the first exec comes at once. Expect failure text `emulator silent for 20 s`, counter file has exactly 1 REQ, run takes about 20 to 22 s, no process left (`leftovers`). The test takes 20 s of wall time; a debug-only override would make it 2 s but the message would then say 2 s, so I keep the real 20 s. Tell me if you prefer the override.
3. **early_kill as a guard.** The stub keeps the conf path in its argv: `trap "" HUP TERM; exec perl -e "sleep 300" -- "$@"` (signal-ignoring) and a plain variant without the trap. For each variant: first a probe run measures, on the host, the time from spawn to `pty.log` and to `pids`; the sweep then runs from 0 ms to max(600 ms, probe pids time + 150 ms) in 50 ms steps, so the window is at least 600 ms. Each run is killed with SIGKILL on a delay from spawn; `OUTDIR/dosbox.conf` must exist for delays past the conf write (not vacuous, KOM-82); after the kill, poll up to 3 s for `leftovers` to be empty; a survivor fails. Besides the delay sweep, I add two state-based kills: poll until `pty.log` exists, kill; poll until `pgrep -P` of `script` shows the stub, kill. Red proof, recorded in PR-91 with the output: `watch()` made a no-op, then the test must fail for both the plain and the signal-ignoring stub (a plain stub also dies from the HUP when `script` goes, so the no-op may pass the plain variant on the sweep; if so I report it and keep the signal-ignoring stub as the guarding one, the plain one covering Drop).
4. `cargo test --workspace` and the checks of build-process § Checks; `shasum -a 256 original/*` before and after; `pgrep -x dosbox-x` empty at the end.

**Facts and sources**
- `LOCAL_PEERPID`: macOS only (R24 makes this the only target); value 2, level `SOL_LOCAL` 0 (Darwin `sys/un.h`). I check the value with a one-line test that the stand's own pid is returned for a loopback pair.
- The 30 s check is dead: `lib.rs` `Mcp::exec`; the read timeout is 20 s (hunt 10 F4, KOM-85 comment).
- Early-kill timings: pty.log at 375 ms, pids at 495 ms in a debug build (KOM-89 F1, hunt 10).
- Hunt 11 run 1 (forged client against a stub that never connects) is the plan for test 1.

**Questions**
1. Foreign client: fail the run at the first refusal (my proposal) or keep waiting for the real emulator?
2. Silence test at the real 20 s, or a debug-only override?
3. Walking the process tree through `ps` has a small race (a child that ends before the check); that fails closed (refused), which I accept.

— implementer agent
