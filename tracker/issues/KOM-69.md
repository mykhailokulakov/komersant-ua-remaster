# KOM-69 — Hunt 6 fixes (process documents)

- **Status:** Todo
- **Owner:** tech lead (docs/rules and process items) and implementer (F6 sweep)
- **Source:** hunt 6 (area 6, Process documents), recorded in `tracker/hunts.md`. All findings non-blocking. Evidence at 5afd05f.
- **Overlaps:** F3 overlaps KOM-44 H7 (Checks count); the process-document items KOM-58, KOM-62, KOM-56 (c) and KOM-35 QUAL 5 are the same files, so do them in one pass with this issue.

Resolved, no work left:
- F1: settled by R19 (vclock) and R21 (coordinator), owner rulings on main in b1004b1. The "relayed by <role>" signing rule is covered by R21.
- F4: settled by R20 (one commit identity per role), same commit. The docs text it implies is item I1 below.
- F5: fixed in the briefs; implementers now read every ruling.

Items, each with its fix:
- I1 (docs, from R20): add the identity rule to `docs/rules/build-process.md`: one table, role to name and email (`<role> agent <role>@commers.local`); commits use `git -c user.name=... -c user.email=...`, which sets author and committer; check `git log --format='%an <%ae>%n%cn <%ce>' main | sort -u` against the table (history before R20 is not rewritten, so the check starts after b1004b1). State the tracker signature form once in `tracker/README.md` (one of "tech lead agent" or "tech-lead agent", matching the table).
- F2 (PR record): PR-22's file gets a merge line and the reviewed state of round 2 (done with this issue's commit: the file records "Merged as 5736961" and that round 2, head bcd7249, was the last review on record, "changes requested", with the fix-round head 2362475 never reviewed). Add the same merge line to PR-21, PR-6 and PR-55 (merge commits d7f0ab1, 4e6927d, d6dab0a). Procedure step 4 writes "Merged as <hash>" into the PR file in the bookkeeping commit.
- F3 (checks pasted): `build-process.md` § Checks says to paste `cargo test --workspace 2>&1 | grep '^test result'` and each check's last line verbatim, and to record the post-merge run on main in the bookkeeping commit. Correct PR-21.md:36 and :55 ("7 + 3": 22 catalogue + 3 rec at its heads) and PR-55.md:67 ("22 tests": 22 + 3 + 2).
- F6 (DONE, PR-69 merged 9b3b44b; `debt_*` names money owed TO the player): rename `debt_*` to `lent_*` in `re/globals.tsv` (DS:4000 `debt_total`, `debt_balance`, `debt_rate`, `debt_due_day`, DS:468A `debt_rate_percent`), keep the old names in the aliases column, and carry the rename through every file that uses them. Do it as ONE sweep across all files, AFTER the open spec PRs (PR-26 to PR-30) have merged, so it conflicts with none of them. Do not start it before then. Also reword `spec-task-notes.md:21` to use the globals.tsv names (`credit_total` for DS:4018).
- F7 (R13 half-applied): the `build-process.md:58` awk accepts `^(0000|05D0|0AB6|0DB6):[0-9A-F]{4}$`, and KOM-56's glossary is written in that form before it is relied on; `seg:off` becomes `SSSS:OOOO` in standards.md (:35, :60), project-rules.md (:15, :20) and build-process.md:55. Outside area 6, for their own areas: `spec/formats.md` (:17, 19, 22, 60) and `re/DECOMPILING.md` (:29, 37).
- F8 (R9 cadence): `tech-lead-procedure.md` step 4 now says: on merge, if the pending window holds 3 or more merges, write "Hunt N due" in `tracker/hunts.md` and say so in the report (done outside the repo with this issue). Whether further merges must stop until the hunt is recorded is the owner's call; not adopted here.
- F9 (INDEX prose): the "Ready now" line in `tracker/issues/INDEX.md` is deleted; the status column is the only source (done with this issue's commit). Procedure step 4 must not reintroduce it.
- Station gap: process-document fixes have no owner. This issue is that owner: it takes KOM-44 H7, KOM-58, KOM-62, KOM-56 (c) and KOM-35 QUAL 5 as one batch.

— tech lead agent

**Comment (tech lead):** the F6 `debt_*` to `lent_*` sweep is now unblocked: all spec PRs (PR-26 to PR-30) have merged. Do it as ONE sweep across all files, including the spec files. Hunt 8 counts 64 uses of `debt_*` in the specs now (29 in bank.md, up from 20 at hunt 7); bank.md:10-11 states the inversion openly and drops that sentence when renamed. Hunt 8 finding F3 (aliases of globals.tsv) touches the same file; do the rename after or together with KOM-80 F3, so the aliases column keeps the old `debt_*` names.

— tech lead agent

### 2026-11-22 — implementer agent (design)

Scope: F6 only (R22). Branch kom-69-lent-rename from main 8ae1fc1.

**Pre-flight: matches, with 2 mismatches.** (1) `spec-task-notes.md` does not exist in the tree, so the "reword :21" part has nothing to edit; I drop it. (2) The issue counts 64 spec uses; now 42 `debt_*` tokens in spec/ (see table). Direction checked in re/globals.tsv (rows 93, 94, 96, 99, 100, 131) and the rules cited there (bank.md rule 12 lend branch, 18 term end, 21 panel): all five `debt_*` rows are lending side; `credit_*` rows (4018/401E, 41AA, 4312, 4402, 4688) are the player's own debt and stay.

**Token inventory** (`debt_*` per file; whole-word identifiers, counted by `grep -aoh`):
- spec/bank.md 17; spec/events.md 8; spec/turn-calendar.md 7 (incl. `debt_rate_percent` at § Game start / rule 17 / bank 16 row, lines 110, 164, 198); spec/bankruptcy.md 5; spec/mafia.md 2; spec/high-scores.md 2; spec/checklist.md 1 (`debt_rate_percent`, line 41; line 31 "debt 7" is prose); spec/glossary.md 1 (line 150 prose).
- re/globals.tsv 9 rows/lines (header line 2, rows 93, 96, 99, 100, 131, plus alias/notes cells); re/symbols.tsv 0; docs/ 0; tools/ 0; re/asm absent (git-ignored, regen needed for listing check; the cited addresses in globals.tsv were not re-derived, direction rests on its F6/H2-1 notes and bank.md).
- re/decomp (history): dc1.pas 10, dc12.pas 7, dc8.pas 3, dc1.notes 4, dc12.notes 2, dc8.notes 2, dc10.notes 1, dc1.globals.tsv 7, dc12.globals.tsv 2, dc8.globals.tsv 3.
- tracker/ (history, records): ~100 across PRs/issues/hunts/reports/rulings.
- Identifier totals outside tracker: debt_total 53, debt_balance 32, debt_rate_percent 21, debt_rate 18, debt_due_day 11 (incl. dc files).

**Names**
| old | new |
|---|---|
| debt_total (DS:3FFA, a[1] DS:4000) | lent_total |
| debt_balance (DS:4042) | lent_balance |
| debt_rate (DS:434E) | lent_rate |
| debt_due_day (DS:438A) | lent_due_day |
| debt_rate_percent (DS:468A) | lent_rate_percent |
| debtor_relation (DS:00E8) | keep: «должна нам», wife/mistress word, unrelated to the bank |
| friend_debt_active, friend_debt_due (dc1 only) | keep: dc1 proposals for 04FC/04AC, superseded; rows are detective_hired / detective_fee_due |
| player_debt, player_debt_schedule (dc12 only) | keep: superseded wrong readings, named in the aliases column |
| prose "debt", "debts", "debt slot" | keep in general prose, except where it names the code identifier; bank.md "debt slot(s)" becomes "lending slot(s)" only if in the same line as a renamed token (no wider rewording) |
Aliases: in globals.tsv the old `debt_*` name is added to the aliases column of each of the 5 rows (KOM-80 F3 already makes check_globals accept aliases), and the sources column stays as is. Header line 2 is reworded: lent_* is the lending side, credit_* the borrowing side; the old debt_* names are aliases.

**re/decomp/dc*.* : leave untouched, recommended.** DECOMPILING.md Output 3 says dc files are never edited after merge and globals.tsv/symbols.tsv win; check_globals keys them through aliases, which now carry `debt_*`. Renaming would break "history as merged" and the dcN: alias keys. The alias column is the alias note; no extra note in the dc files.

**tracker/**: leave all (records of past states); only this issue gets the comment.

**Glossary**: the rows have no `debt_*` names. The term rows stay unchanged: `interest on money lent | Процент под долг` (:25), `owed to you | Вам должны` (:27), `to lend` (:29), `credit` (:24). Only note line 150 is reworded: lending side is `lent_*` (DS:3FFA `lent_total`, a[1] DS:4000), borrowing side `credit_*`; no new term rows (KOM-71 owns missing terms). The English names of the terms are unchanged; the code names now match them («lent»).

**Proof that nothing else changed**
1. Token diff: from `git diff -U0 main` of spec/ and re/globals.tsv, apply the inverse sed (`lent_(total|balance|rate_percent|rate|due_day)` to `debt_...`) to the new side and require the result equals main except the globals.tsv alias cells and header/glossary line 150 and bank.md:10-11 (the inversion sentence, see below); list each of those as expected hunks. Also `git diff --word-diff-regex='[A-Za-z_0-9]+' --stat` shows only these 5 identifiers changing; check the old count: `grep -c 'debt_(total|balance|rate|rate_percent|due_day)'` outside aliases = 0 in spec/ and globals.tsv, and new `lent_*` counts equal the old counts (53-dc, 32-dc, ...).
2. Checks block on the final head: `tools/regen.sh`; `annotate`/`disasm --selfcheck`; `check_globals.py --selfcheck` and run; `check_faults.py --selfcheck` and run; `check_r13.py --selfcheck` and run; the glossary awk; `catalogue check`. `cargo test --workspace` and `real48.py` do not touch these files, so I run cargo only if you want the full block. Each seen green on main first; no red-then-green is possible for a pure rename, so the token diff is the evidence. Also a negative check: sed-rename of just one name in globals.tsv without alias must make check_globals red (shows the aliases carry the rename).

**Decisions to ask**
- bank.md:10-11 states the inversion («долг» is lent, `debt_total`). The tech lead said to drop that sentence after the rename. I will reword it to say `lent_total` is what the player lent («долг» in the game's sense), keeping the «Вам должны» fact, and drop only the "inversion" framing. OK?
- Is touching only the 5 identifiers right for spec/checklist.md:31 "debt 7" (prose, number)? I leave it.
- Is the missing `spec-task-notes.md` item to be dropped? I assume yes.

— implementer agent

— tech lead agent (2026-11-23): F6 done, merged as 9b3b44b (PR-69). Other items still open, so the issue stays Todo.
