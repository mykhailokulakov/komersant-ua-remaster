# Build process

## How this project runs the roles (owner ruling R1)

The roles come from `claude-agent-roles`, but they run in a **reduced mode**:

| design | here |
|---|---|
| each role in its own `hub-agent` session | each role is a **subagent of the owner's session**, briefed with its role file, `conventions.md` and `binding.md` |
| Linear tracker | local files under `tracker/` |
| GitHub pull request | git branch `kom-<n>-<slug>` plus `tracker/prs/PR-<n>.md` (description by `conventions` §12, review threads appended) |
| CI checks | the commands in § Checks, run by whoever claims them, with output pasted in the PR file: that is the merge gate. `.github/workflows/checks.yml` repeats them on GitHub after the push to `main` (§ CI) |

**Known weakening:** a subagent inherits the owner session's tools, not its role's `tools:`
restrictions. Each role therefore **states in its brief** what it may write, and the tech lead
checks that diffs stay inside it. Lenses (spec, quality) and the hunter run as subagents briefed by
the tech-lead stage, as in the design.

## Stages and gates

1. **Owner** writes the milestone and its stories with acceptance criteria (`tracker/milestones/`).
2. **CTO** writes the decision record and the task list (`tracker/decisions/DR-<n>.md`).
3. **Architect** challenges it in the same file. The CTO answers.
4. **Gate 1 — owner rules** (`tracker/rulings.md`). Only then are the issues filed (`tracker/issues/`).
5. **Implementers**: one issue → one branch → one PR file. Several run in parallel, each in its own git worktree.
6. **Tech lead**: runs the spec lens and quality lens on each PR, loops (`conventions` §3), merges to `main`.
7. **Hunter**: every third merge.
8. **QA**: executes the merged state on the `stand` and files Defects (`tracker/defects/`).
9. **CTO**: milestone report. **Gate 2 — owner rules.**

## Roles table — may not

| role | may not |
|---|---|
| CTO | write files outside `tracker/`; approve its own decision; record a gate |
| architect | write the decision it challenges; write outside `tracker/` |
| implementer | merge; touch another branch; edit `tracker/` except its own PR file and issue comments; weaken a check |
| tech lead | merge on a red check or an open blocking Finding; fix a finding itself |
| QA | judge by reading code; give a verdict without an executed run |

No third human gate: the tech lead merges without asking.

## Checks

The checks are these commands and the glossary check below. On a clean machine run `cargo fetch` first: `tools/check_arch.sh` and the `layering` tests build offline (`CARGO_NET_OFFLINE`), so every crate must be in the registry cache.

