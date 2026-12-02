# KOM-6 — ST0 — Spike: DOSBox-X stand feasibility (five checks)

- **Status:** Done
- **Wave:** 1
- **Depends on:** —
- **Branch:** `kom-6-st0-spike-dosbox-x-stand-feasibility`
- **Source:** DR-1 revision 4 § 9, task ST0, approved by R8 (2026-11-22)

## What it builds

**Spike, first:** installs DOSBox-X with Homebrew (R4). Answers yes or no, with a transcript, to the five checks in DR-1 § 5. Sets the seed at the `Randomize` break (`SYSTEM:0ED6`), found by address, not at the first AH=2Ch break. Tries the debugger's MCP `EXEC` route before a terminal multiplexer. If repeated runs differ, builds the virtual-clock fallback (DR-1 § 5) and runs the fifth check again. Stops and asks the owner as DR-1 § 5 says. Adds the stand row to `component-versions`.

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Check 1: an `AUTOTYPE` script drives the game's menus, including Enter and the function keys — yes/no with transcript.
2. Check 2: a `MEMDUMPBIN` dump decodes to the text shown — yes/no with transcript.
3. Check 3: the seed is read and set at the `Randomize` break (`SYSTEM:0ED6`, linear `154F6`), found by address — yes/no with transcript.
4. Check 4: the debugger can be driven without a person (MCP `EXEC` first, terminal multiplexer second) — yes/no with transcript.
5. Check 5: with the emulator's CPU cycles fixed, one script run twice gives identical screens, and the script run at two `AUTOTYPE` paces shows whether pace changes the outcome — yes/no with transcript; if runs differ, the virtual-clock fallback is built and check 5 is run again.
6. Stop and ask the owner (question form, `organization-rules` 2) if scripted input fails, or if neither the debugger nor the fallback gives identical repeated runs. Key delivery tied to the virtual clock is not built without a ruling.
7. `docs/component-versions.md` has the stand row with the installed DOSBox-X version.

## Traces to (M1, quoted from `tracker/milestones/M1.md`)

*Scope: feasibility.*

- **S2.2** — A run can be recorded: inputs typed, and screens captured as text or image.

## Rulings and contracts to respect

- R1 — process: one issue → one branch `kom-<n>-<slug>` → `tracker/prs/PR-<n>.md`; the implementer edits `tracker/` only in its own PR file and comments on this issue (`build-process` § Roles table)
- R2 — nothing is built for a target platform in M1
- R8 — this task is filed exactly as DR-1 revision 4 § 9 states it; a criterion this task seems to lack is a question in a comment here, not extra work
- R4 and R8 (DOSBox-X via Homebrew)
- DR-1 Decision C § 5, including the fallback's limits
- R5.2 / Decision D2: the fallback is written as bytes by a tool crate and checked by disassembling it with `tools/disasm.py`; no assembler is installed
- `original/` is never modified (`project-rules`)

## Approved writes

- `docs/component-versions.md` (stand row; FMT1 adds a row too, whichever merges second rebases)
- only if the fallback is needed: a tool crate under `tools/` and its member line in the root `Cargo.toml`
- the transcripts go in its PR file
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Checks to run

- `tools/regen.sh` — must reproduce sha256 `bdd87d78…f27b` of `re/image.bin` (`build-process` § Checks)
- `.venv/bin/python -I tools/real48.py 84 0 2000` — self-check asserts, prints `10.0` (`build-process` § Checks)
- every other command in `build-process` § Checks as it stands on `main` when the PR is opened (FMT1 adds `cargo test --workspace`, GL1 adds the glossary `awk` check; DR-1 § 7)
- `cargo test --workspace` if the fallback crate is built
- `.venv/bin/python -I tools/disasm.py` over the fallback's bytes, output in the PR

## Note

The fallback crate needs the Cargo workspace that FMT1 (KOM-4) creates in the same wave. DR-1 lists no dependency of ST0 on FMT1; if the fallback is needed before KOM-4 merges, this task rebases on it as DR-1 § 9 does for other wave-1 shared files.

## Comments

### 2026-11-22 — CTO agent

Filed from DR-1 revision 4 § 9 after Gate 1 (R8).

— CTO agent

### 2026-11-22 — implementer agent

Checks 1 to 4 answered (see `tracker/prs/PR-6.md`); check 5 not reached, fallback not built.

