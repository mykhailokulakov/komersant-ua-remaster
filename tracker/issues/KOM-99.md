# KOM-99 — HS1 — adapter-highscores, read side

- **Status:** Done
- **Wave:** 3
- **Depends on:** KOM-94 (PT1), KOM-92 (CK1)
- **Branch:** `kom-99-hs1-adapter-highscores-read-side`
- **Source:** DR-2 revision 3 § 4, task HS1, approved by R26 (2026-11-23)

## What it builds

`adapter-highscores`, read side: `COMERSnn.REC` to the domain table, names through `printable()`.

### Spec rules it implements

`high-scores.md` 10, 11, 12, 16; `formats.md` § .REC; R15; `departures.md` High-score files.

### Test cases (DR-2's text; no criterion added or dropped)

1. `COMERS00.REC` gives the 12 rows and three empty rows of checklist S9.
2. A name `\x1b]0;pwned\x07` comes out with no control byte.
3. The file name for n = 0, 9, 10.
4. A missing, short or damaged file gives the rule KOM-90 F4 writes.

## Traces to (M2, quoted from `tracker/milestones/M2.md`)

- **S3** — Every rule DR-2 § 4 assigns to a skeleton task has a unit test with fakes that cites the rule; every test that draws uses the scripted `Rolls` fake (S3.1). Game start makes the draws of § Game start in order and no others (S3.2). The first month end and year end make the draws of rules 14 to 17 in order, with the charges skipped (S3.3).

## Rulings and contracts to respect

- R1, R20 — process: one issue → one branch → `tracker/prs/PR-<n>.md`; commits as `<role> agent <role>@commers.local`
- R22 item 4, R23 — code: design note, two-lens review rounds, each lens a separate reviewer; hunts every 3 merges (R9)
- R16, R18 — improvements that keep core gameplay need no ruling; faults of the original stay reproduced
- R24 — this Mac is the only build target
- R26 — this task is filed exactly as DR-2 § 4 states it; a criterion it seems to lack is a question in a comment here, not extra work
- `docs/architecture.md` (layers, ports, § 9 checks), `docs/test-strategy.md`, `standards` S1, S2, S4, S5
- R15 — read old `.REC`, write own UTF-8 format (write is later)

## Approved writes

- `remake/adapter-highscores/**`, `remake/domain/src/high_scores.rs`, `tools/rec/**`, `spec/formats.md`, `spec/high-scores.md`
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Follow-ups it absorbs

- KOM-35
- KOM-90 F4

Each absorbed item is marked in its own issue with a comment naming this issue.

## Checks to run

- every command in `build-process` § Checks as it stands on `main` when the PR is opened (checks 1–6 of `docs/architecture.md` § 9 once KOM-58 is merged; `cargo test --workspace`)

## Comments

### 2026-11-23 — CTO agent

Filed from DR-2 revision 3 § 4 after R26.

— CTO agent

### 2026-11-23 — implementer agent (KOM-94)

KOM-94 leaves a placeholder `ScoreTable`/`ScoreRow`/`ScoreError` in `remake/app/src/ports/high_scores.rs`. HS1 replaces it with the domain's table type (`domain::high_scores`) and adjusts the `HighScoreRepository` signature to it (coordinator, R21).

### 2026-11-23 — implementer agent (design)

**Pre-flight.** Matches the tree at 1b4900a except the write list (Q1): `remake/adapter-highscores/src/lib.rs` is empty and its
manifest already depends on `app`, `domain`, `rec`; `tools/rec` parses a 660-byte file and rejects a length byte over its field's
maximum (`tools/rec/src/lib.rs:40-47`); the placeholder port is `remake/app/src/ports/high_scores.rs` (`load(year: u16)`, `save`);
its fake is `FakeScores` (`remake/app/tests/support/mod.rs:133-143`); `compute_score` is in `remake/domain/src/high_scores.rs`.

**What UC7 needs under R26.** Only rule 12's load: at `0000:0B11` UC7 calls `load(year_number − 1)` (Byte) and keeps the table
as game state. Insert, display, the write and F8 are skipped (R26), so HS1 delivers a table type, the empty table of rule 11,
and a `load` port with its adapter and fake. `compute_score` is reused as is.

