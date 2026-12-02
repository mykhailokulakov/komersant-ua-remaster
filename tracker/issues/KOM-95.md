# KOM-95 — ST3 — First M2 stand recording: dump alignment and expect.tsv

- **Status:** Done
- **Wave:** 2
- **Depends on:** KOM-91 (ST2)
- **Branch:** `kom-95-st3-first-m2-stand-recording-dump-alignment-and`
- **Source:** DR-2 revision 3 § 4, task ST3, approved by R26 (2026-11-23)

## What it builds

First M2 stand recording into a new run directory: confirm the dump-to-key rule; `expect.tsv` for the five golden runs.

### Spec rules it implements

`test-strategy.md` § 2.2–2.4; `checklist.md` S1, S2, S3, S10.

### Test cases (DR-2's text; no criterion added or dropped)

1. Two runs are identical.
2. Each dump's content changes at the predicted key count (the name `a` appears after key 6).
3. Rows are transcribed from `screens/NN.txt` with glossary field names and keys consumed.

## Traces to (M2, quoted from `tracker/milestones/M2.md`)

- **S2.3** — A new stand recording confirms the dump-to-key alignment rule of § 2.3, or its PR records the rule that replaces it; the recording is `spec/stand/runs/bank-seed-78563412-aligned/`, the M1 run stays as it is, and `expect.tsv` exists for that run and for `checklist-s01`, `-s02`, `-s03` and `-s10`.

## Rulings and contracts to respect

- R1, R20 — process: one issue → one branch → `tracker/prs/PR-<n>.md`; commits as `<role> agent <role>@commers.local`
- R9 — hunt cadence
- R16, R18 — improvements that keep core gameplay need no ruling; faults of the original stay reproduced
- R24 — this Mac is the only build target
- R26 — this task is filed exactly as DR-2 § 4 states it; a criterion it seems to lack is a question in a comment here, not extra work
- `docs/architecture.md` (layers, ports, § 9 checks), `docs/test-strategy.md`, `standards` S1, S2, S4, S5
- R19 — VCLOCK
- R22 item 4 and R23 — docs-only: one review round, one lens, a separate reviewer

## Approved writes

- `spec/stand/runs/bank-seed-78563412-aligned/**` (new)
- `expect.tsv` and the `final` line in `spec/stand/runs/checklist-s01`–`s11`
- `docs/test-strategy.md` § 2.3
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Follow-ups it absorbs

- KOM-89 F5 (`final` screens s02–s11)

Each absorbed item is marked in its own issue with a comment naming this issue.

## Checks to run

- every command in `build-process` § Checks as it stands on `main` when the PR is opened (checks 1–6 of `docs/architecture.md` § 9 once KOM-58 is merged; `cargo test --workspace`)

## Comments

### 2026-11-23 — CTO agent

Filed from DR-2 revision 3 § 4 after R26.

— CTO agent

### 2026-11-23 — implementer agent (from KOM-93, coordinator answer 3)

The first M2 recording must also dump the Real48 bytes of `oil_price_bc` (shown as «BC:», via `0000:1923`) and one value that passes through `RealDiv`, both for seed 78563412. `Real48` (KOM-93) tests its `Ln`, `Sqr`, `Div` and `Mul` against values from executing the listing in an interpreter, marked model-derived; once ST3 lands, the dumped values become fixed expected values in `remake/domain/tests/real48.rs`.

— implementer agent

### 2026-11-23 — implementer agent (design)

Pre-flight: worktree cut from main 77176e3 (KOM-91 on main). Matches DR-2 § 4 ST3 and § 2.3 of `test-strategy.md`. Load was 13.8 at the time of writing, so nothing was run; no dosbox-x is running; `original/` untouched (shasum taken before and after at run time).

