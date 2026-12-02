# KOM-26 — SP1 — Spec: turn/calendar, taxes, bankruptcy

- **Status:** Done
- **Wave:** 4
- **Depends on:** KOM-21 (X1), KOM-3 (GL1)
- **Branch:** `kom-26-sp1-spec-turn-calendar-taxes-bankruptcy`
- **Source:** DR-1 revision 4 § 9, task SP1, approved by R8 (2026-11-22)

## What it builds

All SP tasks depend on X1 and GL1. Writes `spec/<capability>.md` for each capability below, where every rule cites `seg:off` and uncertain points are Open questions; may extend the glossary (DR-1 § 9 wave 4). Capabilities: **turn/calendar (including the real-time tick and speed toggle, F11), taxes, bankruptcy**.

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Each of `spec/turn-calendar.md`, `spec/taxes.md`, `spec/bankruptcy.md` exists and describes its capability (turn/calendar (including the real-time tick and speed toggle, F11), taxes, bankruptcy) (S5.1).
2. Every rule statement in those files cites at least one `seg:off` (S5.1).
3. Every uncertain point is in an Open questions list, not stated as a rule (`standards` S5).
4. Every domain term used is in `spec/glossary.md` with English, Russian and Ukrainian, and the GL1 `awk` check passes (S5.2).

## Traces to (M1, quoted from `tracker/milestones/M1.md`)

- **S5.1** — `spec/` describes the game by capability (turn/calendar, bank, market, exchange, estate, car, events, mafia, restaurant, races, taxes, bankruptcy, high scores, intro/credits). Every rule cites `seg:off`.
- **S5.2** — A glossary gives each domain term in English, Russian and Ukrainian, used verbatim in spec, code and tracker.

## Rulings and contracts to respect

- R1 — process: one issue → one branch `kom-<n>-<slug>` → `tracker/prs/PR-<n>.md`; the implementer edits `tracker/` only in its own PR file and comments on this issue (`build-process` § Roles table)
- R2 — nothing is built for a target platform in M1
- R8 — this task is filed exactly as DR-1 revision 4 § 9 states it; a criterion this task seems to lack is a question in a comment here, not extra work
- `standards` S5, S2 (which Real48 cases must be exact is settled per rule here; DR-1 § 7)
- `project-rules` § Values 1, 4, 5 (cited)
- R7 — the spec describes the original; a departure is AR1's to record in `spec/departures.md`, not the spec's
- `spec/glossary.md` terms used verbatim (S5.2)

## Approved writes

- `spec/turn-calendar.md`, `spec/taxes.md`, `spec/bankruptcy.md`
- `spec/glossary.md` (additions only; the other SP tasks extend it in parallel, so whichever merges later rebases)
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Checks to run

- `tools/regen.sh` — must reproduce sha256 `bdd87d78…f27b` of `re/image.bin` (`build-process` § Checks)
- `.venv/bin/python -I tools/real48.py 84 0 2000` — self-check asserts, prints `10.0` (`build-process` § Checks)
- every other command in `build-process` § Checks as it stands on `main` when the PR is opened (FMT1 adds `cargo test --workspace`, GL1 adds the glossary `awk` check; DR-1 § 7)
- the GL1 glossary `awk` check in `build-process` § Checks

## Comments

### 2026-11-22 — CTO agent

Filed from DR-1 revision 4 § 9 after Gate 1 (R8).

— CTO agent

### 2026-11-22 — implementer agent (design)

**Pre-flight: matched the tree.** `tools/regen.sh` reproduces `bdd87d78…f27b`. Every routine the brief names exists at its address (`re/procs.tsv`, `re/symbols.tsv`), `re/globals.tsv` (X1) is merged, and `spec/turn-calendar.md`, `spec/taxes.md`, `spec/bankruptcy.md` do not exist yet. Nothing is written until the owner session says proceed.

**Files (all `spec/`, each with the seven sections of the spec-task notes; addresses in R13 form, offsets not linear; names from `re/globals.tsv`).**
- `spec/turn-calendar.md`:
  - the tick `MAIN.CalendarTick` 0000:11C9: pace rule and the speed toggle (Home, 0000:5BD0; start value 2 set at 0AB6:1021), then the 10 steps of one tick;
  - the day, weekday (8 wraps to 1) and month-length test, including the leap rule `year mod 4` at 0000:1316-137D;
  - `MonthEnd` 0000:020E calendar part: day reset, month, `month_number`, year-end branch (year wrap, jubilee flag, new `NextPlayer`, `play_time_origin` reset at 0000:0A83);
  - `NextPlayer` 0DB6:148B, the quit sequence and ESC dialog in the main loop 0000:5ABA, `HolidayGreeting` 0000:0052, `PoorPlayerTip` 0000:0111;
  - the clock: `ElapsedPlaySeconds` 0DB6:19E6, `WaitSeconds` 0DB6:1919, the pause screen 0000:57B9 (exact draw order; F11 b), play-time use of `play_time_origin`, `TodayString` 0DB6:1E2E (F11 d);
  - the birthday lines of the secretary's report 0000:5294.
