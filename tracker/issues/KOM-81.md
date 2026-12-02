# KOM-81 — Follow-up to PR-32: non-blocking review items

- **Status:** Todo
- **Owner:** CL2/CL3 inputs: QA; spec fixes: spec author (implementer); the CTO schedules it
- **Source:** PR-32 (KOM-32 CL1) reviews, rounds 1 and 2, merged at d4cce4a. None of these blocks. Details in `tracker/prs/PR-32.md`.

## First input for CL2/CL3: coverage gap

All 11 scenarios stay on 1-Jan-2000 because the daily events' draws are not modelled. Not covered ("not counted" table): bank money (borrow, lend, maturity), month end and year end after the start, events, mafia, restaurant, races, casino, the races soft lock (needs a forced seed). The casino soft lock is recorded as not reachable by script. A scenario beyond the 11 is a new task (R8). Note: S3 uses the bank on day 1, not "idle to day 2" as coordinator answer 4 said (day 2 is a Sunday and the daily events are unmodelled); the PR should name it as a departure.

## Spec fixes (R17, settled against the listing)

- `spec/high-scores.md` rule 12 and fault 2 are wrong about 0000:0B11: `year_number := year - 1999` at 0000:0B07 comes before `LoadScoreTable(year_number - 1)`, so it never runs with `year_number = 0` (turn-calendar 16.7). The reachable part is F8 before the first tick: `ShowHighScores(255)`, title 2255 over the never-loaded table (F8 handler 0000:8016-8022 in `re/asm/0000.asm`). The checklist's S9 is right.
- `spec/bankruptcy.md` rule 1 says Bankruptcy has two callers; the listing has four (0000:14EE, 0000:19FC, 0000:318D from the market, and an event call at lin 068BC in `re/asm/05d0.asm`).
- PR-32 R17 conflict 2's premise is false: a day did pass at the first tick; only whether a purchase redraws the panel is open.

Done in PR-81 (86f8bfd): the three spec fixes above. Open: the items below.

## Checklist wording and small items (spec/checklist.md, PR-32.md)

- "five / six numbers" (checklist lines 30-31, PR-32.md:22).
- S7 and S8 are listed as "approximate" in the header but the word is not in their sections; S9 calls its rows approximate although only the title depends on Open question 2 (cite the listing 0000:0B07, not "the reviewer's reading").
- S8 has no exactly visible prediction now; a request above 177 (`P f4 n 2 0 0 enter`) would show the «У вас нет столько нефти» box.
- S11's title says "a collapse that is avoided" and its Draws line lists 89, both after the single dump.
- Address range `0AB6:112C-1163` runs into the cash draw; the oil store ends at 0AB6:115F (dc8.pas says 112C-1158). S6 cites estate E2 (house sale) where car C5 covers the car sale. S8 rules: add 14, 15, 18. S1 does not predict the «Подоходный налог: 3» line of screen 14. Line 20 should name k = 7 for the first tick. The glossary awk output is not shown in the PR's checks.
