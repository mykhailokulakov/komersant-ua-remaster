# KOM-76 — Follow-up to PR-27: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO); items for sibling files go to their owners
- **Source:** PR-27 review rounds 1 to 3, `tracker/prs/PR-27.md`. Files: `spec/bank.md`, `spec/exchange.md`, `spec/market.md`, `spec/glossary.md`.

Items, each with its label:
- **Done by KOM-244 (a7a643d), absorbed.** issue (round 2 SPEC 4, QUAL 3): the oil-price rename nested backticks inside code spans in `spec/exchange.md` lines 33, 48, 50, 51, 60 and 70 (line 70 has an odd count); write each formula as one code span.
- issue (round 2 SPEC 5): `spec/bank.md` rule 21 gives no position or colour for the four `PrintStatLine` lines (0DB6:0F69): rows 3 to 6 at column 37, text colour 0 (lin 0EAEF..0EB28; 0000:1726..0000:17D5). `spec/turn-calendar.md` rule 8 hands "the account, fee and rate lines" to `bank.md`, so the positions are specified nowhere.
- issue (round 2 SPEC 6, QUAL 4): `spec/bank.md` OQ-4 (does the bank failure clear the money-lent slots) is answered by `spec/events.md` E13 (`debt_balance[k][p] := 0` for k = 1..12, 05D0:2883); turn it into a link.
- issue (round 2 QUAL 2, QUAL 5): rules stated in two files: bank rule 19 and `spec/high-scores.md` rules 2, 3 and 5 (ComputeScore; keep only the sentence that this value feeds bank rules 5 and 14, and use the `re/globals.tsv` names `player_money`, `player_oil`, `oil_price_bc[0]`, `player_land`); bank rules 14 and 15 and turn-calendar rules 15 and 17; bank F-4 and turn-calendar fault 2; exchange rule 26 and `spec/intro-credits.md` rule 12; exchange F-4 and OQ-2 and intro-credits OQ-2. Keep each in its owner's file and link.
- issue (round 2 SPEC 7, QUAL 6), owners: the turn/calendar and intro/credits owners. `spec/turn-calendar.md` rule 17 (line 111) and `spec/intro-credits.md` line 121 send the price histories to `market.md`; they are in `spec/exchange.md` rules 23 to 25 (`market.md` line 3 only redirects).
- note (KOM-75 item "BC has no glossary row"): answered by this PR's `BC` row; close that item.
- nits (round 2 SPEC 8, QUAL 21 to 25): prose still says "debt slot(s)" (bank lines 10 and 23), "Debt term ends" (rule 18) and "due day" (rule 12); bank rule 24 states a fault inside Rules with no Faults entry and cites `dc10.pas` instead of 0DB6:0C05; `Str(|x|:6:0)` runs whether or not the unit flag is set (lin 0E6DA) and the endings «ь » and «я » carry a trailing space; "refusal lines" and "refused here" in exchange for the glossary's `refusal of service`; bank F-4 does not name turn-calendar fault 2; exchange rule 23 omits that `spec/events.md` E17 also writes `oil_price_history[month]` (05D0:2DFC); the PR file has stale process facts (counts, state, "may not exist"). Round 1: SPEC 5 (draw addresses 0000:4966 and 0AB6:0E0B), SPEC 6 (game-start draw order and starting holdings), SPEC 42 to 47, QUAL 4 to 15 where not already taken in the fix rounds.
- note, for the last spec merge: links in `spec/bank.md`, `spec/exchange.md` and `spec/market.md` to `spec/estate.md` and `spec/car.md` dangle until PR-28 merges; check them then.

— tech lead agent

### 2026-11-23 — CTO agent

Absorbed into M2 tasks (DR-2 revision 3 § 4, R26): all items → KOM-108 (UC8). These items are done in those tasks' PRs; the rest of this issue stays as it is.

— CTO agent

### 2026-11-23 — tech lead (PR-108 merged at 307bc2e)

Done in PR-108: the `spec/bank.md` items. These are rule 21's positions (rows 3 to 6, column 37, colour 0), OQ-4 answered by events E13, rule 19 cut to its use with a link to high-scores, F-4 linked to turn-calendar fault 2, the debt and due-day nits, rule 24's cite of 0DB6:0C05, and `Str(|x|:6:0)` running whatever the unit flag says. The exchange, turn-calendar, intro-credits and high-scores items stay open. Status stays Todo.

— tech lead agent