```
tools/regen.sh          # must reproduce sha256 bdd87d78…f27b of re/image.bin; fails on a changed procedure count
.venv/bin/python -I tools/annotate.py --selfcheck  # prints `annotate self-check ok: 05D0:0CF7 is set_0cf7`
.venv/bin/python -I tools/disasm.py --selfcheck  # prints `disasm self-check ok` and the INT 21h call (`mov ah, 0x2c`) it disassembles
.venv/bin/python -I tools/real48.py 84 0 2000   # self-check asserts, prints 10.0
cargo test --workspace     # Rust crates under tools/ and remake/, including remake/komersant/tests/layering.rs, the planted-violation tests of the six checks below (PATH needs rustup, see component-versions)
.venv/bin/python -I remake/domain/tests/gen/str_val_emu.py --check  # prints "ok: 2298 lines identical": the extended emulator loop reproduces RL1's rtl_vectors.txt (KOM-97)
tools/check_arch.sh 1   # architecture check 1 (docs/architecture.md § 9): `cargo build --workspace` passes
tools/check_arch.sh 2   # check 2: domain and app build for x86_64-unknown-none with -F unsafe_code, all features (the target is check 2's only, R25)
tools/check_arch.sh 3   # check 3: prints exactly `app v0.1.0` and `domain v0.1.0` (resolved graph, all features and targets)
tools/check_arch.sh 4   # check 4: prints nothing; every lib.rs of domain and app starts a line with #![no_std]
tools/check_arch.sh 5   # check 5: prints 0; no build script under remake/domain or remake/app
tools/check_arch.sh 6   # check 6: prints nothing; the word grep over remake/domain/src and remake/app/src, `extern crate alloc;` the only allowed line
cargo run -q -p catalogue -- check .   # exits 0 when spec/catalogue holds every string reference of the listings and its Ukrainian rows pass the lint (width, Russian letters, speaker; glossary is a warning), and the remake-only rows of spec/catalogue/remake.tsv (`rmk_*` ids, `addr` and `ru` `-`) pass the same lint (the glossary warning matches on `ru` and so never fires on them) and appear in no listing part (KOM-210), and spec/catalogue/img_0ab6_205b.bin is the 4000 bytes at 0AB6:205B (KOM-232); after tools/regen.sh
cargo run -q -p catalogue -- complete . # exits 0 when check passes and no quoted game text of re/decomp/dc*.notes.md, dc*.pas or text of DS:0000..1D0F is missing from the catalogue (S6.4)
.venv/bin/python -I tools/check_globals.py --selfcheck && .venv/bin/python -I tools/check_globals.py .  # prints `check_globals ok`: every re/decomp/dc*.globals.tsv key is its re/globals.tsv row's key or one of its aliases (KOM-80 F3)
.venv/bin/python -I tools/check_faults.py --selfcheck && .venv/bin/python -I tools/check_faults.py .  # prints `check_faults ok`: every "fault of the original (R18)" marker anywhere in spec/*.md must sit in a column-0 item under a Faults heading (a marker elsewhere, in an indented entry, or with no ID fails), and each such item is named by spec and ID in the departures.md Not departures sentence it belongs to (also when the marker wraps; the section ends at the next heading of any level, hunt 31 F1); `--selfcheck` plants the hunters' faults in a scratch copy and needs each red (KOM-80 C1, KOM-84 F1, KOM-89 F2, KOM-258; F1, F-1 and CF1 share a key; an unmarked fault is not seen)
.venv/bin/python -I tools/check_r13.py --selfcheck && .venv/bin/python -I tools/check_r13.py .  # prints `check_r13 ok`: in spec/*.md, re/*.tsv, re/*.md, re/decomp/rtl.md, docs/**/*.md and tools/*/src/*.rs every `SSSS:OOOO` and `DS:OOOO` (range ends too, after `..`, `-`, `–` or `—`) is exactly 4+4 uppercase hex digits with no trailing `h` (a token with a 1-2 digit left side, such as a time or ratio, is not an address), no `ds:`-style register, no `SYSTEM:`-style unit prefix, `lin XXXXX` only inside `(lin XXXXX)`, no bare 5-digit hex token that mixes digits and letters, uppercase segment ids; `dcN:` file keys are not addresses; re/procs.tsv and re/segments.tsv are exempt from the bare-token rule only (their start, end and linear columns are linear addresses) (R13, KOM-80 C2, KOM-84 F2, KOM-89 F3)
.venv/bin/python -I tools/check_ci.py --selfcheck && .venv/bin/python -I tools/check_ci.py .  # prints `check_ci ok`: every command of this list, its comment removed, is a `run:` line of .github/workflows/checks.yml (the glossary awk byte for byte), every check-like `run:` line there is in this list, `cargo test --workspace` is the workflow's test commands, and stand's two shards are a name filter and its exact `--skip` complement (KOM-313, KOM-315); `--selfcheck` plants a missing, an extra and a changed step in a scratch copy and needs each red
```

Glossary (exits non-zero unless the table has its header, every row has a capability from the S5.1 list, English, Russian, Ukrainian and an uppercase `SEG:OFF` or `DS:OFF` source in a real segment, no cell is empty or only punctuation, and every capability has a row):

```
awk -F'|' 'BEGIN{n=split("turn/calendar bank market exchange estate car events mafia restaurant races casino taxes bankruptcy high-scores intro/credits",w," "); for(k=1;k<=n;k++)need[w[k]]=1} /^[[:space:]]+\|/{bad=1} /^([^|]|$)/{next} {rows++; if(NF!=7)bad=1; if(rows==2){if($2!~/^-+$/)bad=1; next} for(i=2;i<=6;i++){gsub(/^[[:space:]]+|[[:space:]]+$/,"",$i); t=$i; gsub(/[[:space:][:punct:]]| |–|—/,"",t); if(t=="")bad=1} if(rows==1){if($2!="Capability")bad=1; next} c=$2; gsub(/ /,"-",c); if(!(c in need))bad=1; seen[c]=1; if($6!~/^(0000|05D0|0AB6|0DB6|DS):[0-9A-F][0-9A-F][0-9A-F][0-9A-F]$/)bad=1} END{for(c in need)if(!(c in seen))bad=1; exit(bad||rows<3)}' spec/glossary.md
```

