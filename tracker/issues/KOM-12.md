# KOM-12 — DC6 — Decompile proc_19ce, middle arms

- **Status:** Done (KOM-1, KOM-2, KOM-3 are Done)
- **Wave:** 2
- **Depends on:** KOM-1 (RE1), KOM-2 (RE2), KOM-3 (GL1)
- **Branch:** `kom-12-dc6-decompile-proc-19ce-middle-arms`
- **Source:** DR-1 revision 4 § 9, task DC6, approved by R8 (2026-11-22)

## What it builds

Decompile `proc_19ce`, arms between RE1's first and second split (≈2,100 listing lines, DR-1 § 9 wave 2). Produces pseudo-code (S3.1), exact constants with Real48 decoded by `tools/real48.py` (S3.2), its own `globals.tsv` (input to S3.3), Open questions (S3.4), and names for the U05D0/U0AB6/U0DB6 far targets in its range (S1.3). RE1 may move the range's boundaries to procedure or arm edges; `re/procs.tsv` gives the edges. **If the range holds more than ~2,000 lines of game code, stop at a procedure or arm edge and report the rest to the CTO as a follow-up task** (comment on this issue). DC5–DC7 name `proc_19ce`'s 15 locals in their own notes, from F12, and X1 settles them as it settles globals.

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Every procedure that `re/procs.tsv` lists inside the range has a routine in `re/decomp/dc6.pas` whose header comment gives its address, signature and one-line purpose (S3.1).
2. Every numeric constant, probability and threshold in the range appears exactly in `re/decomp/dc6.pas`; each Real48 immediate is shown with the decoded value `tools/real48.py` prints for it (S3.2).
3. Every DS variable the range touches has a row `ds:OFFS<TAB>proposed_name<TAB>type<TAB>evidence` in `re/decomp/dc6.globals.tsv` (S3.3 input).
4. `re/decomp/dc6.notes.md` has an "Open questions" section; each entry gives the point and the reason it is unresolved (S3.4).
5. Every U05D0/U0AB6/U0DB6 far-call target inside the range has a proposed name (or `?` with a reason in Open questions) in `re/decomp/dc6.*` (S1.3).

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

- `re/decomp/dc6.pas`, `re/decomp/dc6.notes.md`, `re/decomp/dc6.globals.tsv`, `re/decomp/dc6.calls.tsv` — nothing else (`re/DECOMPILING.md`)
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

Pre-flight (tree at 57797f1; `tools/regen.sh` gives sha256 `bdd87d78…f27b`). **Matched, with the size and split-label points below.**

**Range.** `re/procs.tsv` splits `U05D0.proc_19ce` at `05d0:21f5` (linear `07ef5`, listing line 2079) and `05d0:3a40` (`09740`, line 4475). DC6 is `07ef5`–`0973f`: 2,396 listing lines (KOM-36 agrees; DR-1 § 9 said ~2,100), 16 arms (labels at lines 2078, 2235, 2431, 2480, 2530, 2771, 3094, 3269, 3315, 3365, 3416, 3602, 3739, 3824, 3900, 3933). It holds no procedure of its own: `procs.tsv` lists only `proc_19ce` here, so criterion 1 is met by one routine per arm (below). All 16 epilogue jumps go to `0ab59`; the only other exits are 2 jumps at `09608`/`09620` to `09740`, the start of DC7 (fall-through into the next range).

**Over the bar (KOM-36, DR-1 § 9).** I will stop at an arm edge, not decompile all 2,396 lines. Proposed cut: the arm at `0914f` (line 3900). That makes DC6 = `07ef5`–`0914e`, 1,822 lines, 15 arms; the remainder `0914f`–`0973f` (574 lines, 2 arms by label) is reported to the CTO as a follow-up task in a comment here. Note `091a5` (line 3933) is not a true arm edge (`jmp 0x91ab` over a call; KOM-36 nit), so I will not cut there. Needs owner/CTO agreement on the cut (Q1).

**Outputs** (only `re/decomp/dc6.*`, plus my `tracker/prs/PR-<n>.md`): `dc6.pas` (one commented routine per arm: address, signature, purpose; shared 15 locals declared once from `[bp-…]`, named in notes per DR-1 § 9), `dc6.notes.md` (per-arm notes, Mechanics, Open questions), `dc6.globals.tsv`, `dc6.calls.tsv`.

**Coverage and checks.** Arm list generated from the `; ---- arm start` labels in `re/asm/05d0.asm` and ticked off against `dc6.pas` headers by a script in scratch (not committed). Globals: script collects every distinct `ds:XXXX` in the range (127 in the full range) and diffs against `dc6.globals.tsv`. Constants: script lists every `System.Real*`/`LongToReal` site in the range (94 calls; 88 Real arithmetic/compare) and every `Random(n)` argument; each Real48 immediate (`mov ax/bx/dx`/`cx/si/di` triples) is run through `.venv/bin/python -I tools/real48.py AX BX DX` and the printed value pasted next to the hex triple in `dc6.pas`. Far targets: all unnamed ones in range are U0DB6 `proc_0909` (38 calls), `proc_19c0` (18), `proc_0b1e` (13); none in `symbols.tsv` yet, so each gets a name or `?` in `dc6.calls.tsv` and Open questions. Also run `tools/regen.sh` and `real48.py 84 0 2000` (prints 10.0) before the PR.

**Facts and sources.** F12 (DR-1): `proc_19ce` is one frame with 15 locals, independent arms. `re/procs.tsv` rows 94-95: the two splits. `re/asm/05d0.asm` lines 2078-4473: the range; 188 System calls, 0 calls to other units except the three U0DB6 targets (`grep -a -o 'lcall …'`). `re/decomp/rtl.md` and `symbols.tsv` name the System routines called. Epilogue `0ab59` at line 6439.

**Questions.** Q1: approve the cut at `0914f` and the follow-up task for `0914f`–`0973f` (or give another cut). Q2: the CTO should decide whether the follow-up is its own task or goes to a DC7 that is already 1,970 lines (it would then pass 2,500). Q3: after the cut, S3.1-S3.4 for that tail stay uncovered until the follow-up exists; confirm M1 traceability accepts that.

— implementer agent

### 2026-11-22 — implementer agent (design superseded)

R11 item 1 (stop rule: ~2,000 lines applies only when a task cannot finish; no range is cut up front) supersedes the cut at `0914f` and questions Q1-Q3 in the design comment above. DC6 covers the whole range `07ef5`-`0973f`; see `tracker/prs/PR-12.md`.

— implementer agent
