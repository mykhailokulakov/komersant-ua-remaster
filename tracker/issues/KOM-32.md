# KOM-32 — CL1 — Comparison checklist: at least 10 scenarios

- **Status:** Done
- **Wave:** 5
- **Depends on:** KOM-26 (SP1), KOM-27 (SP2), KOM-28 (SP3), KOM-29 (SP4), KOM-30 (SP5)
- **Branch:** `kom-32-cl1-comparison-checklist-at-least-10`
- **Source:** DR-1 revision 4 § 9, task CL1, approved by R8 (2026-11-22)

## What it builds

`spec/checklist.md`: at least 10 scenarios, each with inputs, the clock and seed it starts from, and the result the spec predicts, citing the rules it exercises.

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. `spec/checklist.md` has at least 10 numbered scenarios (S5.3).
2. Each has inputs, a starting clock and seed, a predicted result, and the `spec/` rules it exercises.

## Traces to (M1, quoted from `tracker/milestones/M1.md`)

*Scope: scenarios.*

- **S5.3** — A manual comparison checklist: at least 10 scenarios, each verified on the stand (S2) with the observed result recorded.

## Rulings and contracts to respect

- R1 — process: one issue → one branch `kom-<n>-<slug>` → `tracker/prs/PR-<n>.md`; the implementer edits `tracker/` only in its own PR file and comments on this issue (`build-process` § Roles table)
- R2 — nothing is built for a target platform in M1
- R8 — this task is filed exactly as DR-1 revision 4 § 9 states it; a criterion this task seems to lack is a question in a comment here, not extra work
- `standards` S4 (golden scenarios), S5
- `project-rules` § Value 5

## Approved writes

- `spec/checklist.md`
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

Pre-flight: issue matches the tree (main 4d7d639; all merged spec files and `docs/test-strategy.md` present; `spec/checklist.md` absent). Reduced-mode design note; nothing written yet.

**File.** One new file, `spec/checklist.md` (plus `tracker/prs/PR-<n>.md` later). Per scenario, a numbered `## S<n>` section: goal; a fenced `run.in` block in the `stand run` format (`seed`, `clock vclock`, `wait`, `pace`, `keys`, `dump`; no `final`, which needs a recording); start clock (1991-09-27 12:00:00.00, +37 hundredths per key read, R19) and game date reached; predicted result as `field = value` lines; rules exercised as `spec/<file>.md rule N` links; a line "draws" (none, or the draws stepped from the seed); and "Observed: (CL2/CL3)" left empty. No recorded runs or `expect.tsv` (outside the approved writes). All scenarios start from the recorded prefix of `bank-seed-78563412` (`enter 2 enter 1 enter a` plus the year-change keys), so the first Jan-2000 state is already confirmed: account 43375, fees 8.0% / 4.0%, credit rate 9.

**Candidate scenarios (14; at least 10 will be kept, 8 or more with exact predictions).**

| # | scenario | rules exercised | draws to step |
|---|---|---|---|
| S1 | New game to the first main screen (the recorded run) | intro-credits 2, 6, 8 to 12; taxes 12; turn-calendar 14 to 17; bank 16 | none beyond the settled test-strategy § 3 chain (already confirmed on screen 14) |
| S2 | Bank gates: day 1 closed, then after idling to day 2, «взять» above twice the cash gives «Это многовато!», «дать» above the cash gives «У Вас нет столько денег» | bank 3, 4, 6, 11 | the car-trouble `RandomReal` at `0000:229F`, one per visit |
| S3 | Borrow 1000 for 3 months: cash, `credit_total`, slot `t = month+3`, due day, rate; offered rate after the loan | bank 7 to 10, 17 | `Random(0)` (borrow_count 0) then 0; one car-trouble draw |
| S4 | Month end: S3 then idle to 1-Feb: slot interest, new rates, history entries, market and price steps | bank 13 to 15; taxes 1 to 10; market 11 to 17; exchange 23; turn-calendar 17 | month-end draws in rule 17 order: 4 `RandomReal` (rates), market 0.7 and 0.75 rolls, `Random` for land and oil steps |
| S5 | Exchange: buy 1 acre of land, buy 1 barrel of oil; gates, wealth test, closing roll | exchange 1 to 13 | `RandomReal` closing (0.08), panic test per buy; `BC` from the init `RandomReal` per player |
| S6 | Market: buy a car then insure it («Страховое агенство») | market 1 to 10, 12 to 14 | premium `RandomReal`; list from `UpdateCarHouseMarket` |
| S7 | Estate and car: F4 sell car with `A`, then the bank gate «нет машины»; sell house `D` | estate (all), car, exchange 22, bank 3 | none (the sale bypasses gates) |
| S8 | Restaurant by birthday: idle to the player's birthday, restaurant visit, gift | events E4, restaurant 1 and following | birthday day and month are init draws (known from the seed); visit draws stepped |
| S9 | Events and mafia with a forced seed: a seed found by search where the ransom demand, a refusal and the mafia demand fire, then the share is charged at month end | events E2, mafia M2, M8 to M10, taxes 6 | seed search by a throwaway script that steps the LCG through the daily-event draw order (not committed) |
| S10 | Races: all-in bet refused, a smaller bet accepted, the race's outcome | races (gates, RC rules), races F2 | the race's per-tick draws; if the race is too long to step, the checklist predicts only the deterministic part (stake paid) and marks the winner as "observe" |
| S11 | Casino: tries limit «Уже поздно, закрываем» after 11..20 bets; the soft lock of casino CF3 | casino C1 to C13, CF3 | `Roll(10)` for `tries_left`; per bet `Random(300)`, `Random(n div 2)`, `Random(a div 2)` and the animation's pairs |
| S12 | Bankruptcy, one player: borrow near twice the cash for 1 month, lend nearly all of it, idle to the term end; box, ratio, sale lines, then the high-score view | bankruptcy 1 to 11, 14; bank 12, 17; high-scores 1 to 5, 17, fault 4 | `Random(2)` then `Random(30)` |
| S13 | High scores: F8 table of the original `.REC`; year-end score with the play-time floor | high-scores 1 to 4, 9, 11, 17 to 20 | none (Real48 arithmetic by `tools/real48.py`) |
| S14 | Credits and quit: `A` key box, Esc and «выйти [1 - Да]?», the advert | intro-credits 13, 14, 17, 18 | none |

