# M2 report — for the owner's Gate 2 decision

**Date:** 2026-11-24. **State of main:** b2faf68 (PR-156 merged at 4013999). All 21 DR-2 tasks and every issue of the R30
hardening wave are Done. The owner's key check is recorded on KOM-110 (3249848).
**Checks run on main today:** `tools/regen.sh` reproduces sha256 `bdd87d78…f27b`; the annotate, disasm and real48 self-checks
pass, and `str_val_emu.py --check` prints `ok: 2298 lines identical`; `cargo test --workspace` passes 566 tests in 77 suites,
0 failed, 0 ignored; `tools/check_arch.sh` 1 to 6 pass (3 prints `app v0.1.0` and `domain v0.1.0`, 5 prints `0`, 4 and 6 print
nothing); `catalogue check` and `catalogue complete` pass with 714 entries (24 glossary warnings, which are warnings by design;
PR-144 saw the same 24); the glossary awk, `check_globals`, `check_faults` and `check_r13` pass with their self-checks. The tree
was clean after the run.

**Summary.** M2 is done by R30's definition. Every M2 criterion is met except S3.1, which is partly met: some tests do not pin
the order of Real48 arithmetic. Those gaps are backlog issues, as R30 rules. Hunt 21 is still running.

## 1 M2 criteria against main

| | criterion | verdict | evidence |
|---|---|---|---|
| S1.1 | crates of architecture § 8 exist, `cargo build --workspace` passes | met | 8 crates under `remake/`; `check_arch.sh 1`, run today; PR-58 |
| S1.2 | checks 1–6 in build-process § Checks, pass on main | met | `check_arch.sh 1`–`6`, run today; PR-58 |
| S1.3 | planted-violation tests fail on the planted copy | met | `remake/komersant/tests/layering.rs`, green in today's `cargo test`; PR-58 |
| S2.1 | Real48 test, all six rows | met | `remake/domain/tests/real48.rs`; PR-93 |
| S2.2 | generator seeds and `Random(15) = 1`, `Random(7) = 3` | met | `remake/adapter-random/tests/lcg.rs` `game_start_seeds_and_results`; PR-96 |
| S2.3 | new aligned recording and `expect.tsv` for it and S1, S2, S3, S10 | met | `spec/stand/runs/bank-seed-78563412-aligned/` and the five `expect.tsv` files; PR-95 |
| S3.1 | every skeleton rule has a unit test with fakes; draws use the strict `Rolls` fake | **partly met** | each rule has a test that cites it (PR-101 to PR-109). Hunts 15 and 16 showed that some tests pass when Real48 operations are grouped wrongly: the land bill and `oil_usage` (KOM-127 F1), the bankruptcy sale (KOM-131 F1). Four of five bill kinds are untested (KOM-136). All three are backlog (R30) |
| S3.2 | game start makes the listed draws in order | met | `remake/domain/tests/start.rs`, `remake/komersant/tests/start_stream.rs`; PR-103 |
| S3.3 | first month end and year end make rules 14–17's draws | met | `remake/app/tests/month_end.rs`; PR-107 |
| S4.1 | `cargo run -p komersant` plays intro to quit in Ukrainian | met | owner's play on 3dbc020, "everything else works fine" (KOM-110, 3249848); smoke test in `remake/komersant/tests/smoke.rs`; text from the catalogue (`catalogue_ids.rs`) |
| S4.2 | F1–F10, Home and Del tried on this Mac | met, in R36's form | R36 replaced these keys on the Mac with digits, Tab and ⌫. The owner tried 1, 2, 3, 4, 8, 9, 0 and Tab (KOM-110). The original keys are tested by escape code (`adapter-terminal/tests/keys.rs`). ⌫ at the intro cannot be heard until there is sound (KOM-143) |
| S5.1 | golden replays pass: aligned run keys 1–11 and S1, S2, S3, S10; none ignored | met | `remake/komersant/tests/golden.rs` (`bank_seed_keys_1_to_7`, `_8_to_10`, `_key_11`, `bank_seed_memory`, `checklist_s01`, `_s02`, `_s03`, `_s10`), 0 ignored today; PR-98, PR-107, PR-108 |
| S5.2 | other scenarios not counted | met | nothing to do |

## 2 What the player can do today

On this Mac, in Terminal, in Ukrainian: watch the intro (Enter, Del or ⌫); register one player with a Ukrainian name; see the
year-end price charts and the 1999 box; play on the main screen while the days tick, with Tab toggling the speed; open the bank
with 1 (or F1) to borrow, lend and see the terms, with a wrong amount asked again on the same line; go bankrupt; quit with Esc
and 1. The old high-score files are read. Colours are readable (R33), and the rate panel is aligned (KOM-156).

## 3 What is still missing

- Daily events. Without them every golden replay still stops on 1-Jan-2000, as at M1.
- Every visit except the bank: market, exchange, estate, car and restaurant. Also mafia, races, casino, and writing and showing
  high scores. Keys 2, 3, 4, 8, 9 and 0 do nothing yet.
- Sound. The terminal bell is the only sound until KOM-143 (R34).
- More than one player.
- A coverage figure. None is measured (PR-110b r2 QUAL 22), so there is no number to set against a floor.

