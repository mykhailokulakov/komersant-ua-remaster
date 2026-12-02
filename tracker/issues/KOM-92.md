# KOM-92 — CK1 — Shared printable() filter, fault and R13 checks, catalogue temp file

- **Status:** Done
- **Wave:** 1
- **Depends on:** —
- **Branch:** `kom-92-ck1-shared-printable-filter-fault-and-r13-checks`
- **Source:** DR-2 revision 3 § 4, task CK1, approved by R26 (2026-11-23)

## What it builds

One shared `printable()` terminal filter; fault and R13 checks that see every case; the catalogue temp-file fix.

### Spec rules it implements

`bank.md` rule 24 → F-5; `departures.md`; `standards` S5 (R13); `docs/architecture.md` § 6 (filter).

### Test cases (DR-2's text; no criterion added or dropped)

1. `printable()` shows C0, 0x7F, C1 and bidi overrides as `\xNN`, tested with `\x1b]0;pwned\x07` and `\x1b]0;pwned\x07\x1b[2J`.
2. Plants FA, FB, FC turn `check_faults` red.
3. The four KOM-89 F3 plants turn `check_r13` red.
4. A symlink at the catalogue temp name is not followed.

## Traces to (M2, quoted from `tracker/milestones/M2.md`)

*Scope: enables S4 (terminal output) and HS1; hunt follow-ups.*

- **S4** — `cargo run -p komersant` in a macOS terminal of at least 80 × 25 goes from the intro to the main screen, opens the bank with F1, toggles the speed with Home and quits with Esc and `1`, every text from the Ukrainian catalogue (S4.1); F1 to F10, Home and Del are tried on this Mac and recorded (S4.2).

## Rulings and contracts to respect

- R1, R20 — process: one issue → one branch → `tracker/prs/PR-<n>.md`; commits as `<role> agent <role>@commers.local`
- R22 item 4, R23 — code: design note, two-lens review rounds, each lens a separate reviewer; hunts every 3 merges (R9)
- R16, R18 — improvements that keep core gameplay need no ruling; faults of the original stay reproduced
- R24 — this Mac is the only build target
- R26 — this task is filed exactly as DR-2 § 4 states it; a criterion it seems to lack is a question in a comment here, not extra work
- `docs/architecture.md` (layers, ports, § 9 checks), `docs/test-strategy.md`, `standards` S1, S2, S4, S5

## Approved writes

- `tools/printable/**` (new crate), `tools/rec/**`, `tools/catalogue/src/**`, `tools/stand/src/main.rs` (print points), `tools/check_faults.py`, `tools/check_r13.py`, `Cargo.toml` (members), `spec/bank.md`, `spec/departures.md`, `docs/architecture.md` § 6, `.gitignore`
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Follow-ups it absorbs

- KOM-89 F2, F3
- KOM-90 F3 (with KOM-63 F4)
- KOM-63 F7
- KOM-86 (tool items)

Each absorbed item is marked in its own issue with a comment naming this issue.

## Checks to run

- every command in `build-process` § Checks as it stands on `main` when the PR is opened (checks 1–6 of `docs/architecture.md` § 9 once KOM-58 is merged; `cargo test --workspace`)

## Comments

### 2026-11-23 — CTO agent

Filed from DR-2 revision 3 § 4 after R26.

— CTO agent

### 2026-11-23 — implementer agent (design)

Pre-flight: matched. Tree at e68fd36; `check_faults` and `check_r13` are green on main, none of the plants exist; `catalogue::write` (lib.rs:701-709) still uses the fixed `.{name}.tmp` with `fs::write`; `rec` returns raw decoded names (lib.rs:42-45); `stand` prints `Mcp::exec` errors raw (main.rs:15).

**Where `printable()` lives.** A new crate `tools/printable` (workspace member, no dependencies, std only). `rec`, `catalogue` and `stand` depend on it by path; KOM-91 and later `adapter-terminal` use the same two functions:
- `printable(&str) -> String`: for any external text. Every C0 (0x00-0x1F), 0x7F and C1 (U+0080-009F) char becomes `\xNN` (lowercase hex); bidi overrides U+202A-202E and U+2066-2069 become `\u{202e}`; all else unchanged. A literal backslash stays as is (the output is for the eye, not for parsing).
- `glyphs(&str) -> String`: for game text the tool decodes from CP866 (names in `.REC`, catalogue glyph rows). C0 and 0x7F become the CP866/CP437 glyphs (U+263A ... U+25BC for 0x01-0x1F, U+2302 for 0x7F; 0x00 shown as U+2400 so it is not blank); C1 and bidi go through `printable`'s escape. `rec` runs names and dates through `glyphs` at decode, so `Entry.name` has no control byte (KOM-63 F4 "inside rec"); the 660-byte length check already exists (`BadSize`, FILE_SIZE) and stays.
Print points: `stand` main.rs `eprintln!` (via a small `stand::report(&str)` so it is testable; KOM-91 rebases on it); catalogue main.rs `warning:`/problem lines/`fail`; catalogue rows reach the terminal only through those lines.

