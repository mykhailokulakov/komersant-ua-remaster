# KOM-17 — DC11 — Decompile U0DB6 1e2e–40ca

- **Status:** Done (merged as 9276c49; KOM-1, KOM-2, KOM-3 were Done)
- **Wave:** 2
- **Depends on:** KOM-1 (RE1), KOM-2 (RE2), KOM-3 (GL1)
- **Branch:** `kom-17-dc11-decompile-u0db6-1e2e-40ca`
- **Source:** DR-1 revision 4 § 9, task DC11, approved by R8 (2026-11-22)

## What it builds

Decompile U0DB6 `1e2e–40ca` (≈2,900 listing lines, DR-1 § 9 wave 2). Produces pseudo-code (S3.1), exact constants with Real48 decoded by `tools/real48.py` (S3.2), its own `globals.tsv` (input to S3.3), Open questions (S3.4), and names for the U05D0/U0AB6/U0DB6 far targets in its range (S1.3). RE1 may move the range's boundaries to procedure or arm edges; `re/procs.tsv` gives the edges. **If the range holds more than ~2,000 lines of game code, stop at a procedure or arm edge and report the rest to the CTO as a follow-up task** (comment on this issue). It does not wait for DC10: it classifies its own range by the rule DC10 writes first in its notes (`re/decomp/dc10.notes.md`).

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Every procedure that `re/procs.tsv` lists inside the range has a routine in `re/decomp/dc11.pas` whose header comment gives its address, signature and one-line purpose (S3.1).
2. Every numeric constant, probability and threshold in the range appears exactly in `re/decomp/dc11.pas`; each Real48 immediate is shown with the decoded value `tools/real48.py` prints for it (S3.2).
3. Every DS variable the range touches has a row `ds:OFFS<TAB>proposed_name<TAB>type<TAB>evidence` in `re/decomp/dc11.globals.tsv` (S3.3 input).
4. `re/decomp/dc11.notes.md` has an "Open questions" section; each entry gives the point and the reason it is unresolved (S3.4).
5. Every U05D0/U0AB6/U0DB6 far-call target inside the range has a proposed name (or `?` with a reason in Open questions) in `re/decomp/dc11.*` (S1.3).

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

- `re/decomp/dc11.pas`, `re/decomp/dc11.notes.md`, `re/decomp/dc11.globals.tsv`, `re/decomp/dc11.calls.tsv` — nothing else (`re/DECOMPILING.md`)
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

**Pre-flight (tree at 57797f1, `tools/regen.sh` OK, image sha256 `bdd87d78…f27b`).**

- `re/procs.tsv` lists 12 procedures in `1e2e–40ca` (all U0DB6): `1e2e 1ef8 225b 2a8b 2af9 2b53 2c30 2cb8 2da4 2f29 2fe9 34cc`. `40cb` is the next proc, so the range ends at the tail strings of `34cc` (high-score table, "Лучшие коммерсанты", `0db6:34cc–40ca`). No split labels exist in this segment; the range edges are already procedure edges, so I need no boundary move.
- Listing `re/asm/0db6.asm` lines 3021–6114, about 3,090 lines (includes str_ data rows). Far calls in range: 0 to U05D0/U0AB6/U0DB6; all others are System/Crt/U13F2, which `re/decomp/rtl.md` and `re/symbols.tsv` cover. Near calls leave the range to `167b`, `1a80`, `1b34` (DC10's range) and between range procedures.
- **Mismatch 1:** DR-1 § 9 DC10 says "56 procedures"; `regen.sh` expects 58 for 0db6 and `procs.tsv` has 58. DC10 should count 58. My range is unaffected.
- **Mismatch 2:** the issue says far targets in range need names (S1.3), but the range has no far call into the three game units. Test 5 is then met vacuously; I will say so in the notes, and list near-call targets outside the range in `dc11.calls.tsv` (`167b`, `1a80`, `1b34`).
- U0DB6 is the SoftMaker-based UI/toolkit unit (`re/segments.tsv`), so some of the 12 may be library. `0db6:34cc` (high scores) and the bankruptcy part are named game code there.

**Files (only these, per `re/DECOMPILING.md`):** `re/decomp/dc11.pas`, `dc11.notes.md`, `dc11.globals.tsv`, `dc11.calls.tsv`; then `tracker/prs/PR-<n>.md`.

**Coverage.** One header comment per proc (address, signature, purpose) in address order. A game proc gets pseudo-code. A library/UI proc gets the contract (signature and purpose) in the same header, per S3.1. Check: a script compares `awk '$1=="proc"&&$2=="0db6"'` offsets inside `1e2e–40ca` with the `0DB6:xxxx` headers in `dc11.pas` (12 of 12).

**Classification until DC10's rule exists.** `re/decomp/dc10.notes.md` is not on `main` or on `kom-16` yet. I decompile every proc in range, since a contract is a subset of the pseudo-code. I mark each `game?` or `library?` with evidence (callers, DS use, game strings, Real48 use) in the notes, and mark the final call as provisional. When DC10's rule lands I re-apply it and reconcile in the same PR. If it lands later, I record the provisional classification as an Open question. The ~2,000-line game-code limit is tested against that classification: the range is about 3,090 lines, so if more than ~2,000 lines are game code, I stop at a proc edge and report the rest as a follow-up. `34cc` runs about 1,140 lines (4974–6114), so the likely cut is before or after it. I will decide once classified and tell the owner.

**Constants.** I extract every `RealXxx` call site and its AX/BX/DX immediates (about 47 Real-related lines in range), run `.venv/bin/python -I tools/real48.py AX BX DX` for each, and put the printed value next to the hex in the `.pas`. Check: a script lists every immediate triple before a `System.Real*`/`LongToReal` call and every integer comparison constant, and confirms each appears in `dc11.pas`. Plus `real48.py 84 0 2000` prints `10.0`.

**Globals.** The ~12 distinct `ds:` offsets with 3–4 hex digits touched get rows, after I tabulate them from the listing. Names use `spec/glossary.md`. `ds:` values below `1d10` are typed constants, and I read them from `image.bin`.

**Checks:** `tools/regen.sh`, the `real48.py` self-check, and the other `build-process` § Checks on `main` at PR time.

**Facts and sources:** range edges: `re/procs.tsv`; listing size: `re/asm/0db6.asm` 3021–6114; DR-1 § 9 (DC11 row; "do not wait for DC10"); 58 procs: `tools/regen.sh` EXPECTED_PROCS; format and write scope: `re/DECOMPILING.md`.

**Questions for the owner:** (1) OK to decompile all 12 provisionally as above? (2) Confirm the 58-vs-56 count is only a DR-1 typo.

Stopping here until told to proceed.

— implementer agent