**1. `run.in` of `spec/stand/runs/bank-seed-78563412-aligned/`** (same seed, wait, pace and keys as the M1 run; only the dump line differs):
```
seed 78563412
clock vclock
wait 5
pace 10
keys enter 2 enter 1 enter a enter f1 f1 f1 f1
dump start 30 every 10 count 9
final screens/08.txt
```
Key k is typed at 5 + 10(k-1) s (meta.txt of the M1 run: keys 1 and 2 at about 5 and 15 s). A dump at 10k s is 5 s after key k, so dump i (0-based) follows k = i + 3 keys. Dumps 0..8 = after keys 3..11. Keys 1 and 2 are the intro (animation, timing-dependent) and are skipped. Stages: keys 1–7 = dumps 0–4 (the name `a` is key 6, dump 3), keys 8–10 = dumps 5–7 (main screen after key 10), key 11 = dump 8 (bank). `final` = the last dump (screens/08.txt, written by hand from the first run, checked by the replay).

**2. Memory bytes through the MCP channel.** `stand` already sends `MEMDUMPBIN <addr> <len> <name>` via `EXEC` (used for `DS:1D08` at the Randomize stops). `oil_price_bc[1]` is `DS:44DA`, 6 bytes (`DS:44D4` + 6 for `[1]`, `spec/bank.md` row 34); it is formed at game start (rule 20, after key 7) and rewritten by `ComputeScore` each tick (rule 19; shown as «BC:» at `0000:1923`..`0000:1964`). Dump it with each screen dump: `MEMDUMPBIN DS:44DA 6 bcNN.bin`. Real48 bytes are in little-endian memory order and decode with `tools/real48.py`. The RealDiv value: `oil_price_bc[1]` itself is `Sqr(Ln(S)/3.0)`, so it covers `Ln`, `RealDiv` and `RealSqr` end to end; a stored pure quotient is asked in Q2.

**3. `expect.tsv` columns** (tab separated, per `test-strategy.md` § 2.2 item 4): `dump`, `keys` (consumed), `field` (glossary term, else the spec name), `value` (as printed, or 12 hex digits for a memory row), `line` (screen line `NN.txt:row`, or `mem DS:44DA` for a memory row). Values are transcribed, never computed. Files: the aligned run, and `checklist-s01`, `-s02`, `-s03`, `-s10`.

**4. Confirming alignment.** (a) Two runs of the same `run.in` alone: `diff -r` of `dumps/` is empty. (b) Predicted changes: the name `a` is absent in dump 2 (5 keys) and present in dump 3 (6 keys); the year-change screens and main screen appear at dumps 5–7 (keys 8–10) and the bank at dump 8 (key 11); no screen change between dumps beyond that. If a change lands one dump late or early, the PR records the replacing rule and edits § 2.3 (rule confirmed, or replaced). The M1 checklist runs have one dump each, so they cannot test the rule; their `keys` value comes from it: dump time T follows `floor((T-5)/10)+1` keys (s01: 10, s03: 12 at T=120, s10: 11 at 110). Note s02 (T=140, 15 keys typed, the 15th at 145 s) is consumed 14 keys by that formula, not 15, so it may not show what its keys intended. To be seen when decoded.

**5. The 10 `final` replays** (KOM-89 F5; s01 has `final` already). One run at a time, alone, host load below 4.5, `~/work/agent-tmp/.stand-test.lock` free and no dosbox-x; each: copy the recorded last screen (`screens/NN.txt`) to the run directory as `final.txt`, add `final final.txt`, replay `cargo run -q -p stand -- run run.in OUTDIR`, expect exit 0. Order, shortest first: s04 (110), s10 (110), s03 (120), s02 (140), s05 (190, two dumps, final = dump 1), s11 (190), then s06–s09 by dump time. The aligned recording goes first and twice (about 2 × 2 min). Total about 30 min of stand time.

