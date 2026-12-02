# KOM-3 — GL1 — Glossary draft (English, Russian, Ukrainian) with its awk check

- **Status:** Done
- **Wave:** 1
- **Depends on:** —
- **Branch:** `kom-3-gl1-glossary-draft-english-russian-ukrainian`
- **Source:** DR-1 revision 4 § 9, task GL1, approved by R8 (2026-11-22)

## What it builds

Glossary `spec/glossary.md`: each S5.1 capability's domain terms in English, Russian and Ukrainian, the Russian taken from a game string whose address is cited. Ukrainian per `standards` S6 (R6). Done when every row has all three terms and a source address, checked by one `awk` command that GL1 adds to `build-process` § Checks (Decision D2: a command, not a tool; it needs no workspace).

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Each S5.1 capability (turn/calendar, bank, market, exchange, estate, car, events, mafia, restaurant, races, taxes, bankruptcy, high scores, intro/credits) has at least one term row.
2. The `awk` command exits 0 when every row has English, Russian, Ukrainian and a source address.
3. The same command exits non-zero on a copy with one Ukrainian cell emptied, and on a copy with one source address removed.

## Traces to (M1, quoted from `tracker/milestones/M1.md`)

*Scope: draft; SP1–SP5 complete it.*

- **S5.2** — A glossary gives each domain term in English, Russian and Ukrainian, used verbatim in spec, code and tracker.

## Rulings and contracts to respect

- R1 — process: one issue → one branch `kom-<n>-<slug>` → `tracker/prs/PR-<n>.md`; the implementer edits `tracker/` only in its own PR file and comments on this issue (`build-process` § Roles table)
- R2 — nothing is built for a target platform in M1
- R8 — this task is filed exactly as DR-1 revision 4 § 9 states it; a criterion this task seems to lack is a question in a comment here, not extra work
- R6 and `standards` S6 (load the `ukrainian` skill)
- DR-1 Decision D2: the check is one command line, not a tool
- `project-rules` § Value 4 (cited)

## Approved writes

- `spec/glossary.md`
- `docs/rules/build-process.md` § Checks (one `awk` line; FMT1 edits the same section in wave 1, so whichever merges second rebases)
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Checks to run

- `tools/regen.sh` — must reproduce sha256 `bdd87d78…f27b` of `re/image.bin` (`build-process` § Checks)
- `.venv/bin/python -I tools/real48.py 84 0 2000` — self-check asserts, prints `10.0` (`build-process` § Checks)
- every other command in `build-process` § Checks as it stands on `main` when the PR is opened (FMT1 adds `cargo test --workspace`, GL1 adds the glossary `awk` check; DR-1 § 7)
- the `awk` command GL1 adds, plus its two negative runs, output pasted in the PR

## Comments

### 2026-11-22 — CTO agent

Filed from DR-1 revision 4 § 9 after Gate 1 (R8).

— CTO agent
