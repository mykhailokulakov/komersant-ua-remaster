# M1 report — for the owner's Gate 2 decision

**Date:** 2026-11-23. **State of main:** a068939 (PR-34 merged at 847dbf6). All 34 M1 tasks are Done.
**Checks run on main today:** `tools/regen.sh` reproduces sha256 `bdd87d78…f27b`; the annotate, disasm and real48 self-checks pass;
`cargo test --workspace` passes; `catalogue check` and `catalogue complete` pass with 714 entries (one glossary warning, `ds_0538`);
the glossary awk, `check_globals`, `check_faults` and `check_r13` pass. The tree was clean after the run.

**Summary.** M1 is met except for three criteria that are partly met (S5.1, S5.2, S6.3). Each gap has an open issue. Four of
those issues should be done before M2 code starts. They are small spec and naming fixes.

## 1 M1 criteria against main

| | criterion | verdict | evidence |
|---|---|---|---|
| S1.1 | regen reproduces image and listings | met | `tools/regen.sh`, run today; PR-1, PR-73 |
| S1.2 | each decoder self-checks | met | `--selfcheck` of annotate.py, disasm.py; real48.py asserts; PR-1, PR-44 |
| S1.3 | every far-call target named or `?` with reason | met | `re/symbols.tsv`, `re/decomp/rtl.md` § Open questions; PR-2, PR-21 |
| S2.1 | documented run command, on a copy | met | `tools/stand`, build-process § Stand; PR-6, PR-19, PR-80 |
| S2.2 | runs recorded (keys in, screens out) | met | `tools/screen`; run `spec/stand/runs/bank-seed-78563412`; PR-19 |
| S2.3 | owner approves the emulator | met | R4, R8 (DOSBox-X), R19 (VCLOCK) |
| S3.1–3.4 | every game routine decompiled, constants exact, one globals table, open questions | met | `re/decomp/dc1`–`dc12.*`, `re/globals.tsv` (`check_globals ok`); PR-7 to PR-18, PR-21 |
| S4.1 | .REC format and reader | met | `spec/formats.md`, `tools/rec` (test reads all 10 files, "roma", "BORIS", "24-12-92"); PR-4 |
| S4.2 | COMCASE.CMR | met | `spec/comcase-cmr.md`; PR-5 (one wrong sentence on restaurant rounds, KOM-39) |
| S4.3 | DS typed-constant tables | met | `spec/ds-typed-constants.md`; PR-5, PR-55 |
| S5.1 | spec by capability, every rule cites `seg:off` | **partly met** | all 15 capability files in `spec/`; PR-26 to PR-30. The game start has no spec section yet (it cites `dc8.pas`, KOM-84 F3), and two rules are known wrong (KOM-81) |
| S5.2 | glossary EN/RU/UK, used verbatim | **partly met** | `spec/glossary.md`, awk passes; PR-3, PR-56. About 20 terms the spec uses have no row (day, tick, cash, loan, deposit…: KOM-71, KOM-70, KOM-78), and `debt_*` names mean "lent" (KOM-69 F6) |
| S5.3 | ≥ 10 scenarios verified on the stand | met | `spec/checklist.md`, 11 scenarios, runs `checklist-s01` to `s11`, all match; PR-32, PR-33, PR-34 |
| S6.1 | catalogue of every user-visible string | met | `spec/catalogue/part1`–`3.tsv`, 714 entries; PR-20, PR-48 |
| S6.2 | terms follow glossary, adaptations noted | met | `catalogue check` lint; adaptation notes in the context column; PR-22, PR-23, PR-31 |
| S6.3 | credits kept, translation credit added | **partly met** | credit lines are verbatim. Only the DS-table credit rows are guarded by `check`; the inline ones are not (KOM-57, KOM-63 F3). The translation credit's wording is only in `tracker/prs/PR-22.md` (KOM-22 Q2), because the catalogue holds only original strings. It becomes one of the remake's own messages in M2 |
| S6.4 | no shown string missing | met | `catalogue complete`, PR-31 |
| S7.1 | language chosen from ≤ 3 options | met | `tracker/decisions/DR-1.md` rev 4, R8 (Rust) |
| S7.2 | layers, ports, adapters, dependency rule | met | `docs/architecture.md`; PR-24. § 9 checks enter the build with the first M2 crate (KOM-58) |
| S7.3 | test strategy, golden scenarios, `Random` | met | `docs/test-strategy.md` § 1–4; PR-25 |
| S7.4 | walking-skeleton plan | met | `docs/test-strategy.md` § 5 |