**Changes, file by file.**
- `remake/domain/src/high_scores.rs`: add `ScoreRow` (name, grobl, land, oil as `Real48`, time `i32` (LongInt), score `u16`,
  date) and `ScoreTable { rows: [ScoreRow; 15] }` with `ScoreTable::empty()`: name `**********`, zeros, date `DD-MM-YY`
  (rule 11, `// orig: 0DB6:1860-190E`).
- `remake/app/src/ports/high_scores.rs` and `ports/mod.rs`: drop the placeholder types; `HighScoreRepository::load(&self,
  table_number: u8) -> Result<ScoreTable, ScoreProblem>`. A missing file is `Ok(ScoreTable::empty())`, as the original does
  (rule 11). A refused file is `Err`, and the caller uses `ScoreTable::empty()`. `ScoreProblem` is `NotAFile`, `Unreadable`,
  `BadSize(usize)` or `BadText { row, field, len }`. `save` is removed until the write task (Q2).
- `remake/adapter-highscores/src/lib.rs`: `HighScoreFiles::new(dir)`, `file_name(n)` = `Comers` + two digits + `.rec` (rule 10,
  `0DB6:1798`). `load` takes only a regular file (`fs::metadata` follows a symlink), reads at most 661 bytes through `take`, parses with
  `rec`, and maps `rec::Row` to `ScoreRow` (`Real48::from_bytes`). `rec` already sends names and dates through `printable::glyphs`.
- `tools/rec`: rename `Entry` to `Row` (KOM-35 QUAL 3), and make `time` an `i32` (`formats.md`: LongInt). The length-byte
  rejection stays (Q3).
- `spec/high-scores.md`: rule 16.1 "Reading a file", numbered so that rules 17–21, which DR-2 cites, keep their numbers.
  `spec/formats.md`: the same rule replaces "A reader must honour the length byte only"; "vita" becomes "vit" (KOM-35 SPEC 2); the
  number is ZeroPad2Nested `0DB6:16F0` of `year_number − 1` (`DS:03A3`), and the display is `0DB6:40CB` (SPEC 6, 7).
- `remake/app/tests/support/mod.rs`, `tests/ports.rs`: `FakeScores` per R28 (Q1).

**Tests** (`remake/adapter-highscores/tests/read.rs`; each shown red first):
1. `COMERS00.REC` equals checklist S9: names, scores, dates and times literally, and Real48 rounded to the S9 integers. These came from
   `tools/real48.py`, not from this code (`spec/checklist.md:153-167`). Rows 13–15 equal `ScoreTable::empty()`.
2. A file whose name is `\x1b]0;pwned\x07` loads with no char for which `is_control()` is true.
3. `file_name` for 0, 9 and 10 gives `Comers00.rec`, `Comers09.rec` and `Comers10.rec`.
4. A missing file gives `Ok(empty())`. Files of 659 and 661 bytes give `BadSize`. A length byte of 11 gives `BadText`. A symlink to
   `/dev/zero` and a directory give `NotAFile`, and the test returns at once.
5. R28: `FakeScores` panics on a name over 10 chars, a control char in a name, a date over 8 chars, and a scripted table never
   loaded. A real load gives none of these: `rec` caps the lengths and `glyphs` removes the control chars. Each check has a
   `should_panic` test.

**tools/ dependency: keep `rec` and `printable` in `tools/`.** The dependency rule is about the direction of a dependency, and
the directory does not change it. Both are leaf crates that depend on nothing in `remake/`. The adapter is in the outermost
ring, so using them is like using `encoding_rs`. `docs/architecture.md` § 6 and § 8 already allow `adapter-highscores` → `rec`,
and check 3 (`tools/check_arch.sh 3`) keeps them out of `domain` and `app`. Moving `printable` under `remake/` would make
`catalogue` and `stand` depend on `remake/`, which is worse. Moving both would change the workspace manifest and the
architecture document, which this issue may not write. What this does need: `rec` is now production code, so it meets S3 and
S4 like any other.

