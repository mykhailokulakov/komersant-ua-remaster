# KOM-4 — FMT1 — .REC format spec, Cargo workspace and the tools/rec reader

- **Status:** Done (merged e27c874, PR-4)
- **Wave:** 1
- **Depends on:** —; Gate 1 ruling on B — met by R8 (Rust)
- **Branch:** `kom-4-fmt1-rec-format-spec-cargo-workspace`
- **Source:** DR-1 revision 4 § 9, task FMT1, approved by R8 (2026-11-22)

## What it builds

Installs the Rust toolchain (R5.1) and creates the Cargo workspace at the root; adds `cargo test --workspace` to `build-process` § Checks and the language row to `component-versions`. `.REC` format in `spec/formats.md`, field by field with `seg:off` of the code that reads and writes it (F7), including the date from GetDate at `0DB6:1E5A` (F11). Crate `tools/rec` (CP866 via `encoding_rs`) with a test that parses all 10 files and finds "roma", "BORIS", "24-12-92".

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. `spec/formats.md` gives every `.REC` field with offset, size, type and the `seg:off` of the code that reads or writes it, including the date field and its GetDate source `0DB6:1E5A`.
2. `cargo test --workspace` runs a test that parses all 10 `original/COMERS0*.REC` files without error.
3. The same test asserts that the parsed names and dates include "roma", "BORIS" and "24-12-92".
4. The test reads the files from `original/` without modifying them.
5. `docs/component-versions.md` has the language row with the installed version.

## Traces to (M1, quoted from `tracker/milestones/M1.md`)

- **S4.1** — The `.REC` high-score format is specified field by field, and a reader parses all 10 shipped `.REC` files with the names and dates visible in them (e.g. "roma", "BORIS", "24-12-92").

## Rulings and contracts to respect

- R1 — process: one issue → one branch `kom-<n>-<slug>` → `tracker/prs/PR-<n>.md`; the implementer edits `tracker/` only in its own PR file and comments on this issue (`build-process` § Roles table)
- R2 — nothing is built for a target platform in M1
- R8 — this task is filed exactly as DR-1 revision 4 § 9 states it; a criterion this task seems to lack is a question in a comment here, not extra work
- R5.1 (installing the toolchain is allowed), R8 (Rust)
- DR-1 Sub-decision A′: the reader is a tool crate, not remake code
- R7: whether the date field forces a change is read from this spec by AR1 (DR-1 § 7)

## Approved writes

- `Cargo.toml` and `Cargo.lock` at the root
- `tools/rec/`
- `spec/formats.md`
- `.gitignore` (Cargo's `target/`)
- `docs/rules/build-process.md` § Checks (GL1 edits it too; whichever merges second rebases)
- `docs/component-versions.md` (ST0 adds a row too; same rule)
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Checks to run

- `tools/regen.sh` — must reproduce sha256 `bdd87d78…f27b` of `re/image.bin` (`build-process` § Checks)
- `.venv/bin/python -I tools/real48.py 84 0 2000` — self-check asserts, prints `10.0` (`build-process` § Checks)
- every other command in `build-process` § Checks as it stands on `main` when the PR is opened (FMT1 adds `cargo test --workspace`, GL1 adds the glossary `awk` check; DR-1 § 7)
- `cargo test --workspace`

## Comments

### 2026-11-22 — CTO agent

Filed from DR-1 revision 4 § 9 after Gate 1 (R8).

— CTO agent
