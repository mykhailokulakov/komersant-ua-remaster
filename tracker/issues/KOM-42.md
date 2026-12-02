# KOM-42 — Follow-up to PR-18: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-18 review rounds 1 and 2, `tracker/prs/PR-18.md`. None of these is a class (a), (b) or (c) item. Files: `re/decomp/dc12.*`.

Items:
- issue: align 57ae's label with DC10's final table (library by the rule, R11 item 3); the full pseudo-code stays; reword notes row, Open question 3, PR text "game by the rule's tie-break" and cite R11 item 3 instead of "coordinator's instruction"
- issue: `author_rows` names the stack local in `dc12.pas` lines 264-310 but ds:0340 in globals and spec; rename the local; use the globals names (`player_money`, `player_debt?`, `player_debt_schedule?`, `player_bankrupt?`) in the `.pas` (QUAL 1, SPEC 13)
- issue: classification cites commit ab18c62, which no branch contains now; cite 2f56170 or the merged DC10 file (QUAL 2)
- issue: type ranges `note_freq array[0..9]` (ds:1c4e) and `semitone_ratio array[0..13]` (ds:1c84) overlap neighbouring tables; spec table cite should point to `spec/ds-typed-constants.md` (SPEC 14, SPEC 15)
- issue: stale counts in PR-18: Open questions are 13 not 9; size is 2,295 listing lines, not "about 2,250" (QUAL 4, QUAL 5)
- issue: notes line 55 says `lines[1..6]`, now `author_rows`; Open question 7 omits caller 05baa; MAIN addresses mix 4- and 5-digit offsets (SPEC 16, QUAL 6)
- nit: `?` sits in the evidence column of `dc12.calls.tsv` but in the name column of `dc12.globals.tsv` (QUAL 7); 5b45 purpose line omits the conditional 3-space prefix and the `!` colour class (SPEC 17)
- note: spec/comcase-cmr.md says the colour comes from DS:3CDB with 7 replaced by 13; the listing takes the colour before the replacement (round 1 SPEC 10); X1 reconciles the array-base convention (element 0 vs first element)
