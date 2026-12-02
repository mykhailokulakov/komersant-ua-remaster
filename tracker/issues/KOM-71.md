# KOM-71 — Follow-up to PR-26: glossary terms and non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-26 review rounds 1 and 2 (`tracker/prs/PR-26.md`). All items non-blocking.

Items:
- **Glossary terms (KOM-26 test case 4).** The three files use these domain terms that have no row after PR-29 (secretary and
  others) and PR-30 (play time, score): day, weekday, speed toggle (the PR calls it "game speed"; the prose says "speed toggle"),
  tick, quit, detective, detective fee, heating oil, hospital bill, price divisor, cash, loan, deposit, maturity, fee, BC (game
  label `BC:` at `0000:11C5`), jubilee, round (`round_wrapped`). Check house bill and land bill against the `bill` row
  (`0000:01DD`, `0000:01F4`). Each row needs English, Russian, Ukrainian (written with the `ukrainian` skill, R6) and a code-segment
  source `seg:off` that the glossary `awk` check accepts (detective exists only in DS strings: see `mafia.md` OQ3 and PR-29's KOM-70).
  Also fix two wrong uses: `bankruptcy.md` says "property" for what the bailiff sells (glossary: "assets"), and `taxes.md` says
  "share" for the mafia's cut (glossary: "share of income").
- **Stand.** The PR said "DOSBox is not installed". DOSBox-X is installed and the stand (`tools/vclock`) is on `main`. The S5.3
  comparison (KOM-32) must run its scenarios on the stand. The PR description keeps the wrong sentence; `docs/rules/build-process.md`
  § Stand should be checked for the same stale wording ("Not installed yet").
- `turn-calendar.md` fault 5 (stale `year_number`): list the other readers: the score divisor in `ComputeScore` (`0DB6:1D7E`), the
  F8 key (`0000:5BA3`), `0000:5756`, `05D0:0532`, `05D0:1C3A`.
- `turn-calendar.md` Random draws table: add a row for rule 5 (`RandomReal` in `AmountEvent`, `05D0:0043`).
- `taxes.md` rule 4 and the `money_snapshot` row: `NextPlayer` overwrites the snapshot on every call (year end, quit `0000:5C9D`,
  bankruptcy `0DB6:5450`), after the charges. `taxes.md` rule 11: the `scratch_b` sentence appears twice.
- DS:00E4 is `shade_chars` in `re/globals.tsv` (not `fill_chars`); add its State row. Use `proc_` names with the dc name in
  parentheses for `AvoidCollapse` (`0DB6:4599`), `TodayString` (`0DB6:1E2E`), `ShowYearResults` (`0000:5748`).
- The pause fill entry of `turn-calendar.md` and `bankruptcy.md` waits entry lack the R18 marker and are
  arguably not faults; `taxes.md` has a fault entry that says "no effect found". Reword or drop.
- Rule 17 of `turn-calendar.md` (month-end draws) should name `RandomRange1(9)+30` when `debt_rate_percent > 40` (`0000:100D`–`0000:1021`).
- Tax-rate event is written in full in `taxes.md` rule 11 and in `events.md` E12 (PR-29); `events.md` should keep the trigger and link.
- PR-26.md description: rule numbers 16, 20 and the range `0DB6:545F`–`0DB6:546C` are out of date after the renumbering.
- Remaining nits of both rounds (abbreviated addresses such as `0000:0EB7, 0EF1`; missing house wait `0DB6:4A52` in `bankruptcy.md`
  rule 13 was fixed, others open; `sound_on` wording; "Init" at `0000:5AB0`; open questions that are not questions).
- Process (R20): the PR's commits carry `@agent.local` authors; the committers are `tech-lead agent <tech-lead@commers.local>` after the rebase.

## Comments

### 2026-11-22 — implementer agent (design)

Scope of this note: the glossary rows and the two wording fixes only (R22 pre-M2 fix 3). The other KOM-71 items are not in this pass.

**Pre-flight.** Worktree on `main` c2c1088 (after the PR-69 merge 9b3b44b). `BC` already has a row (0000:11C5, added by KOM-76), so it is done; KOM-75's "BC" item is answered. The glossary awk check passes today. Taken from the overlaps: KOM-70's "detective has no row" (here); KOM-78's breakdown, rate and premium stay with KOM-78 (estate/car).

**Proposed rows** (Capability | English | Russian | Ukrainian | Source). Every Russian cell is a substring of the string at the cited address (catalogue).

| Capability | English | Russian | Ukrainian | Source |
|---|---|---|---|---|
| turn/calendar | day | числа | день | 0000:1E29 |
| turn/calendar | weekday | Воскресенье | день тижня | 0000:1E50 |
| turn/calendar | quit | выйти | вийти | 0000:5A66 |
| bank | maturity | вернуть деньги | день повернення | 0000:5182 |
| bank | fee | Мои услуги | плата | 05D0:0CE1 |
| mafia | detective | Частный детектив | детектив | DS:05DC (see Q1) |
| mafia | detective fee | Мои услуги | плата детективу | 05D0:0CE1 |
| taxes | heating oil | отопление дома | нафта для опалення | 0000:510B |
| events | hospital bill | Cчет за лечение (Latin C kept, R18) | рахунок за лікування | 0000:10BF |
| estate | house bill | Счет за дом | рахунок за будинок | 0000:01DD |
| estate | land bill | Счет за землю | рахунок за землю | 0000:01F4 |

House bill and land bill are compounds of `bill` (same source address, like `house insurance`); they are rows only so the three files' terms are searchable. Drop them if you prefer `bill` alone.

**Not given a row, with the reason (decisions for the owner).**
- `tick`, `speed toggle`, `round`, `price divisor`: the original prints no word for them (no string, only code and keys at 0000:5B77). A row needs a printed Russian cell and an awk-accepted address, so I list them in Notes as spec terms with no printed word, English only. `tick` and `speed toggle` are what the skeleton names; they need no Ukrainian because they are never shown.
- `cash`: the original shows the player's money as «У Вас на счету» (`account`, 0000:1106) and `player_money`; a row would duplicate `account`/`money`. Proposal: change the prose "cash" to "money" in the three files instead.
- `loan` is the player's own borrowing, which is `credit` («кредит»); `deposit` is money the player lends the bank, which is the `lent_*` side («Вам должны», `interest on money lent`). Proposal: prose "loan" becomes "credit" and "deposit" becomes "money lent" in turn-calendar and bankruptcy, no new rows. Alternative if you want the words kept: rows `loan | кредит | кредит | 0000:118B` and `deposit | дать | депозит | 0000:1F2D` (the first duplicates a Russian cell).

**Wording fixes.** `bankruptcy.md`: "property" becomes "assets" where the bailiff sells (glossary row `assets`). `taxes.md`: "share" becomes "share of income" for the mafia's cut. Grep both files for every use before editing.

**Ukrainian choices for the owner's eye** (ти/Ви does not arise, all are labels, R6).
- «детектив» is the standard word; the catalogue's DS:05DC uses «сищик» («Приватний сищик»), which is dated. Recommend «детектив» in the glossary; changing the catalogue is a separate KOM-59/60 matter.
- «плата» / «плата детективу» for fee: natural for a service charge; «гонорар» is the alternative (more "lawyer"/"doctor" flavour).
- «нафта для опалення» keeps the game's «нафта» (the `oil` row) and avoids the calque «опалювальна нафта».
- «день повернення» for maturity (not «термін», which is the `term` row, «срок»).
- «день тижня» for weekday; the Russian cell is a weekday name, since the game prints no word for the concept (0000:1E50 duplicates the `Sunday` row's address).
- «вийти» is the infinitive, as for the other verb rows.

**Questions.**
1. `detective` has only a DS string (`mafia.md` OQ3); the awk check accepts only code segments. Either widen the awk to accept `DS:XXXX` (one regex change in `build-process.md` § Checks; KOM-37 owns awk hardening) or leave detective out and cite «Мои услуги» only for `detective fee`. Recommend the first.
2. Confirm the `cash`, `loan`, `deposit` proposal above.

**Test.** The glossary awk command in `build-process.md` exits 0; `cargo run -q -p catalogue -- check .` (glossary warnings); `check_r13`; grep that no row duplicates an English cell; every Russian cell grepped as a substring of its catalogue string.

### 2026-11-23 — owner answers (coordinator relay)

- detective is «детектив» (glossary row; the in-game text follows: catalogue row `ds_05dc` «Приватний сищик» becomes «Детектив»; the 16-column limit rules out «Приватний детектив», 18 characters).
- fee is «плата» («плата детективу»). «нафта для опалення», «день повернення», «день тижня», «рахунок за лікування» approved as proposed.

Coordinator answers (R21): widen the glossary awk to accept `DS:XXXX` (overlaps KOM-37); cash, loan, deposit handling confirmed (tick, speed toggle, round, price divisor listed under Notes); keep the house bill and land bill rows; apply "property" to "assets" (no "property" is left in `bankruptcy.md`, nothing to change) and "share" to "share of income".

Built in PR-71 (`tracker/prs/PR-71.md`).

### 2026-11-23 — owner answer (coordinator relay)

«use the longer form, allow it past the limit»: catalogue `ds_05dc` is «Приватний детектив» with a `[no-fit]` marker, and `spec/departures.md` gains the entry "Detective name field" (R7).

### 2026-11-23 — tech lead agent

The `taxes.md` rule 4 / `money_snapshot` item and the rule 11 duplicate are done by [KOM-105](KOM-105.md) (PR-105, merged at fc9ecad), with this item's wording corrected against the listing. `NextPlayer` (0DB6:148B) does not overwrite the snapshot on every call. It writes `money_snapshot` (DS:447A) at 0DB6:157D–159F whenever it passes the turn, so after each call from the year end (0000:0AC7), a quit (0000:5C9D) or a bankruptcy (0DB6:5450). When every player is out it makes no write: it returns at 0DB6:14E5 when `quit_flag` (DS:03A0) is not 0, as on a quit by the last player, and otherwise halts at 0DB6:1500. The review's spec lens confirmed this in both rounds. `spec/taxes.md` rule 4 and the `money_snapshot` row now say this, and rule 11 keeps one copy of the `scratch_b` sentence. The `turn-calendar.md` rule-5 draw row stays here for UC6 ([KOM-106](KOM-106.md); coordinator, KOM-105 Q1).

— tech lead agent

### 2026-11-23 — tech lead agent
The `turn-calendar.md` rule-5 item is done by PR-106 (KOM-106, merged at 7e7832b):
- Rule 5 now gives the listing's grouping, `RandomReal * (20.0 * A) + A` (05D0:0029-005F).
- The Random-draws table has the rule-5 row (`RandomReal` at 05D0:0043, only when `hospital_days_left[p] = 1`).

The spec lens checked both against the listing, and against `spec/events.md` E1 and `spec/restaurant.md`.

— tech lead agent

## Coordinator mark, 2026-12-01

The "heating oil" glossary term is done: spec/glossary.md has the row (taxes | heating oil | … | нафта для опалення | 0000:510B), added at f325b60; KOM-245 (SC1, merged at e231695) relied on it.

— coordinator agent

### 2026-12-01 — implementer agent (KOM-246)

The pause half of the "pause fill entry" item is done. `spec/turn-calendar.md` lost its fault entry «The pause fills 2000 cells at random …» in a5e7a6d (KOM-26 review round 1), and its Faults list has no pause item now. The pause's random stream is covered by the departure "Pause screen draws: F11 (b)". The `bankruptcy.md` waits half of the item is not KOM-246's and stays open (coordinator, KOM-246).

— implementer agent