## 4 Departures that are live in the code

From `spec/departures.md` § Departures, only those the M2 code already does:

| departure | ruling |
|---|---|
| Clock seed from `Clock::now()` | F6, DR-1 |
| Unicode text and glyphs | R7 |
| Terminal on crossterm | R7, `docs/architecture.md` § 6 |
| Original score files read (the write is not built yet) | R15 |
| One name-character rule with Ukrainian letters | R29 |
| Damaged score files refused | R16 (KOM-90 F4) |
| Bell instead of tones | R16, R34 |
| Ukrainian money word by the last two digits | R27 |
| Readable colours | R33 |
| Digit keys, Tab and ⌫ | R36 (supersedes R35) |
| Name echo after a Backspace past the wrap | none of its own; KOM-148, merged under R30 |
| A character outside the line rule on the bank line | R29's rule; KOM-148 |
| Rate panel alignment | none; owner's request of 2026-11-24, KOM-156 |
| Kyiv in the credits (a text change, not in departures.md) | R32 |

The last three rows carry no R number. If you want each departure to have one, the panel and the two KOM-148 rows need a ruling.
The pause screen and the detective name field are departures too, but nothing in M2 draws them yet.

## 5 Plan against what happened

- **Planned:** 21 tasks, 10 agent-days on the critical path (DR-2 § 4), then a hardening wave of 2 items (R30).
- **Actual:** the 21 tasks in 22 PRs (TU1 split into PR-110a and PR-110b), one stand fix (KOM-123), and 7 hardening PRs. M2 ran
  from 2026-11-23 08:38 to 2026-11-24 09:55: 413 commits, 37 merges (4 of them the pre-M2 wave), hunts 12 to 20.
- **Why the hardening wave grew from 2 items to 9:** your play found 4 items (unreadable colours R33, F-keys on the Mac R35 and
  R36, the translation fixes of KOM-144, the panel KOM-156), plus Kyiv (R32). Hunts 19 and 20 found 2 (window text wrap KOM-148,
  bank retry KOM-152). Playing the game found what the reviews did not.
- **Failed checks:** none on main today. Hunt 20 found that a `[no-fit]` note turns off the catalogue's width check (KOM-153 F3),
  so that check passes on rows it does not measure.
- **Lessons:** (1) Have the owner play earlier, at the first runnable build, not at the end. (2) The Real48 grouping gaps
  went through two review rounds and were found only by hunts. Reviews now check grouping (KOM-131 F1), but the old tests are
  still unfixed. (3) The process cost stayed high: 37 merges and 39 new follow-up issues for 21 tasks.

## 6 Open backlog (R30)

84 open issues: 45 from M1 and 39 from M2. KOM-131 and KOM-135 are partly done. There is no size field, so the sizes below are
estimated from issue length.

- **Large (6):** KOM-69, KOM-71 (pre-M2 residue), KOM-115 and KOM-139 (hunt 12 and 18 fixes), KOM-131 F1 and F4 (grouping tests and
  fakes), KOM-135 F1 (stand peer check).
- **Medium (46):** most review follow-ups, for example KOM-127 (grouping tests), KOM-136 (bill tests), KOM-141 (TU1 follow-up),
  KOM-149 and KOM-153 (hunt 19 and 20 fixes), and KOM-154, KOM-155 and KOM-157 (follow-ups of the last three PRs).
- **Small (32):** mostly M1 decompile and RE tidy-ups (KOM-38 to KOM-68).

None of them is visible in play. Three weaken S3.1: KOM-127 F1, KOM-131 F1 and KOM-136.

## 7 Hunt 21 is running

The window is PR-151 (digit keys), PR-152 (bank retry) and PR-156 (panel). Its full-depth area is 3, spec/. Its result is not
in this report. Under R30, a finding a player could notice would be fixed first, and anything else would go to the backlog.

## 8 Risks

- **Replays stop on day 1.** Nothing after 1-Jan-2000 has been compared with the original. The next spec errors will show up
  only when daily events let the replays go further.
- **Weak tests in the arithmetic.** M3 adds more Real48 arithmetic (events, market, exchange). If KOM-127 F1, KOM-131 F1 and
  KOM-136 stay open, the same kind of untested grouping will grow.
- **Order of work after M2.** R22 item 4 made daily events the first task after the skeleton. R34 makes sound the task
  "straight after M2" (KOM-143). Both cannot be first.
- **Backlog size.** 84 open issues, up from 44 at M1.

## 9 Decisions for the owner at Gate 2

1. **Do you accept M2 as done under R30?** Recommendation: yes, now. If Hunt 21 finds something a player could notice, it is
   fixed first in M3, as R30 already says.
2. **In M3, does sound (KOM-143, R34) come first and daily events (R22 item 4) second?** Recommendation: yes, sound first as
   R34 says, then events right after it, because events are what take the replays past day 1.
3. **Should the three test gaps under S3.1 (KOM-127 F1, KOM-131 F1, KOM-136) be fixed before the events task, not left in the
   backlog?** Recommendation: yes. They are small, and events build on the same arithmetic.

— CTO agent
