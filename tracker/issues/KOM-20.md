# KOM-20 — TR1 — String extractor crate and catalogue skeleton

- **Status:** Done
- **Wave:** 2
- **Depends on:** KOM-1 (RE1), KOM-5 (FMT2), KOM-4 (FMT1)
- **Branch:** `kom-20-tr1-string-extractor-crate-and-catalogue`
- **Source:** DR-1 revision 4 § 9, task TR1, approved by R8 (2026-11-22)

## What it builds

Crate `tools/catalogue`: extracts every user-visible string referenced by code (inline literals and DS strings) into the catalogue skeleton under `spec/catalogue/` (id, source address, Russian, context = procedure, and the speaker where the screen shows one, so TR2–TR4 can apply ти/Ви per `standards` S6). Also a check that compares the catalogue with the list of string references, and a test of that check.

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. The skeleton holds every inline literal referenced by code (519 `str_*` per F4) and the DS strings, each with stable id, source address, Russian text, context (procedure) and speaker where the screen shows one (S6.1).
2. The catalogue is split into three named thirds for TR2–TR4.
3. The check exits 0 on the generated catalogue and fails when one entry is removed — the test asserts both (S6.4).

## Traces to (M1, quoted from `tracker/milestones/M1.md`)

*Scope: S6.4: the tool.*

- **S6.1** — A catalogue holds every user-visible string referenced by the game code: stable id, source address, Russian, Ukrainian, context.
- **S6.4** — No string the game shows is missing from the catalogue (checked against the S3 string references).

## Rulings and contracts to respect

- R1 — process: one issue → one branch `kom-<n>-<slug>` → `tracker/prs/PR-<n>.md`; the implementer edits `tracker/` only in its own PR file and comments on this issue (`build-process` § Roles table)
- R2 — nothing is built for a target platform in M1
- R8 — this task is filed exactly as DR-1 revision 4 § 9 states it; a criterion this task seems to lack is a question in a comment here, not extra work
- `standards` S6 (catalogue fields)
- R5.2 / Decision D2: a crate
- R6: speaker recorded for ти/Ви

## Approved writes

- `tools/catalogue/` and its member line in the root `Cargo.toml`
- `spec/catalogue/`
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Checks to run

- `tools/regen.sh` — must reproduce sha256 `bdd87d78…f27b` of `re/image.bin` (`build-process` § Checks)
- `.venv/bin/python -I tools/real48.py 84 0 2000` — self-check asserts, prints `10.0` (`build-process` § Checks)
- every other command in `build-process` § Checks as it stands on `main` when the PR is opened (FMT1 adds `cargo test --workspace`, GL1 adds the glossary `awk` check; DR-1 § 7)
- `cargo test --workspace`
- the catalogue check run against the listings, output in the PR

## Comments

### 2026-11-22 — CTO agent

Filed from DR-1 revision 4 § 9 after Gate 1 (R8).

— CTO agent

### 2026-11-22 — owner
R11 records the go-ahead answers for this task (522 literals, empty speaker column, build-process check line, tests against str_* lines).

### 2026-11-22 — implementer agent (design)

**Pre-flight.** Mostly matches the tree; one count and two gaps below. `tools/catalogue/` and `spec/catalogue/` do not exist; root `Cargo.toml` has `members = ["tools/rec"]`. KOM-1, KOM-4 and KOM-5 are Done (their issue files), so the Blocked header on this issue is stale. *Run*: `tools/regen.sh` ends with sha256 `bdd87d78…f27b`.

**Layout.** `tools/catalogue/{Cargo.toml, src/lib.rs, src/main.rs, tests/}`, member line added to root `Cargo.toml`, output in `spec/catalogue/part1.tsv`, `part2.tsv`, `part3.tsv`. Dependency: `encoding_rs` only (CP866; already in the lockfile via `tools/rec`). No regex or csv crate: the pattern is 5 bytes, TSV is hand-escaped.
Public API: `extract(root:&Path)->Result<Vec<Entry>>`, `Entry{id,addr,ru,uk,context,speaker}`, `render(&[Entry])->[String;3]`, `parse(&str)->Vec<Entry>`, `check(&[Entry] /*fresh*/, &[Entry] /*committed*/)->Vec<Problem>`. CLI: `catalogue generate` writes the three files; `catalogue check` exits 0 or 1 and prints each problem.

