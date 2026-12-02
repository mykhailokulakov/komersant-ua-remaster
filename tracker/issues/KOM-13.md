# KOM-13 — DC7 — Decompile proc_19ce, last arms to the epilogue

- **Status:** Done (KOM-1, KOM-2, KOM-3 are Done)
- **Wave:** 2
- **Depends on:** KOM-1 (RE1), KOM-2 (RE2), KOM-3 (GL1)
- **Branch:** `kom-13-dc7-decompile-proc-19ce-last-arms`
- **Source:** DR-1 revision 4 § 9, task DC7, approved by R8 (2026-11-22)

## What it builds

Decompile `proc_19ce`, arms from RE1's second split to the epilogue (≈2,100 listing lines, DR-1 § 9 wave 2). Produces pseudo-code (S3.1), exact constants with Real48 decoded by `tools/real48.py` (S3.2), its own `globals.tsv` (input to S3.3), Open questions (S3.4), and names for the U05D0/U0AB6/U0DB6 far targets in its range (S1.3). RE1 may move the range's boundaries to procedure or arm edges; `re/procs.tsv` gives the edges. **If the range holds more than ~2,000 lines of game code, stop at a procedure or arm edge and report the rest to the CTO as a follow-up task** (comment on this issue). DC5–DC7 name `proc_19ce`'s 15 locals in their own notes, from F12, and X1 settles them as it settles globals.

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Every procedure that `re/procs.tsv` lists inside the range has a routine in `re/decomp/dc7.pas` whose header comment gives its address, signature and one-line purpose (S3.1).
2. Every numeric constant, probability and threshold in the range appears exactly in `re/decomp/dc7.pas`; each Real48 immediate is shown with the decoded value `tools/real48.py` prints for it (S3.2).
3. Every DS variable the range touches has a row `ds:OFFS<TAB>proposed_name<TAB>type<TAB>evidence` in `re/decomp/dc7.globals.tsv` (S3.3 input).
4. `re/decomp/dc7.notes.md` has an "Open questions" section; each entry gives the point and the reason it is unresolved (S3.4).
5. Every U05D0/U0AB6/U0DB6 far-call target inside the range has a proposed name (or `?` with a reason in Open questions) in `re/decomp/dc7.*` (S1.3).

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

- `re/decomp/dc7.pas`, `re/decomp/dc7.notes.md`, `re/decomp/dc7.globals.tsv`, `re/decomp/dc7.calls.tsv` — nothing else (`re/DECOMPILING.md`)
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

**Pre-flight: matches the tree.** `tools/regen.sh` reproduces sha256 `bdd87d78…f27b`. No question raised; no mismatch.

**Range.** `re/procs.tsv` lists `split 05d0 3a40 07ef5…09740 arm start` (2nd split). Range = `05D0:3A40` (linear `09740`, listing line 4475 of `re/asm/05d0.asm`, labelled `; ---- arm start  (split point)`) to the epilogue `0AB59–0AB5C` (`mov sp,bp / pop bp / retf`, line 6441). That is 1,967 listing lines, under the ~2,000 cap, so I expect no follow-up task. It holds 12 further `; ---- arm start` labels (13 arms).

**Procedures.** `re/procs.tsv` has no `proc` row inside the range (the last `05d0` rows are `19ce`, then the splits). The only routine is the tail of `U05D0.proc_19ce` (header `05D0:19CE`, far, one frame, `retf` at `0AB5C`). So criterion 1 is met by one `proc_19ce` part-routine in `dc7.pas` (header gives `05D0:3A40..0AB5C`, signature as seen in the prologue/args, purpose), written arm by arm with the arm's address in a comment. The 15 locals are named in `dc7.notes.md` from F12.

**Outputs (only these, per `re/DECOMPILING.md`).** `re/decomp/dc7.pas`, `dc7.notes.md` (routine entry, Mechanics, Open questions), `dc7.globals.tsv` (`ds:OFFS<TAB>name<TAB>type<TAB>evidence`), `dc7.calls.tsv`. Plus `tracker/prs/PR-<n>.md`.

**Coverage and checks.**
- Read the listing arm by arm, linearly, so no line is skipped. Then scripted completeness checks with `.venv/bin/python -I` over lines 4475–6441: (a) every `ds:XXXX` and every `[di+0xNNNN]` / `[bx+…]` DS operand has a row in `dc7.globals.tsv`; (b) every `lcall` target has a row in `dc7.calls.tsv` or is a System/Crt routine already contracted in `re/decomp/rtl.md`; (c) every arm start in range appears as a labelled block in the `.pas`.
- Constants: every Real48 immediate (`ax/bx/dx` loaded before `RealMul/Div/Add/Sub/Cmp`, `LongToReal`) is run through `.venv/bin/python -I tools/real48.py AX BX DX`, and its printed value goes beside the hex in the `.pas`. Also every integer threshold and `Random(N)` bound. A script extracts the immediates and I diff the list against the `.pas`. Run `real48.py 84 0 2000` (expect `10.0`) and `tools/regen.sh` before the PR.
- Real48 and Random in range, by count: 78 lines with `RealXxx`/`LongToReal`/`RandomReal`; `System.RandomReal` x17, `System.Random` x3.

**Far-call targets (S1.3).** The range has no U05D0 or U0AB6 far target. It has 10 U0DB6 targets, all absent from `re/symbols.tsv` (each is only a `proc` row in `re/procs.tsv`): `proc_0909` (x32), `0b1e` (x11), `19c0` (x9), `1919` (x6), `0458` (x4), `0662` (x2), `5aab`, `34cc`, `225b`, `01e4` (x1 each). Each gets a proposed name, or `?` plus a reason, in `dc7.calls.tsv`. DC10 (also wave 2) classifies U0DB6; I name only what I can show from the call sites and callee bodies, and mark the rest `?`.

**Facts and sources.**
1. The two split points are `07ef5` and `09740`: `re/procs.tsv` lines 94–95; labelled at `re/asm/05d0.asm` lines 2078 and 4474–4475 (*run*, `/usr/bin/grep -a`).
2. Epilogue `0ab59`: `re/asm/05d0.asm` lines 6439–6441. `proc_19ce` has one frame `sub sp,0x700` and 242 jumps (DR-1 F12).
3. The range's call counts above: `/usr/bin/grep -a -o "lcall …"` over lines 4475–6441.
4. Of F12's three non-epilogue cross-arm jumps, `098df→09a2a` and `0991d→09a2a` lie inside my range (both addresses are above `09740`), so those arms must be read together; `086d8→08923` is DC6's. Addresses from DR-1 F12; I did not re-scan.

**Questions.** None blocking. One heads-up: DC5/DC6 and I each name the same 15 locals, so names may differ until X1 settles them. I will give each its `[bp-…]` offset in the notes so they can be matched.

— implementer agent
