# KOM-16 — DC10 — Classify U0DB6 procedures; contracts for 0000–1e2d

- **Status:** Done (PR-16 merged)
- **Wave:** 2
- **Depends on:** KOM-1 (RE1), KOM-2 (RE2), KOM-3 (GL1)
- **Branch:** `kom-16-dc10-classify-u0db6-procedures-contracts-for`
- **Source:** DR-1 revision 4 § 9, task DC10, approved by R8 (2026-11-22)

## What it builds

U0DB6: classify all 56 procedures as game or library, with evidence; contracts for `0000–1e2d` (≈2,900 lines, mostly contracts). The classification rule is written **first** in its notes, because DC11 and DC12 classify their own ranges by it. Game procedures in `0000–1e2d` get pseudo-code as the other DC tasks do. If the range holds more than ~2,000 lines of game code, stop at a procedure edge and report the rest to the CTO as a follow-up task.

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. `re/decomp/dc10.notes.md` opens with the game-or-library classification rule.
2. Each of U0DB6's procedures (56 per F2, or the count in `re/procs.tsv` after RE1) is classified game or library, with evidence.
3. Every library/UI routine in `0000–1e2d` has a contract (signature + purpose); every game procedure there has pseudo-code with its address (S3.1).
4. Every U0DB6 far-call target in the range has a proposed name, or `?` with a reason in Open questions (S1.3).

## Traces to (M1, quoted from `tracker/milestones/M1.md`)

- **S3.1** — Every procedure in segments MAIN, 05D0, 0AB6, and the game procedures of 0DB6 has pseudo-code in `re/decomp/` with its address. Library/UI routines of 0DB6, Crt and System have a contract (signature + purpose) instead.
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

- `re/decomp/dc10.pas`, `re/decomp/dc10.notes.md`, `re/decomp/dc10.globals.tsv`, `re/decomp/dc10.calls.tsv` — nothing else
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Checks to run

- `tools/regen.sh` — must reproduce sha256 `bdd87d78…f27b` of `re/image.bin` (`build-process` § Checks)
- `.venv/bin/python -I tools/real48.py 84 0 2000` — self-check asserts, prints `10.0` (`build-process` § Checks)
- every other command in `build-process` § Checks as it stands on `main` when the PR is opened (FMT1 adds `cargo test --workspace`, GL1 adds the glossary `awk` check; DR-1 § 7)

## Comments

### 2026-11-22 — CTO agent

Filed from DR-1 revision 4 § 9 after Gate 1 (R8).

— CTO agent

### 2026-11-22 — implementer agent (design)

**Classification rule (committed first, `ab18c62`, top of `re/decomp/dc10.notes.md`).** A U0DB6 procedure is game if: G1 it shows a Russian string naming a game concept (not toolkit chrome such as Да/Нет, Esc, file errors); or G2 it reads or writes a DS variable that MAIN, U05D0 or U0AB6 also use as game state, or does Real48 arithmetic on game values; or G3 it calls a game procedure with game state. Otherwise library (works on parameters and toolkit state only). Unclear cases are classed game and listed in Open questions. Each verdict cites a `0DB6:off`.

**Pre-flight.** `tools/regen.sh` reproduced sha256 `bdd87d78…f27b`. One mismatch: the issue and DR-1 F2 say 56 procedures, `re/procs.tsv` has **58** `proc` rows for `0db6` (`regen.sh` EXPECTED_PROCS says `0db6=58`; `grep -c '^; ----' re/asm/0db6.asm` gives 58). So RE1 found 2 more than F2 counted. I classify all 58 (the issue allows "the count in `re/procs.tsv` after RE1"). The range `0000–1e2d` holds 35 procedures (`0000` to `1b34`), listing lines 2–3019, ending at the `retf` of `proc_1b34` (`0F98B`); `proc_1e2e` starts the next range at line 3020, so the boundaries are procedure edges. 25 of the 58 procedures hold string literals (`str_*`). No split labels apply to this segment (`re/procs.tsv` `split` rows are U05D0 only).

**Files (only these, as the issue lists).**
- `re/decomp/dc10.notes.md`: the rule, a table of all 58 procedures (address, game or library, evidence, in-range or not), a contract per library procedure in range (signature + purpose), notes per game procedure in range, Mechanics, Open questions.
- `re/decomp/dc10.pas`: pseudo-code with address header for each game procedure in `0000–1e2d`, address order. Library procedures appear as header-only contract stubs so every procedure of the range is present.
- `re/decomp/dc10.globals.tsv`, `re/decomp/dc10.calls.tsv`: DS variables touched, and targets outside the range (RTL names from `re/decomp/rtl.md` and `re/symbols.tsv`; other U0DB6 procedures, proposed names or `?` with a reason).
- `tracker/prs/PR-<n>.md`.

**Coverage.** Read `re/asm/0db6.asm` lines 2–3019 procedure by procedure. Check: the set of addresses in the table equals the 58 `proc` rows (`awk` on `re/procs.tsv` diffed against the table), and the 35 in-range ones each have a contract or a pseudo-code block (`grep` of addresses in `dc10.pas`). S1.3: every `lcall U0DB6.proc_*` in the range, and in the whole classification, appears in `dc10.calls.tsv` or the table with a name or `?` and reason. If the game code in range exceeds ~2,000 lines, I stop at a procedure edge and report the rest.

**Constants.** Each Real48 immediate decoded with `.venv/bin/python -I tools/real48.py AX BX DX`, value written beside the address. Final checks: `tools/regen.sh`, `tools/real48.py 84 0 2000` (prints `10.0`), the other `build-process` § Checks.

**Facts and sources.**
- 58 procedures, 35 in range, boundaries at `1e2e` and `40cb`: `re/procs.tsv`, `re/asm/0db6.asm`.
- U0DB6 is called from MAIN, U05D0 and U0AB6 (most from `proc_0909`, `0b1e`, `19c0`, `0458`, `03dc`): `grep lcall` over `re/asm/*.asm`.
- `proc_0000` is a thin BIOS wrapper (INT 10h via `U13F2.Intr`, `0DB86`): a library candidate.
- Segment role "UI/toolkit unit + bankruptcy, high scores": `re/segments.tsv`; bankruptcy and scores sit in `0000–1e2d` or later, to be settled by the rule.
- RTL contracts to reuse: `re/decomp/rtl.md`.

**Questions.** (1) The 56 versus 58 count: confirm the table should list 58. (2) Tie-break "unclear means game" is my choice where the design is silent; it raises the pseudo-code load, not the risk of a missed game rule. Say if you want the opposite.

— implementer agent

### 2026-11-22 — implementer agent (fix round 1)

Decisions this task rests on: the tie-break "an unclear case counts as game, marked as a tie-break" is R11 item 3; the cross-segment name rule is R11 item 2; ad-hoc scripts stay uncommitted, R11 item 4; the 58 procedures are the count in `re/procs.tsv` after RE1, as this issue allows, and DR-1's 56 is logged in KOM-36. Round 1 (PR-16): the blocking findings are fixed (12f1 draw order, 5488/54d3 tie-break, string-result functions), with the table settled by the rule as written. Final counts: 26 game (8 tie-break) and 32 library; in `0000–1e2d` 10 game and 25 library. Details are in `tracker/prs/PR-16.md`, "Fix round 1". The rebase rewrote the rule commit `ab18c62` as `2f56170` with the same text.

— implementer agent