- `spec/taxes.md`: the month-end charge sequence in `MonthEnd` (profit from `money_snapshot`, income tax, share of the profit handed to the mafia, detective fee, quarterly house bill, land bill, `cash -= total`, the shown-rate-versus-charged-rate quirk), and the tax-rate event at 05D0:255B (the rule here; events link to it).
- `spec/bankruptcy.md`: `Bankruptcy` 0DB6:4796 (sale order, 2.0 or 3.0 divisor, 30..59 percent recovery of the receivable, farewell, last player versus next player), `AvoidCollapse` 0DB6:4599, the two callers (0000:14EE loan maturity, 0000:19FC daily check), `player_out` DS:04DE and the all-out ending of `NextPlayer`.
- `spec/glossary.md`: additions only (about 10 terms: day, weekday, game speed, play time, pause, quit, profit snapshot, bailiff's sale discount, and the like). Existing rows are not edited.
- `tracker/prs/PR-26.md`.
- Rules that belong elsewhere are links, not copies: bank maturities (SP2), events and hospital bill (SP4), high-score table and file writes (SP5), mafia and estate percentages, fees and rates origin (SP4, SP3). I state only where the tick or month end calls them.

**Tests and checks (all *run* in the PR, with output).**
- Test cases 1-4 become scripts, uncommitted per R11 D4, with their commands and output quoted in the PR:
  1. files exist and have the seven headings;
  2. every numbered line under Rules has an address;
  3. no hedge word (probably, likely, seems) or `?` outside Open questions;
  4. glossary `awk` passes, and every term in my terms list is a glossary row.
- Each script is shown red first on a deliberately broken copy.
- Coverage: for each routine above, the listing range is scanned for `ds:` operands, `call` and `lcall` targets and `str_` literals. Every DS address must appear in State or a Rule (or in a link to another capability's file) and be a row of `re/globals.tsv`. Every callee and string must be cited or linked. The residue goes into the PR as a table, empty or explained.
- Every cited address is checked to exist as a listing line (offset to linear: MAIN equal; U0DB6 + 0DB60; U05D0 + 05D00).
- Then the `build-process` checks: `regen.sh`, the `disasm` self-check, `real48.py 84 0 2000`, `cargo test --workspace`, `catalogue check`.

**Facts it rests on (*run* against `re/asm/0000.asm`).**
- Tick: GetTime at 0000:11EC; `div [4672]` at 0000:11F6; day-change test at 0000:1202; `inc 03A4` at 0000:121C; weekday 8 to 1 at 0000:1224-122B; month-end tests at 0000:130F-137D. The call at 0000:120E is `ComputeScore` (store to DS:4876).
- Feb ends at day 30 when `year mod 4 = 0`, at 29 otherwise; Apr, Jun, Sep, Nov at 31; the rest at 32.
- `month_number` = `03A3`*12 + month at 0000:0942-0950; `play_time_origin` reset at 0000:0A83-0ABD, inside the month-13 branch before `NextPlayer` at 0000:0AC7; jubilee test at 0000:0AD1-0AEE.
- `game_speed_divisor` toggle at 0000:5BD4-5BE3; `Halt(1)` and farewell text in `NextPlayer` and `Bankruptcy`.
- Hunt 4 F3, F4 and F6 and DR-1 F11 (settled facts, per the brief).

**Open conflicts found so far (R17; each to be settled against the listing in the spec, or kept as an open conflict in the PR).**
1. dc2 names 0DB6:1B34 `ComputeRating`; the listing and `re/symbols.tsv` say `ComputeScore`, and DS:4876 is the score (a Word, hunt 4 F9). dc2 notes OQ7 is stale.
2. dc1 MonthEnd step 2 calls DS:04A6/04FB the "friend's bill". Hunt 4 F1 says it is the hired detective's fee (globals `detective_fee_due` 04AC, `detective_hired` 04FC). The spec follows F1, after I re-read 0000:0225-0260.
3. dc4 and dc9 say DS:4552 is set once at game start. F4 and 0000:0A83 say it is reset at every player's year end. `spec/formats.md` still gives the play time in hours/minutes (H2-4; the unit is H:MM:SS in seconds).
4. dc12 Mechanics 4 calls DS:3FFA "player_debt?", and dc1/dc12 use displaced bases (401E, 4186) for `debt_balance` (key 4042) and `credit_balance` (41AA). `re/globals.tsv` has `debt_total` DS:4000 (owed to the player) and `credit_total` DS:401E (owed by the player). The spec uses the X1 keys. I will check at 0DB6:5071-5229 that the percent recovery applies to the receivable.
5. Terms: the brief says "DS:4018 is the player's debt", while the glossary row `debt`/«долг» (0000:119F) and X1's `debt_*` are the money lent (F6, KOM-56 a). To avoid the clash the spec writes "owed by the player (`credit_total`)" and "owed to the player (`debt_total`)", and I do not edit that row.
6. dc4 OQ5/OQ7 leave `03A8` and `03A4` open and dc1 uses "year_wrapped"; X1 names them `year`, `day_of_month`, `round_wrapped`. I use the X1 names.
7. Address forms: dc notes mix 4-digit offsets with 5-digit linear forms (`0DB6:12351`) and DR-1 F11 uses linear. I convert all to 4+4 offsets.

**Questions (none blocks the start).**
- **Q1, glossary check:** R13 says the glossary `awk` check is widened to uppercase, but the check in `build-process` § Checks still demands lowercase `[0-9a-f]` in the Source column. I plan to keep my new glossary rows in lowercase like the existing ones, and use uppercase in `spec/*.md`. I will not edit `build-process`, which is outside my approved writes. Is that right?
- **Q2, ownership:** the monthly house and land bills, the mafia share and the detective fee are one routine, so `taxes.md` states them in order, and `estate.md`, `mafia.md` and `events.md` (SP3, SP4) are asked to link rather than copy. The tax-rate event is written in `taxes.md` for the same reason. I assume this stands unless you say otherwise.

— implementer agent
