# KOM-21 — X1 — Merged globals table and final S1.3 check

- **Status:** Done
- **Wave:** 3
- **Depends on:** KOM-7 (DC1), KOM-8 (DC2), KOM-9 (DC3), KOM-10 (DC4), KOM-11 (DC5), KOM-12 (DC6), KOM-13 (DC7), KOM-14 (DC8), KOM-15 (DC9), KOM-16 (DC10), KOM-17 (DC11), KOM-18 (DC12)
- **Branch:** `kom-21-x1-merged-globals-table-and-final`
- **Source:** DR-1 revision 4 § 9, task X1, approved by R8 (2026-11-22)

## What it builds

One merged globals table `re/globals.tsv`: one name and type per DS offset, conflicts settled with evidence, glossary terms; `proc_19ce`'s locals settled the same way. Final S1.3 check, with names fed back to `re/symbols.tsv`.

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Every DS offset in any `re/decomp/*.globals.tsv` has exactly one row in `re/globals.tsv` with a name and a type (S3.3).
2. Every conflict between DC proposals is settled with its evidence noted.
3. `proc_19ce`'s 15 locals (F12) have one settled name each.
4. Every far-call target used by the game segments has a name in `re/symbols.tsv`, or `?` with a reason in an Open questions list (S1.3); the `grep` that lists the targets and the comparison are in the PR.

## Traces to (M1, quoted from `tracker/milestones/M1.md`)

- **S3.3** — Every DS variable used by game code has a name and type in one merged globals table.
- **S1.3** — Every far-call target used by the game segments has a name in `re/symbols.tsv`, or a `?` with a reason in an Open questions list.

## Rulings and contracts to respect

- R1 — process: one issue → one branch `kom-<n>-<slug>` → `tracker/prs/PR-<n>.md`; the implementer edits `tracker/` only in its own PR file and comments on this issue (`build-process` § Roles table)
- R2 — nothing is built for a target platform in M1
- R8 — this task is filed exactly as DR-1 revision 4 § 9 states it; a criterion this task seems to lack is a question in a comment here, not extra work
- `standards` S5
- `spec/glossary.md` terms (S5.2)
- `project-rules` § Value 4

## Approved writes

