# KOM-54 — Follow-up to PR-12: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-12 review rounds 1 to 3, `tracker/prs/PR-12.md`. None of these is a class (a), (b) or (c) item. Files: `re/decomp/dc6.*`.

Items (items fixed in rounds 1 and 2 are not repeated):
- issue: `0ab6:0bbcd` mixes segment and linear notation (`dc6.globals.tsv` ds:4691 row, `dc6.notes.md` Open question 6, PR file); write `0ab6:106d (linear 0bbcd)` (round 2 SPEC 2, QUAL 3)
- issue: `dc6.calls.tsv` row 4 (`U0DB6.proc_0909`) still says "first 07717"; the first store into ds:1d0f in range is `0803d` (round 2 SPEC 3, QUAL 2)
- issue: names inside DC6 versus DC5 differ: `strbuf_a..c` against `text_1..3`, `AmountEvent?` against `Gain`, `player_wealth` against `player_rank?`; X1 reconciles (R11 item 2) (round 1 QUAL 10)
- issue: `?` marks sit in the name column of `dc6.calls.tsv` and in the evidence column of `dc6.globals.tsv`; `dc6.notes.md` Open question 1 says globals names it `player_wealth?` (round 2 QUAL 5)
- note: `ds:4697` and `ds:4698` are single bytes shared by all players; a remake decision for AR1/AR2 beside Open question 3 (round 2 SPEC 4)
- note: whether game start clears the whole data segment (another clear of `ds:4697`) was not checked (round 2 spec lens limitation)
- Nit: PR-12.md Known limits calls the first oddity "probably intended" under "probable oddities"; process statements in its "Fix round 1" section (round 2 QUAL 6, 7)
- Nit: string address form in `dc6.calls.tsv` row 3 (code addresses against DS string offsets elsewhere); glossary term for «счету» in the `ds:44f2` row; prose in the TSV header lines (round 1 QUAL 25-27)

— tech lead agent