Each issue that adds code adds its own check command here in the same PR.

## CI

`.github/workflows/checks.yml` (KOM-308, R61; jobs since KOM-315) runs every command of § Checks and the glossary check on
GitHub Actions. It runs on each push to `main` (except a push that changes only `tracker/`), on pull requests opened on GitHub
(`pull_request`; a branch of this repository's PR files is not one), and by hand (`workflow_dispatch`). A newer run cancels an
older run on the same ref. It checks after the merge; § Checks run by hand stays the merge gate.

- **Runner:** `macos-26` (arm64, R24) for every job. Each job has its own `timeout-minutes`; every checkout has
  `persist-credentials: false`; `CARGO_INCREMENTAL=0` throughout.
- **Jobs:**
  1. `gate`: the toolchain, `.venv` (it fails unless `/usr/bin/python3 -V` prints `Python 3.9.6`), `cargo fetch --locked`,
     then every § Checks command except `cargo test --workspace` and check_arch 1 and 2, and the glossary check. It uploads
     regen's `re/image.bin`, `re/asm/` and `re/procs.tsv` (artifact `regen`). Nothing else starts unless it passes.
  2. `build` (`needs: gate`): `cargo test --no-run` for each package set the test jobs select, check_arch 1 and 2, and
     `target/debug` as a tar (artifact `target-debug`, kept 1 day).
  3. `test` (`needs: build`), three jobs in parallel: `stand-a` runs stand's tests whose names hold `feed`, `seed` or
     `gap`; `stand-b` the rest of stand's (by `--skip` of the same words) and then the workspace without stand and
     komersant; `komersant` komersant's. `early_kill` (`needs: build`) runs `cargo test -p stand --test early_kill` alone
     (KOM-224, load-sensitive), with no retry; `sigkill_of_stand_in_the_first_moments_leaves_nothing` is skipped by name
     everywhere else. Together they are `cargo test --workspace` (`tools/check_ci.py` checks the split).
- **Reuse:** each test job unpacks `target/debug` and sets every tracked file's and git's `HEAD`, `index` and branch ref
  mtime to 2000-01-01, so cargo takes the build job's binaries as fresh; it fails if `cargo test --no-run` compiles anything.
  `GIT_OPTIONAL_LOCKS=0` in every job keeps `git status` (komersant's build script, adapter-highscores' tests) from
  rewriting the index that build script watches.
- **Cache:** the cargo registry, keyed by `Cargo.lock` (saved by `build`, restored in the others); `target/`, keyed by
  `Cargo.lock` and `rust-toolchain.toml`, in `build` only. A cache entry is saved once per key, when its job succeeds.
- **New checks:** an issue that adds a command to § Checks adds its step to the workflow in the same PR; check_ci fails
  until both agree.
- **Not run in CI:** the stand itself (`stand run` with DOSBox-X, which the runner does not have) and the owner's play checks.
  No test needs either. The stand tests drive stub emulators, and the smoke tests make their own 80 × 25 pseudo-terminal with
  `script`. So no test is left out of CI.
- **Lint:** `actionlint -verbose .github/workflows/checks.yml` (component-versions) whenever the workflow changes.

## Stand

- **Reference:** the original in DOSBox-X 2026.10.01 (Homebrew, `/opt/homebrew/bin/dosbox-x`, macOS only in M1), driven by
  `tools/stand` through DOSBox-X's MCP `EXEC` channel (DR-1 § 5, PR-6). `tools/screen` decodes the screens. `tools/vclock`
  writes `VCLOCK.COM`, which `stand` loads before the game.
- **Run command** (from the repository root; OUTDIR must not exist and may use only `A-Z a-z 0-9 . _ - /`):

  ```
  cargo run -q -p stand -- run SCRIPT.in OUTDIR
  cargo run -q -p stand -- cleanup OUTDIR     # kills the processes in OUTDIR/pids, each only if its command line carries OUTDIR/dosbox.conf
  cargo run -q -p screen -- [--attrs] DUMP.BIN   # decode one dump
  ```

  `stand run` copies `original/` (regular files only; a symlink is an error) to `OUTDIR/game/`, writes `VCLOCK.COM` there and a
  `dosbox.conf`, starts DOSBox-X under a pty (`script -q /dev/null`, needed by the macOS debugger), types the
  script (a typed run; a feed run types nothing, see Key feed), and kills DOSBox-X itself (SIGTERM, 2 s, SIGKILL) and `script` when it ends or fails. `script` puts DOSBox-X in its own session,
  so a process-group kill would miss it. A small watcher process (`stand watch OUTDIR/dosbox.conf`) is started before the emulator, on a stdin pipe that only
  `stand` holds. It ends everything whose command line carries that conf path when the pipe ends: `stand` killed by Ctrl-C,
  SIGTERM or SIGKILL at any moment, even before a pid is known, or left as a zombie. A normal end finds nothing to kill. It refuses to start while any `dosbox-x` is running. `original/` is never mounted. Check it with
  `shasum -a 256 original/*` before and after.
- **MCP channel:** `stand` accepts one connection on its port and only from the emulator it started or a descendant of it. It finds the client's pid with `lsof`, matching the full `127.0.0.1:<client port>->127.0.0.1:<listener port>` pair (`LOCAL_PEERPID` is AF_UNIX only; on TCP it fails with ENOPROTOOPT), refuses a peer that is not the emulator or its descendant, and also an answer that names no pid or more than one, at once, failing the run ("refused MCP client pid N" for a foreign pid, "cannot tell which process owns the client" when no pid can be named); the listener is closed after the one connection. A reply line over 64 KiB fails the run. One run deadline (typed run: the dumps' time plus 60 s; feed run: 300 s, restarted at every key stop; a debug build honours `STAND_SLACK_SECS` for both) is checked before every chunk read and bounds its socket timeout, so a reply that never ends, even one byte at a time with no newline, fails too. Every refusal or failure of the peer lookup (a foreign pid, no pid, several pids) fails the run before any command is sent. The emulator is silent when a read waits 20 s (a debug build honours `STAND_SILENCE_SECS`): the run fails with "emulator silent for 20 s", nothing is retried or re-sent, and the caller re-runs the whole scenario, alone, on a quiet host.
  The stand tests (stubs, no real emulator) take one `flock` on `~/work/agent-tmp/.stand-test.lock`, shared by every worktree, so two `cargo test` runs never overlap their stubs; a test waits for the lock.
