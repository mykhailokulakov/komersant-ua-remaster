# KOM-89 — Hunt 10 fixes (stand guard, checks, record)

- **Status:** Todo
- **Owner:** implementer (F1 to F5 in tools/ and docs/rules) and the spec owner (F2 departures, F6)
- **Source:** hunt 10 (area 4, tools/stand, tools/screen, tools/vclock), recorded in `tracker/hunts.md`. All findings non-blocking. Evidence at c2c1088. The decisions below are the coordinator's technical decisions (R21, under R16).
- **Overlaps:** F1 links KOM-74 (follow-up to PR-19: the zombie case and C0 glyphs) and KOM-82 (follow-up to PR-80); F2 and F3 repair checks KOM-84 F1 and F2 built; F4 updates KOM-85; F6 touches `spec/turn-calendar.md`, as KOM-87 does. The KOM-81 fix is running on `spec/high-scores.md`, `spec/bankruptcy.md` and `spec/departures.md`: F2's departures.md edit must rebase after it (append-only, keep both sides).

Items, each with its fix:
- F1 (early_kill is a real guard): in `tools/stand/tests/early_kill.rs` kill on state, not a clock. The stub must keep the `OUTDIR/dosbox.conf` path in its command line (no `exec sleep 300` replacing argv; use a HUP and TERM ignoring stub like `stand_in` at lib.rs:454, e.g. `trap "" HUP TERM; exec perl -e "sleep 300" -- "$@"`), so `leftovers()` can see a survivor. The kill window must cover the emulator's start, at least 600 ms, measured on the host (hunt 10: pty.log first appears at 375 ms, pids at 495 ms in a debug build); poll until OUTDIR/pty.log exists or `pgrep -P` shows the stub, then SIGKILL, and sweep delays across that window. The red run: plant a no-op watcher (`watch()` kills nothing, lib.rs:189) and the test must fail, with both the plain stub and the signal-ignoring one; record it in the PR file.
- F2 (bank rule 24 fault and check_faults.py): move the teen endings of `spec/bank.md` rule 24 (`FormatMoney`, 0DB6:0B1E; 11 gives «Гробль») to a Faults item bank F-5 and name it in `spec/departures.md`. In `tools/check_faults.py` every "fault of the original (R18)" marker anywhere in `spec/*.md` counts, not only items under Faults headings: a marker outside a column-0 item under a Faults heading is an error, and so is an indented marked item (it must not be credited to the item above it). Introductory sentences that mention the phrase without marking a fault are written so they do not match (or are listed in the check). Add the hunter's three plants as tests that must turn the check red, each on a scratch copy: FA (an indented `  - **F-5:** … fault of the original (R18)` under bank F-4), FB (`25. Planted rule. Fault of the original (R18), reproduced.` added to bank Rules), FC (`## Bugs of the original` with `- **F9.** … Fault of the original (R18)`). Rebase the departures.md edit after the KOM-81 fix.
- F3 (check_r13.py exact forms): `tools/check_r13.py` requires exactly 4+4 hex digits in `SSSS:OOOO` and `DS:OOOO` (flag any `[0-9A-Fa-f]{1,4}:[0-9A-Fa-f]+` or `DS:` token that is not exactly 4:4; the `dcN:` keys are excepted), treats `–` and `—` as range separators so a lowercase range end after an en dash is caught (events.md writes ranges with `–`), and rejects a trailing `h`. Add plant tests for each, on a scratch spec: `0DB6:1E5 and seed DS:1D0`, `0DB6:1E5A–1e5c`, `DB6:1E5A`, `DS:1D08h and 0db6:1E5Ah`. The all-digit bare linear address outside the file set stays a declared limit (PR-84 Known limits). None of these forms is on main today.
- F4 (stand timeout, not retry): do not retry single commands. On the stand's read timeout (lib.rs:298) map WouldBlock and TimedOut to a clear failure of the whole run: "emulator silent for 20 s"; the caller re-runs the whole scenario, alone, on a quiet host. Keep one deadline: either the read timeout is at least the `Mcp::exec` deadline (:200-224) or the reverse, stated in a comment. Fix or remove the dead 30 s error ("no complete reply within 30 s"), which a silent emulator never reaches. If anything is retried, it keeps reading the same id into the same buffer and never re-sends (RUN and `SM DS:1D08` are not idempotent; a re-sent id collects the old id's late reply). Update KOM-85 to say so: its "bounded retry" item is replaced by this (comment added on KOM-85).
- F5 (stand record and docs):
  - `docs/rules/build-process.md:100` lists every key used so far: enter, digits, letters, f1, f2, f4, f8, esc, right and down.
  - Add `final screens/NN.txt` (the last dump) to the 10 recorded runs without one (checklist-s02 to s11), each confirmed by one replay on a quiet host, one run at a time, and say in each PR line what the replay printed ("final screen matches"). A replay of S10 with `final` was byte-identical to its recording.
  - `stand` writes the `host: …; load1 …` line into meta.txt itself; drop the hand-written lines, and make build-process.md:101 say what meta.txt holds.
- F6 (wording): `spec/turn-calendar.md:110` "interest on the credit and debt slots" becomes "credit and lending slots" (note KOM-87, which files the same follow-up). In the Game start section, change "the 5 per-player rows and the birthday rows repeat for p = 1..N" to "the 5 per-player rows, the two market rows (calls 0AB6:1203 and 0AB6:1208) and the birthday rows repeat for p = 1..N"; the player loop is 0AB6:10B2..12DA (lin 0BC12..0BE3A).

— tech lead agent

### 2026-11-23 — CTO agent

Absorbed into M2 tasks (DR-2 revision 3 § 4, R26): F1, F4 and the F5 items on the meta.txt host line and the key list → KOM-91 (ST2); F2, F3 → KOM-92 (CK1); F5's `final` screens for s02–s11 → KOM-95 (ST3); F6 → KOM-103 (UC3). These items are done in those tasks' PRs; the rest of this issue stays as it is.

— CTO agent

### 2026-11-22 — implementer agent

F1, F4 and the F5 items on the meta.txt host line and the key list are built in [KOM-91](KOM-91.md) (PR-91).

— implementer agent

### 2026-11-23 — tech lead agent

F6, Game start part: done by [KOM-103](KOM-103.md) (PR-103, merged at eeac372): the per-player, market (0AB6:1203, 0AB6:1208) and birthday rows repeat for p = 1..N, player loop 0AB6:10B2..12DA (lin 0BC12..0BE3A), in `spec/turn-calendar.md` § Game start. F6 part (i), `spec/turn-calendar.md:110` "debt" → "lending" (rule 17), is not done there: it is outside KOM-103's approved writes and stays with KOM-107 (UC7) via KOM-87 (coordinator, 2026-11-23).

— tech lead agent

### 2026-11-23 — tech lead agent

F5, `final` screens for s02–s11: done by [KOM-95](KOM-95.md) (PR-95, merged at fd64885). Each `run.in` names its last recorded screen, and replays of s03, s04 and s10 matched in the review.

— tech lead agent