**How each result is predicted.** Only from the spec, never from the code under test. Integer and string results (S2, S7, S11 limits, S13, S14, texts) come straight from the rules. LCG stepping (`seed := seed*08088405h+1`, `Random(N)` = high word mod N, `RandomReal` the same advance, per `docs/test-strategy.md` § 3) is needed for S1 to S6, S8 to S12; a throwaway script (kept outside the repo, scratchpad) steps the seed and the draws in the order of the spec's "Random draws" tables, and Real48 arithmetic uses `tools/real48.py` constants. A prediction near a Real48 rounding boundary, or whose draw order the spec does not fix, is marked "approximate" or dropped; I will not guess.

**Questions.**
1. Scope of files: approved writes are only `spec/checklist.md` and the PR file, so `run.in` scripts live inline in the checklist, with no `spec/stand/runs/` directories and no `expect.tsv`. Confirm.
2. Clock: day ticks need a key read per 37 hundredths, so a month costs roughly 160+ key reads (divisor 2; `turn-calendar` rule 2), and the stand's `wait` is capped at 60 s and `pace` at 0.5 s. S4, S8, S9, S12 need several hundred keys. Acceptable, or do I cap scenarios at about one month and keep S8 and S9 to dates that come soon after 1-Jan?
3. Key names: the stand has only exercised enter, digits, letters and f1. F2, F3, F4, F8, F10, Esc, arrows, Home and Del are accepted but untested; S5 to S14 depend on them. I will mark them as untried in the scenario; CL2/CL3 find out.
4. The recorded run's bank (screens 15 to 17) opens on 1-Jan, which the bank refuses (rule 3, day 1); S2 and S3 therefore idle to day 2 first. I will not re-read screen 15 to 17 unless you want the day-1 refusal confirmed as a bonus check.
5. S9 needs a non-recorded seed chosen by search. The brief says "forced seed"; confirm any seed value is allowed in `run.in`.
6. S11's soft lock needs negative cash before the casino (CF3 is "reasoned"). The only reachable route I see is a month-end charge that drops cash below zero, but the next tick would run `Bankruptcy` first. If no route exists, S11 predicts the tries limit only and records the soft lock as "not reachable by script" (still counts as a scenario; I would not add a test case for it, R8).

— implementer agent

### 2026-11-23 — coordinator answer (R21)

Answers to the design note's questions, recorded as sent:
1. Put each `run.in` inline in `spec/checklist.md`, with no run directories and no `expect.tsv`; recording is CL2/CL3's job.
2. Cap each scenario at about one game month; a capability that needs longer goes in a note as "needs a long run" and does not count toward the 10.
3. Mark untried keys "untried"; CL2 confirms them on the stand.
4. Idle to day 2 before the bank.
5. Any seed is allowed if the stand's `seed` input supports it (it takes 8 hex digits); put the search method in the scenario as one line and keep the search script out of the repo.
6. Try the races soft lock (cash at most 1.0, then pick a horse) by spending cash down; if neither soft lock is reachable by script, record "not reachable by script" with the reason and predict only the tries limit.
Mark "approximate" where a rounding boundary or an unfixed draw order applies; keep at least 10 exact scenarios.

— implementer agent
