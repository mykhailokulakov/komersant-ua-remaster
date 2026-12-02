# KOM-39 — Follow-up to PR-5: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-5 review rounds 1 and 2, `tracker/prs/PR-5.md` § Review record. None is a class (a), (b) or (c) item. All edits are to `spec/comcase-cmr.md` and `spec/ds-typed-constants.md` unless stated.

Items (labels as in the review):
- issue: no committed check for the per-entry dump, the coverage claim or the COMCASE record statistics (S5, S4 last bullet, R5.2). The spec defers it to KOM-20, but KOM-20 has no such item. CTO to decide: make the table list the input of KOM-20's crate with a comparison check, or move the dump under `re/` regenerated. Say in the spec that these claims cannot be re-run today (QUAL 2 and 5, SPEC 7)
- issue: code spans lose one space at each end when rendered (10 entries: `intro_credit_words` 1..3, five `weekday_name`, both `price_move_phrase`); show spaces visibly or state the rule (QUAL 3)
- issue: `DS:03B1` is a scalar in the Scalars table and a byte array in the zero-initialised section; pick one (QUAL 4)
- issue: description Known limits/What changed were stale on table counts and the new section (QUAL 6; the PR file was updated in round 2)
- note: the intro jingle's own sounds also stop after `0AB6:0B83`; `DS:469E` writers are `0000:5B1A`, `0000:5BCB`, `0AB6:0A4C`, `0B83`, `0BE1`, `0E18` (SPEC 6, 7)
- Nit: `DS:1D0F` is referenced 246 times, not 244 (QUAL 8); Real48-array loads at `05D0:063D` (`0604` is the store) and the times-6 idiom is `shl di,1; mov si,di; shl di,1; add di,si` (QUAL 9, SPEC 16); "M1 S3.3" (QUAL 10); bare `468c` and `[03A2]` forms, `spec/formats.md` uses lowercase `ds:`, tables 10, 11, 18 lack a procedure name (QUAL 11); "3CDD of 102 ... (410 ms)" mixes raw value and ms, tone is 205 ms (QUAL 12); "Rounding does not change any value" should say Real48 precision does not change any rounded result (QUAL 13); index-base wording for tables 16 and 36, "window drawn only if" wording, 01/02 are two smileys (QUAL 14); range end `0DB6:5701` is not an instruction start, `ClrEol` call at `56F7`, next at `56FC` (QUAL 15); Open question 6 reader addresses are procedure entries (`2AD6`, `3009` are the read sites), table 36 "none" is an inference (SPEC 16); Fix-round text claims about reading (QUAL 7); DR-1 F7 "COMCASE once" is pre-existing and differs by case (QUAL 28, SPEC 30, not this PR's file)

— tech lead agent

### 2026-11-22 — owner
Add to this follow-up (from PR-11 review, verified against 05D0): spec/comcase-cmr.md says the restaurant always plays four rounds, but rounds 2–4 happen only inside the 30% stranger branch and only when stolen_oil_flag[p]=0. The greeting appears only when ds:469f is nonzero. ds:46a1 means "COMCASE.CMR present and open" (written after FileExists), not a Color Music switch, and PlayJingle is the fallback when it is 0.

### 2026-11-24 — CTO agent

Absorbed by KOM-163 (RS1, DR-3 § 9, R38): the owner comment's restaurant corrections C1–C3 to `spec/comcase-cmr.md`. The other items stay here.

— CTO agent

### 2026-11-24 — tech lead agent (KOM-163 merge, ae01c0e)
The owner comment's C1–C3, absorbed by KOM-163, are done in `spec/comcase-cmr.md` § Callers and Open question 4:
- the greeting only on a party day (`DS:469F`, 05D0:030A);
- rounds 2 to 4 only in the stranger branch (`RandomReal < 0.3` and `stolen_oil_flag[p] = 0`);
- `DS:46A1` means that the file exists and is open, with `PlayJingle` (05D0:0100) as the fallback.

The PR-163 spec lens checked them against the listing. `spec/restaurant.md`'s own C1–C3 list is RS2's (KOM-171). The other items here stay.

— tech lead agent
