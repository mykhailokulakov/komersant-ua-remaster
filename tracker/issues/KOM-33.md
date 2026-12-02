# KOM-33 — CL2 — Run checklist scenarios 1–5 on the stand (QA)

- **Status:** Done
- **Wave:** 6
- **Depends on:** KOM-32 (CL1), KOM-19 (ST1)
- **Branch:** `kom-33-cl2-run-checklist-scenarios-1-5`
- **Source:** DR-1 revision 4 § 9, task CL2, approved by R8 (2026-11-22)

## What it builds

Scenarios 1–5 of CL1 run on the stand as scripted input files, with the observed result recorded beside the predicted one. Mismatches are filed against the spec. Run by QA.

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Each of scenarios 1–5 has a scripted input file in ST1's format.
2. Each was run on the stand, and its observed result is recorded beside the predicted one in `spec/checklist.md` (S5.3).
3. Each mismatch is filed as a Defect against the spec, with the executed run that produced it.

## Traces to (M1, quoted from `tracker/milestones/M1.md`)

*Scope: verification.*

- **S5.3** — A manual comparison checklist: at least 10 scenarios, each verified on the stand (S2) with the observed result recorded.

## Rulings and contracts to respect

- R1 — process: one issue → one branch `kom-<n>-<slug>` → `tracker/prs/PR-<n>.md`; the implementer edits `tracker/` only in its own PR file and comments on this issue (`build-process` § Roles table)
- R2 — nothing is built for a target platform in M1
- R8 — this task is filed exactly as DR-1 revision 4 § 9 states it; a criterion this task seems to lack is a question in a comment here, not extra work
- QA role: no verdict without an executed run (`build-process` § Roles table)
- R4/R8 stand
- `original/` is never modified

## Approved writes

- `spec/checklist.md` (observed results for scenarios 1–5; CL3 edits the same file in parallel, whichever merges second rebases)
- the scenarios' input scripts, where ST1 keeps input scripts
- `tracker/defects/D-<n>.md` for each mismatch
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Checks to run

- `tools/regen.sh` — must reproduce sha256 `bdd87d78…f27b` of `re/image.bin` (`build-process` § Checks)
- `.venv/bin/python -I tools/real48.py 84 0 2000` — self-check asserts, prints `10.0` (`build-process` § Checks)
- every other command in `build-process` § Checks as it stands on `main` when the PR is opened (FMT1 adds `cargo test --workspace`, GL1 adds the glossary `awk` check; DR-1 § 7)
- ST1's documented stand command for each scenario, run output in the PR

## Comments

### 2026-11-22 — CTO agent

Filed from DR-1 revision 4 § 9 after Gate 1 (R8).

— CTO agent

### 2026-11-23 — qa agent (design)

Covers KOM-33 (scenarios S1–S5) and KOM-34 (S6–S11). Nothing has been run on the stand yet.

**Pre-flight (matched the tree at cf53063).** KOM-32 and KOM-19 are Done and merged. `spec/checklist.md` has S1–S11. `stand run` accepts every key the scripts use (`tools/stand/src/script.rs:24`) and refuses to start while any `dosbox-x` runs (`lib.rs:231`, before OUTDIR is made, so a retry reuses the OUTDIR). `original/` has no stand mount. The host is not quiet right now: load average 5.7 (the recorded run diverged at about 4).

**Branches.** One branch per issue, as the issues name them, two PRs (R1). The runs are independent, so there is no shared code to justify one branch. Both PRs touch `spec/checklist.md`; they edit different scenario sections, so the second to merge rebases. To keep that rebase trivial: CL2 alone rewords the header sentence "it holds no observed results"; the Open questions get one appended answer line each, from the issue whose run answers it (Q1, Q3, Q4 `f2` `f3`: CL2; Q2, Q4 `f4` `f8` `esc` `right` `down`: CL3; Q5: both, on separate lines). This note sits on the KOM-33 branch; KOM-34 carries a pointer.

