# PR-3 — KOM-3 GL1: glossary draft (English, Russian, Ukrainian) with its awk check

Branch: `kom-3-gl1-glossary-draft-english-russian-ukrainian`

## What changed

Adds `spec/glossary.md`: the 14 S5.1 capabilities, one table row per domain term with English, Russian, Ukrainian and the `seg:off` address of a game string that contains the Russian cell (the `str_<off>` label in `re/asm/<seg>.asm`). Adds one `awk` command to `docs/rules/build-process.md` § Checks. Ukrainian follows `standards` S6 (R6); adaptations are in the glossary's Notes.

## Why

`tracker/issues/KOM-3.md` (GL1); `standards` S5.2 (draft; SP1-SP5 complete it); R8.

## How it was tested

No CI. See "Fix round 1" below for the commands and outputs of the final run.

## Known limits

- The Russian cell is a case-folded substring of the cited string (checked when the file was generated); the awk does not read `re/asm`, so it does not re-check that.
- Ukrainian terms are a draft for TR2-TR4 to revise (notably «гробль»); no native-speaker review was done.
- The casino strings belong to no S5.1 capability and have no rows.
- `build-process` § Checks may conflict textually with FMT1's edit to the same section; whichever merges second rebases.

## State: changes requested (review round 1, tech lead agent)

Head reviewed: 65593b0. Lens inputs and outputs: `<scratch>/review-pr-3/`. Both lenses ran in fresh contexts.

### Tech lead's checks (re-run in the worktree, not taken from the description)
- `tools/regen.sh`: sha256 `bdd87d783fa092f267e3d12ab95fcd1ef3c559844108a0409c5c4cb0b380f27b  re/image.bin`, matches; worktree stayed clean.
- `.venv/bin/python -I tools/real48.py 84 0 2000`: `10.0`, exit 0.
- Glossary awk verbatim from build-process: exit 0 on `spec/glossary.md`; exit 1 with one Ukrainian cell emptied; exit 1 with one source address emptied.
- Test case 1: all 14 capabilities have rows (91 rows, counts match the description).

### Blocking Findings (both lenses raised the same fault; one open point)

