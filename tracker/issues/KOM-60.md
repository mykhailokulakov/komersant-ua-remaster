# KOM-60 — Follow-up to PR-22: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-22 review rounds 1 to 3, `tracker/prs/PR-22.md`. Files: `spec/catalogue/part1.tsv`, `spec/glossary.md`, `tracker/issues/KOM-23.md`, `tracker/issues/KOM-31.md`.

- issue (SPEC 12, lens called it blocking, rejected): speaker vocabulary across parts. Part1 `insurer` vs part2 `insurance agency` for one window title; settle with KOM-59's item on speaker vocabulary, in one rename pass.
- issue (SPEC 13, QUAL 15): `str_0000_1e65`, `str_0000_3281`, `str_0000_428f` are `system` but complete the secretary's sentence; bill windows carry `system`, `narrator` and `hospital`. One value per window title.
- suggestion: PR-31's glossary lint (rule G) reports 4 part1 rows: `str_0000_119f` (deliberate, KOM-56 settles the glossary «долг» row), `str_0000_2967` «застрахувати будинок», `str_05d0_0c7d` «% від доходу!», `str_05d0_10e8` «отруїлися» (word forms). Whichever of PR-22 and PR-31 merges second needs `[term-exempt: reason]` marks or glossary forms so `catalogue check` stays green.
- note: the KOM-23 and KOM-31 comments may still list «У результаті чого нафта» (row 10a4 is «Внаслідок чого нафта»); the relative table is dc6.pas:67.
- note: nothing guards the credit rows `str_0000_5a14` and `str_0000_5a28` against later edits (checker compares uk only when the fresh uk is non-empty); own task if wanted.
- accepted: comments on KOM-23, KOM-31 and KOM-56 are outside KOM-22's Approved writes; the CTO settles whether cross-issue comments are allowed.
