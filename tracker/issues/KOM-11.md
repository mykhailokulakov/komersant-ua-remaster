# KOM-11 — DC5 — Decompile U05D0 0000–19cd and proc_19ce's first arms

- **Status:** Done (merged as b6b3ce3, PR-11; follow-up KOM-52)
- **Wave:** 2
- **Depends on:** KOM-1 (RE1), KOM-2 (RE2), KOM-3 (GL1)
- **Branch:** `kom-11-dc5-decompile-u05d0-0000-19cd-and`
- **Source:** DR-1 revision 4 § 9, task DC5, approved by R8 (2026-11-22)

## What it builds

Decompile U05D0 `0000–19cd` + `proc_19ce`'s prologue and first arms, to RE1's first split (≈2,100 listing lines, DR-1 § 9 wave 2). Produces pseudo-code (S3.1), exact constants with Real48 decoded by `tools/real48.py` (S3.2), its own `globals.tsv` (input to S3.3), Open questions (S3.4), and names for the U05D0/U0AB6/U0DB6 far targets in its range (S1.3). RE1 may move the range's boundaries to procedure or arm edges; `re/procs.tsv` gives the edges. **If the range holds more than ~2,000 lines of game code, stop at a procedure or arm edge and report the rest to the CTO as a follow-up task** (comment on this issue). DC5–DC7 name `proc_19ce`'s 15 locals in their own notes, from F12, and X1 settles them as it settles globals.

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Every procedure that `re/procs.tsv` lists inside the range has a routine in `re/decomp/dc5.pas` whose header comment gives its address, signature and one-line purpose (S3.1).
2. Every numeric constant, probability and threshold in the range appears exactly in `re/decomp/dc5.pas`; each Real48 immediate is shown with the decoded value `tools/real48.py` prints for it (S3.2).
3. Every DS variable the range touches has a row `ds:OFFS<TAB>proposed_name<TAB>type<TAB>evidence` in `re/decomp/dc5.globals.tsv` (S3.3 input).
4. `re/decomp/dc5.notes.md` has an "Open questions" section; each entry gives the point and the reason it is unresolved (S3.4).
5. Every U05D0/U0AB6/U0DB6 far-call target inside the range has a proposed name (or `?` with a reason in Open questions) in `re/decomp/dc5.*` (S1.3).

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

- `re/decomp/dc5.pas`, `re/decomp/dc5.notes.md`, `re/decomp/dc5.globals.tsv`, `re/decomp/dc5.calls.tsv` — nothing else (`re/DECOMPILING.md`)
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

**Pre-flight (run):** `tools/regen.sh` reproduces sha256 `bdd87d78…f27b`; `.venv/bin/python -I tools/real48.py 84 0 2000` prints `10.0`. The brief matches the tree, with the two notes under Questions.

**Facts, with sources**
- `re/procs.tsv` lists four `proc` rows in U05D0: `proc_0000` (05d00), `proc_0100` (05e00), `proc_02e6` (05fe6), `proc_19ce` (076ce). It lists `split 05d0 21f5` (07ef5), the first split, and `split 05d0 3a40`. Range `0000–19cd` is linear 05d00–076cd, i.e. the first three procedures; the issue's `19ce` is the fourth.
- Listing `re/asm/05d0.asm`: lines 1–2078 end just before the first split (line 2079 is `07ef5`, marked `arm start (split point)`). `proc_19ce` has its prologue at line 1259 and arm starts at lines 1500, 1791 and 1968 before the split. Of the 2078 lines, 164 are `str_` data lines, so game code is about 1,900 lines, under the 2,000 stop-rule. No follow-up task expected.
- The range has 51 `lcall` to U0DB6 over 8 targets (`proc_0909` 19, `19c0` 11, `194f` 8, `0b1e` 5, `54d3` 4, `1919` 2, `4796` 1, `0662` 1); all 8 are `proc` rows in `re/procs.tsv`, and none has a name in `re/symbols.tsv` (it holds only Crt, System, U13F2 rows). The range calls no U0AB6 and no U05D0 target. (*run*: `grep -a -o "lcall U…"` over listing lines 1–2078.)
- Real48 work in range: 62 `System.Real*` or `LongToReal` calls (20 RealMul, 16 RealCmp, 10 RealDiv, 8 RealAdd, 2 RealSub, 2 RealSqr, 4 LongToReal, 15 RandomReal). Operands come from `[bp+..]`, `ds:` words and immediates; the contracts are in `re/decomp/rtl.md` and `re/symbols.tsv`.
- `proc_19ce` has one frame (`sub sp, 0x700`) and 15 locals (DR-1 F12).

**Files I will write** (only these, `re/DECOMPILING.md`): `re/decomp/dc5.pas`, `dc5.notes.md`, `dc5.globals.tsv`, `dc5.calls.tsv`; then `tracker/prs/PR-<n>.md`. Branch `kom-11-dc5-decompile-u05d0-0000-19cd-and`.

**Coverage**
1. `dc5.pas`: one routine per procedure in address order: `proc_0000`, `proc_0100`, `proc_02e6`, then `proc_19ce` prologue plus arms 1–4 up to 07ef4, each arm labelled with its start address and exit jump. Each has a header comment (address, signature, purpose). Completeness check: a script compares the `proc`/`split` rows of `re/procs.tsv` for 05d0 against the header addresses in `dc5.pas`.
2. Constants: a script lists every immediate, every `ds:` typed constant read, and every Real48 triple (`mov` of ax/bx/dx or cx/si/di immediates, or 6 bytes read from DS below 0x1d10) in 05d00–07ef4. Each is run through `tools/real48.py` (register or `--bytes` form), and the decoded value is written next to the literal in `dc5.pas`. Check: every listed constant has a match in the `.pas`; every Real48 line carries a decoded value. Integer thresholds and `Random(N)` arguments are copied exactly.
3. `dc5.globals.tsv`: every `ds:` offset in the range (direct and `[di+off]` table forms), with proposed name, type and evidence. Check: the script's offset set equals the TSV's set. The 15 locals of `proc_19ce` are named in `dc5.notes.md`.
4. `dc5.notes.md`: per-routine notes, Mechanics, "Open questions" (each with the reason).
5. `dc5.calls.tsv`: the 8 U0DB6 targets, each with a proposed name or `?` with a reason in Open questions. The in-range procedures are named in the `.pas` headers.

**Questions**
- Q1 (note, no block): criterion 1 says every procedure "inside the range" has a routine. `proc_19ce` is only partly in range, so its routine will cover the prologue and arms up to 07ef4 and its header will say so.
- Q2 (note): DR-1 §9 and the issue say F12 "records" `proc_19ce`'s 15 locals, but F12 gives only the count (15), not their offsets or names. I will derive the locals from the listing and name them in my notes, which DR-1 §9 asks DC5–DC7 to do anyway. Another DC task that names the same frame slots may choose a different name; X1 settles it.
- Q3 (note): `dc5.calls.tsv` in DECOMPILING.md is for routines outside the range. I read criterion 5 as "the U0DB6 targets go there". Say so if you want something else.

Stopping here until the owner session says to proceed.

— implementer agent