## 2 What M1 delivered

- **Specification.** 15 capability files in `spec/` (turn/calendar, bank, market, exchange, estate, car, events, mafia,
  restaurant, races, casino, taxes, bankruptcy, high scores, intro/credits), plus formats, COMCASE.CMR, DS tables, glossary and
  departures. Each rule cites the original's code address. All of it rests on the full decompile in `re/decomp/`.
- **Ukrainian catalogue.** 714 strings, each with id, address, Russian, Ukrainian and context, in `spec/catalogue/`. They were
  written with the `ukrainian` skill (R6), and the tool checks that the catalogue is complete and passes the lint.
- **Architecture.** Rust (R8). Ports and adapters: a pure `domain` crate, an `app` use-case crate, adapters for terminal,
  messages, random, clock and high scores, and one composition root (`komersant`). The build enforces the dependency rule
  (`docs/architecture.md` § 9).
- **Reference stand.** DOSBox-X runs the unmodified original from a copy. `tools/stand` types keys and `tools/screen` decodes
  screens. VCLOCK (R19) fakes the DOS clock so that every run draws the same random numbers.
- **Random model, settled.** The original's generator is `seed := seed * 08088405h + 1`. The seed is injected at the point
  where the game reseeds (`0AB6:0C42`). The welcome draw and the first fee draws reproduce screen 14 of the recorded run exactly
  (`docs/test-strategy.md` § 3).
- **Checklist.** 11 scenarios. All 11 were run on the stand and all match on everything a screen shows (`spec/checklist.md`).
- **Test strategy.** Unit tests on domain and use cases with fakes, golden replays of recorded stand runs through one
  key-and-clock fake, and the M2 skeleton plan (`docs/test-strategy.md`).

## 3 Open follow-up issues (44 of KOM-35 to KOM-85; 7 are Done)

**(a) Before M2 starts. M2 depends on these.**
- KOM-84: F3, a "Game start" section in `turn-calendar.md` (75 draws in order), which the skeleton implements. F4 makes the music-draw rule exact. F1 and F2 repair checks.
- KOM-69: F6, rename `debt_*` to `lent_*` across spec and `re/` (after KOM-84 F3), since code names follow the spec. The other items are process-document fixes.
- KOM-71: glossary rows for the terms the skeleton names (day, weekday, tick, speed toggle, quit, cash, loan, deposit, maturity, fee, BC). Also the missing rule-5 draw row in turn-calendar and the snapshot rule in taxes.
- KOM-81: two spec rules are wrong in the skeleton's path: `LoadScoreTable` timing (high-scores rule 12) and the four bankruptcy callers. The checklist wording can wait.

**(b) In M2, alongside the work.**
- KOM-58: the first M2 crate adds architecture checks 1–6 and the no-std target.
- KOM-79: test-strategy gaps (scripted roll format, what the replay fake does when keys run out, which results must be bit-exact). Do it in the first replay task.
- KOM-35: `.REC` reader tests and naming. Keep `rec::Entry` out of the domain. Do it with `adapter-highscores`.
- KOM-63: security fixes. F4 (control bytes from `.REC` names) must be done before `adapter-highscores` shows names. F6 and F7 cover tools.
- KOM-76: bank spec details (stat-line positions, links, "debt" wording). Do them with the bank visit.
- KOM-75: high-scores and intro wording, and the `quit_flag` address. Do them with the intro and Esc tasks.
- KOM-47: dc4 notes on the year-end store and the `15E3` draw. Check them against the spec in the year-end task.
- KOM-85: the stand retries on EAGAIN. Needed before M2 records new runs.
- KOM-39: the restaurant-rounds sentence in `comcase-cmr.md`. Do it with the restaurant task.
- KOM-78: estate, car and restaurant spec items and glossary rows. Do them with those visits.
- KOM-70: races, casino and events spec items and the `odds` row. Do them with those tasks.

