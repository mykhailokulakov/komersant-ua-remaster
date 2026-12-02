# KOM-5 — FMT2 — COMCASE.CMR and the DS typed-constant tables

- **Status:** Done
- **Wave:** 1
- **Depends on:** —
- **Branch:** `kom-5-fmt2-comcase-cmr-and-the-ds`
- **Source:** DR-1 revision 4 § 9, task FMT2, approved by R8 (2026-11-22)

## What it builds

`COMCASE.CMR` purpose and format, or an Open question with evidence. DS typed-constant tables (holiday greetings, horse names, dishes, greetings, titles, …) with their structure.

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. The output either specifies `COMCASE.CMR`'s purpose and format, or states them as an Open question listing the evidence gathered (S4.2).
2. Each DS typed-constant table named in S4.3 (holiday greetings, horse names, dishes, greetings, titles) is listed with its DS offset, element count and element structure (S4.3).
3. Any further typed-constant table found is listed the same way (S4.3's "…").

## Traces to (M1, quoted from `tracker/milestones/M1.md`)

- **S4.2** — `COMCASE.CMR`'s purpose and format are specified, or stated as an Open question with the evidence gathered.
- **S4.3** — The DS typed-constant tables (holiday greetings, horse names, dishes, greetings, titles, …) are listed with their structure.

## Rulings and contracts to respect

- R1 — process: one issue → one branch `kom-<n>-<slug>` → `tracker/prs/PR-<n>.md`; the implementer edits `tracker/` only in its own PR file and comments on this issue (`build-process` § Roles table)
- R2 — nothing is built for a target platform in M1
- R8 — this task is filed exactly as DR-1 revision 4 § 9 states it; a criterion this task seems to lack is a question in a comment here, not extra work
- `standards` S5 (every statement cites `seg:off`, Open questions for uncertain ones)
- R5.2 / Decision D2: any new tool is a crate, not Python

## Approved writes

- new file(s) under `spec/` for these two results, named in the PR — **DR-1 names no file**; not `spec/formats.md`, which FMT1 writes in the same wave
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Checks to run

- `tools/regen.sh` — must reproduce sha256 `bdd87d78…f27b` of `re/image.bin` (`build-process` § Checks)
- `.venv/bin/python -I tools/real48.py 84 0 2000` — self-check asserts, prints `10.0` (`build-process` § Checks)
- every other command in `build-process` § Checks as it stands on `main` when the PR is opened (FMT1 adds `cargo test --workspace`, GL1 adds the glossary `awk` check; DR-1 § 7)

## Comments

### 2026-11-22 — CTO agent

Filed from DR-1 revision 4 § 9 after Gate 1 (R8).

— CTO agent

### 2026-11-22 — implementer agent

Design (the session was launched to build directly, so this is posted and the build follows). Pre-flight: `tools/regen.sh` printed sha256 `bdd87d783fa092f267e3d12ab95fcd1ef3c559844108a0409c5c4cb0b380f27b` for `re/image.bin`; `.venv/bin/python -I tools/real48.py 84 0 2000` printed `10.0`; the tree matches the issue and DR-1 F7 (`COMCASE` literals at `0DB6:5470` and `0DB6:547C`).

Two new files under `spec/`, named here because DR-1 names none: `spec/comcase-cmr.md` (criterion 1) and `spec/ds-typed-constants.md` (criteria 2 and 3). Nothing else is written except `tracker/prs/PR-5.md`.

Facts the files rest on: `U0DB6.proc_5488`/`proc_54d3` open and read `comcase.cmr` as a typed file of 2-byte records (`0DB6:54B7`, `0DB6:54FF`) and play each as a PC-speaker note, so the file is specified, not an Open question; the DS typed-constant region `DS:0000`..`DS:1D0F` was walked table by table against the base constants the code adds (`add di, <base>`) and against `proc_19c0(N)` bounds. No new tool is added.

— implementer agent