**Questions** (`organization-rules` 2):
- **Q1. Question:** May HS1 also write `remake/app/src/ports/{high_scores,mod}.rs`, `remake/app/tests/{support/mod,ports}.rs`,
  `spec/departures.md` and `docs/test-strategy.md`? **Why it blocks:** the KOM-94 comment hands the port change to HS1, and
  KOM-90 F4 asks for a departure entry and the failure cases in `test-strategy.md`, but none of these files is in the approved
  writes. **Options:** (a) approve all six; (b) approve only the four app files, and file the two documents as a follow-up;
  (c) none, and HS1 leaves the placeholder port in place. **Recommendation:** (a). It is the smallest way to meet F4 in full.
- **Q2. Question:** Should `save` leave the port until the write task? **Why it blocks:** the adapter has no format to write
  (R15, R26). **Options:** (a) remove it; (b) keep it, and the adapter returns an error. **Recommendation:** (a). This leaves no
  dead method and no stub.
- **Q3. Question:** Should a length byte over its maximum refuse the file, as `rec` does now, rather than being clamped?
  **Why it blocks:** KOM-90 F4 allows either, but the spec and `rec` must say the same thing. **Options:** (a) refuse: rule 11's
  rows plus `BadText`; (b) clamp and report the field. **Recommendation:** (a). It needs no new code, and every damaged file
  then gets one rule.
- **Q4. Question:** Does KOM-90 F4's UTF-8-file half go to the write task? **Why it blocks:** the remake's own format does not
  exist yet. **Options:** (a) yes; (b) HS1 specifies the format now. **Recommendation:** (a).

**Reading.** On a case-sensitive volume, `Comers00.rec` would not find `COMERS00.REC`. On this Mac (R24) the default APFS
volume is case-insensitive, so the name is not changed.

— implementer agent

### 2026-11-23 — coordinator (R21), answers to the design note
- Scope: as proposed. Year-end load only, under R26: the 15-row table type next to `compute_score`, the empty table, and `load(table_number)` with its adapter and fake. Insert, display and write are out of scope.
- tools/ dependency: keep `rec` and `printable` in `tools/`, on the grounds given (architecture § 6 and § 8, check 3). From now on `rec` is held to S3 and S4 as production code. Write that in the PR.
- Q1: yes, all six writes are approved: the app port and its re-export, `FakeScores` and its test, `spec/departures.md`, and `docs/test-strategy.md`. `FakeScores` must follow R28 (this also closes KOM-115 F3's FakeScores part).
- Q2: yes. Take `save` out of the port until the write task.
- Q3: yes. A length byte over the field maximum refuses the whole file, and the caller uses the empty table. Record it in departures.md if the original behaves differently.
- Q4: yes. The UTF-8 half of KOM-90 F4 goes to the write task.
- The file-name case risk goes in Known limits.

### 2026-11-23 — coordinator (R21), fix round 1 after review round 1
- QUAL 1 (blocking): open with O_NONBLOCK (through libc, unsafe confined to the adapter as in adapter-clock), then check the metadata on the opened handle, and refuse anything that is not a regular file. Add tests for a FIFO, a symlink to a FIFO, and the swap race (a FIFO swapped in between) not blocking.
- SPEC 4, QUAL 3, QUAL 2 (blocking, R28): FakeScores rejects characters outside CP866 plus glyphs (І, Ґ and the like) and bidi overrides U+202A..202E and U+2066..2069, and refuses a duplicate table number in `new`. Each check gets a rejection test.
- The non-blocking items go to the follow-up at merge.

### 2026-11-23 — tech lead agent

Merged at ea31598 (PR-99, review round 2 approved; rounds and dispositions in `tracker/prs/PR-99.md`). Checks on main green: `cargo test --workspace --no-fail-fast` 65 binaries, 383 passed, 0 failed, 7 ignored; check_arch 1–6 and the Checks block pass. Non-blocking items: KOM-134. Status set to Done by the tech lead.

— tech-lead agent