- **Input script** (`run.in`, one directive per line, `#` starts a comment):

  ```
  seed 78563412        # 4 bytes, written in this order to DS:1D08 at every Randomize return (1462:0EE2); `none` keeps the host-clock seed
  clock vclock         # required; the only clock
  wait 5               # AUTOTYPE -w, 0..60 s
  pace 10              # AUTOTYPE -p, 0.5..10 s (DOSBox-X caps it at 10)
  keys enter 2 enter 1 enter a enter f1 f1 f1 f1   # enter esc space tab bs up down left right f1..f12 a-z A-Z (feed only) 0-9
  dump start 18 every 6 count 18                   # MEMDUMPBIN B800:0000 at start + k*every seconds
  final screens/17.txt # optional: expected decoded text of the last dump (a file under the script's directory)
  memdump DS:44DA 6 bc # optional, repeatable: LEN bytes at SEG:OFF (SEG hex or DS, read once at the first Randomize stop; DS needs a seed) with every dump, kept as dumps/NN.bc; a dump of another size fails the run
  ```

  Keys used so far: enter, digits, letters, uppercase `A` (feed), f1, f2, f3, f4, f8, f9, esc, right and down (typed and feed); the other key names are accepted but untested.
- **Key feed** (`feed`, R38 item 4, KOM-164): VCLOCK.COM holds the script's keys and hands them out when the game reads them, so
  nothing is typed and no key can be dropped during a wait. A feed script has `seed`, `clock vclock`, `feed`, `keys`, and
  optionally `final` and `memdump`; `wait`, `pace` and `dump` are refused, a seed is required, `home` is accepted (typed runs
  refuse it), and `f11` and `f12` are refused, since INT 16h AH=00h never returns them. Each key is the BIOS word: scan code ×
  256 + ASCII (US layout, `stand::key_word`); an uppercase letter is the shifted word, its key's scan code with the uppercase ASCII (`A` = 1E41h, KOM-249), and a typed run refuses it.
  - VCLOCK, with keys: on AH=00h it hands out the next word, adds 1 to `fed` (the word at offset 010F of its segment), and steps the clock
    37 hundredths, as before. It never chains AH=00h to the BIOS. On AH=01h it answers "ready" with the next word, except in
    the `MessageBox` flush (`while KeyPressed do ReadKeyExt`, 0DB6:0940, the only drain loop among the listing's seven
    `Crt.KeyPressed` callers), where it answers "none". VCLOCK recognises the flush by the stack it sees inside
    `Crt.KeyPressed` (1400:02FA, no frame, `int 16h` at 1400:0303): return IP 0305, then the caller's return 0945 in the
    segment 064A paragraphs below Crt's. A read past the last key parks VCLOCK (`sti / jmp $`). Without `feed`, VCLOCK.COM is
    byte for byte the build of every typed recording.
  - The stand: after the first Randomize stop it sets `BP` at Randomize's return and `BPINT 16 00`, which stops at
    `Crt.ReadKey`'s `int 16h` (1400:031A) before every hand-out. At each such stop it reads VCLOCK's segment once, from the
    INT 16h vector (0000:0058), and `fed`, which must equal the number of keys stopped for so far ("key stop missed"
    otherwise). It takes dump k there, the screen after k keys, with the memdumps and `dumps/NN.keys` (`fed`, 2 bytes), and
    sends `RUN`. At the stop where `fed` equals the number of keys, the game asks for one key more than the script holds: that
    is the normal end. The stand takes the last dump, sends no `RUN` at that stop, so VCLOCK never reaches its park, and checks
    `final`. A stop at the AH=00h of Crt's
    Ctrl-Break drain (1400:015A) fails the run.
  - A feed run has no `wait`: the intro's Randomize stop must come within 5 s of the peer check, the default `wait`.
  - The run deadline is a gap of 300 s between key stops (a debug build honours `STAND_SLACK_SECS`); the game's longest waits,
    the restaurant music and a race, are under 2 minutes. "A feed that runs out fails the run": only if a stop was missed can
    the game read past the last key; VCLOCK then parks, no stop comes, and the gap limit fails the run. Each stop stays under the 5 s limit below; `meta.txt` gives
    the longest.
