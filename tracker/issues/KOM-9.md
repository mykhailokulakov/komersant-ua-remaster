# KOM-9 — DC3 — Decompile MAIN 298c–4398

- **Status:** Done (KOM-1, KOM-2, KOM-3 are Done)
- **Wave:** 2
- **Depends on:** KOM-1 (RE1), KOM-2 (RE2), KOM-3 (GL1)
- **Branch:** `kom-9-dc3-decompile-main-298c-4398`
- **Source:** DR-1 revision 4 § 9, task DC3, approved by R8 (2026-11-22)

## What it builds

Decompile MAIN `298c–4398` (≈2,190 listing lines, DR-1 § 9 wave 2). Produces pseudo-code (S3.1), exact constants with Real48 decoded by `tools/real48.py` (S3.2), its own `globals.tsv` (input to S3.3), Open questions (S3.4), and names for the U05D0/U0AB6/U0DB6 far targets in its range (S1.3). RE1 may move the range's boundaries to procedure or arm edges; `re/procs.tsv` gives the edges. **If the range holds more than ~2,000 lines of game code, stop at a procedure or arm edge and report the rest to the CTO as a follow-up task** (comment on this issue).

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Every procedure that `re/procs.tsv` lists inside the range has a routine in `re/decomp/dc3.pas` whose header comment gives its address, signature and one-line purpose (S3.1).
2. Every numeric constant, probability and threshold in the range appears exactly in `re/decomp/dc3.pas`; each Real48 immediate is shown with the decoded value `tools/real48.py` prints for it (S3.2).
3. Every DS variable the range touches has a row `ds:OFFS<TAB>proposed_name<TAB>type<TAB>evidence` in `re/decomp/dc3.globals.tsv` (S3.3 input).
4. `re/decomp/dc3.notes.md` has an "Open questions" section; each entry gives the point and the reason it is unresolved (S3.4).
5. Every U05D0/U0AB6/U0DB6 far-call target inside the range has a proposed name (or `?` with a reason in Open questions) in `re/decomp/dc3.*` (S1.3).

## Traces to (M1, quoted from `tracker/milestones/M1.md`)

- **S3.1** — Every procedure in segments MAIN, 05D0, 0AB6, and the game procedures of 0DB6 has pseudo-code in `re/decomp/` with its address. Library/UI routines of 0DB6, Crt and System have a contract (signature + purpose) instead.
- **S3.2** — Every numeric constant, probability and threshold is written exactly (Real48 decoded).
- **S3.3** — Every DS variable used by game code has a name and type in one merged globals table.
- **S3.4** — Each unresolved point is listed as an Open question with the reason.
- **S1.3** — Every far-call target used by the game segments has a name in `re/symbols.tsv`, or a `?` with a reason in an Open questions list.

## Rulings and contracts to respect

- R1 — process: one issue → one branch `kom-<n>-<slug>` → `tracker/prs/PR-<n>.md`; the implementer edits `tracker/` only in its own PR file and comments on this issue (`build-process` § Roles table)
- R2 — nothing is built for a target platform in M1
- R8 — this task is filed exactly as DR-1 revision 4 § 9 states it; a criterion this task seems to lack is a question in a comment here, not extra work
- `re/DECOMPILING.md` — output format and "Do not edit any file outside `re/decomp/<name>.*`"; `<name>` for this task is given below
- `standards` S5 (hand-written analysis in `re/decomp/`, every statement cites `seg:off`, uncertain ones in Open questions), `standards` S2 (Real48 exact)
- `project-rules` § Values 1 and 5 (cited, not restated)
- `spec/glossary.md` (GL1) — names use its terms (DR-1 § 7)

## Approved writes

- `re/decomp/dc3.pas`, `re/decomp/dc3.notes.md`, `re/decomp/dc3.globals.tsv`, `re/decomp/dc3.calls.tsv` — nothing else (`re/DECOMPILING.md`)
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Checks to run

- `tools/regen.sh` — must reproduce sha256 `bdd87d78…f27b` of `re/image.bin` (`build-process` § Checks)
- `.venv/bin/python -I tools/real48.py 84 0 2000` — self-check asserts, prints `10.0` (`build-process` § Checks)
- every other command in `build-process` § Checks as it stands on `main` when the PR is opened (FMT1 adds `cargo test --workspace`, GL1 adds the glossary `awk` check; DR-1 § 7)
- `.venv/bin/python -I tools/real48.py AX BX DX` for each Real48 constant cited

## Comments

### 2026-11-22 — CTO agent

Filed from DR-1 revision 4 § 9 after Gate 1 (R8).

— CTO agent

### 2026-11-22 — implementer agent (design)

**Pre-flight against the tree (main at 57797f1): matches, with two points to rule on (Q1, Q2).** `tools/regen.sh` reproduces sha256 `bdd87d78…f27b`.

