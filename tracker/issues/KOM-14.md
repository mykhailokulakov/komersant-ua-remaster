# KOM-14 — DC8 — Decompile U0AB6 0000–1326

- **Status:** Done (PR-14 merged at 380fda9; KOM-1, KOM-2, KOM-3 were Done)
- **Wave:** 2
- **Depends on:** KOM-1 (RE1), KOM-2 (RE2), KOM-3 (GL1)
- **Branch:** `kom-14-dc8-decompile-u0ab6-0000-1326`
- **Source:** DR-1 revision 4 § 9, task DC8, approved by R8 (2026-11-22)

## What it builds

Decompile U0AB6 `0000–1326` (≈1,820 listing lines, DR-1 § 9 wave 2). Produces pseudo-code (S3.1), exact constants with Real48 decoded by `tools/real48.py` (S3.2), its own `globals.tsv` (input to S3.3), Open questions (S3.4), and names for the U05D0/U0AB6/U0DB6 far targets in its range (S1.3). RE1 may move the range's boundaries to procedure or arm edges; `re/procs.tsv` gives the edges. **If the range holds more than ~2,000 lines of game code, stop at a procedure or arm edge and report the rest to the CTO as a follow-up task** (comment on this issue).

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Every procedure that `re/procs.tsv` lists inside the range has a routine in `re/decomp/dc8.pas` whose header comment gives its address, signature and one-line purpose (S3.1).
2. Every numeric constant, probability and threshold in the range appears exactly in `re/decomp/dc8.pas`; each Real48 immediate is shown with the decoded value `tools/real48.py` prints for it (S3.2).
3. Every DS variable the range touches has a row `ds:OFFS<TAB>proposed_name<TAB>type<TAB>evidence` in `re/decomp/dc8.globals.tsv` (S3.3 input).
4. `re/decomp/dc8.notes.md` has an "Open questions" section; each entry gives the point and the reason it is unresolved (S3.4).
5. Every U05D0/U0AB6/U0DB6 far-call target inside the range has a proposed name (or `?` with a reason in Open questions) in `re/decomp/dc8.*` (S1.3).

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

- `re/decomp/dc8.pas`, `re/decomp/dc8.notes.md`, `re/decomp/dc8.globals.tsv`, `re/decomp/dc8.calls.tsv` — nothing else (`re/DECOMPILING.md`)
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

**Pre-flight: matches the tree, no mismatch.** `tools/regen.sh` reproduces sha256 `bdd87d78…f27b`.

**Range.** U0AB6 `0000–1326` = linear `0ab60–0be86`, listing `re/asm/0ab6.asm` lines 2–1824 (1,823 lines, under the ~2,000 stop line). `re/procs.tsv` lists 5 procedures in it: `proc_0000` (near), `proc_0097` (near), `proc_084d` (far), `proc_0c5c` (far), `proc_0d4d` (far). `proc_1327` (`0be87`) starts DC9, so the range ends on a procedure edge and needs no RE1 move. No split labels apply in U0AB6 (they exist only for U05D0 `proc_19ce`). Callers: `0000:05b1f/05b24/05b2e` call `084d`, `0c5c`, `0d4d`; `0097` is called from `084d` (`0b3f5`).

**Files (only these, `re/DECOMPILING.md`).** `re/decomp/dc8.pas`, `dc8.notes.md`, `dc8.globals.tsv`, `dc8.calls.tsv`; later `tracker/prs/PR-<n>.md`.

**Coverage.** `dc8.pas` gets one routine per procedure above, in address order, header = address, signature, purpose. I read each from `re/asm/0ab6.asm` and `tools/disasm.py` where the listing is unclear. Strings are quoted with their `str_` address (19 literals in range). Arms and loops are cited by `seg:off`.

**Completeness check (scripted, results go in the PR).** (1) Each name in `procs.tsv` for `0ab6` offsets `<1327` appears in a `dc8.pas` header. (2) Every distinct `ds:XXXX` in the range listing (52 now) has a row in `dc8.globals.tsv`. (3) Every `lcall` target (U0DB6 targets: `03dc, 0458, 19c0, 5488, 0662, 01e4, 54d3, 12f1, 0fd1, 03a1`) has a row in `dc8.calls.tsv`. (4) Every `System.Random`/`RandomReal` (19 sites), `Crt.Delay` (18), `Sound` (4) and Real-op site (RealMul 6, RealDiv 5, RealAdd 4, RealRound 3, LongToReal 10, Sqr, Ln) is accounted for in `dc8.pas` and its notes entry.

**Constants.** Each Real48 immediate (register triples) is run through `.venv/bin/python -I tools/real48.py AX BX DX` and the printed value is written beside the raw words. I run `real48.py 84 0 2000` (expect `10.0`). Integer constants, `Random(N)` bounds and Delay/Sound values are copied from the listing. The `Random` and `Randomize` calls follow DR-1 F6 and F11 (`0AB6:0861`, `0AB6:088B`, `0AB6:0C42`).

**Facts it rests on.**
- Range and 5 procs: `re/procs.tsv`, `re/asm/0ab6.asm` (lines above).
- Text-screen image data begins at `0AB6:205B`, is outside my range, and is copied by `proc_084d` at `0AB6:0866`: DR-1 F3. Data inside the range (string literals) is inline before its user (`re/DECOMPILING.md`).
- Calling convention, Real48 in `dx:bx:ax`: `re/DECOMPILING.md`. Crt/System contracts: `re/decomp/rtl.md`, `re/symbols.tsv` (they name Crt, System and U13F2 only).

**Questions / things to know.**
1. `re/symbols.tsv` has no U0DB6 or U0AB6 or U05D0 rows, so all 10 U0DB6 targets used here are unnamed; I propose names (or `?` with reason) in `dc8.calls.tsv`, as test case 5 asks. Their names stay mine and will need merging with DC10–DC12's for the same targets (X1). Is that the intended flow?
2. U0DB6 contracts are DC10–DC12's job. I will read each target only as far as I need to name it and state its signature, and cite that in `dc8.calls.tsv`.
3. Test case 3 says "every DS variable the range touches", and I include variables read only through a callee's arguments, not those touched inside callees. Say if you want otherwise.

I will stop here until told to proceed.

— implementer agent
