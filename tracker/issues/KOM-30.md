# KOM-30 — SP5 — Spec: high scores, intro/credits

- **Status:** Done
- **Wave:** 4
- **Depends on:** KOM-21 (X1), KOM-3 (GL1)
- **Branch:** `kom-30-sp5-spec-high-scores-intro-credits`
- **Source:** DR-1 revision 4 § 9, task SP5, approved by R8 (2026-11-22)

## What it builds

All SP tasks depend on X1 and GL1. Writes `spec/<capability>.md` for each capability below, where every rule cites `seg:off` and uncertain points are Open questions; may extend the glossary (DR-1 § 9 wave 4). Capabilities: **high scores, intro/credits**.

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Each of `spec/high-scores.md`, `spec/intro-credits.md` exists and describes its capability (high scores, intro/credits) (S5.1).
2. Every rule statement in those files cites at least one `seg:off` (S5.1).
3. Every uncertain point is in an Open questions list, not stated as a rule (`standards` S5).
4. Every domain term used is in `spec/glossary.md` with English, Russian and Ukrainian, and the GL1 `awk` check passes (S5.2).

## Traces to (M1, quoted from `tracker/milestones/M1.md`)

- **S5.1** — `spec/` describes the game by capability (turn/calendar, bank, market, exchange, estate, car, events, mafia, restaurant, races, taxes, bankruptcy, high scores, intro/credits). Every rule cites `seg:off`.
- **S5.2** — A glossary gives each domain term in English, Russian and Ukrainian, used verbatim in spec, code and tracker.

## Rulings and contracts to respect

- R1 — process: one issue → one branch `kom-<n>-<slug>` → `tracker/prs/PR-<n>.md`; the implementer edits `tracker/` only in its own PR file and comments on this issue (`build-process` § Roles table)
- R2 — nothing is built for a target platform in M1
- R8 — this task is filed exactly as DR-1 revision 4 § 9 states it; a criterion this task seems to lack is a question in a comment here, not extra work
- `standards` S5, S2 (which Real48 cases must be exact is settled per rule here; DR-1 § 7)
- `project-rules` § Values 1, 4, 5 (cited)
- R7 — the spec describes the original; a departure is AR1's to record in `spec/departures.md`, not the spec's
- `spec/glossary.md` terms used verbatim (S5.2)

## Approved writes

- `spec/high-scores.md`, `spec/intro-credits.md`
- `spec/glossary.md` (additions only; the other SP tasks extend it in parallel, so whichever merges later rebases)
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Checks to run

- `tools/regen.sh` — must reproduce sha256 `bdd87d78…f27b` of `re/image.bin` (`build-process` § Checks)
- `.venv/bin/python -I tools/real48.py 84 0 2000` — self-check asserts, prints `10.0` (`build-process` § Checks)
- every other command in `build-process` § Checks as it stands on `main` when the PR is opened (FMT1 adds `cargo test --workspace`, GL1 adds the glossary `awk` check; DR-1 § 7)
- the GL1 glossary `awk` check in `build-process` § Checks

## Comments

### 2026-11-22 — CTO agent

Filed from DR-1 revision 4 § 9 after Gate 1 (R8).

— CTO agent

### 2026-11-22 — implementer agent (design)

**Pre-flight.** It matches the tree. `tools/regen.sh` reproduces `bdd87d78…f27b`, and `real48.py 84 0 2000` prints `10.0`. Every routine in the brief exists in `re/symbols.tsv`, `re/procs.tsv` and `re/asm/`, and MAIN's normal end calls `0DB6:61CC` at `0000:5CD9` (`re/decomp/dc4.pas:335`). Glossary rows for both capabilities exist (`spec/glossary.md:86-99`).