- **Question:** Under the debugger, host-side `AUTOTYPE` keys are lost while the emulator is stopped at the seed breaks, so I cannot yet show two identical runs on a seed-dependent screen. How do I proceed?
- **Why it blocks:** the issue ties the fallback and the stop-and-ask to check 5 failing, and it has neither passed nor failed.
- **Options:** (a) Rerun check 5 with the seed set once and a much slower pace (about 15 s per key, runs of about 4 minutes), no new code. (b) Build the virtual-clock fallback now, which needs the FMT1 workspace, and rerun. (c) Accept the title-to-welcome screens as the check-5 observable and record that deeper play needs key delivery tied to the virtual clock, which needs a ruling.
- **Recommendation:** (a), because it costs no code and the issue's own order is debugger first.

— implementer agent

### 2026-11-22 — owner: option (a)

Set the seed once at the Randomize break, release the debugger, then type the AUTOTYPE script at about 15 s per key, with no new code. Run the same script twice and compare the screen dumps from the title to past the welcome, going as deep into play as possible. Then run it at a second pace to show whether pace changes the outcome. If runs still differ, stop and ask again; no fallback without a new answer. (Relayed by the coordinator.)

— implementer agent

### 2026-11-22 — owner: fix in the trial (diagnose key loss after the debugger break; show a seeded run past the players prompt)

Relayed by the coordinator after PR-6 round 1: KOM-6 stays open until a seeded run gets past the players prompt and two same-seed runs are compared on a seed-dependent screen.

— implementer agent

### 2026-11-22 — implementer agent

Key loss diagnosed and fixed; the comparison now fails, so test case 6 applies. Details are in `tracker/prs/PR-6.md` check 5. AUTOTYPE keys that fall due while the emulator is stopped at the debugger are lost; with the seed set in one pause of about 4.5 s and pace 10 s the script reaches the exchange charts. Two runs with seed `78563412` and pace 10 s give different charts (14 of 25 rows differ); a third at pace 14 s differs from both.

- **Question:** With the seed fixed and the CPU cycles fixed, the repeated runs still differ on the exchange chart; may I build the virtual-clock fallback of DR-1 § 5 (INT 21h AH=2Ah/2Ch answered from a virtual clock, written as bytes by a tool crate) and rerun check 5?
- **Why it blocks:** test case 5 asks for identical screens, and the issue forbids the fallback without a ruling once the debugger alone fails.
- **Options:** (a) Build the fallback as DR-1 § 5 describes it (needs the Cargo workspace from KOM-4, now on main; cost: one small tool crate and a rerun). (b) Close the spike as "runs differ", and leave the clock to the recording workflow in ST1 (KOM-19). (c) Rerun with `TIME`/`DATE` set before the game as well, to see how much of the difference is the wall clock (no code, but it cannot remove per-call clock reads).
- **Recommendation:** (a), because the game reads the clock in its key-wait loop (F13), which a fixed seed and fixed cycles cannot control.

— implementer agent

### 2026-11-22 — owner: build the virtual-clock fallback

Relayed by the coordinator. Build the DR-1 § 5 fallback: a DOS resident program hooking INT 21h AH=2Ah and AH=2Ch (and INT 1Ah or the tick count if the game reads them), answering from a deterministic virtual clock, written as bytes by a new Rust tool crate under `tools/` (workspace member), checked with `tools/disasm.py`, with tests. Then rerun the comparison: two same-seed runs identical on the exchange chart, a different seed different. If runs still differ, stop and ask again.

— implementer agent

### 2026-11-22 — implementer agent: fix round 2 (correction of the pace statements)

The earlier statement "a third at pace 14 s differs from both" (comment of the key-loss diagnosis) was about runs before the fallback and is unsupported as a pace result: DOSBox-X caps AUTOTYPE `-p` at 10, so a "14 s" run ran at 10. The fallback result "run H at 14 s is identical to E" proves nothing for the same reason. Corrected in `tracker/prs/PR-6.md` (section "Fix round 2"): with the fallback, seed `78563412` at paces 10, 7 and 4 s all end on the same Bank screen (balance 43375, fee 8.0%), the dump lists differ only in how long each screen stays; pace above 10 s was not run. The key-loss cause is a correlation, not a shown mechanism.

— implementer agent
