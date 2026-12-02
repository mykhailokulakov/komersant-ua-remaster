# KOM-18 — DC12 — Decompile U0DB6 40cb–end

- **Status:** Done (merged as PR-18)
- **Wave:** 2
- **Depends on:** KOM-1 (RE1), KOM-2 (RE2), KOM-3 (GL1)
- **Branch:** `kom-18-dc12-decompile-u0db6-40cb-end`
- **Source:** DR-1 revision 4 § 9, task DC12, approved by R8 (2026-11-22)

## What it builds

Decompile U0DB6 `40cb–end` (≈2,900 listing lines, DR-1 § 9 wave 2). Produces pseudo-code (S3.1), exact constants with Real48 decoded by `tools/real48.py` (S3.2), its own `globals.tsv` (input to S3.3), Open questions (S3.4), and names for the U05D0/U0AB6/U0DB6 far targets in its range (S1.3). RE1 may move the range's boundaries to procedure or arm edges; `re/procs.tsv` gives the edges. **If the range holds more than ~2,000 lines of game code, stop at a procedure or arm edge and report the rest to the CTO as a follow-up task** (comment on this issue). It does not wait for DC10: it classifies its own range by the rule DC10 writes first in its notes (`re/decomp/dc10.notes.md`).

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Every procedure that `re/procs.tsv` lists inside the range has a routine in `re/decomp/dc12.pas` whose header comment gives its address, signature and one-line purpose (S3.1).
2. Every numeric constant, probability and threshold in the range appears exactly in `re/decomp/dc12.pas`; each Real48 immediate is shown with the decoded value `tools/real48.py` prints for it (S3.2).
3. Every DS variable the range touches has a row `ds:OFFS<TAB>proposed_name<TAB>type<TAB>evidence` in `re/decomp/dc12.globals.tsv` (S3.3 input).
4. `re/decomp/dc12.notes.md` has an "Open questions" section; each entry gives the point and the reason it is unresolved (S3.4).
5. Every U05D0/U0AB6/U0DB6 far-call target inside the range has a proposed name (or `?` with a reason in Open questions) in `re/decomp/dc12.*` (S1.3).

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

- `re/decomp/dc12.pas`, `re/decomp/dc12.notes.md`, `re/decomp/dc12.globals.tsv`, `re/decomp/dc12.calls.tsv` — nothing else (`re/DECOMPILING.md`)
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

**Pre-flight: matches the tree, no mismatch.** Range is U0DB6 `40cb` (linear `11c2b`) to segment end (`13f1f`): `re/asm/0db6.asm` lines 6114–9028 = 2,915 lines (DR-1 § 9: ~2,900). `tools/regen.sh` reproduces sha256 `bdd87d78…f27b`. `re/procs.tsv` has no `split` rows for U0DB6 (only two, both U05D0), so the edges are procedure edges.

**Facts it rests on**
- 11 procedures in range per `re/procs.tsv` (`0db6` rows): `40cb 43ed 4454 4599 4796 5488 54d3 57ae 5aab 5b45 61cc`. `61cc` runs to the `retf` at `13f11`, then zero padding to `13f1f` (`0db6.asm` 8764–9028).
- The listing shows code and inline string literals (e.g. high-score table texts at `11b12`–`11be3`, just before `40cb`). It prints no data region for U0DB6, so no data-only part to skip.
- Calls in range: 229 `lcall`, all to System/Crt (RTL contracts exist in `re/decomp/rtl.md`, RE2/KOM-2). None to U05D0/U0AB6. Near calls go to U0DB6 procs, in range and below it (`5b45` x25, `194f` x19, `0b1e` x14, `03dc` x7, others fewer; `0db6.asm` 6114–9028). Those below 40cb are DC10/DC11 territory.
- `re/symbols.tsv` has no U0DB6 rows yet, so every U0DB6 target I name starts unnamed.
- DC10's branch `kom-16-…` has no commit yet, so `re/decomp/dc10.notes.md` does not exist (`git log kom-16-…` = main head).

**Output (only these, per `re/DECOMPILING.md` and the issue)**: `re/decomp/dc12.pas`, `dc12.notes.md`, `dc12.globals.tsv`, `dc12.calls.tsv`; my own `tracker/prs/PR-<n>.md`.

**Coverage**: one routine per row of the 11 above, in address order, each with a header comment (address, signature, one-line purpose). I will check it with a script that diffs the `re/procs.tsv` list against the `{ 0DB6:xxxx }` headers in `dc12.pas`. Each routine is decompiled fully, or given a contract only if classed library.

**Game vs library until DC10's rule exists**: I do not wait. I classify with a provisional rule stated at the top of `dc12.notes.md`: library/UI = the routine touches only screen/window/key/UI-toolkit state and no game variable (DS offsets read or written), with the evidence cited; anything else is game. Where unsure it is decompiled as game and listed in Open questions. When `dc10.notes.md` lands I re-read it and reclassify before the PR. A routine decompiled in full that DC10 calls library is kept. It costs nothing but length.

**Completeness and constants**: Every `mov`/`push` immediate feeding a Real48 call (`RealAdd/Sub/Mul/Div/Cmp`, `LongToReal`) and every `Random(N)`, compare threshold and formula literal is written exactly. For each Real48, the AX/BX/DX triple is taken from the listing and run through `.venv/bin/python -I tools/real48.py AX BX DX`, and the printed value is quoted in the `.pas` comment. A script scans lines 6114–9028 for the immediates in each call chain and I tick off each against the `.pas`. I also run `real48.py 84 0 2000` (prints `10.0`) and `regen.sh`. Every DS offset in the range gets a `dc12.globals.tsv` row, checked by a grep for `ds:`/`[0x…]` operands in the range minus the rows. `dc12.calls.tsv` covers the near targets below `40cb` that I had to read, and I name U0DB6 targets in range.

**Questions**
1. The 2,000-line game-code limit: the range is 2,915 lines, and the largest procedure is `4796` (lines 6644–7921, 1,277). Whether the game code stays under the limit depends on the classification (inline strings and library routines do not count). I will check this after I classify and report at a procedure edge if over. Is that as you intend?
2. S1.3 asks for U05D0/U0AB6/U0DB6 far-call targets. There are none to U05D0/U0AB6, and the U0DB6 targets are near calls. I will name them in `dc12.calls.tsv` as near targets. Say if that is wrong.

STOP here, awaiting the owner's go-ahead.

— implementer agent