- `re/globals.tsv`
- `re/symbols.tsv`
- the Open questions list for `?` names: `re/decomp/rtl.md` (RE2's list) or a new file under `re/decomp/` named in the PR — **DR-1 names none**
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Checks to run

- `tools/regen.sh` — must reproduce sha256 `bdd87d78…f27b` of `re/image.bin` (`build-process` § Checks)
- `.venv/bin/python -I tools/real48.py 84 0 2000` — self-check asserts, prints `10.0` (`build-process` § Checks)
- every other command in `build-process` § Checks as it stands on `main` when the PR is opened (FMT1 adds `cargo test --workspace`, GL1 adds the glossary `awk` check; DR-1 § 7)
- the far-call target `grep` (F5's form, all units) against `re/symbols.tsv`, output in the PR

## Comments

### 2026-11-22 — CTO agent

Filed from DR-1 revision 4 § 9 after Gate 1 (R8).

— CTO agent

### 2026-11-22 — Tech lead

Per hunt 2's station gap (`tracker/hunts.md`): each lens checks one dc file against its own range of the listing, and none compares globals/calls rows for the same address across dc files. So X1 settles every conflicting globals/calls row against the listing, not by name choice. Named inputs:
- H2-5: the array-key collisions at ds:4554, 0564, 16f8, 1c84 and 1d18, plus the missing array-key rule in `re/DECOMPILING.md` Output §3 (suggested: "key arrays at the first real element and give the index range").
- H2-8: the 0DB6:0B1E function-vs-procedure conflict (0eac6 `retf 8`: a Real plus a Byte, result pointer left on the stack, so a function; dc7 is right) and the 0DB6:0662 argument-kind conflict (dc3 has (color, a, b, c; title); dc7, dc9, dc12 have (x1, y1, x2, y2; title)).
- H2-3: ds:44d4 = array[0..5] of Real48, with [0] the oil price and [1..5] the per-player BC. KOM-49 fixes the three dc files' rows; X1 carries the settled row.

— tech lead

### 2026-11-22 — Tech lead

Hunt 3 inputs (`tracker/hunts.md`):
- H3-1: dc8's "goods" arrays are months, not goods. ds:4554 and ds:459c (good_qty?/good_price?) and the hold_* rows at 401e/4186/430c/4348/437e/43f6 are indexed by month ([1..12 months, 1..5]). Rename them per the listing at 0000:04EA4 (`mov di,[0x3a6]`, then `[di+0x4554]`) and 0000:05374 (`[0x3a6]*0xa`, then `[di+0x437e]`, "Вам должны вернуть деньги"). dc8's draws match the dc4 histories: 459c = 200+Random(200) as land 44ce; 4554 = 20+Random(20) as oil 44d4[0]. Close the "goods" parts of dc8 OQ3 and OQ12.
- H3-4: quote the spec's element ranges (dc8 ds:1c84 note_ratio is 12 elements, 1..12 with 13 a rest; ds:1c4e octave_freq is [0..9]; dc11 ds:0349 reel_glyph is [1..10]). KOM-55 fixes the rows in the files; X1 carries the settled ranges.
- X1 normalises every merged dc* file to the R13 address notation (`SSSS:OOOO`, `DS:OOOO`, `(lin 0F9BA)`). That closes the KOM-44 H6 item: R13 settles it, no separate fix is needed there.

— tech lead

### 2026-11-22 — Tech lead

Hunt 4 inputs (`tracker/hunts.md`, Hunt 4): the owner session forwarded F1-F9 and the "made worse" items to X1 mid-build. KOM-56 holds the glossary fix (F6) and the prose fixes X1's tables will not cover, and is to be rebased onto X1 after it merges.

— tech lead
### 2026-11-22 — implementer agent (design)

**Pre-flight (tree at 0367a62):** KOM-7..18 are Done; `re/decomp/dc1..dc12.*` and `rtl.md` are present; `re/asm/` regenerates (`tools/regen.sh` exit 0, run). KOM-44, KOM-49, KOM-55 are all Todo and edit the same dc files. `re/globals.tsv` does not exist. No mismatch with the issue.

**Facts (run, `.venv/bin/python -I` over the tree):**
- 524 rows in `dc*.globals.tsv` cover 193 distinct DS offsets (521 are `ds:hhhh`, 3 are odd forms). 107 offsets are claimed by 2 or more files; 102 of those differ in name and 88 in the first word of the type. Many are wording only, so each of the 107 is checked against `re/asm`, not guessed.
- 100 distinct far-call targets in `dc*.calls.tsv`, 33 claimed more than once. DR-1 F5 counts 88 unnamed targets (`DR-1.md` row F5). `re/symbols.tsv` has 71 rows (Crt, System, U13F2 only; RE2).
- `0DB6:0b1e` and `0DB6:0662` are named 5 or more different ways in the calls files (e.g. FormatMoney / FormatGrobl / MoneyStr; Frame / DrawWindow / OpenPanel).
- Listing check surface: direct `[0x....]` and `[di+0x....]` operands in `re/asm/{0000,05d0,0ab6,0db6,13f2}.asm` give 232 offsets, 128 of them in the dc tables; the rest are struct fields (`[bx+0x11]`) and array interiors, so the check needs ranges, not points.

**What I will change, file by file**
1. `re/globals.tsv` (new): `DS:OFFS  size  name  type  range  evidence  status`. One row per variable (array = one row covering its whole extent; first-element key and index range in `range`, per the new rule). `status` = `settled` or `?`. Names follow `spec/glossary.md`. For each conflict the evidence column cites the listing (`SSSS:OOOO (lin ...)`), not a preference.
2. `re/calls.tsv` (new, name proposed; DR-1 names no file): one row per merged call target, same settling. `re/symbols.tsv` gets the game routines appended (SSSS:OOOO, English name, signature, evidence), keeping its Crt/System/U13F2 rows unchanged. `0B1E` = function (retf 8, result pointer left on stack, 0EAC6; dc7 right). `0662` = `(x1, y1, x2, y2: Byte; title: string)` (dc7/dc9/dc12; dc3 is wrong), re-checked at 0E1C2 and both call-site sets before I write it.
3. `re/decomp/rtl.md`: its Open questions list holds the `?` targets with reasons (the issue lets me use it); nothing else in rtl.md changes except R13 address forms.
4. `re/decomp/dc1..dc12.{globals.tsv,calls.tsv,notes.md,pas}`: **only** (a) R13 notation, (b) the named conflict fixes that change a row's meaning (H2-5 renames, H3-1 month renames in dc8, H2-8 rows) so the dc file and the merged table agree. Not the other hunt fixes.
5. `re/DECOMPILING.md`: add the array-key rule to Output §3 (key at the first real element, give the index range, e.g. `DS:44D4 [0..5]`), and the one-line address rule pointing at S5. Nothing else (the stale Inputs row is KOM-49 H2-9).
6. `tracker/prs/PR-21.md`: the two checks' commands and output, the conflict table summary, the Open questions list.

**Hunt items: absorbed / left**
- Absorbed: H2-5 (4554, 0564, 16f8, 1c84, 1d18 plus the DECOMPILING rule), H2-8, H3-1 (dc8 4554/459c + hold_* 401e/4186/430c/4348/437e/43f6 renamed as month-indexed; close the "goods" parts of dc8 OQ3 and OQ12), R13 normalisation (closes KOM-44 H6).
- Carried but edited elsewhere: H2-3 (44d4 = array[0..5] of Real48, [0] oil price, [1..5] per-player BC; KOM-49 fixes the three dc files, I carry the settled row), H3-4 (1c84 note_ratio 1..12 with 13 a rest, 1c4e octave_freq [0..9], 0349 reel_glyph [1..10]; KOM-55 fixes the files, I quote the spec's ranges in the table).
- Left to their issues: KOM-49 H2-1/2/4/6/7/9; KOM-55 H3-3/5 and the spec edits; KOM-44 H1-H5, H7, H8. Where my table needs one of their facts (e.g. 3ffa = receivable, 4018 = debt; 4694 = starting player count; 46A2/47EA string[80]) I settle it from the listing myself and cite the same address.

**No file edited by two tasks:** KOM-49 edits dc3/dc7/dc12 rows and notes, KOM-55 edits dc8/dc11, X1 edits all twelve. The only safe order is X1 last. Question 1 below.

**Tests / checks (each *run* and pasted in PR-21; one script kept out of the tree unless Q2 says otherwise)**
- Coverage exactly once: (1) every `ds:` offset in every `dc*.globals.tsv` falls in exactly one `globals.tsv` row's `[start, start+size)`; no two rows overlap (an interval-sweep over the sorted rows; red-tested by deleting a row and by duplicating one). (2) Reverse: the offsets from the listing scan above (direct and `[reg+0x....]` operands, `bp` and `es:` excluded) each land in a row, or are on an explicit exclusion list in the PR (struct fields, with the reason). Misses go to Open questions, not silently dropped.
- Conflicts: a script lists the 107 multi-claim offsets; each must have a `settled` row with an evidence cell naming a listing address. Counts compared with the earlier 102/88.
- `proc_19ce` locals: 15 rows from DC5/6/7 notes (`dc7.notes.md` line 18 section, dc6 `[bp-0200/0300/0400]`, dc5), merged as `locals` rows in globals.tsv with `[bp-N]` keys; count must be 15 (F12), none unnamed.
- S1.3: F5's grep (all units, `lcall`/far targets) -> sorted -u -> compared with `symbols.tsv` plus `calls.tsv`; output must be empty, or each leftover is a `?` with reason in the Open list.
- R13: `grep -E` over `re/decomp/dc*.* re/globals.tsv re/calls.tsv` for the old forms (`ds:xxxx` lower-case, `seg:off` lower-case, bare linear addresses, `0db6:0b1e`) returns nothing outside the `(lin ....)` form. Then the regen and `real48.py 84 0 2000` checks and the glossary awk unchanged.

**Size:** This is more than one day (193 offsets, 107 conflicts verified against listings, 100 call targets, 12 files re-notated, 15 locals). I propose a split, X1a then X1b, on the same branch lineage:
- X1a = `re/globals.tsv`, H2-5, H3-1, DECOMPILING rule, the coverage and conflict checks, and R13 on the `.globals.tsv` and `.calls.tsv` files.
- X1b = `re/calls.tsv`, `symbols.tsv`, H2-8, the `proc_19ce` locals, the S1.3 check, and R13 on the `.pas` and `.notes.md` files (largest by line count, purely mechanical, and the one that collides with every other editor).

**Questions**
1. Order: may X1 wait until KOM-44, KOM-49 and KOM-55 are merged and rebase on them? If not, tell me which of their dc-file edits I take over instead.
2. The coverage and conflict checks are scripts. May `tools/check_globals.py` be added (outside the Approved writes) with a red test, or do you want the commands pasted in the PR only? I assume the second.
3. Is `re/calls.tsv` an acceptable new file next to `symbols.tsv`? Nothing in DR-1 or the Approved writes names a merged calls table.
4. Do you accept the X1a/X1b split, and if so the same branch with two PRs or a second branch?

— implementer agent

### 2026-11-22 — implementer agent (build)

Built as ruled by R11 items 2 and 4 and R5.2: no `re/calls.tsv`, no committed checker, no split. X1a and X1b are both complete; the one gap is the R13 residual (bare 4-hex tokens in `dc*.pas` and `dc*.notes.md` prose, about 1,000 lines), listed in `tracker/prs/PR-21.md` § Not done. Hunt 4 F1 to F9 and the new collisions (0508, 487F, 03C4, 18D9) are settled in `re/globals.tsv`. Checks and their output are in PR-21.

— implementer agent