**(c) Any time.**
- KOM-36, KOM-77: RE tooling (annotate labels, regen asserts, `catalogue_size` formula note).
- KOM-38, KOM-40, KOM-41, KOM-42, KOM-43, KOM-45, KOM-46, KOM-50, KOM-51, KOM-52, KOM-53, KOM-54, KOM-61, KOM-64, KOM-66, KOM-67, KOM-68: decompile-file tidy-ups (addresses, names, stale PR text). The spec already holds the settled facts.
- KOM-37: glossary awk hardening and two rows.
- KOM-57, KOM-65: catalogue tool robustness and lint gaps.
- KOM-59, KOM-60: translation wording and speaker vocabulary.
- KOM-72: the catalogue notes on the advert.
- KOM-62, KOM-74, KOM-82: stand and check hardening, vclock tests, the unauthenticated local listener.
- KOM-83: checklist wording and records.

## 4 Faults of the original kept for review after migration (R18)

**38 faults**, by spec ID, are listed in `spec/departures.md` § "Not departures". `check_faults` counts 37 because it misses
`races.md` F3 on a wrapped line (KOM-84 F1). They include two soft locks: the racetrack, slot machine and roulette cannot be left
with little or negative cash. All 38 are reproduced as-is until you review them.

## 5 Proposed M2 scope — for owner approval

The walking skeleton of `docs/test-strategy.md` § 5, one player:
- the intro's two key reads and the sound rule;
- the title and registration screen, with the credits visible, the welcome test, player count and name;
- the start-of-game initialisation with all its draws;
- the first month end and year end (the price charts, the 1999 box, the read-only score load, interest, rates and the price updates);
- the main panel and the tick;
- daily charges and bankruptcy;
- one visit, the bank;
- Esc quits.

Its first golden test replays the recorded run `bank-seed-78563412`. Left for later M2 tasks: the daily events, the market,
exchange, estate, car and restaurant visits, mafia, races, casino, and writing high scores.

## 6 Risks

- **Coverage stays on day 1.** The daily events' draws are not modelled, so all 11 scenarios and the skeleton's replay stop on
  1-Jan-2000. The borrowing, lending and maturity screens, later month ends, events, mafia, restaurant, races and casino have never
  been compared on the stand (KOM-81). Spec errors in those areas will show only when they are replayed.
- **Music-draw state.** In the restaurant, each note makes 4 to 408 random draws, set by the COMCASE.CMR record (KOM-84 F4). A
  replay through the restaurant matches only if the remake keeps the music file's record and read position as game state.
- **Stand flakiness.** One S6 run failed with EAGAIN and passed on re-run (KOM-85). Runs need machine load below 4.5 (PR-33).
  Keys were lost after long debugger stops (KOM-62). A failed run must be re-run before anyone reads it as a defect.
- **Usage cost of the process.** 34 tasks took 41 PR files with two or three review rounds each, 9 hunts, 405 commits and
  44 open follow-ups. The work hit the API usage limit once (pause report). Running the same process on code in M2 costs more per task.
- **Follow-up backlog.** 44 open issues is more than the 34 tasks. Most are tidy-ups, but they age as code builds on the spec.
- **Late spec errors.** Hunt 9 found that the game start had no spec section, and CL1 found two wrong rules. More errors of this
  kind are likely, and only the golden replays will find them.
- **Terminal keys.** F1 to F10, Home and Del have not been tried in a terminal on Windows 11 or macOS (`docs/architecture.md` § 6).

## 7 Decisions for the owner at Gate 2

1. **Do you approve the M2 scope in § 5 (the walking skeleton) as written?** Recommendation: yes.
2. **Must the four (a) items (KOM-84, KOM-69 F6, KOM-71, KOM-81 spec fixes) be done before M2 code starts?** Recommendation: yes,
   as one short wave of spec and naming fixes, about one agent-day.
3. **Should any R18 fault, such as the two soft locks, be fixed now instead of after migration?** Recommendation: no. Keep R18.
   The soft locks are in races and casino, which are outside the skeleton.
4. **Should modelling the daily events' draws be the first M2 task after the skeleton, so that golden tests can go past day 1?**
   Recommendation: yes.
5. **Should the remake keep the music file's record and read position as game state, so restaurant visits replay exactly?**
   The alternative is to keep restaurant visits out of golden tests. Recommendation: keep it as state.
6. **May the process be lighter in M2: one review round with a single lens for docs-only follow-ups, the full rounds and hunts kept for code?**
   Recommendation: yes, to cut usage cost.
7. **May the translation credit become one of the remake's own messages in M2, which would close S6.3?** Recommendation: yes.

— CTO agent
