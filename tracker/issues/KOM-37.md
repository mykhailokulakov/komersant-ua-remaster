# KOM-37 — Follow-up to PR-3: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-3 review rounds 1 and 2, `tracker/prs/PR-3.md`. None of these is a class (a), (b) or (c) item. Item numbers refer to the lens reports of round 2.

Items (labels as in the review):
- issue: `scoring rule` row has Russian «подсчета очков» and Ukrainian «підрахунок очок», which mean "scoring"; use «Правило подсчета очков» (substring of 0db6:405f) and «правило підрахунку очок» (QUAL 1)
- issue: `room` row has the adjective «кімнатний» for the noun `room`; use «кімната» or rename the term `N-room` (QUAL 2)
- issue: the build-process sentence and the PR say the awk checks the "header"; it compares only the first cell of the header and separator rows; word it exactly or compare the whole line (QUAL 3)
- issue: the awk's source segments (`0000|05d0|0ab6|0db6`) exclude the data segment 1629, which holds game strings («Новым Годом», «Рынок», «Биржа»); SP1 to SP5 may need it, so widen the pattern and the glossary header (QUAL 4)
- issue: the awk fails on a second pipe table or `| --- |` separators in the file, and passes `TODO`, `n/a`, zero-width-space cells, `high-scores` spelling and text after the last pipe; state "exactly one pipe table, `|---|` separator" or harden (SPEC 11, SPEC 13, QUAL 5)
- issue: glossary header says the Russian cell is "as printed", but `Гробл` (05d0:0fde) and `праздник` (0000:0041) are stems; cite 0db6:0b02 with «Гроблей» and use «праздником», or say "word, stem or phrase" (SPEC 12)
- suggestion: the awk is one line of about 870 characters; lay it out over several lines in the block if D2 allows, else keep the prose sentence exact (QUAL 6)
- note: one address per cell; the awk checks format and segment, not that the offset holds a string; run it under gawk and mawk (only macOS awk was tried) (SPEC 12 of round 1, QUAL 8)
- Nit: glossary line 4 is unwrapped; the PR says every negative copy was made with awk, one used `grep -v` (QUAL 19, QUAL 20)

— tech lead agent

### 2026-11-22 — owner
R10: add casino terms (slot machine, roulette, stake, etc.) to spec/glossary.md under a new "casino" capability.