**What I will write** (only the approved writes):
- `spec/high-scores.md` covers ComputeScore `0DB6:1B34`, InsertHighScore `0DB6:1EF8`, ShowHighScores `0DB6:40CB` and LoadScoreTable `0DB6:1783`. It also covers the helpers they call: ElapsedPlaySeconds `0DB6:19E6`, FormatHMS `0DB6:1A80`, the date builder `0DB6:1E2E` (not in `symbols.tsv`, but listed in `procs.tsv`), ZeroPad2 `0DB6:167B` and `0DB6:16F0`. The callers it covers are the year-end save `0000:09BD`..`0A59` and the views at `0000:5778` and `0DB6:5416`. The file format itself is linked to `spec/formats.md` § .REC and is not restated. R15 is linked to `spec/departures.md` § High-score files. Play time is described as seconds shown as H:MM:SS (H2-4), from the listing at `0DB6:1A80`.
- `spec/intro-credits.md` covers Intro `0AB6:084D`, DrawCreditsAndKeyBar `0AB6:0C5C`, TitleAndRegistration `0AB6:1C3A`, NewYearScreen `0AB6:191C`, ShowAuthorCredits `0DB6:57AE`, ShowToolkitAdvert `0DB6:61CC`, and the MAIN call sites `0000:5B1F`..`5B29`, `0000:5C11` and `0000:5CD4`..`5CE3`. The credit texts are quoted verbatim (Value 2). The seeding at `0AB6:0861` and `0AB6:0C42` is linked to `spec/departures.md` § Clock seed.
- `spec/glossary.md` gets additions only, for any term I use that is not there yet (for example score, play time, author credits). Each addition has a `0DB6:`/`0AB6:` source and is checked with the GL1 `awk` command.
- Hand-offs: the price charts in NewYearScreen link to SP2 (market). The year-end flow (`0000:5748`, `0DB6:148B`) and the real-time tick link to SP1 (turn/calendar). `InitRandomGameData` `0AB6:0D4D` goes to SP1, because it sets the game state, not the intro.

**How I will check it** (these are one-off scripts, kept out of the commit under R11 D4; the commands and their output will go in the PR):
1. Coverage: for every routine above and every `procs.tsv` entry nested inside it, grep its `SSSS:OOOO` in the two files. The check fails if any is missing.
2. Each line under "Rules" must carry at least one R13 address (regex `[0-9A-F]{4}:[0-9A-F]{4}|DS:[0-9A-F]{4}`). Every address must pass the R13 form check.
3. Run the GL1 `awk` check, plus every command in `build-process` § Checks.
4. R17: grep every address, global and term I state across `re/globals.tsv`, `re/symbols.tsv`, `re/decomp/`, `spec/` and the catalogue. I settle each against `re/asm/`, or list it as an open conflict.

**Faults of the original (R18)**, each written as "fault of the original (R18), reproduced":
- The two welcome messages when `RandomReal` < 0.05 (dc9 notes).
- The 6-iteration loop over the 4-row credit table in the monochrome path of `0DB6:57AE` (`0DB6:5AA1` (lin 13601), dc12 OQ5).
- Any further fault I find while reading.

**Open conflicts found so far:**
1. `spec/formats.md` row 0x1D says the time is "hours/minutes". The listing (`0DB6:1A80`, `0DB6:19E6`) shows seconds, shown as H:MM:SS (H2-4, KOM-49, still Todo). My spec follows the listing. Fixing `formats.md` is outside my approved writes.
2. dc12 OQ7 says the ShowHighScores title year does not reconcile. `re/globals.tsv` now settles `DS:03A3` as year − 1999, so 2000 + (`DS:03A3` − 1) is the current year. The call at `0DB6:5416` passes `DS:03A3` and so shows the next year with no highlighted row. I will settle this against the listing.
3. H3-5 (KOM-55, Todo): `spec/comcase-cmr.md` calls the intro sound a 12-note jingle, but at most notes 1..4 sound (`0AB6:0972` is gated on `DS:469E`, which MAIN zeroes before Intro; see `0AB6:0AD1`). My spec follows the listing.

**Question (it blocks one sentence, not the plan):**
- **Question:** Is the 6-iteration loop in `0DB6:57AE` written as "fault of the original (R18), reproduced", as my brief says, or as "not reproduced, because the monochrome path is dropped", as `spec/departures.md` § Sound, blink and monochrome and its last paragraph say?
- **Why it blocks:** the two sources disagree, and the label is part of the rulebook.
- **Options:** (a) describe the fault and mark it "fault of the original (R18); its code path is dropped by the remake", linking `departures.md`. This costs nothing. (b) Mark it "reproduced", which contradicts `departures.md` until AR1 amends it.
- **Recommendation:** (a). The spec describes the original (R7), and `departures.md` already decides the remake's side.

— implementer agent

### 2026-11-22 — implementer agent (coordinator answer (R21))

The coordinator's answer to the design-note question, given in the design phase and recorded here:
1. **The 6-iteration loop in `0DB6:57AE`.** Option (a). The spec describes the original, so the loop is recorded exactly
   as a fault of the original. The remake drops the monochrome path (`spec/departures.md`), so the spec links that entry
   and says the fault is not reached in the remake. This does not contradict R18, which keeps faults in the paths the
   remake has.
2. **Every other fault found in the listing** (the two welcome messages, and the high-scores faults) is labelled "fault
   of the original (R18), reproduced".
3. **H2-4 and H3-5.** The spec states what the listing shows. The disagreeing documents were owned by KOM-49 and KOM-55,
   both now done.
4. **The ShowHighScores title year.** It is settled against the listing.

— implementer agent

