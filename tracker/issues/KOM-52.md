# KOM-52 — Follow-up to PR-11: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-11 review rounds 1 and 2, `tracker/prs/PR-11.md` § Review record. None of these is a class (a), (b) or (c) item. Files: `re/decomp/dc5.*`. Merged as b6b3ce3.

Items:
- issue: term drift left by the round-1 renames: `dc5.pas` line 216 writes `helper_names` where the globals row `ds:0598` and notes call the table `helper_name_table`; line 89 still says `i = ds:468c` for `loop_counter`; line 93 still says "a stranger (waiter)" (QUAL 1, round 2)
- issue: `dc5.pas` line 83 calls `OpenPanel(` without the `?` that `dc5.calls.tsv` and Q7 carry (QUAL 2, round 2)
- issue: PR-11.md text is stale: Known limits "the true first element address is not stated" (every array is now keyed at element 1); What changed says "the 15 locals" (it is 15 frame offsets, one declared local) (QUAL 3, SPEC 25)
- issue: `ds:X[p]` notation mixes element-1 addresses (changed lines) and displaced bases (unchanged comments at `.pas` lines 29, 95, 110, 194, 198, 210, 226, 263); pick one (QUAL 4)
- issue: names differ from the merged `spec/ds-typed-constants.md` for the same four tables (`helper_name_table`/`detective_name`, `helper_greeting`/`greeting_word`, `helper_advice`/`detective_report`, `stranger_address`/`apology_phrase`); Q3 should cite its settlement of `ds:03A4` as day and `ds:03A6` as month (SPEC 2); X1 (KOM-21) reconciles
- note: `spec/comcase-cmr.md` line 32 disagrees with the code (greeting only when `ds:469f` is set; rounds 2 to 4 only inside the 30% branch with `stolen_oil_flag[p] = 0`); already filed on KOM-39 (SPEC 1)
- Nit: globals row `ds:46a1` cites `06692` (the `je`) where the `cmp` is at `0668d`; the PR cites `06439` for the 1.0 store, it is at `0643b`; notes line 18 gives the data end as `076c0`, it is `076cd`
- Nit: the `?` sits in different places (`mafia_contact[p]?` vs `player_rank?[p]`); `timer_3c4` is keyed at `ds:03c6`; `helper_greeting` row omits the greeting at `ds:1078`; Mechanics lines 81 to 83 lack the "intent" marker; `.pas` line 232 calls `ds:468e` `advice` where the row says `visit_total`; Q7 says "first 40 lines" where the PR says "20 to 140"
- Nit: `dc5.calls.tsv` row 5 omits that `PlayComcaseNote` skips `Sound` when `ds:469e = 0` (`1315e cmp [469e],0; je 131b1`)
