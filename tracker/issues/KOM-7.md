# KOM-7 — DC1 — Decompile MAIN 0000–11c8

- **Status:** Done (KOM-1, KOM-2, KOM-3 are Done)
- **Wave:** 2
- **Depends on:** KOM-1 (RE1), KOM-2 (RE2), KOM-3 (GL1)
- **Branch:** `kom-7-dc1-decompile-main-0000-11c8`
- **Source:** DR-1 revision 4 § 9, task DC1, approved by R8 (2026-11-22)

## What it builds

Decompile MAIN `0000–11c8` (≈1,550 listing lines, DR-1 § 9 wave 2). Produces pseudo-code (S3.1), exact constants with Real48 decoded by `tools/real48.py` (S3.2), its own `globals.tsv` (input to S3.3), Open questions (S3.4), and names for the U05D0/U0AB6/U0DB6 far targets in its range (S1.3). RE1 may move the range's boundaries to procedure or arm edges; `re/procs.tsv` gives the edges. **If the range holds more than ~2,000 lines of game code, stop at a procedure or arm edge and report the rest to the CTO as a follow-up task** (comment on this issue).

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Every procedure that `re/procs.tsv` lists inside the range has a routine in `re/decomp/dc1.pas` whose header comment gives its address, signature and one-line purpose (S3.1).
2. Every numeric constant, probability and threshold in the range appears exactly in `re/decomp/dc1.pas`; each Real48 immediate is shown with the decoded value `tools/real48.py` prints for it (S3.2).
3. Every DS variable the range touches has a row `ds:OFFS<TAB>proposed_name<TAB>type<TAB>evidence` in `re/decomp/dc1.globals.tsv` (S3.3 input).
4. `re/decomp/dc1.notes.md` has an "Open questions" section; each entry gives the point and the reason it is unresolved (S3.4).
5. Every U05D0/U0AB6/U0DB6 far-call target inside the range has a proposed name (or `?` with a reason in Open questions) in `re/decomp/dc1.*` (S1.3).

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

- `re/decomp/dc1.pas`, `re/decomp/dc1.notes.md`, `re/decomp/dc1.globals.tsv`, `re/decomp/dc1.calls.tsv` — nothing else (`re/DECOMPILING.md`)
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

**Pre-flight: matched the tree.** `tools/regen.sh` reproduces sha256 `bdd87d78…f27b`. `re/procs.tsv` (RE1) gives the range edge: `MAIN.proc_11c9` starts at `0000:11c9` (`re/asm/0000.asm` line 1557), so `0000–11c8` is listing lines 1–1556 with no boundary move. The range holds 4 procedures, not a long list: `proc_0021`, `proc_0052`, `proc_0111`, and `proc_020e` (`020e–11c8`, about 1,400 lines, frame `sub sp,0x208`). `0000–0020` is two string literals (`"Простите"`, `"У Вас нет столько денег"`) belonging to `proc_0021`. Under the ~2,000-line game-code limit; no split needed. No arm labels apply (only U05D0 `proc_19ce` has them).

**Files (only these, per `re/DECOMPILING.md`):** `re/decomp/dc1.pas`, `dc1.notes.md`, `dc1.globals.tsv`, `dc1.calls.tsv`; PR file `tracker/prs/PR-<n>.md`.

**Coverage.** Test 1: one routine per `procs.tsv` row in `0000` with start < `11c9`; a script lists those rows and checks each address appears in a header comment of `dc1.pas` (command and output go in the PR). Test 3: a script extracts every `ds:XXXX` and `[0x…]` operand from lines 1–1556 (57 distinct plain `[0x…]` offsets, plus indexed `[di+0x44f2]`-style tables) and checks each base has a row in `dc1.globals.tsv`. Test 5: the far targets in range are `U0DB6` `0909` (8 calls), `0b1e` (5), `19c0` (2), `19e6`, `1783`, `167b`, `148b`, `12f1`, `0fd1`, `1ef8`, `40cb` (1 each) and `U0AB6.proc_191c`; none into U05D0. Each gets a `dc1.calls.tsv` row (signature from its pushes and `retf n`, purpose from the call sites) or `?` with a reason in Open questions. `U13F2.GetTime` and the Crt/System calls are RE2's (`re/decomp/rtl.md`), cited and not renamed.

**Constants (S3.2).** About 69 Real48 operation calls (`System.RealAdd/Sub/Mul/Div/Cmp`, `LongToReal`) in range. For each inline immediate triple I run `.venv/bin/python -I tools/real48.py AX BX DX` and write the decoded value beside the hex in `dc1.pas`. Real48 held in DS typed constants (`ds < 0x1d10`) are decoded from `re/image.bin` bytes the same way. Check: a script lists every `mov ax/bx/dx, imm` triple feeding a `Real*` call and every integer immediate compared or used as a `Random(N)` argument; each must appear in `dc1.pas`. Also `real48.py 84 0 2000` prints `10.0`.

**Facts and sources:** calling convention, Real48 in `dx:bx:ax`, DS base `0x16290`, `Random(N)` = 0..N-1 (`re/DECOMPILING.md`); RTL names (`re/decomp/rtl.md`, `re/symbols.tsv`); procedure edges (`re/procs.tsv`); glossary for names (`spec/glossary.md`); task text (DR-1 § 9 row DC1, this issue).

**Questions:** none blocking. Notes: (a) several far targets are in `U0DB6`, whose game/library classification belongs to DC10/DC11/DC12; I name them by observed use only, and X1 settles conflicts. (b) `proc_40cb` is `DC12`'s start; I propose a name and leave its body to DC12. (c) `dc1.calls.tsv` is not in the test cases but is in `DECOMPILING.md` and the approved writes, so I write it.

— implementer agent
