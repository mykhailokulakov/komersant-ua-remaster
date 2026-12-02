# KOM-10 — DC4 — Decompile MAIN 4399–end (main body, pause screen)

- **Status:** Done (merged as PR-10; follow-up KOM-47)
- **Wave:** 2
- **Depends on:** KOM-1 (RE1), KOM-2 (RE2), KOM-3 (GL1)
- **Branch:** `kom-10-dc4-decompile-main-4399-end-main`
- **Source:** DR-1 revision 4 § 9, task DC4, approved by R8 (2026-11-22)

## What it builds

Decompile MAIN `4399–end` (incl. main body and the pause screen, F11 b) (≈2,270 listing lines, DR-1 § 9 wave 2). Produces pseudo-code (S3.1), exact constants with Real48 decoded by `tools/real48.py` (S3.2), its own `globals.tsv` (input to S3.3), Open questions (S3.4), and names for the U05D0/U0AB6/U0DB6 far targets in its range (S1.3). RE1 may move the range's boundaries to procedure or arm edges; `re/procs.tsv` gives the edges. **If the range holds more than ~2,000 lines of game code, stop at a procedure or arm edge and report the rest to the CTO as a follow-up task** (comment on this issue).

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Every procedure that `re/procs.tsv` lists inside the range has a routine in `re/decomp/dc4.pas` whose header comment gives its address, signature and one-line purpose (S3.1).
2. Every numeric constant, probability and threshold in the range appears exactly in `re/decomp/dc4.pas`; each Real48 immediate is shown with the decoded value `tools/real48.py` prints for it (S3.2).
3. Every DS variable the range touches has a row `ds:OFFS<TAB>proposed_name<TAB>type<TAB>evidence` in `re/decomp/dc4.globals.tsv` (S3.3 input).
4. `re/decomp/dc4.notes.md` has an "Open questions" section; each entry gives the point and the reason it is unresolved (S3.4).
5. Every U05D0/U0AB6/U0DB6 far-call target inside the range has a proposed name (or `?` with a reason in Open questions) in `re/decomp/dc4.*` (S1.3).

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

- `re/decomp/dc4.pas`, `re/decomp/dc4.notes.md`, `re/decomp/dc4.globals.tsv`, `re/decomp/dc4.calls.tsv` — nothing else (`re/DECOMPILING.md`)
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

**Pre-flight (run on this branch after `tools/regen.sh`, sha256 `bdd87d78…f27b` reproduced).**
- Range is `0000:4399` to the end of MAIN (`05cff`); the listing `re/asm/0000.asm` lines 5868–8145 hold 2,278 lines (`sed -n '5868,$p'`). The last 16 lines (`05cf0`–`05cfe`) are zero padding (`add [bx+si],al`).
- `re/procs.tsv` lists 5 procedures in range: `proc_4399` (1,425 listing lines), `proc_5294` (490), `proc_5748` (34), `proc_57b9` (247, the pause screen entered on key `0xC4`, DR-1 F11 b), `proc_5aba` (214, the main body; ends `call System.Halt` after `xor ax,ax` at `05ceb`). `re/procs.tsv` has no split rows for MAIN. `proc_5aba` is found by "prologue" only, not by a call, which fits a program body.
- Far targets in range, 24 distinct: U0DB6 `0031 0049 01e4 02d8 03a1 0458 0662 0909 0b1e 148b 15e3 1783 40cb 4454 57ae 61cc`; U0AB6 `084d 0c5c 0d4d 1c3a`; U13F2 `GetTime` (named in `re/symbols.tsv`). **None of the 16 U0DB6 and 4 U0AB6 targets has a name in `re/symbols.tsv` or `re/decomp/rtl.md`.** Every `System.*`/`Crt.*` callee in range is named and has a contract in `rtl.md` (RE2).
- Real48 arithmetic: about 52 calls to RealAdd/Sub/Mul/Div/Cmp/LongToReal, 9 `RandomReal`, 7 `Random`. 27 inline string literals (`str_` lines). About 39 distinct `[0x....]` operands (upper bound on DS variables; the real count comes from the decompile).

**Output (only these, `re/DECOMPILING.md`):** `re/decomp/dc4.pas`, `dc4.notes.md`, `dc4.globals.tsv`, `dc4.calls.tsv`; plus `tracker/prs/PR-<n>.md`. `dc4.calls.tsv` carries the 20 far targets above and the near targets outside range (`proc_298c`, `proc_31b5`, `proc_33a2`, `proc_1b21`, `proc_1c73`, `proc_1d0d`, `proc_1f4c`, `proc_11c9`, if I need them) as `target<TAB>name<TAB>signature<TAB>evidence`. A far target I cannot name gets `?` plus a reason in Open questions.

**Coverage.** Work procedure by procedure in address order, reading `re/asm/0000.asm` (and `tools/disasm.py` where the listing is unclear). `dc4.pas` gets one routine per row of `re/procs.tsv` in range, header comment = address, signature, purpose. I will not rely on memory for completeness: a script (kept in the scratchpad, not pushed) will diff the `proc` rows of `re/procs.tsv` with `0000:` addresses in `dc4.pas` headers.

**Constants.** Every Real48 immediate (three register loads `ax/bx/dx`) is decoded with `.venv/bin/python -I tools/real48.py AX BX DX` and written in `dc4.pas` as the decoded value with the three words beside it. A script will list every `mov`-immediate triple feeding a Real call and check each appears in `dc4.pas` with the tool's output. Integer constants, `Random(N)` bounds, compare thresholds and `str_` literals (with address) are checked the same way against the listing's immediates. Also run `real48.py 84 0 2000` (prints `10.0`) and every other command in `build-process` § Checks.

**Facts this rests on.** Calling convention and Real48 register order: `re/DECOMPILING.md` § Runtime facts. Pause screen = `proc_57b9`, clock uses at `0000:585D`, `ds:4552`, `ds:4672` toggle at `0000:5BD4`: DR-1 F11. RTL contracts: `re/decomp/rtl.md`. Procedure edges: `re/procs.tsv`.

**Questions and mismatches.**
1. The issue says "if the range holds more than ~2,000 lines of game code, stop at an edge and report the rest". The range is 2,278 listing lines (about 2,260 without padding), and inline string data lines count in it, so game code may be under or over 2,000. I will not split unless you say so; the edge would be `proc_5294` (after 1,425 lines). Please confirm: do all five procedures in this run?
2. 20 far-call targets are unnamed in `re/symbols.tsv`. The same U0DB6 and U0AB6 targets are probably used in other DC ranges. I name them in `dc4.calls.tsv` only (S1.3), and I do not edit `re/symbols.tsv`, since the issue's approved writes exclude it. Merging is for a later task; confirm.
3. DC10 (U0DB6 contracts) is not done, so a U0DB6 contract here is only what the call site shows (arguments pushed, return use). That may leave some `?` names. This is expected and goes into Open questions.

— implementer agent
