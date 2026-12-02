# KOM-57 — Follow-up to PR-48: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-48 review rounds 1 and 2, `tracker/prs/PR-48.md`. None of these is a class (a), (b) or (c) item. Files: `tools/catalogue/`, `tools/annotate.py`, `docs/rules/build-process.md`, `tracker/prs/`.

- issue: `write` leaves `.partN.tsv.tmp` files behind on any error, and a rename failure between the renames leaves mixed parts; remove the temp files on error and reword the doc comment at `lib.rs:614` (round 2 QUAL 1, SPEC 18)
- issue: inline copyright lines `str_0000_5a14` and `str_0000_5a28` are translatable and not guarded by `check`; mark verbatim (round 1 SPEC 5)
- issue: a removed id holding only hand-edited context is dropped silently (round 2 SPEC 14)
- issue: no test pins `SET_ROUTINE_OFFSETS` to the `System.Set*` rows of `re/symbols.tsv` (U1 survives); no negative case for the `push ax` length-word check or a reversed segment range (round 2 QUAL 3, QUAL 4)
- issue: `cargo clippy -p catalogue --all-targets` warns `needless_lifetimes` at `lib.rs:135` while PR-48 says clippy is clean (QUAL 2)
- suggestion: split long functions `ds_tables`, `inline_literals`, `ds_entries` (round 1 QUAL 9)
- note: `tools/annotate.py` (KOM-44 H8) must drop a literal when any use is a `System.Set*` operand, or the listing test and the catalogue diverge (round 1 SPEC 6)
- note: PR-20.md still says 522 / 209 / 731; the correction is in PR-48.md (round 1 SPEC 4)
- Nit: `docs/rules/build-process.md:52` "holds every string reference of the listings" overstates after R12/R16; PR-48.md "How it was tested" still says 19 tests and 713 entries; test `merge_names_what_changed_and_refuses_a_repeated_id` covers two behaviours; `by_id` map built twice; `inline_literals` doc cites R12 not R16; a literal past the image is blamed on `re/segments.tsv`; a temp-file write error names the part, not the `.tmp` path

— tech lead agent

**Comment (tech lead):** hunt 5 finding F3 is filed in KOM-63 (Hunt 5 fixes, security). It widens the credit-line item here: the inline credit rows marked verbatim by hand (part2 rows 72, 73, 102, 103, 104; part1 str_0000_5a14, str_0000_5a28; part3 str_0db6_6014) are unguarded by check. Fix it together with this item; KOM-63 carries the evidence.

— tech lead agent