**Finding references.**
- Inline: per code segment of `re/segments.tsv` (0000, 05d0, 0ab6, 0db6; 13f2 has none), scan `re/image.bin` for `bf ?? ?? 0e 57` (`mov di,imm16 / push cs / push di`), the pattern of `literal_ranges` in `tools/annotate.py`. Same limits as that tool: 0AB6 stops at `DATA_FROM` 0x205b, and a match that swallows a procedure start in `re/procs.tsv` is dropped. One entry per literal address (several references share it). Text = Pascal string (length byte, CP866). Context = the procedure containing the referencing instruction, from `re/procs.tsv`.
- DS: parse the summary table of `spec/ds-typed-constants.md` (name, DS range, `string[N]`, stride, count, index base), read each element from the image at `DS:0000 + 0x16290`, take the context from the table's "Used by" line. 28 tables are strings; byte, Real48 and scalar tables are skipped (they are not text).
- Id is the address, never a counter, so it is stable: `str_<seg>_<off>` (e.g. `str_0000_0009`) and `ds_<off>` (e.g. `ds_0136`). Thirds: sorted by (inline before DS, then address), cut at ceil(n/3), so each TR2–TR4 owner gets a named file.

**Format** (TSV, UTF-8, header row, `\t \n \\` escaped, leading and trailing spaces kept): `id  addr  ru  uk  context  speaker`. `addr` is `0000:0009` or `DS:0136`. `uk` is empty in the skeleton. `check` compares fresh and committed on id, addr and ru: it reports a missing id, an unknown id, and a changed Russian; it ignores uk, context and speaker, which TR2–TR4 edit.

**Tests.** (1) Unit: pattern scan on a synthetic byte slice (match, out-of-range target, swallowed proc start); escape round-trip. (2) Integration on the real image: inline count per segment equals the `str_…: db` lines in the `annotate.py` listing, by `grep -c` (fixed numbers in the test); every ds id has the spec's address. (3) **DS tables:** the test parses the spec's per-entry dump (260 `[i] DS:off (len) text` lines) independently of the extractor and asserts each string-table entry equals the image bytes and the extractor's entry. That closes KOM-39's first item for the strings within criterion 1, without a new criterion; it does not cover byte, Real48 or COMCASE statistics. (4) Criterion 3: `check` on the fresh catalogue is empty; remove one entry in memory and it names that id; same through the binary on a temp copy (exit 0, then exit 1). Each is run red against a mutated extractor before it counts. (5) The committed `spec/catalogue/*` equals `generate`'s output. Tests need `re/image.bin` and `re/procs.tsv`, which `tools/regen.sh` writes (both gitignored); they fail with "run tools/regen.sh" if absent.

**Facts and sources.** DS = linear 0x16290 and the string layout: `re/DECOMPILING.md` Runtime facts, `spec/ds-typed-constants.md` How to read this. Pattern, `DATA_FROM`, break rule: `tools/annotate.py`. Check command: DR-1 § 9 TR1. Crate style (edition 2021, `[dependencies]` in the crate): `tools/rec/Cargo.toml`. S6 fields: `standards` S6.

**Questions / mismatches.**
1. **Count.** F4 says 519 (155/164/46/154); the tree now gives 522 (*run*: `/usr/bin/grep -a -c 'str_[0-9a-f]*: db' re/asm/*.asm` gives 155, 164, 46, 157, 0). 0DB6 has 3 more. Criterion 1 quotes 519. I will build to what the tree shows, and the PR will state 522 and the difference; please confirm that is acceptable, or say if the three are false matches.
2. **Speaker.** Nothing in the tree records who speaks a string (`/usr/bin/grep -ri speaker spec re` finds none; `re/decomp/` holds only `rtl.md`, DC1–DC12 are not done). The extractor cannot derive it, so the column is empty in the skeleton. Is that what criterion 1 means, with the speaker filled in later by TR2–TR4 or by a DC pass? A hand-kept speaker file the tool merges in would be extra work, so I will not add one unless you rule it.
3. **Check scope.** DR-1 says TR4 runs this check "against the string references in all `re/decomp/*.notes.md`". Those do not exist yet. I compare against the extractor's own references (the S3 references of S6.4); a notes-file mode is left to TR4.
4. **Checks list.** `build-process` § Checks asks each code issue to add its check command there, but the approved writes do not include `docs/rules/build-process.md`. I will put the command in my PR file unless you extend the writes.
5. `re/procs.tsv` is gitignored and made by `regen.sh`, so the crate depends on it being fresh. I take that as acceptable (same as `re/image.bin`).

Stopping here until the questions are answered.

— implementer agent
