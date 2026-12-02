# DR-2 — How the M2 walking skeleton is built

**Status: Final, revision 3, 2026-11-23. Approved by R26** (`tracker/rulings.md`, 914c38b). The 21 tasks of § 4 are filed
as issues (§ 4 gives each task's number).

Revision history: revision 1 (2026-11-23, 3912e2d, first draft); revision 2 (2026-11-23, c2bc258, the architect's review under R23,
R24, R25, hunt 11); revision 3 (2026-11-23, final, R26).

## Revision 3 — what changed and why (R26)

- **R26 approves** the 21 tasks and the M2 stories as written, and answers Q3 "skip for now" with the round-3 correction B8:
  `ComputeScore` stays inside `turn-calendar.md` 16.2, because it rewrites `oil_price_bc[p]`, which feeds the next year's
  interest rates. Only the table insert, the display and the `.rec` write are skipped. § 7 now gives R26's answer.
- **UC7** gains a unit test for the kept `ComputeScore` call.
- **Filed.** § 4 gives each task its issue number: SK1 is KOM-58, and the others are KOM-91 to KOM-110 in wave order.

## Revision 2 — what changed and why (architect review, R24, R25, hunt 11)

- **Platform (B7, R24, R25).** Q2 is gone: R24 answers it (this Mac only; no cross-compiling, packaging or Windows trial). R25
  keeps `x86_64-unknown-none` as check 2's compile target only (B1); nothing runs or ships there. SK1 now writes the two
  binding lines that still named Windows (`docs/test-strategy.md:149`, `docs/architecture.md:104-105`).
- **`alloc` and the fakes (B2, coordinator decision under R21).** `domain` and `app` may use `alloc`. Check 6 allows exactly one
  line, `extern crate alloc;`, and every other `extern` stays a hit. Fakes live in each crate's integration tests (`tests/`), not
  in `#[cfg(test)]` modules, which cannot reach `std` in a `#![no_std]` crate without an `extern` line. § 3 and SK1 are updated.
- **Order (B3).** UC7 now depends on UC1, RP1 and HS1. UC8 and UC9 depend on UC7, because their golden stages replay through
  the first month end and year end. The critical path is now 10 agent-days.
- **UC8 citations (B4).** `bank.md` 22 (the secretary) is dropped. `turn-calendar.md` 10 (holiday gate) and `car.md` C3, C4
  are added: the bank's car-trouble draw can call `CarBreakdown`, so it is in the skeleton (§ 1).
- **Q3 widened (B5)** to every step that inserts, shows or writes high scores (quit, one-player bankruptcy, the `year_number > 0`
  year end of `turn-calendar.md` 16.2, F8) and to the other main-loop keys of rule 12. One answer is recommended.
- **Golden stages by key count (B6).** ST3 records into a new run directory and keeps the M1 run. Stages and M2 S5.1 are
  defined by keys consumed, not by screen numbers.
- **Hunt 11 (KOM-90).** F2 (the stand's peer check) goes to ST2. F3 (one shared `printable()` filter, which takes in KOM-63 F4)
  goes to CK1. F4 (the `.REC` failure rules) goes to HS1. HS1 and TU1 now depend on CK1. KOM-63 F6 is resolved (hunt 11), so
  CK1 drops it.
- **Non-blocking items.** N1 to N11 are applied (the new task RL2 answers N1), and N12 is a filing step in Q1. Details are in
  § 8. The task count is 21.

## 1 · Scope

R22 item 1, quoted exactly:

> "Approve": the M2 scope is the walking skeleton of `docs/test-strategy.md` § 5 as written (intro key reads, one player with
> name entry, main screen and day tick, the first month and year end, daily charges, bankruptcy, the bank, reading old high
> scores, Esc to quit). Events and the other visits come later in M2.

This record plans that skeleton and nothing more. "Daily charges" is read as § 5 maps it: `taxes.md` 1–10 at the month end and
the hospital bill of tick step 4.3. The bank's gates include the car-trouble draw, which can call `CarBreakdown` (`car.md` C3).
That routine is part of the bank's own path, and leaving it out would change gameplay, so UC8 builds it. The pre-M2 wave of R22
item 2 is merged (KOM-84 Done; KOM-69 F6 at `9b3b44b`; KOM-71 at `08ed119`; the KOM-81 spec part at `86f8bfd`). The work
after the skeleton is named in § 4 wave 6, and a revision of this record plans it once the skeleton runs.

## 2 · Done for M2 (the skeleton)

The skeleton builds and runs on this Mac (R24), and `cargo test -p komersant --test golden` passes the new aligned
recording of `bank-seed-78563412` (ST3) and the checklist scenarios that stay inside the skeleton, **S1, S2, S3 and S10**
(`spec/checklist.md`). S4 to S8 and S11 need visits outside the skeleton. S9 needs F8's display (R26). The criteria are the
M2 stories S1 to S5.

## 3 · Choices this plan makes (R16 and the coordinator's B2 decision)

- **Fakes and `alloc` (B2).** Options considered: (a) fakes in `#[cfg(test)]` modules, which fails, because a `#![no_std]` crate
  needs `extern crate std;` for them and check 6 flags it; (b) core-only fakes over fixed arrays, which are awkward for view
  models and names; (c) integration tests in `remake/{domain,app}/tests/` with `std`, plus `alloc` in the crates. **(c) is
  taken.** `domain` and `app` declare `extern crate alloc;`, and check 6 allows exactly that line. The scripted `Rolls` fake is in
  `remake/domain/tests/support/`, and the port fakes are in `remake/app/tests/support/`. They test only the `pub` API. A shared
  fakes crate would fail check 3 as a dev-dependency.
- **Golden wiring (N7).** `remake/komersant/tests/golden.rs` uses the real `adapter-random`, the real `adapter-highscores` on a
  copy of `original/COMERS00.REC`, the replay fake, a recording `Presenter` and an id-recording `Messages` fake. Values are
  compared from view models.
- **Golden stages (B6).** There is one `#[test]` per stage, `#[ignore]`d until the task named in § 4 removes the attribute. Keys
  are counted as the original reads them, from the first key of `run.in`. The `bank-seed` stages are: keys 1–7 (intro reads,
  welcome answer, player count, name), keys 8–10 (year-change screens, 1999 box, main screen) and key 11 (bank). The other
  stages are checklist S1, S2, S3 and S10. M2 S5.1 requires that no stage stays ignored.
- **Daily events.** Tick step 4.8 (`turn-calendar.md` 4) calls nothing until EV1. No golden stage reaches day 2.
- **Player count (N11).** The prompt keeps accepting 1 to 5 (`intro-credits.md` 10), and per-player rows repeat for each player.
  Turn order comes from UC4 and UC7 (`turn-calendar.md` 18). Only one-player play is golden-tested.

## 4 · Task list in waves (filed as `tracker/issues/KOM-<n>.md` only after the ruling)

Each task is about one agent-day. "Rules" are `spec/` files and rule numbers unless another file is named. Tests: **U** unit
tests with fakes, **G** golden stage enabled. Every code task passes `build-process` § Checks, and checks 1–6 apply once SK1
is merged.

### Wave 1 — skeleton and stand (parallel)

| id | goal | depends | rules | tests | approved writes | absorbs |
|---|---|---|---|---|---|---|
| SK1 (KOM-58) | Crates of `architecture.md` § 8 under `remake/`, empty, with `extern crate alloc;`; `x86_64-unknown-none` as check 2's target only (R25); checks 1–6 in § Checks, with check 6 amended for `alloc`; planted-violation tests | — | `docs/architecture.md` § 8, § 9; `docs/test-strategy.md` § 6.2; R24, R25 | U: `layering.rs` (a) outward `use` gives `E0432`, an outward manifest dependency gives `cyclic package dependency`; (b) `use std::fs` in `domain` gives `E0463`/`E0432` in check 2; (c) `extern crate std;` fails check 2 and hits check 6, `extern crate alloc as a;` and `extern "C"` hit check 6, `extern crate alloc;` alone does not, and a planted `domain` dependency changes check 3's output. Each check passes on the unplanted copy | `Cargo.toml` (members); `remake/*/Cargo.toml`, `remake/*/src/lib.rs`, `remake/komersant/src/main.rs`; `remake/komersant/tests/layering.rs`; `docs/rules/build-process.md` § Checks; `docs/component-versions.md`; `docs/architecture.md` § 9 and lines 104-105; `docs/test-strategy.md:149` | KOM-58; KOM-63 F2 |
| ST2 (KOM-91) | The stand accepts only its own emulator, fails a silent run cleanly, and its kill guard is real | — | `docs/rules/build-process.md` § Stand; R19 | U: a client whose `LOCAL_PEERPID` is not the emulator or its child is refused; `early_kill` goes red with a no-op watcher (plain and signal-ignoring stub); a silent fake emulator fails the run with "emulator silent for 20 s", and nothing is re-sent | `tools/stand/**`; `docs/rules/build-process.md` § Stand | KOM-89 F1, F4, F5 (meta.txt host line, key list); KOM-85 (EAGAIN); KOM-90 F2 |
| CK1 (KOM-92) | One shared `printable()` terminal filter; fault and R13 checks that see every case; the catalogue temp-file fix | — | `bank.md` rule 24 → F-5; `departures.md`; `standards` S5 (R13); `docs/architecture.md` § 6 (filter) | U: `printable()` shows C0, 0x7F, C1 and bidi overrides as `\xNN`, tested with `\x1b]0;pwned\x07` and `\x1b]0;pwned\x07\x1b[2J`; plants FA, FB, FC turn `check_faults` red; the four KOM-89 F3 plants turn `check_r13` red; a symlink at the catalogue temp name is not followed | `tools/printable/**` (new crate), `tools/rec/**`, `tools/catalogue/src/**`, `tools/stand/src/main.rs` (print points), `tools/check_faults.py`, `tools/check_r13.py`, `Cargo.toml` (members), `spec/bank.md`, `spec/departures.md`, `docs/architecture.md` § 6, `.gitignore` | KOM-89 F2, F3; KOM-90 F3 (with KOM-63 F4); KOM-63 F7; KOM-86 (tool items) |

### Wave 2 — replay foundations

| id | goal | depends | rules | tests | approved writes | absorbs |
|---|---|---|---|---|---|---|
| RL1 (KOM-93) | `Real48` in `domain`: byte constructor, `to_f64`, add, subtract, multiply (`u128`), divide, compare, `Round`, `Sqr`, `Ln`, `LongToReal`, as the RTL does | SK1 | `docs/architecture.md` § 2; `re/decomp/rtl.md` (`Ln` `1462:0B66`, `LongToReal` `1462:09B8`, the other Real routines) | U: the six rows of `test-strategy.md` § 6.3; each operation against values decoded by `tools/real48.py`; `Ln` and `Sqr` on the game-start BC formula (`bank.md` 20); `Random(n) + k` through `LongToReal` | `remake/domain/src/real48.rs`, `remake/domain/src/lib.rs`, `remake/domain/tests/**` | — |
| PT1 (KOM-94) | Ports `Presenter`, `PlayerInput`, `HighScoreRepository`, `Messages` and `Clock`, their fakes, and `adapter-clock` | SK1 | `docs/architecture.md` § 4, § 5; `test-strategy.md` § 1 | U: each fake's contract (the `Clock` fake's `sleep` does not move `now()`, and the `PlayerInput` fake fails when keys run out); `adapter-clock`'s `now()` has hundredths, and `sleep(ms)` waits at least `ms` | `remake/app/src/ports/**`, `remake/app/tests/support/**`, `remake/adapter-clock/**` | — |
| ST3 (KOM-95) | First M2 stand recording into a new run directory: confirm the dump-to-key rule; `expect.tsv` for the five golden runs | ST2 | `test-strategy.md` § 2.2–2.4; `checklist.md` S1, S2, S3, S10 | Two runs are identical; each dump's content changes at the predicted key count (the name `a` appears after key 6); rows are transcribed from `screens/NN.txt` with glossary field names and keys consumed | `spec/stand/runs/bank-seed-78563412-aligned/**` (new); `expect.tsv` and the `final` line in `spec/stand/runs/checklist-s01`–`s11`; `docs/test-strategy.md` § 2.3 | KOM-89 F5 (`final` screens s02–s11) |

### Wave 3 — random source, Real48 text, replay harness, two adapters

| id | goal | depends | rules | tests | approved writes | absorbs |
|---|---|---|---|---|---|---|
| RN1 (KOM-96) | `Rolls` in `domain`, `RandomSource` in `app`, and the original LCG in `adapter-random` | RL1, PT1 | `test-strategy.md` § 3; `re/decomp/rtl.md` (`1462:0E4F`, `1462:0E65`); `departures.md` Clock seed | U: from `12345678h` the seeds `CB5B9059h`, `79FFB5BEh`, `D9A484B7h`; `Random(15) = 1` and `Random(7) = 3`; `RandomReal` about 0.794 as exact Real48; `Random(0) = 0`; the scripted fake fails on an extra draw and on an unused one | `remake/domain/src/rolls.rs`, `remake/domain/tests/support/**`, `remake/app/src/ports/random.rs`, `remake/adapter-random/**` | — |
| RL2 (KOM-97) | Real48 text: `StrReal` and `ValReal` as the RTL does, for money output and amount entry | RL1 | `re/decomp/rtl.md` (`StrReal` `1462:13B8`, `ValReal`; the weak points at `rtl.md:126`) | U: `Str(x:6:0)` and `Str(x:0:1)` widths and rounding on panel values (43375, 8.0, -9001.29); `Val` accepts what `ReadRealInRange` accepts and rejects the rest | `remake/domain/src/real48_text.rs`, `remake/domain/tests/**` | — |
| RP1 (KOM-98) | Golden harness: `run.in` and `expect.tsv` reader, replay fake (`PlayerInput` + `Clock`), recording `Presenter`, stages ignored | PT1, ST3 | `test-strategy.md` § 2.4–2.5, § 3; R19 | U: after the two intro keys `now()` is 12:00:00.74 on 1991-09-27; every key of a line entry adds 37 hundredths; `sleep` does not move it; keys running out fails the test with the key count; a malformed `expect.tsv` row is rejected | `remake/komersant/tests/golden.rs`, `remake/komersant/tests/support/**`; `docs/test-strategy.md` (KOM-79 answers) | KOM-79 |
| HS1 (KOM-99) | `adapter-highscores`, read side: `COMERSnn.REC` to the domain table, names through `printable()` | PT1, CK1 | `high-scores.md` 10, 11, 12, 16; `formats.md` § .REC; R15; `departures.md` High-score files | U: `COMERS00.REC` gives the 12 rows and three empty rows of checklist S9; a name `\x1b]0;pwned\x07` comes out with no control byte; the file name for n = 0, 9, 10; a missing, short or damaged file gives the rule KOM-90 F4 writes | `remake/adapter-highscores/**`, `remake/domain/src/high_scores.rs`, `tools/rec/**`, `spec/formats.md`, `spec/high-scores.md` | KOM-35; KOM-90 F4 |
| MS1 (KOM-100) | `adapter-messages`: id plus parameters to Ukrainian text from `spec/catalogue/*.tsv` | PT1 | `docs/architecture.md` § 6; `standards` S6; Value 2 (credits verbatim) | U: all 714 ids load; the skeleton's ids return the `uk` column; parameters are substituted; an unknown id is an error, not a panic; credit lines equal the source | `remake/adapter-messages/**`, `remake/app/src/messages.rs` | — |

### Wave 4 — the skeleton's use cases, in dependency order

| id | goal | depends | rules | tests | approved writes | absorbs |
|---|---|---|---|---|---|---|
| UC1 (KOM-101) | Intro key reads and `sound_on`; title and registration: frame, credits, notice, welcome draw, player count, names | RN1, RP1 | `intro-credits.md` 2, 6–11, fault 1 (R18) | U: Del as the second key gives `sound_on = 0`; `RandomReal < 0.05` shows both welcome boxes; `6 0 7 8` consume no draw; the name window takes 10 letters; the credit ids stay on screen. G: `bank-seed` keys 1–7 | `remake/app/src/registration.rs`, `remake/app/tests/**`, `remake/komersant/tests/golden.rs` | KOM-75 (intro and high-score wording) |
| UC2 (KOM-102) | `UpdateCarHouseMarket` and `UpdateMarketPrices` as domain rules with their draws | RN1 | `market.md` 11–21 | U: `catalogue_size` 7 makes 28 draws (4M + max(0, M − 7)); `month = 12` makes 5 draws with the land reset; the branches above 800.0 and below 150.0; the 16-bit `month * 20` | `remake/domain/src/market.rs`, `remake/domain/tests/**` | — |
| UC3 (KOM-103) | Game start: `InitRandomGameData`, draws 2–76 in order | UC2 | `turn-calendar.md` § Game start, 27; `taxes.md` 12; `bank.md` 16, 20; `market.md` 20, 21; `exchange.md` 24 | U: 75 scripted values give each state field; one value fewer or more fails; with two players the per-player, market and birthday rows repeat | `remake/domain/src/**` (start state), `remake/domain/tests/**`, `remake/app/src/start_game.rs`; `spec/turn-calendar.md` § Game start; `re/symbols.tsv:92` | KOM-89 F6; KOM-86 (spec items) |
| UC4 (KOM-104) | Bankruptcy and the poor-player tip | UC3, RL2 | `bankruptcy.md` 1–15, faults 1–3; `turn-calendar.md` 4.9, 6, 13, 18; `bank.md` 24 | U: `Random(2)` gives the ratio 2 or 3; `Random(30)` is drawn once; collapse avoided and not avoided; each 2-s wait adds 2 to the origin; the box amount is printed as in checklist S11 («-  9001 Гробль»); a one-player bankruptcy ends the game (R26) | `remake/domain/src/bankruptcy.rs`, `remake/domain/src/money.rs`, `remake/app/src/bankruptcy.rs`, `remake/*/tests/**` | — |
| UC5 (KOM-105) | Monthly charges | UC3 | `taxes.md` 1–10, fault 1 | U: `month_number = 0` skips everything; income tax applies only to profit; the house bill comes in months 3, 6, 9, 12 and the land bill in 4, 8, 12; oil floors at 0.0; the result may go negative | `remake/domain/src/taxes.rs`, `remake/domain/tests/**` | — |
| UC6 (KOM-106) | Main screen: the tick, panel, speed toggle, score per tick, hospital bill, maturities, play clock; the other keys per R26 | UC3, UC4 | `turn-calendar.md` 1–5, 7–9, 12, 20–23 (4.8 calls nothing, § 3); `bank.md` 17, 18, 21, 24; `high-scores.md` 1–6 | U (`Clock` fake): a day passes only on an even second unlike the last; Home toggles 2 and 1; no catch-up; weekday 8 becomes 1; a maturity below 0.0 runs bankruptcy and returns; the panel's fields and money format; each Q3 key costs no draw and no game time | `remake/domain/src/calendar.rs`, `remake/domain/src/bank.rs`, `remake/domain/src/high_scores.rs`, `remake/app/src/main_screen.rs`, `remake/*/tests/**` | — |
| UC7 (KOM-107) | Month end and year end: charges call, calendar, `NewYearScreen` with charts and the 1999 box, score-table load, interest, rates, price updates, history entries | UC1, UC2, UC5, UC6, RP1, HS1 | `turn-calendar.md` 14–17 (16.2 per R26); `bank.md` 13–15; `market.md` 11, 15; `exchange.md` 23, 26–30; `intro-credits.md` 12; `high-scores.md` 9, 12, 15 | U: the first call skips charges; rule 17's draw order (four `RandomReal`, then 0.7, then 0.75); `year_number = 0` skips the score steps; with `year_number = 1`, 16.2 adds the play time and calls `ComputeScore` once (the scripted fake sees its rolls, and `oil_price_bc[p]` is rewritten), and it inserts, shows and writes nothing (R26); the 1999 box adds 2; `LoadScoreTable(year_number − 1)` goes through the port. G: `bank-seed` keys 8–10, S1, S2 | `remake/domain/src/calendar.rs`, `remake/app/src/month_end.rs`, `remake/*/tests/**`, `remake/komersant/tests/golden.rs`; `spec/turn-calendar.md` rule 17 wording | KOM-47; KOM-87 |
| UC8 (KOM-108) | Bank visit: table, gates (holiday, no car, car trouble and `CarBreakdown`), borrow, lend, term, rate rise | UC7, RL2 | `bank.md` 1–12, 24; `turn-calendar.md` 10; `car.md` C3, C4 | U: the day-1 and Sunday gates end the visit with no draw; holiday and no-car gates; the car-trouble draw is made first and a hit runs `CarBreakdown`; refusal; amount and term ranges; slot update; the `credit_rate_percent` rise. G: `bank-seed` key 11, S3 | `remake/domain/src/bank.rs`, `remake/domain/src/car.rs`, `remake/app/src/bank_visit.rs`, `remake/*/tests/**`, `remake/komersant/tests/golden.rs`; `spec/bank.md` wording | KOM-76; KOM-88 |
| UC9 (KOM-109) | Esc to quit | UC7 | `turn-calendar.md` 19; `intro-credits.md` 17 (to the display, R26) | U: the box carries the name; `1` ends the game; any other key clears `quit_flag` and play goes on; no draw. G: S10 | `remake/app/src/quit.rs`, `remake/app/tests/**`, `remake/komersant/tests/golden.rs` | KOM-75 (`quit_flag` address) |

### Wave 5 — it runs on this Mac

| id | goal | depends | rules | tests | approved writes | absorbs |
|---|---|---|---|---|---|---|
| TU1 (KOM-110) | `adapter-terminal` on crossterm 0.29 and the composition root: the skeleton playable in a macOS terminal in Ukrainian | MS1, HS1, CK1, UC1, UC7–UC9 | `docs/architecture.md` § 6, § 7; `departures.md` Unicode, Terminal or window, Clock seed, Sound; R24 | U: crossterm keys map to the original's codes (F1 `BBh` … F10 `C4h`, Home `C7h`, Del `D3h`, Esc); a view model renders into an 80 × 25 buffer; all output goes through `printable()`. Manual: M2 S4.1 and S4.2 on this Mac, recorded in the PR | `remake/adapter-terminal/**`, `remake/komersant/src/**`, `docs/component-versions.md` | — |

### Wave 6 — first task after the skeleton (R22 item 4; detailed in the next revision)

| id | goal |
|---|---|
| EV1 | Model the daily events' draws (`05D0:19CE`, tick step 4.8) so that golden replays can go past day 1. Absorbs the events part of KOM-70. |

**Count: 21 tasks** (wave 1: 3, wave 2: 3, wave 3: 5, wave 4: 9, wave 5: 1), plus EV1 named. **Critical path:** SK1 → RL1 →
RN1 → UC2 → UC3 → UC4 → UC6 → UC7 → UC8 → TU1, **10 agent-days**. The stand branch ST2 → ST3 → RP1 → UC1 ends on day 4 and
has slack until UC7 needs it. **Shared files:** the wave-4 tasks add modules to `remake/domain/src/lib.rs` and
`remake/app/src/lib.rs` and re-enable stages in `golden.rs`; whichever merges second rebases. CK1 and ST2 both touch
`tools/stand`; ST2 rebases on CK1. **Not absorbed:** KOM-39, KOM-78 and the races and casino part of KOM-70 wait for their
visits, and the (c) list of the M1 report stays any-time.

**Traceability.** M2 S1: SK1 · S2.1 RL1, RL2 · S2.2 RN1 · S2.3 ST3 · S3: UC1–UC9 (with RP1, HS1, MS1) · S4: TU1 · S5: RP1 and
the G stages of UC1, UC7, UC8, UC9. No task adds a criterion.

## 5 · Process

As `docs/rules/build-process.md`, R22 item 4 and R23: every code task posts a design note and gets two-lens review rounds (spec
lens and quality lens), each lens run by its own reviewer agent, separate from the tech lead and the implementer. A hunt runs
once per 3 merges (R9). ST3 changes only recordings and docs, so it gets one review round with one lens, run by a separate
reviewer. QA records the runs and does not review them. Commits use the role identities (R20). Faults of the original stay
reproduced (R18, R22 item 3).

## 6 · Risks

- **Real48 exactness.** If `Ln`, `Sqr` or `StrReal` differ in the last bit or digit, BC, `oil_usage` and the panel drift. RL1 and
  RL2 test against `real48.py`; UC7's golden stage is the final check.
- **Day 1 only.** No golden stage passes day 1 until EV1, so later ticks, month ends and the bank's borrow and lend paths have
  unit tests only.
- **Dump alignment.** The § 2.3 rule is reasoned, not run. If ST3 refutes it, expect rows fall back to one dump at a known key
  count, as the CL runs did.
- **Late spec errors.** Golden stages will find spec errors that the CL runs could not see. Each one becomes a spec fix before
  the code.
- **macOS keys.** The terminal may take F-keys as media keys. TU1 records what works.
- **Usage cost.** 21 code-heavy tasks with separate-reviewer lenses (R23) and about 7 hunts cost more per task than M1 did.

## 7 · Questions for the owner

**Q1, answered by R26 ("Approve").** Do you approve the 21 tasks of § 4 and the M2 stories S1 to S5 (`tracker/milestones/M2.md`) as written?**
Recommendation: yes. The CTO then files exactly that list, with SK1 as KOM-58, and brings `tracker/issues/INDEX.md` up to date
(KOM-69, KOM-71 and KOM-81 still show as Todo there; N12).

**Q3, answered by R26 ("skip for now").** The skeleton ends right after the quit or bankruptcy box. At a later year end it
still runs `ComputeScore` inside `turn-calendar.md` 16.2, because that call rewrites `oil_price_bc[p]`, which feeds the next
year's interest rates; dropping it would change gameplay (review round 3, B8). It skips only the table insert, the display and
the `.rec` write. F8 and the other main-screen keys whose tasks come later (F2, F3, F4, F9, F10, Del, upper-case `A`) are read
and ignored, with no draw and no game time. The high-score task adds all of these later. UC7 carries a unit test for the kept
`ComputeScore` call.

(Q2 is answered by R24.)

## 8 · Challenges and answers

### Architect review (R23) — revision 1 — 2026-11-23

Changes required: 7 blocking items and 12 non-blocking items (`~/work/agent-tmp/dr2-review.md`, at 3912e2d and 57c9ea1).

### CTO answer — revision 2 — 2026-11-23

- **B1:** answered by R25. SK1 uses the target only for check 2.
- **B2:** option (c), by the coordinator's decision (§ 3). Check 6 is amended in SK1, and SK1's planted tests cover both the allowed line and the forbidden ones.
- **B3:** accepted. The new dependencies are in § 4, and the critical path is 10 days.
- **B4:** accepted. UC8 now cites `turn-calendar.md` 10 and `car.md` C3, C4, and § 1 explains why.
- **B5:** accepted. Q3 is widened, with one recommendation.
- **B6:** accepted. ST3 writes a new directory, and the stages are defined by key count (§ 3).
- **B7:** accepted. R24 is cited, Q2 is dropped, and SK1 writes the two stale lines.
- **N1:** `LongToReal` is added to RL1. The new task RL2 builds `StrReal` and `ValReal`.
- **N2:** UC2 drops `exchange.md` 23 and cites `market.md` 11 and 15.
- **N3:** `taxes.md` fault 2 is dropped from UC5. § 1 states what "daily charges" means.
- **N4:** UC1 cites `intro-credits.md` 7 and no longer depends on MS1.
- **N5:** `bank.md` 24 is added to UC4 and UC6.
- **N6:** registration has its own file. PT1 and RN1 write separate paths.
- **N7:** golden uses HS1 (§ 3), and UC7 depends on HS1.
- **N8:** KOM-86 goes to CK1 and UC3, KOM-87 to UC7 and KOM-88 to UC8.
- **N9:** R23 is cited in § 5.
- **N10:** this section, and the options in § 3.
- **N11:** player count is stated in § 3.
- **N12:** handled at filing (Q1).
- **Not applied:** none.

— CTO agent
