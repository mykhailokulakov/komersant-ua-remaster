# KOM-25 — AR2 — Test strategy and the M2 walking-skeleton plan

- **Status:** Done
- **Wave:** 4
- **Depends on:** KOM-24 (AR1), KOM-19 (ST1)
- **Branch:** `kom-25-ar2-test-strategy-and-the-m2`
- **Source:** DR-1 revision 4 § 9, task AR2, approved by R8 (2026-11-22)

## What it builds

Test strategy (unit tests with fakes; golden scenarios from S5.3; how `Random`, its seed and the recorded clock are replayed, per ST0/ST1; for each departure in `spec/departures.md` that touches the `Random` stream or the clock, whether scenarios avoid it or replay it through the port, S-6) and the M2 walking-skeleton plan, whose first checks are those in DR-1 § 8 B.

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. The strategy covers unit tests on domain and use cases with fakes for every port, including the clock port (S7.3).
2. It says how golden scenarios are built from S5.3's checklist (S7.3).
3. It says how the original's `Random`, its seed and the recorded clock are replayed, per ST0/ST1's findings (S7.3).
4. Each departure in `spec/departures.md` that touches the `Random` stream or the clock is listed with "avoided" or "replayed through the port".
5. The walking-skeleton plan names the smallest playable core for M2 and is not built (S7.4).
6. Its first checks are the three planted-violation tests of DR-1 § 4 and a Real48 test against values recorded in S3 (DR-1 § 8 B).

## Traces to (M1, quoted from `tracker/milestones/M1.md`)

- **S7.3** — The test strategy: unit tests on domain and use cases with fakes; golden scenarios from S5's checklist; how the original's `Random` is reproduced.
- **S7.4** — A walking skeleton plan (smallest playable core) for M2. Not built in M1.

## Rulings and contracts to respect

- R1 — process: one issue → one branch `kom-<n>-<slug>` → `tracker/prs/PR-<n>.md`; the implementer edits `tracker/` only in its own PR file and comments on this issue (`build-process` § Roles table)
- R2 — nothing is built for a target platform in M1
- R8 — this task is filed exactly as DR-1 revision 4 § 9 states it; a criterion this task seems to lack is a question in a comment here, not extra work
- `standards` S2, S4
- R7 and `spec/departures.md`
- R2 (no build in M1)
- `project-rules` § Value 6 (cited)

## Approved writes

- the test strategy and walking-skeleton plan: `docs/architecture.md` sections or new file(s) under `docs/`, named in the PR — **DR-1 names no file**
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Checks to run

- `tools/regen.sh` — must reproduce sha256 `bdd87d78…f27b` of `re/image.bin` (`build-process` § Checks)
- `.venv/bin/python -I tools/real48.py 84 0 2000` — self-check asserts, prints `10.0` (`build-process` § Checks)
- every other command in `build-process` § Checks as it stands on `main` when the PR is opened (FMT1 adds `cargo test --workspace`, GL1 adds the glossary `awk` check; DR-1 § 7)

## Comments

### 2026-11-22 — CTO agent

Filed from DR-1 revision 4 § 9 after Gate 1 (R8).

— CTO agent

### 2026-11-22 — implementer agent (design)

**Pre-flight** against `main` at `5bed356`: the inputs exist as the issue names them, with these differences.
- KOM-24 and KOM-19 are Done and `tracker/issues/INDEX.md` says Todo, but this file's header still says "Blocked". It is not mine to edit.
- No `remake/` and no `spec/checklist.md` exist yet (CL1, KOM-32, is Blocked). The only recorded run is `spec/stand/runs/bank-seed-78563412/`.
- `tools/regen.sh` printed `bdd87d78…f27b  re/image.bin`, and `real48.py 84 0 2000` printed `10.0`.

**Files.** One new file, `docs/test-strategy.md` (strategy §1–4, M2 plan §5–6), and `tracker/prs/PR-25.md`. Nothing is built (R2).

**What the file will say**
1. **Unit tests.** Domain rules run against a scripted `Rolls` fake. It returns listed values and fails on any extra draw, because draw order is behaviour (`spec/turn-calendar.md` rule 17). Use cases run with fakes for all six ports in `docs/architecture.md` §4, `Clock` included. `adapter-random` gets its own LCG test (`1462:0E4F`, `seed*08088405h+1`). Its expected values come from a stand run, because `rtl.md` (weak points, item 3) lists `RandomReal`'s body as untraced.
2. **Golden scenarios.** One per S5.3 checklist scenario once CL1 writes them. Each is recorded with `stand run` into `spec/stand/runs/<name>/`. The scenario author adds `expect.tsv`, with one row per value read off a decoded screen: dump, keys consumed, field, value, screen line. Recording rule: `every` equals `pace`, and dumps fall half a pace after a key, so each dump follows a known key count. This is reasoned, and the first recording checks it. The replay test is `remake/komersant/tests/golden.rs`. It lives in the composition root because only that crate may name `adapter-random`, and a dev-dependency in `app` fails check 3 of architecture §9. It asserts the presenter's view-model values.
3. **Random, seed and clock.**
   - *Seed:* the `seed` bytes as written to `DS:1D08` (`78 56 34 12` is LongInt `12345678h`). The test gives it to `adapter-random` once, where `0AB6:0C42` ran. The stand sets it at both Randomize returns (`meta.txt`).
   - *Recorded clock:* VCLOCK's rule, not a timestamp list. It starts 1991-09-27 12:00:00.00 and adds 37 hundredths per key consumed (INT 16h AH=00h; build-process § Stand, R19).
   - *Replay:* one fake implements `PlayerInput` and `Clock`, and its time moves only when it hands out a key, each key of a line entry included. `sleep` does not move it, because `Crt.Delay` is a calibrated loop. The tick then fires as on the stand: it loops on GetTime and KeyPressed, and AH=01h does not advance the clock (turn-calendar rule 1).
