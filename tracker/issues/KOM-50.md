# KOM-50 — Follow-up to PR-7: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-7 review rounds 1 to 3, `tracker/prs/PR-7.md` § Review round 1 to 3. None of these is a class (a), (b) or (c) item. Files: `re/decomp/dc1.*`. Items the implementer fixed in rounds 1 and 2 are not repeated here; the ones below were open at the merge head (1ce275d).

Items:
- issue: `dc1.notes.md:3` still says "Addresses are linear = MAIN offsets", while the Conventions section says SEG:xxxxx five-digit forms are linear and four-digit SEG:xxxx forms are segment:offset; four-digit forms also occur outside `dc1.calls.tsv` column 1 (notes 56, 68; calls.tsv evidence rows 5, 6, 9); the section writes `re/asm/SEG.asm` in upper case but files are lower case (QUAL 5, round 2)
- issue: `account` is a glossary term (cash balance); the round 2 rename to `slot` settles it, but `dc1.pas` still names the 12 credit/debt slots by the loop variable only; X1 (KOM-21) should give the 12 slots one glossary-based name (QUAL 2, round 2)
- issue: PR-7.md wording: "not committed, as the CTO instructed ... and not committed" repeats itself, "CTO instructed" and "CTO ruling" should cite R11.4 and R11.2, "the two analysis scripts" are three test-case scripts, and the Fix-round line says HolidayGreeting callers are the same in `.pas` and notes although the `.pas` header gives none (QUAL 6, SPEC 7, round 2)
- note: `dc1.calls.tsv` and the first-call text rest on call structure only for `U0DB6:01e4` (menu), `19c0`, the CreditOffers loop and `proc_1c3a`; their bodies belong to DC10 to DC12 and X1 should re-check the first-call order when it merges (spec lens round 2 limitations)
- note: ds:44d4 and ds:44c8 evidence is recorded in OQ1 and OQ2 for X1 (KOM-21), together with the DC3, DC4 and DC10 readings; this range does not settle element 0 as one oil price versus per-player prices