**Questions.**
- Q1. `MEMDUMPBIN` of the 6 bytes needs a new `run.in` directive and a few lines in `tools/stand/src/{script,lib}.rs` (today only `B800:0000` is dumped). `tools/stand` is not in the approved writes. May I touch it (small, with a stub test), or should the bytes be read in a separate run by hand?
- Q2. Which stored value is a pure `RealDiv` result for seed 78563412 (not through `Ln`)? Proposal: only `oil_price_bc[1]`, unless the coordinator names an address.
- Q3. `DS:` is the debugger's current DS, which is the game's data segment only while inside game code; at an idle poll it may differ. I propose reading the real DS once at the first Randomize stop and using `seg:off` for later dumps. Decided by whoever approves Q1.
- Q4. Dump timing assumes AUTOTYPE types key 1 at exactly `wait` and the rest every `pace`; that is what the run confirms in 4(b), and the rule may be replaced.

— implementer agent

### 2026-11-23 — coordinator (R21): answers to the design note
1. A `memdump SEG:OFF LEN FILE` directive in tools/stand/src/{script,lib}.rs, with a stub test (approved write). Under R28 the stub rejects a malformed directive and an out-of-range dump.
2. oil_price_bc[1] (6 bytes) is the memory anchor, covering Ln, RealDiv and Sqr. If it disagrees with RL1's vector, that is a Defect, not a silent fix.
3. Read the game's DS at the first Randomize stop and dump by seg:off.
4. The aligned run confirms or replaces the timing rule. If it is replaced, test-strategy § 2.3 is edited.
- s02: if its dump precedes its last key, the dump time moves later, with the reason recorded. Predictions are unchanged.
- Runs need load < 4.5 (retry up to 20 min). A divergent run is re-run alone. original/ shasum is taken before and after.

### 2026-11-23 — implementer agent (coordinator answers recorded, work done)

Coordinator answers 1-4 (R21): 1 `memdump` directive in `tools/stand` approved, with the R28 stub tests; 2 `oil_price_bc[1]` alone, decode with `tools/real48.py`, a difference from RL1 is a Defect; 3 DS read once at the first Randomize stop; 4 the aligned run confirms or replaces the timing rule. All applied; see `tracker/prs/PR-95.md`. The s02 trap did not occur (14 keys, dump follows 14). `oil_price_bc[1]` = 842e60a58b72 = 15.159093261434464 (S = 118232); RL1 has no vector for that input.

— implementer agent

### 2026-11-23 — coordinator (R21), fix round 1 after review round 1
- QUAL 1 (blocking): `memdump` sends LEN in hex, the base the DOSBox-X debugger reads. Add a stand run, or a stub test once QUAL 3 is fixed, with LEN ≥ 10 (for example 16) that returns exactly LEN bytes.
- QUAL 2 (blocking): `n_done` counts screen dumps only, so memdump files never shift the screen numbering or the `final` check. Add a test with `seed none`, `count 3` and a memdump that fails on the current code.
- QUAL 3 (blocking, R28): the stub's MEMDUMPBIN path parses LEN as hex, like the real debugger, and rejects a zero length, a malformed address and a malformed LEN, with a test each. The older stub gaps stay in KOM-122 F2.
- SPEC 1: rename the `expect.tsv` fields `box_title`, `closed_on_day_1` and `quit_prompt` to existing spec or glossary names. If no name fits, add a glossary row in this PR as an approved write.
- SPEC 3: correct the R17 section (`date`, `weekday`, `profit` and `bank` have glossary rows).
- Round 2 needs the full `cargo test --workspace` summary, with nothing cut, plus the full Checks block. Stand runs go under the lock, at load below 4.5.
- The single Randomize hit is a KOM-91 regression, tracked as KOM-123. It does not block PR-95.

### 2026-11-23 — tech lead agent

Merged as PR-95 at fd64885 after two review rounds. Both lenses ran in each round, as separate reviewer agents. Non-blocking items are in [KOM-125](KOM-125.md). The single-Randomize-hit regression found here is [KOM-123](KOM-123.md). KOM-89 F5 (`final` screens s02–s11) is done here.

— tech lead agent
