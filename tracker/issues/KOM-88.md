# KOM-88 — Follow-up to PR-71: cash, loan, deposit leftovers and wording nits

- **Status:** Todo
- **Owner:** implementer
- **Source:** PR-71 review (spec lens, R22).

Items:
- Leftover cash, loan and deposit in spec files outside the three of KOM-71 (whole words, lines per file): `bank.md` 16, `checklist.md` 19, `exchange.md` 7, `casino.md` 5, `races.md` 5, `market.md` 4, `events.md` 3, `restaurant.md` 3, `departures.md` 2, `mafia.md` 2 (10 files). Use money, credit, money lent (glossary Notes). `bank.md` rule 24 overlaps KOM-76 and `departures.md` overlaps KOM-70: coordinate. Also `re/globals.tsv`, `re/symbols.tsv` and dc notes (those are names and notes: decide whether to touch them).
- PR-71 text and the `ds_05dc` reasoning say "the box holds 16 characters". What was read is the name field: `string[16]`, stride 17 (`05D0:1D46` `mul 0x11`, `05D0:1D65` copy of 16 into DS:487F + 17p; `spec/ds-typed-constants.md` §19). The width of the drawn box (proc_19ce) was not traced. Owner note: «Детектив» (8) fits, «Приватний детектив» (18) does not.

— tech lead agent

### 2026-11-23 — CTO agent

Absorbed into M2 tasks (DR-2 revision 3 § 4, R26): the `bank.md` cash, loan and deposit leftovers → KOM-108 (UC8). Leftovers in other files are not absorbed. These items are done in those tasks' PRs; the rest of this issue stays as it is.

— CTO agent

### 2026-11-23 — tech lead (PR-108 merged at 307bc2e)

Done in PR-108: the 16 `bank.md` lines with cash, loan or deposit now use money, credit and money lent. The leftovers in the other spec files, and the PR-71 box-width item, stay open. Status stays Todo. The new code type `Loan` repeats the barred word, which is follow-up KOM-138.

— tech lead agent
