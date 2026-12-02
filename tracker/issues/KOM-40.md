# KOM-40 — Follow-up to PR-9: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-9 review rounds 1 to 3, `tracker/prs/PR-9.md` § Review record. None of these is a class (a), (b) or (c) item. Files: `re/decomp/dc3.*`.

Items:
- issue: `ds:469b` text: "declined" in notes:43 and Mechanics 5 also covers the forced '0' answer when the player cannot afford the panic price (`03ab8`); the `04b1a` caller of `proc_31b5` is the DC4 sell-side panic (QUAL 18, SPEC 21)
- issue: `dc3.calls.tsv` row `0db6:0458` lists 2 of its 4 call sites (`02b7c`, `02b90`, `02c44`, `02c58`) (QUAL 19, SPEC 22)
- issue: "R48 on every Real constant" is not literally true; `dc3.pas` lines 95-96, 180, 211, 225 repeat constants without R48 (QUAL 16)
- issue: alignment broken by the renames in `dc3.pas` (QUAL 20, SPEC 23)
- issue: Q1 and the PR text, KOM-9 done comment still say "aliases oil_price for p = 0" in PR-9.md and KOM-9.md (SPEC 19, QUAL 17)
- issue: KOM-9.md coordinator entry has no "— <role> agent" signature; PR-9 says "nothing else outside this file" and "R5.2" for uncommitted scripts (QUAL 21)
- suggestion: Q9 could name the month rollover explicitly in the globals evidence of `treatment_left` (SPEC 20)
- Nit: DC3 reviews found the exact fault pattern "name asserts more than the code shows" (`_today`, `ReadKeyExt`, first car); X1 (KOM-21) should re-check DC3 names when it merges the globals
