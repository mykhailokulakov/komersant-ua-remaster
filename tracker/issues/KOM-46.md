# KOM-46 — Follow-up to PR-17: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-17 review rounds 1 and 2, `tracker/prs/PR-17.md`. None of these is a class (a), (b) or (c) item. Files: `re/decomp/dc11.*` and `tracker/prs/PR-17.md`.

Items (labels from the review file; items fixed in round 1 are not repeated):
- issue: Open question Q6 cites `0DB6:1f8a` (linear `0faea`, a `mul` in InsertHighScore); the FormatMoney flag at `10ae7` is `0DB6:2f87` (SPEC 1, round 2)
- issue: PR-17 text is stale: "all game code" (game code is about 2,860 lines after the reclassification), "Nothing outside ... was touched" omits the KOM-17 comment, the size paragraph cites a "coordinator" ruling where R11 point 1 is the record, "9 candidate triples" next to 11 values (QUAL 1, QUAL 26, SPEC 29)
- issue: naming leftovers: `dc11.pas` lines 14-15 `land`/`oil`; `ds:468c`/`468d` as `pick`/`lane`/`ds468c` in the pas vs `scratch_a`/`scratch_b`; globals evidence `FormatHMS(play_time[p])`; "money desk" at pas line 340 (cash desk) (QUAL 2, QUAL 21, SPEC 23)
- note: DC11 names differ from DC12 on main for `ds:448c`, `46a2`, `468c`, `03a1`, `4831`; X1 (KOM-21) reconciles (QUAL 3)
- issue: citations one instruction early or late: calls.tsv `0DB6:2529` (call is at `1008a`), notes `0DB6:34ea` and `0DB6:2a7c`, pas `114D1` should be `114D4`, notes "call at `0DB6:252d`" should be `252a` (SPEC 22, SPEC 25, QUAL 22)
- issue: notes table says `2af9` "not a game procedure call" while `2a8b` is game; Q4 does not say when the race keeps running (only when a later lane laps in the same sweep) and the `225b` note still says "the race ends when a lap makes 4" (SPEC 24, SPEC 30)
- note: the notes heading cites the DC10 rule commit `ab18c62`, now `2f56170` (SPEC 28)
- Nit: "year mod 100" wording in the `1e2e` contract (code subtracts 1900 or 2000); `1.7e37` shorthand in notes and calls.tsv; `array[1..n]` types at the element-0 address in globals; comment alignment after the rename; "0.03% chance" comment; `2af9`'s DC10 verdict is not in the table the lens was given (SPEC 26, SPEC 27, QUAL 23-25)
