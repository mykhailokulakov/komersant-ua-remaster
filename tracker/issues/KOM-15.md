# KOM-15 — DC9 — Decompile U0AB6 1327–end (code only)

- **Status:** Done (merged PR-15; follow-up KOM-41)
- **Wave:** 2
- **Depends on:** KOM-1 (RE1), KOM-2 (RE2), KOM-3 (GL1)
- **Branch:** `kom-15-dc9-decompile-u0ab6-1327-end-code`
- **Source:** DR-1 revision 4 § 9, task DC9, approved by R8 (2026-11-22)

## What it builds

Decompile U0AB6 `1327–end` (code only, data per RE1) (≈1,150 listing lines, DR-1 § 9 wave 2). Produces pseudo-code (S3.1), exact constants with Real48 decoded by `tools/real48.py` (S3.2), its own `globals.tsv` (input to S3.3), Open questions (S3.4), and names for the U05D0/U0AB6/U0DB6 far targets in its range (S1.3). RE1 may move the range's boundaries to procedure or arm edges; `re/procs.tsv` gives the edges. **If the range holds more than ~2,000 lines of game code, stop at a procedure or arm edge and report the rest to the CTO as a follow-up task** (comment on this issue).

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Every procedure that `re/procs.tsv` lists inside the range has a routine in `re/decomp/dc9.pas` whose header comment gives its address, signature and one-line purpose (S3.1).
2. Every numeric constant, probability and threshold in the range appears exactly in `re/decomp/dc9.pas`; each Real48 immediate is shown with the decoded value `tools/real48.py` prints for it (S3.2).
3. Every DS variable the range touches has a row `ds:OFFS<TAB>proposed_name<TAB>type<TAB>evidence` in `re/decomp/dc9.globals.tsv` (S3.3 input).
4. `re/decomp/dc9.notes.md` has an "Open questions" section; each entry gives the point and the reason it is unresolved (S3.4).
5. Every U05D0/U0AB6/U0DB6 far-call target inside the range has a proposed name (or `?` with a reason in Open questions) in `re/decomp/dc9.*` (S1.3).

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

- `re/decomp/dc9.pas`, `re/decomp/dc9.notes.md`, `re/decomp/dc9.globals.tsv`, `re/decomp/dc9.calls.tsv` — nothing else (`re/DECOMPILING.md`)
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

Pre-flight against the tree at `57797f1`: matched. `tools/regen.sh` reproduces `bdd87d78…f27b`. No question, no mismatch.

**Facts (source)**
- Range is `0AB6:1327` to the code end at `0AB6:205A` = listing `re/asm/0ab6.asm` lines 1825–2967 (1,143 lines, under the 2,000 cap; no follow-up task needed). (*run*: `sed`/`grep -n '^; ---'`.)
- `re/procs.tsv` lists three procedures in range: `proc_1327` (`0be87`, near call), `proc_191c` (`0c47c`, far), `proc_1c3a` (`0c79a`, far). No split labels apply (those are for `U05D0.proc_19ce`).
- The listing marks data from `0AB6:205B` ("data, not code (4005 bytes)", line 2968). `proc_1c3a` ends with `retf` at `0cbba` (line 2966; DR-1 F3). So the code ends at `0AB6:205A` and the 4,000-byte screen image is out of scope.
- Calls in range: Crt 8 distinct, System about 25 distinct (all named in `re/symbols.tsv`/`rtl.md` by RE2), U0DB6 targets `proc_01e4`, `0458` (20 calls), `0662`, `0909`, `194f`. No U05D0 or U0AB6 far targets. The five U0DB6 targets have no name in `symbols.tsv` yet: that is S1.3 for this task (criterion 5).
- Inbound: `0000:0972` far-calls `proc_191c`; `0000:1b93` jumps into MAIN near `1c3a` (not our procedure); `proc_1c3a` is a far target of U05D0/MAIN (to confirm while reading).
- Real48 immediates: about 20 `mov ax/bx/dx, imm` triples around `RealMul/Div/Add/Sub/Cmp/LongToReal` (about 17 calls). I will count them exactly during work.

**Files (all under `re/decomp/`, nothing else, plus `tracker/prs/PR-15.md`)**
- `dc9.pas`: one routine per procedure in address order, header with address, signature, purpose. Sub-blocks of the three large procedures are commented with `seg:off`.
- `dc9.notes.md`: per-routine purpose, inputs, outputs, globals, random rolls, formulas, UI texts; Mechanics; Open questions.
- `dc9.globals.tsv`: `ds:OFFS / name / type / evidence`, one row per distinct DS offset touched.
- `dc9.calls.tsv`: `target / proposed_name / signature / evidence` for the five U0DB6 targets (`?` with a reason where unsettled, mirrored in Open questions).

**Coverage and checks**
1. Procedures: a script lists `proc` rows of `re/procs.tsv` with off in `1327..205a` and checks each address appears in a `dc9.pas` header (expect 3/3).
2. Constants: extract every immediate (`0x..`, decimals, strings) from lines 1825–2967 and check each is in `dc9.pas`; each Real48 triple is run through `.venv/bin/python -I tools/real48.py AX BX DX` and the printed value is placed beside the constant. Also `real48.py 84 0 2000` prints `10.0`.
3. Globals: extract every `[0x....]` DS operand (about 28 distinct, from the listing) and diff against `dc9.globals.tsv` keys.
4. Far calls: every `lcall U0DB6.proc_*` target in range appears in `dc9.calls.tsv`.
5. Run the other commands in `build-process` § Checks as on `main`; `git diff --name-only` must show only the approved paths.

Names use `spec/glossary.md` terms; anything I cannot settle goes to Open questions with the reason, not into code (R8).

Waiting for the owner's go-ahead.

— implementer agent
