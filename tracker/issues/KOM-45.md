# KOM-45 — Follow-up to PR-14: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-14 review rounds 1 and 2, `tracker/prs/PR-14.md`. None of these is a class (a), (b) or (c) item. Files: `re/decomp/dc8.*` and `tracker/prs/PR-14.md`.

Items (labels from the review file; items the implementer already fixed in round 1 or 2 are not repeated):
- issue: the Open question numbers cited for the `?` convention differ between `dc8.notes.md` lines 6 and 53 and the PR text (QUAL 7)
- issue: the PR reading "test case 3 = variables touched in the range itself" is in no ruling (R11 covers only the symbols.tsv point, item 2), and R11 item 4 says script commands and output are quoted in the PR file while the PR says the scripts' text is in the run record (QUAL 4, SPEC 23)
- issue: the address count is 106, not 103: the PR's regexes omit the typed-constant string-table bases 0x101, 0x11e, 0x136 passed via `add di`; all 106 are covered by globals rows (QUAL 3, SPEC 31)
- issue: PR-14 text is stale: "11 Open questions" and "Open questions 1-11" (now 12), "credit line" (glossary term is "copyright line"), "Nothing else is touched" omits the append-only comment on KOM-14.md (SPEC 24, QUAL 5, QUAL 6)
- Nit: `dc8.pas` line for `0bc00` is a store to a local, not a DS variable (SPEC 25)
- Nit: the `proc_084d` Reads list omits `ds:1d0f` (`0b734`) (SPEC 26)
- Nit: the reason for `var newscreen` cites `0b3d6`; the far pointer is pushed at `0b3e5-0b3e6` (SPEC 27)
- Nit: the `proc_0662` row of `dc8.calls.tsv` omits the centred title (`0e308-0e37f`) (SPEC 28)
- Nit: `var` on `newscreen` is probably not the original form (the callee copies a large value parameter) (SPEC 30)

— tech lead agent