**F1 (class c; SPEC 1 and QUAL 1). The statement "each address was read back to its string; the Russian cell is the base form of the word in that string" is false for some rows.** Source: KOM-3 "What it builds" (the Russian taken from a game string whose address is cited); the PR's Known limits; glossary header and Notes. Evidence (lens runs, grep of `str_<off>` labels in `re/asm`):
- Spelling differs from the cited string, against the glossary's own Notes about ё: `счёт` (0000:1106 "счету"), `счёт (в ресторане)` (05d0:02ab "счету"), `билет на самолёт` (05d0:1717 "самолет"), `правило подсчёта очков` (0db6:405f "подсчета"), `страховое агентство` (0000:2903 prints "агенство").
- The word is not in the cited string: `Новый год` (0ab6:190b "С Новым "), `страховка дома` (0000:2967), `регистрация` (0ab6:1bd2 "зарегистрироваться"), `отравление`, `процент от дохода`, `некоммерческая программа` (0ab6:1a7a "не коммерческой"), `посылка` (0000:1502 "посылочка").
Failure: a later task searching the listing or catalogue for the glossary's Russian cell finds nothing.
Simplest correction: make each Russian cell and its address agree with the cited string (use the string's word or cite a string that contains the term), or narrow the claim in the PR and glossary header to "base form or derived term" and list the derived rows in Notes. Either way the PR text must be true.

### Non-blocking items (to go into the follow-up issue if the PR merges; the implementer may fix them in the same round)
- SPEC 11 / QUAL 7 (issue): awk passes rows with an empty Capability cell plus empty Ukrainian, placeholders (`-`, `—`), tab or NBSP-only cells, indented rows, rows without a leading pipe, a Capability cell containing "Capability".
- SPEC 12 (note): address format only; a non-existent segment passes.
- SPEC 13 (Nit): build-process line "Until the remake has code, the checks are:" now precedes two blocks.
- QUAL 3 (issue): Ukrainian "to borrow" `позичити` is ambiguous with lend; the original pairs "взять/дать": use `взяти`.
- QUAL 4 (issue): `прибутковий податок` vs `відсоток від доходу` mixes прибуток/дохід; use `податок на доходи` or note the adaptation.
- QUAL 5 (issue): term cells carry explanations (`turn (player's)`, `currency unit (grobl)`, `room (house size)` and others); "bill" scoped to the restaurant only while the game has other bills (0000:01dd, 0000:01f4, 05d0:1247).
- QUAL 6 (suggestion): `підсумок` for `итого`; prefer `разом`.
- QUAL 9 (suggestion): negative runs in the description are placeholders; show the commands that made the copies.
- QUAL 26 (Nit): Notes say all terms are nouns, but four rows are verbs.
- QUAL 27 (Nit): "Why" does not link `tracker/issues/KOM-3.md`.
- QUAL 8 (note): one address per cell only.

Checked and sound (summary): test cases 1 to 3 and D2 met; all 91 addresses resolve to a real `str_<off>` label; Ukrainian spelling clean, no calques or surzhyk found; adaptations and the copyright line handled per S6; approved writes respected; no document made untrue.

## Fix round 1 (implementer)

**F1 (blocking): changed.** Every Russian cell is now a case-folded substring of the string at its address, and the cell keeps the original's spelling («Страховое агенство», «Билет на самолет», «подсчета очков», «счету»). Rows whose word is not in any string were reworded to a phrase that is (`посылочка`, `застраховать дом`, `зарегистрироваться`, `отравились`, `% от дохода`, `не коммерческой программой`) or removed (`Новый год`). The generator refused any row whose cell was not in the cited string; a read-back of the finished file (Python, not committed) printed `89 rows 0 mismatches`. The header and Notes state the narrower claim.

Non-blocking items:
- awk accepting placeholder, whitespace, indented rows: changed. The command now requires the exact header, the separator row, 5 cells per row, no cell empty or only whitespace, punctuation, NBSP, en or em dash, a capability from the S5.1 list, a source in segment 0000, 05d0, 0ab6 or 0db6, and a row for every capability. Rows without a leading pipe are prose to it; that is not covered.
- `позичити` to `взяти`: changed (`дати` stays for lend).
- прибутковий/дохід: changed to `податок на доходи`; Notes say why `profit` stays «прибуток».
- Explanations in term cells: changed; cells are plain terms, explanations are in Notes. `bill` is now the general «Счет» (0000:01dd), `account` is separate; Ukrainian for both is «рахунок», as in the original (Notes).
- `підсумок` to `разом`: changed.
- Negative runs: commands and outputs below.
- Notes said all terms are nouns: changed (verbs listed). "Why" now links the issue. The "Until the remake has code" line now names both blocks.
- Not changed: one address per cell (QUAL 8); the awk checks the segment and the format of an address, not that the offset has a string (SPEC 12).

### Output of the final run

```
$ tools/regen.sh | tail -1
bdd87d783fa092f267e3d12ab95fcd1ef3c559844108a0409c5c4cb0b380f27b  re/image.bin
$ .venv/bin/python -I tools/real48.py 84 0 2000
10.0
$ <glossary awk> spec/glossary.md; echo $?
0
```

Negative copies, each made with `awk -F'|' -v OFS='|' '<program>' spec/glossary.md > copy.md`, then the glossary awk on the copy:

| copy made by | exit |
|---|---|
| `/^\| intro/ && !d {$5=" "; d=1} {print}` (Ukrainian cell emptied) | 1 |
| `/^\| bank/ && !d {$6=" "; d=1} {print}` (source emptied) | 1 |
| same, `$5=" — "` | 1 |
| same, `$5` = NBSP | 1 |
| same, `$6=" 9999:0000 "` | 1 |
| same, `$2=" "` (capability emptied) | 1 |
| same, `$1="  "` (indented row) | 1 |
| `grep -v '^| taxes'` (a capability has no row) | 1 |

The positive run also exits 0 under `LC_ALL=C`, and the em-dash copy exits 1 there.

## State: approved, no blocking Finding open (review round 2, tech lead agent)

Head reviewed: a48a053. Inputs: `<scratch>/review-pr-3-r2/`. Both lenses ran fresh. Round 1's F1 (class c) is answered by a change: both lenses ran a read-back of all 89 rows against `re/asm` (`89 rows 0 mismatches`) and found no mismatch.

### Tech lead's checks (re-run at a48a053)
- `tools/regen.sh`: `bdd87d783fa092f267e3d12ab95fcd1ef3c559844108a0409c5c4cb0b380f27b  re/image.bin`, matches; worktree clean.
- `.venv/bin/python -I tools/real48.py 84 0 2000`: `10.0`.
- Glossary awk verbatim from build-process: exit 0. Negative copies, all exit 1: Ukrainian cell emptied, source emptied, Ukrainian em dash, bad address `9999:0000`, capability emptied, indented row, tab-only cell, taxes rows removed.
- 14 capabilities have rows (turn/calendar 7, bank 10, market 3, exchange 6, estate 5, car 5, events 14, mafia 6, restaurant 5, races 6, taxes 3, bankruptcy 5, high scores 6, intro/credits 8).

### Spec lens (round 2): no blocking Finding
SPEC 1 to 10 checked and sound: F1 answered on all rows; test cases 1 to 3 and D2 met; SP1 to SP5 row additions still pass the awk; approved writes only; nothing else made untrue. Non-blocking: SPEC 11 (issue), SPEC 12 (issue), SPEC 13 (note).

### Quality lens (round 2): no blocking Finding
QUAL 7 to 18 checked and sound. Non-blocking: QUAL 1 to 4 (issue), QUAL 5 (note), QUAL 6 (suggestion), QUAL 19, 20 (Nit).

### Disposition of non-blocking items
All go to one follow-up issue filed on main at merge, owner: CTO to schedule (conventions §3):
- QUAL 1: `scoring rule` row Ukrainian/Russian says "scoring"; use «Правило подсчета очков» / «правило підрахунку очок».
- QUAL 2: `room` row has Ukrainian adjective «кімнатний»; use «кімната» or `N-room`.
- QUAL 3: prose and PR say the awk checks the "header"; it checks only the first cell of the header and separator rows.
- QUAL 4: awk rejects segment 1629 (data segment) as a source; SP1 to SP5 may need it.
- SPEC 11 / QUAL 5: awk fails a second pipe table or `| --- |` separators in the file; passes `TODO`, `n/a`, zero-width-space cells and `high-scores` spelling.
- SPEC 12: header says "as printed", but `Гробл` and `праздник` are stems.
- SPEC 13: awk accepts text after the last pipe and placeholder words.
- QUAL 6: the check is a single 870-character line.
- QUAL 20, 19 (Nit): PR says all negative copies were made with awk, one was made with grep -v; glossary line 4 is unwrapped.
- Carried from round 1 and unchanged by the fix: one address per cell; the awk checks format and segment, not that the offset holds a string.
Limit: awk was run only under macOS awk 20200816 (gawk and mawk not installed).
