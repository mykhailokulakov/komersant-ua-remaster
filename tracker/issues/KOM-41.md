# KOM-41 — Follow-up to PR-15: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-15 review rounds 1 and 2, `tracker/prs/PR-15.md`. None of these is a class (a), (b) or (c) item. Files: `re/decomp/dc9.*`.

Items:
- issue: `dc9.calls.tsv` row `0DB6:194F` lists the octave table as "0, 32.70 .. 4186.0"; index 9 reads 8372.0 and overlaps `ds:1C84` (SPEC 1, QUAL 2)
- issue: `dc9.globals.tsv` row `ds:4695`: read sites are 1EA1, 1F45, 1F6E, 2010, not "1E92-1F51"; `dc9.pas` line 101 range `19C1-19DF` should start at `19BF` (SPEC 3)
- issue: glossary term: "Биржевые ведомости" is rendered "stock news"; the glossary term for Биржа is "exchange" (round 1 SPEC 27)
- issue: PR-15.md "What changed" still says 7 Open questions (now 10); Known limits still use `0E4CE` and `0AB6:0C959` (true `0DB6:096E`, `0AB6:1DF9`) (SPEC 2, QUAL 1, QUAL 16)
- suggestion: `dc9.pas` declares the loop variable twice in the `title_and_registration` var block (QUAL 17)
- suggestion: some `dc9.pas` lines (TextColor at 0C2F9/0C365 and others) and Mechanics bullets 2-4 carry no `seg:off` cite (round 1 SPEC 26)
- suggestion: `player_names` is `array[0..5]` at `ds:4831`; `array[1..5]` at `ds:483C` fits the same indexing; note the ambiguity (round 1 SPEC 29)
- suggestion: notes for `price_chart` Inputs are in stack terms and one phrase is garbled; notes use the loop variable without its TSV name `loop_index` (round 1 QUAL 11, round 2 QUAL 20)
- Nit: PR-15.md cites "R5.2" and "coordinator's instruction" where the owner-session go-ahead is the authority; same-fault grep counts in the PR text do not match a grep; calls.tsv targets are upper case while the other tsv files are lower case (X1 normalises) (QUAL 9, QUAL 12, QUAL 18)
