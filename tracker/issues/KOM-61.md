# KOM-61 — Follow-up to PR-21: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-21 review rounds 1 and 2, `tracker/prs/PR-21.md`. Files: `re/decomp/dc*.*`, `re/globals.tsv`, `re/symbols.tsv`, `re/DECOMPILING.md`, `tracker/issues/KOM-21.md`.

Items, each with its label:
- issue (SPEC 1, round 2): `re/decomp/dc8.globals.tsv` evidence cells still say "goods" and point at OQ12: lines 32-38 ("hold_* names ? (Open question 12)"), 45 ("12 = goods count is inferred"), 46. Reword to months; OQ12 now says the names are settled.
- issue (R13 residual, decided not to block KOM-21): bare 4-hex tokens in about 1,000 lines of `dc*.pas` and `dc*.notes.md` prose, about 490 bare tokens in `.tsv` evidence cells, mixed range forms (`13047..0DB6:54FF`, `0DB6:5053..12bcd`), five-digit hybrids in the PR text. Not mechanical: each needs a read. KOM-21's criteria (globals table, S1.3) do not depend on it.
- issue (QUAL 1, round 2): three PR-21 sentences are stale: "The bare 4-hex conversion in the tsv files is heuristic", DECOMPILING.md "Inputs rows" (only the array-key rule and `DS:OFFS` changed), "69 game routine rows ... U13F2" (68).
- issue (QUAL 2): the KOM-21 build comment cites R11 item 2 for "no re/calls.tsv, no split"; no ruling says that. Cite the real source.
- suggestion (QUAL 3, round 1 QUAL 4): the array-key rule does not cover a scalar in an array's element-0 slot (DS:03B1/03B2, 03C4/03C6, 4672/4674); add "a separate scalar in that slot is its own row".
- note (SPEC 23, QUAL 8, QUAL 20): `text_buf` ([bp-0x200], 256 bytes) overlaps `advice_set_stored`, `advice_set_loaded`, `ring_limit`; say in the header that they are reused compiler temporaries.
- note (round 1): dc keys for the bank arrays keep displaced-base keys (401E means `debt_balance` in dc files, `credit_total` in `globals.tsv`); keys 03C4, 0508, 4672, 487F shared in dc files; resolved only through `aliases`.
- note (round 1 QUAL 2): `debt_*` names the lending side; the glossary «долг» row is KOM-56(a), and the five `debt_*` rows follow it.
- nits: SPEC 25-27 (mixed ranges, three upper-cased Real48 words in dc2.pas, unbalanced parenthesis in DS:4693 evidence); QUAL 16 (birthday_day cites 0AB6:12A5, the store is 0AB6:12A7), 17, 18 (stray blank line in DECOMPILING.md), 19, 21, 22 (stale test counts in the PR, dc8 OQ4 wording); round 1 QUAL 25-28 (bare offsets in `extent`/`aliases`, lowercase `byte` types, spelling `colour`/`color`, scratch names, 14 `proc_` mentions in symbols notes).

For KOM-44: the new names make `re/procs.tsv` print doubled prefixes (`U05D0.U05D0.DailyEvents`, the H1 bug); `tools/annotate.py:169` hard-codes `U05D0.proc_19ce` in the split rows; `tools/catalogue/src/lib.rs` `is_procedure_token` accepts only `.proc_XXXX`.
For KOM-48: `spec/catalogue` `context` columns (and `spec/ds-typed-constants.md`, `spec/comcase-cmr.md`) still hold old `proc_XXXX` names; `catalogue check` ignores context and passes.