- **Recorded run** (`OUTDIR/record/`, copied under `spec/stand/runs/<name>/` to keep it): `run.in`, `meta.txt` (DOSBox-X version,
  EXE and `VCLOCK.COM` sha256, clock, seed and the seed read before it was set, dump timing (typed runs) or the feed line with the longest stop (feed runs), and the `host:` line `stand` writes itself: hardware model, macOS version, start time and load averages at start and end), `dumps/NN.bin` (the 4000 bytes of the
  page), `screens/NN.txt` (text) and `screens/NN.attrs` (attribute hex). A replay is the same `run.in`. Identical dumps need a **quiet host**: one stand run at a time and nothing heavy running (a run on a host at load about 4 diverged from the recording). `stand run` therefore checks the last screen against the script's `final` file and exits non-zero on a mismatch; a mismatch is re-run alone on a quiet host before it is filed against the spec. Without `final` the run is not checked.
- **Clock and seed** (PR-6): under VCLOCK the time starts 12:00:00.00 on 1991-09-27 and advances 37 hundredths per key read
  (INT 16h AH=00h). The seed is set at both Randomize returns, found by address; the host clock does not matter. A seeded run sends
  `BPINT 21 2C` as its first command, right after the peer check (whose `lsof` lists only the emulator and its descendants,
  not every process), because the intro's Randomize comes soon after the game starts. The first stop at
  Randomize's INT 21h (IP 0ED8) gives the code segment; `stand` then deletes that breakpoint, sets `BP` at Randomize's `retf`
  and sends `RUN`. Apart from the `RUN` right after `BPINT`, it sends `RUN` only at a stop at a breakpoint it set (two equal `CS:IP` readings of the running game are
  not a stop: Crt.Delay's inner loop at 1400:02BE-02C3 gives them). The run fails if that first stop is not seen within
  `wait` seconds of the peer check, and a seeded run fails with fewer than two Randomize hits (0AB6:0861 at the intro's
  start, 0AB6:0C42 at its end; KOM-123). meta.txt records the peer check's time, when `BPINT` was sent and when the first
  stop was seen. No game day passes
  while the player is idle, and the per-key-read step is not yet confirmed by the owner (KOM-62).
- **Debugger stops** stay about 1 s; `stand` aborts a run whose stop lasts over 5 s (long stops are correlated with lost keys; the
  cause is not shown). In a typed run the first dumps (title animation) depend on timing, so a script starts its dumps after it; a feed run's dumps
  are taken at key reads and do not.
- **Cleanup:** `stand` kills only the processes it started, never `pkill dosbox-x`. If the watcher was also lost, run
  `stand cleanup OUTDIR`.
- **Remake:** its own test runner, once the architecture names one.