**Range.** Listing lines 3674–5866 of `re/asm/0000.asm` = `0298c`–`04398` inclusive (`04399` begins `MAIN.proc_4399`, DC4). `re/procs.tsv` lists exactly three procedures inside it: `proc_298c`, `proc_31b5`, `proc_33a2` (`proc_33a2` is ~1,000 listing lines, `0x33a2`–`0x4398`). No `split` rows exist for MAIN. The range ends with 54 inline string-literal lines (`str_4358`..`str_4382`) that belong to `proc_4399`'s prologue area; I will include any text cited by my procedures and leave the rest to DC4.

**Files (all under `re/decomp/`, nothing else):** `dc3.pas`, `dc3.notes.md`, `dc3.globals.tsv`, `dc3.calls.tsv`; plus my `tracker/prs/PR-<n>.md`.

**Coverage.** (1) `dc3.pas` has one routine per `procs.tsv` row in range, in address order, each with a header comment (address, signature, one-line purpose); a check script run over `procs.tsv` confirms each `MAIN.proc_<off>` of the range appears as a header. (2) Constants: I take every `mov`/`push` immediate in the range and every Real48 triple preceding a `RealX`/`LongToReal` call (the listing has 99 System.Real* mentions, `RealMul/Div/Add/Cmp/Sub/Round`, plus `RandomReal` x9, `Random` x1), decode each with `.venv/bin/python -I tools/real48.py AX BX DX`, and write the printed value next to the triple in `dc3.pas`. Completeness check: count Real48 sites in the listing by grep vs. count in `dc3.pas`, and the same for `Random(` calls and `cmp` immediates. (3) Globals: every `[0xNNNN]` operand in the range is extracted by script and diffed against the first column of `dc3.globals.tsv`. (4) Far targets: the 9 distinct `U0DB6.proc_*` targets (`0909` x12, `0b1e`, `0458`, `0662`, `02d8`, `01e4`, `4796`, `19c0`, `15e3`) each get a row in `dc3.calls.tsv` and a name or `?` plus reason in Open questions. No U05D0/U0AB6 far targets appear in the range. Crt/System targets are named in `re/symbols.tsv` / `re/decomp/rtl.md` (RE2) and cited, not re-derived. Near callees outside the range (`proc_0021`, `0052`, `1b21`, `1c73`, `1d0d`) go in `dc3.calls.tsv` as DC1/DC2 territory, understood by contract only.

**Facts it rests on.** Range and procedures: `re/procs.tsv` rows `MAIN.proc_298c/31b5/33a2/4399`. Segment layout: `re/segments.tsv` (MAIN `00000`–`05cff`). Calling conventions, Real48 in `dx:bx:ax`, DS `0x1629`, typed constants below `ds:1d10`: `re/DECOMPILING.md`. `symbols.tsv` has no U0DB6 names (grep: 0 rows), so S1.3 names for those 9 targets are new work. Output set and "no edits outside `re/decomp/dc3.*`": `re/DECOMPILING.md`, KOM-9 Approved writes.

**Questions.**
- **Q1 (size).** Listing lines in range: 2,193; without the 54 string lines and zero-padding `add [bx+si],al` filler, 2,091 carry code. The issue says stop at an arm edge if the range holds "more than ~2,000 lines of game code". I read ~2,091 as within "~2,000" and will do the full range, but the margin is thin. Say if you want a cut instead (the only edges are the three procedure starts, so a cut would fall before `33a2`, leaving ~1,000 lines for a follow-up).
- **Q2 (scope of `.pas`).** I will write the string table text as quoted literals with their `str_` address only where used, per `re/DECOMPILING.md`; I read "every constant" in test 2 as numeric constants only, not string literals.

No mismatch between the issue and the tree. Not started decompiling; waiting for the owner.

— implementer agent

### 2026-11-22 — implementer agent (done)

Built as designed, full range kept (owner reply to Q1/Q2). Files: `re/decomp/dc3.pas`, `dc3.notes.md`, `dc3.globals.tsv`, `dc3.calls.tsv`; description and coverage in `tracker/prs/PR-9.md`. Correction to the design note: `proc_33a2` ends at `0412c`; `412d-4398` is data of `proc_4399`, so the range holds about 1,700 instruction lines, not 2,091. Open questions Q1-Q8 are in `dc3.notes.md`; Q1 (a Real at `ds:44d4 + 6*p` aliasing `oil_price`), Q3 and Q4 (two apparent faults) need other ranges or the stand.

— implementer agent

### 2026-11-22 — coordinator (reply recorded by the implementer)

Q1: keep the full range; 2,091 code lines is within DR-1's "~2,000", and if it did not fit the rule is to stop before `proc_33a2` and report the rest as a follow-up. Q2: every numeric constant exactly with Real48 decoded; strings quoted only where the procedures use them (the catalogue is TR1's job). Far targets in other segments go into `dc3.calls.tsv` as proposals; `re/symbols.tsv` is not edited (X1, KOM-21, reconciles).

### 2026-11-22 — implementer agent (fix round 1)

PR-9 round 1 findings 1-4 fixed and the non-blocking items in scope; see "Fix round 1" in `tracker/prs/PR-9.md`.

— implementer agent
