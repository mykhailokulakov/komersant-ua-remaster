# KOM-53 — Follow-up to PR-16: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-16 review rounds 1 and 2, `tracker/prs/PR-16.md`. None of these is a class (a), (b) or (c) item. Files: `re/decomp/dc10.*`, plus the cross-PR items below.

Items (items fixed in round 1 are not repeated):
- issue: `2b53` and `2c30` are `game (tie-break)` in DC10 but library in DC11 (`dc11.notes.md:15-16`); DC10's own `2c30` evidence says G1-G3 are clearly absent. `57ae` is library in DC10 and game in DC12 (KOM-42). DC10 is authoritative (R11 item 3): settle the three and make the counts (26 game, 8 tie-break, 32 library) agree across dc10, dc11 and dc12 (SPEC 14)
- issue: `dc10.notes.md:130` numbers the `0fd1` draws R1..R4 in expression order; the listing draws R2, R1, R4, R3 (`0EC1F`, `0EC73`, `0ED00`, `0ED3A`), with the `t` draw (`0EBF0`) first when k >= 8; `dc10.pas:201-203` lists them in order but puts `0EBF0` last (SPEC 15, QUAL 1)
- issue: PR-16.md says the rule text was not changed, but line 5 changed from "cites the `0DB6:off`" to "cites an address"; the G1-G3 lines are unchanged (QUAL 2)
- issue: ds:44ce and ds:44d4 are "market values" in prose but `market_trend_a?`/`market_trend_b?` in globals and `UpdateMarketTrends?` in calls; "value" also names `player_value_a..c`; pick one term (QUAL 3)
- issue: `notes:137` and `globals.tsv:42`: the tick at `0000:0120E` also needs the second to differ from ds:1d14 (`0000:01205-01209`) and stores the `1b34` result into ds:4876 at `0000:01213`; only proc_1ef8 (`0FA9B`) is named as storing it (SPEC 18, QUAL 4)
- note: DC11 and DC12 cite the rule at `ab18c62`, which is not in main's history after the rebase (the rule is `2f56170`); DC10 writes `0DB6:` plus 5 hex digits (linear), DC11 and DC12 write 4 digits (seg:off); `globals.tsv:29` cites `0DB6:1FF9` (seg:off); X1 reconciles names (SPEC 20, QUAL 5)
- Nit: `54d3` row cites the ds:469e read at `10180` (outside 54d3; the read inside is at `1315E`); `57ae` row cites `133C1` for 03dc (it is `proc_03a1`; 03dc is first called at `1340C`); `1919` row cites `0000:0A83` (GetTime; the store is `0A8D`) (SPEC 16, 17, 19)
- Nit: Open question 1 says names from `spec/formats.md` carry `?` in globals (they do not); PR-16.md "rating variables" after the rename to Score; Known limits and Open question 3 disagree on ds:44d4; stale commit `cc87f40` in the PR file (QUAL 6, 7, 8)
- suggestion: `.gitignore` entry `.venv/` does not match the `.venv` symlink; use `.venv` (round 1 QUAL 32). `spec/formats.md:12` names `167B` where `1783` calls `16F0` (round 1 QUAL 33)

— tech lead agent