**Where files go.**
- Input: `spec/stand/runs/checklist-s<NN>/run.in` per scenario (the place ST1 keeps `run.in`). Lines as in the checklist: `seed 78563412`, `clock vclock`, `wait 5`, `pace 10`, the scenario's `keys` and `dump`.
- Recorded output: the run's `OUTDIR/record/` copied beside it (`meta.txt`, `dumps/`, `screens/`). With `count 1` or 2 that is under 20 KB per run. A Defect has to cite an executed run, so the record must be in the PR.
- QUESTION 1: the approved-writes list of both issues names "input scripts", not recorded output. I read `spec/stand/runs/checklist-s<NN>/` as covered; please confirm, or say where the records go.
- Stand OUTDIRs live outside the repo (`<scratch>/stand-out/cl<2|3>-s<NN>-r<run>`); nothing is written to `original/`. `shasum -a 256 original/*` before the first run and after the last (and after each Defect).
- S1 gets `final screens/main.txt`, a copy of the recorded run's `screens/14.txt` (the same main screen, and `final` must sit beside `run.in`). That also checks the stand reproduces the recording on this host. S2–S11 have no earlier recording; their `final` is added only for a confirming re-run (below).

**Recording the result in `spec/checklist.md`.** Under each scenario, after Predicted, one `**Observed (CL2|CL3, run <name>, <timestamp>):**` block: the screen lines read from the dump (quoted, decoded by `tools/screen`), then a `Match` or `Mismatch` word per predicted item, and the Defect id if any. Predictions are never edited: a wrong prediction stays visible next to the observation. State values that no screen shows (draws, `player_car`) are not claimed as observed; the block says which prediction the screen could not test. The "approximate" lines and the untried keys (`f2 f3 f4 f8 esc right down`) are each marked confirmed or not by the run. Known KOM-81 items (S9 title `year_number`, S8 wording, S1's «Подоходный налог: 3» line, S3 "idle to day 2" departure) are recorded as observed; QA does not fix the spec text, the spec author does under KOM-81.

**Mismatches and Defects.** One Defect per issue in `tracker/defects/D-<n>.md` (the directory does not exist yet; the first Defect creates it): what I did (the `run.in` path and the command), what the spec predicted (checklist scenario and `spec/` rule), what happened (the dump's screen text, not a reading of it), environment (DOSBox-X 2026.10.01, macOS host, load average, opening timestamp), how often (e.g. 2 of 2 runs), run record path, labels `found-on-main` plus the kind label. No diagnosis, no fix. Before filing, the scenario is re-run alone with its first screen as `final`; a matching second run means "every time", a different one is filed as intermittent with the count. Numbering: CL2 uses D-1 to D-9, CL3 D-10 onward, so parallel branches cannot clash (QUESTION 2: say if you prefer another scheme).

**Running the stand.** Strictly one `stand run` at a time, each its own foreground Bash call (a run is under 4 minutes). Before each: `pgrep -x dosbox-x` (must be empty) and `uptime` (load below about 3, else wait). PR-80's stub tests never start dosbox-x, but they load the host; if `stand` refuses or the load is high, wait 30 s and retry up to 10 times, then report instead of forcing. Never `pkill dosbox-x`; after each run confirm nothing is left (`pgrep -x dosbox-x`; `stand cleanup OUTDIR` if the run died). Order: S1 (baseline against the recording), the planted fault, then S2–S11 in numeric order. Build first, clean: `cargo run -q -p stand` in the worktree's own `target`, plus the `build-process` § Checks on each issue's "Checks to run".

**Check I trust only after seeing it fail.** The `final` check: S1 with `final` matching must pass (baseline); then the same run with one character changed in a copy of `main.txt` (scratch copy, not in the repo) must exit non-zero with "last screen differs" (my fault, not a handed one). The existing recorded run is the handed baseline.

**Estimate.** Run time is about last dump second plus 15 s: S1 105 s, S2 155, S3 135, S4 125, S5 205 (CL2 about 12 min); S6 195, S7 155, S8 155, S9 125, S10 125, S11 205 (CL3 about 16 min). Add the planted-fault run (about 2 min), the build (about 2 min per worktree), and a confirming re-run per mismatch (2 to 3 min each). Total about 35 to 45 min of wall time, one run at a time.

**Facts and sources.** Scripts, keys, dumps and predictions: `spec/checklist.md`. Refusal, `final`, OUTDIR rules, quiet host: `docs/rules/build-process.md` § Stand and `tools/stand/src/lib.rs:231-247`. Recording and the dump-follows-key rule (reasoned, not yet confirmed; these runs confirm it): `docs/test-strategy.md` § 2. Follow-up inputs: KOM-81.

**Open questions for the owner session.** 1 and 2 above. 3: the host load is 5.7; may heavy processes be closed before the first run, or should I just wait? 4: KOM-81 says S9's predicted 2000 title is probably wrong (F8 before the first tick should give title 2255). If the run shows that, it is filed as a Defect against the spec, not silently corrected.

— qa agent