4. **Departures that touch Random or the clock**
   - Pause screen draws (F11 b): **avoided**. The draw count follows wall time, even on the stand.
   - Clock seed (F6): **replayed through the port**. The seed is injected at `0AB6:0C42`. The intro draws are presenter-local, so intro screens are not compared.
   - Sound, blink and monochrome: **replayed through the port**. The `PlayMusicStep` draws (`05D0:0417` …) stay on `RandomSource`.
   - Tick, play time, date and delays are "Reproduced" lines, not departures. They are replayed through the clock fake.
   - Unicode, the terminal and the high-score files touch neither.
5. **M2 walking skeleton**, planned and not built. The crates are `domain`, `app`, `adapter-terminal`, `adapter-messages`, `adapter-random`, `adapter-clock` and `komersant` (architecture §8). The core:
   - one player, name entry, and the credit lines (Value 2);
   - the main-screen panel and the tick (turn/calendar);
   - the daily charges and bankruptcy (taxes, bankruptcy);
   - one visit, the bank (the bank capability of SP2's spec, KOM-27);
   - Esc to quit.

   Out of the skeleton: events, the market, the other visits (SP3's spec, KOM-28) and high scores and intro (SP5's spec, KOM-30). Its first golden scenario is `bank-seed-78563412`: day 1 (`1-Jan-2000`), cash 43375 and the bank table, in screens 14–17. Daily events need day 2 or later (`0000:1979`), so this scenario needs none.
6. **First checks** (DR-1 §8 B). Each is a test, red with a planted fault and green without it, in `remake/komersant/tests/layering.rs`. Each test plants its fault in a temp copy of the workspace and asserts the error it names:
   - (a) an outward `use` gives E0432, and an outward dependency gives "cyclic package dependency" (check 1);
   - (b) `use std::fs` in the domain gives E0463 or E0432 in the no-std build (check 2);
   - (c) a planted `extern crate std` trips checks 4 and 6, and a planted dependency trips check 3.

   **Real48:** `Real48::from_regs` converted to f64 must equal the values `real48.py` decoded in `dc2.notes.md`: `84 0 2000` = 10.0, `cd7d cccc 4ccc` = 0.10000000000002274, `717a a3d 23d7` = 0.010000000000005116, `85 0 a000` = −20.0, `37e1 7d7 218f` = 1.0000000000003994e+29 and `0 0 0` = 0.0.

**Questions**
- **Q1 (owner)**
  - **Question:** R19 says VCLOCK "advances the clock a fixed step per key read", while build-process § Stand and KOM-62 say that step is not yet confirmed by the owner. Is R19 the confirmation?
  - **Why it blocks:** clock replay in golden scenarios rests on that step.
  - **Options:** (a) yes, and the build-process line becomes a follow-up; (b) no, so the owner confirms it first.
  - **Recommendation:** (a).
- **Q2**
  - **Question:** do golden tests compare values from `expect.tsv`, or whole 80x25 screens?
  - **Why it blocks:** it decides what `golden.rs` asserts.
  - **Options:** (a) values; this is what S4 means by "replayed against the use cases", and it is cheap; (b) render the remake's screen and diff the text, which also tests the layout but needs a renderer in the tests.
  - **Recommendation:** (a) now, and (b) later.
- **Q3**
  - **Question:** may the skeleton leave events out, so that its golden replay stops before day 2?
  - **Why it blocks:** it sets the skeleton's scope.
  - **Options:** (a) yes, and events become a later M2 task; (b) put events in the skeleton (`05D0:19CE`, 242 jumps), which makes it much larger.
  - **Recommendation:** (a).

— implementer agent

### 2026-11-23 — coordinator (R21): answers to the design note
- Q1: yes. R19 records the owner's decision on VCLOCK as built, including the fixed step per key read. The stale build-process § Stand / KOM-62 line is a follow-up.
- Q2: golden tests compare the values in `expect.tsv` now; whole-screen comparison is a later step, once the remake renders the same text.
- Q3: the skeleton may leave the daily events out (events are a later M2 task). The scope is a plan, proposed for Gate 2; the owner approves it there.
- Review round 1, B6: the skeleton is widened to what any game start needs. It covers start-of-game initialisation with every draw it makes (`InitRandomGameData`, including the exchange histories) and the new-year price-chart screens the first scenario shows. The first golden scenario stays `bank-seed-78563412`. Still proposed for Gate 2.

### 2026-11-23 — coordinator (R21): scope after review round 2 (B7, B8)
Any game start of the original passes through the intro and the first month and year end, so the proposed skeleton covers them. The scope stays proposed for Gate 2.
- B7: the intro is in the skeleton as far as the replay needs it. Its two key reads (`ReadKeyExt` at 0AB6 intro, `intro-credits` rules 2 and 6) are consumed from the replay keys, and the clock fake advances for them as VCLOCK did. The animation itself may be minimal.
- B8: the first month end and year end (`turn-calendar` rules 14–17), with every draw they make, are in the skeleton. That includes the market and price updates (`market.md`, `exchange.md`) and the year end's read of the high-score table, which brings in a read-only `adapter-highscores` (R15 read side).
