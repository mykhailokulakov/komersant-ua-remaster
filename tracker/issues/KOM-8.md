# KOM-8 — DC2 — Decompile MAIN 11c9–298b (real-time tick)

- **Status:** Done (merged as PR-8; KOM-1, KOM-2, KOM-3 are Done)
- **Wave:** 2
- **Depends on:** KOM-1 (RE1), KOM-2 (RE2), KOM-3 (GL1)
- **Branch:** `kom-8-dc2-decompile-main-11c9-298b-real`
- **Source:** DR-1 revision 4 § 9, task DC2, approved by R8 (2026-11-22)

## What it builds

Decompile MAIN `11c9–298b` (incl. the real-time tick, F11 a) (≈2,110 listing lines, DR-1 § 9 wave 2). Produces pseudo-code (S3.1), exact constants with Real48 decoded by `tools/real48.py` (S3.2), its own `globals.tsv` (input to S3.3), Open questions (S3.4), and names for the U05D0/U0AB6/U0DB6 far targets in its range (S1.3). RE1 may move the range's boundaries to procedure or arm edges; `re/procs.tsv` gives the edges. **If the range holds more than ~2,000 lines of game code, stop at a procedure or arm edge and report the rest to the CTO as a follow-up task** (comment on this issue).

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Every procedure that `re/procs.tsv` lists inside the range has a routine in `re/decomp/dc2.pas` whose header comment gives its address, signature and one-line purpose (S3.1).
2. Every numeric constant, probability and threshold in the range appears exactly in `re/decomp/dc2.pas`; each Real48 immediate is shown with the decoded value `tools/real48.py` prints for it (S3.2).
3. Every DS variable the range touches has a row `ds:OFFS<TAB>proposed_name<TAB>type<TAB>evidence` in `re/decomp/dc2.globals.tsv` (S3.3 input).
4. `re/decomp/dc2.notes.md` has an "Open questions" section; each entry gives the point and the reason it is unresolved (S3.4).
5. Every U05D0/U0AB6/U0DB6 far-call target inside the range has a proposed name (or `?` with a reason in Open questions) in `re/decomp/dc2.*` (S1.3).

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

- `re/decomp/dc2.pas`, `re/decomp/dc2.notes.md`, `re/decomp/dc2.globals.tsv`, `re/decomp/dc2.calls.tsv` — nothing else (`re/DECOMPILING.md`)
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

**Pre-flight: matches the tree, with two points for the owner (below).** `tools/regen.sh` reproduces `bdd87d78…f27b`. Nothing is written yet.

**Range.** MAIN `11c9–298b` (linear = offset in segment 0000) starts on `proc_11c9` and ends one byte before `proc_298c`, both in `re/procs.tsv` (rows `near call, prologue`), so it needs no boundary move. The listing `re/asm/0000.asm` holds 2,103 lines in range (2,061 without string-literal lines), matching DR-1 § 9's 2,110. `re/procs.tsv` has no `split` or arm label in this range (its two `split` rows are U05D0.proc_19ce).

**Procedures in range (7, from `re/procs.tsv`; listing lines each):** `proc_11c9` (882, the wait-for-key loop with the tick, F13), `proc_1a62` (66), `proc_1b21` (114), `proc_1c73` (39), `proc_1d0d` (16), `proc_1d4b` (76), `proc_1f4c` (910).

**Files I will write, nothing else (`re/DECOMPILING.md`):** `re/decomp/dc2.pas`, `dc2.notes.md`, `dc2.globals.tsv`, `dc2.calls.tsv`; later my `tracker/prs/PR-<n>.md`.

**Coverage.** One routine per procedure above, in address order, each with a header comment (address, signature, purpose); I take the list from `re/procs.tsv`, not from my reading. Then check by script: every row of `procs.tsv` with `0000` and offset in `11c9–298b` has a header with that address in `dc2.pas`. Arms of the two large procedures get `{ 0000:xxxx }` address comments so every statement is traceable (S5).
**Constants.** Script-extract every immediate that loads a Real48 triple (`lcall System.Real*` neighbours, `RealRound`, `Random`/`RandomReal`) and every compare threshold in range; run `.venv/bin/python -I tools/real48.py AX BX DX` for each triple and write the decoded value beside the hex in `dc2.pas`. Completeness check: the script's list of immediates and its count of Real48 call sites (RealAdd 8, RealSub 5, RealMul 4, RealDiv 4, RealCmp 9, LongToReal 2 in range) against what `dc2.pas` cites.
**Globals.** Script-extract every `ds:` operand in range; each gets a row in `dc2.globals.tsv`; check the set difference is empty.
**Far calls (S1.3).** Targets in range: `U0DB6` procs 0909, 0458, 0662, 0f69, 4796, 02d8, 1b34, 0b1e, 5aab, 00e9, 01e4; `U05D0.proc_0000` and `proc_19ce` (F12 events); no `U0AB6` target in range. `re/symbols.tsv` has no U0DB6/U05D0 name yet, so each gets a proposed name (or `?` with a reason in Open questions) in `dc2.calls.tsv` and `dc2.pas`. Crt/System/U13F2 calls use the names in `re/decomp/rtl.md`. Near calls to `proc_020e`, `proc_1d4b`, `proc_0111`, `proc_1d0d`, `proc_0052`, `proc_1c73`, `proc_1b21`, `proc_0021` are MAIN routines outside or inside range; the ones outside get `dc2.calls.tsv` rows.
**Open questions** section in `dc2.notes.md`, one entry per unsettled point with its reason; weak RTL points (`rtl.md` § weak points: StrReal/WriteReal format, RealCmp) are marked where my code depends on them.

**Facts this rests on:** DR-1 § 9 row DC2; F11 a and F13 (DR-1 § 5 table: GetTime at `0000:11EC`, tick body `01230–01A45`, `ds:4672`, `03a2`, `03a4`); `re/procs.tsv`; `re/decomp/rtl.md` (Real48 register convention line 16, GetTime stores `ds:1d10/12/16/18`); `re/DECOMPILING.md` (Pascal convention, output format). Counts above are from `re/asm/0000.asm` by script.

**Questions for the owner.**
1. **Size.** 2,061 non-string lines is just over the "~2,000 lines of game code" stop rule. Of those, 80 are System.Write*/IOCheck call lines (UI text output), which I count as game code. I plan to do the whole range and not split it, since the stop point would have to fall inside `proc_11c9` or `proc_1f4c`, which are single procedures. Confirm, or tell me where to stop.
2. **Names of far targets.** I will name U0DB6/U05D0 targets by their evident job (for example the `0909`/`0458` UI calls) and mark library-vs-game as unclassified for DC10; names may be revised by X1.

— implementer agent