**Tests, each red before, green after (red run recorded in the PR file):**
1. `tools/printable/tests`: `\x1b]0;pwned\x07` and `\x1b]0;pwned\x07\x1b[2J` give no byte below 0x20 or 0x7F, no C1, and equal `\x1b]0;pwned\x07` as text; bidi and C1 cases; `glyphs` of 0x01, 0x1B, 0x7F.
2. Through each tool: rec (a `.REC` with that name: `parse` gives a name with no control char), catalogue (a problem line for a row holding the bytes, via a lib fn the main uses), stand (`stand::report` of an error holding them). Red: before, each returns the raw bytes.
3. `check_faults --selfcheck`: FA (indented `  - **F-5:**` under bank F-4), FB (`25. Planted rule. Fault of the original (R18)` in Rules), FC (`## Bugs of the original` + `- **F9.**`) each red on a scratch copy; plus two asserts for the new item rule. Red on current main (all three print ok).
4. `check_r13 --selfcheck` plants on a scratch spec: `0DB6:1E5 and seed DS:1D0`, `0DB6:1E5A–1e5c`, `DB6:1E5A`, `DS:1D08h and 0db6:1E5Ah`. Red on main.
5. Catalogue: a symlink at `.part1.tsv.tmp` to a decoy outside the dir; `write` returns an error, the decoy stays empty, `part1.tsv` is not a link. Fix: `OpenOptions::create_new(true)` (O_EXCL does not follow links); `.gitignore` gets `.part*.tmp`.

**Bank rule 24 to F-5.** Cut "Fault of the original (R18), reproduced: the teen endings." from rule 24 (keep the teen sentence as a plain statement); add `- F-5: fault of the original (R18), reproduced. FormatMoney (0DB6:0B1E) does not treat the teens: 11 gives «Гробль», 12 gives «Гробля».` under Faults; departures.md names `bank.md` F-5 in the Added-from-Faults list. KOM-81 is already on main (checked git log), so no rebase.

**Commit order (Checks green at each):**
1. `printable` crate + its tests + workspace member.
2. `rec` uses `glyphs` + rec test; catalogue print points + test; stand `report` + test; architecture § 6 text (the filter, both functions, the print points).
3. Catalogue temp file `create_new` + symlink test + `.gitignore`.
4. bank F-5 + departures + `check_faults` stricter rule + FA/FB/FC selfcheck (one commit, so the real tree stays green).
5. `check_r13` exact 4:4 / en dash / trailing `h` + plants, plus fixes to any tree line the stricter check newly flags.
6. PR file with the red-run evidence.

**Questions / risks:**
- Q1: `docs/rules/build-process.md` lines 56-57 describe the two checks ("plants three faults"; the r13 forms) and is not in my approved writes. May I update those two lines, or is it a follow-up?
- Q2: the stricter `check_r13` may flag existing lines in spec/docs/re outside my approved writes; if it does I will list them and ask rather than edit.
- Q3: 0x00 shown as U+2400 (not blank, unlike CP437). Say if you prefer a space.
- `rec` already clamps nothing: it rejects a length byte over max (`BadStringLength`). KOM-90 F4 reconciles that in HS1; I leave it.
- KOM-86 tool items are the `check_r13`/`check_faults` items already in the list above (linear `0x...` form and the 8 lowercase `segments.tsv` cells were checked: not in KOM-92's four plants; I will not widen scope unless told).

— implementer agent

### 2026-11-23 — coordinator (R21): answers (recorded after merge, KOM-112)
- Design: build-process.md lines 56–57 may be updated. Lines the stricter check_r13 flags are fixed in the same PR, address form only. U+2400 for 0x00. KOM-86 scope as read.
- Fix round 1: remake/komersant/tests/layering.rs may copy tools/printable (approved write). Print points must be guarded by tests. `\n` is kept as a line break in multi-line errors.
