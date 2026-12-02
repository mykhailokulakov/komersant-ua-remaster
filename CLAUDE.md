# CLAUDE.md

A faithful terminal remaster of the 1991 DOS game «Коммерсантъ» (V. A. Kharchenko, Rada Ltd., Kyiv), in Rust, translated into Ukrainian. The game's rules, numbers and random draws match the original byte for byte, except for the changes listed in `spec/departures.md`.

## Where things are

- `remake/`: the game. Clean Architecture: `domain` (no_std game rules, Real48 maths) → `app` (use cases, ports) → `adapter-*` (terminal, messages, sound, scores, clock, random, debug log) → `komersant` (composition root and main loop `komersant::play`, in `remake/komersant/src/lib.rs`). See `docs/architecture.md`.
- `spec/`: the behaviour spec of the original, with listing addresses (`SSSS:OOOO`). `spec/catalogue/*.tsv` holds every on-screen string (`ru` original, `uk` translation). `spec/departures.md` lists every deliberate difference. `spec/stand/runs/` holds recordings of the original used by the golden tests.
- `re/`: reverse-engineering inputs (the disassembly listing is rebuilt by `tools/regen.sh`). `original/`: the original game files.
- `tools/`: checks and the stand (DOSBox-X driver, `tools/stand`; screen decoder, `tools/screen`; catalogue tool, `tools/catalogue`).
- `tracker/`: issues (`issues/KOM-<n>.md`, `issues/INDEX.md`), PR files (`prs/PR-<n>.md`), owner rulings (`rulings.md`, `R<n>`), hunts (`hunts.md`), gaps (`gaps.md`), milestones and reports.
- `docs/rules/`: `build-process.md` (§ Checks is the merge gate), `project-rules.md`, `standards.md`, `organization-rules.md`. `binding.md` maps the role process onto this repo.

## Commands

```sh
cargo run -p komersant                       # play (terminal ≥ 80×25, UTF-8)
KOMERSANT_DEBUG=1 cargo run -p komersant     # write a replayable game log
tools/regen.sh                               # rebuild the listing (run first in a fresh checkout)
cargo test --workspace                       # all tests, golden stages included
tools/check_arch.sh 1 … 6                    # architecture checks
cargo run -q -p catalogue -- check .         # catalogue lint
```

The full merge gate is every command in `docs/rules/build-process.md` § Checks. CI (`.github/workflows/checks.yml`) runs the same on every push to `main`. Python checks run with `.venv/bin/python -I`.

## Rules that are not negotiable

- **IMPORTANT: never modify `original/` or the recordings in `spec/stand/runs/`.** They are the reference.
- **Faithful first.** Behaviour, numbers, random-draw order and the order of state changes against message boxes follow the listing. The original's own faults are reproduced (R18) unless an owner ruling makes a departure. Every departure is recorded in `spec/departures.md`, citing its ruling.
- **Real48 maths:** any expression with more than one operation gets a test that pins its grouping, on an input where every regrouping gives different bytes. Expected bytes come from `remake/domain/tests/gen/rtl_emu.py`. Any rounding or truncation where the fraction decides gets a test that fails under the other rounding.
- **Tests go red first.** Show each new test failing against the old code or a planted fault before it counts. Test fakes reject anything the real component never produces, with a test per check (R28).
- **Text:** every on-screen string comes from the catalogue. The player sees the `uk` column only. The game's name in Latin letters is `komersant` (R60), never the double-m spelling.
- **Layers:** `domain` and `app` stay `no_std`, with no I/O; check 3 must print only `app` and `domain`.
- **IMPORTANT: no absolute paths or personal details in any committed file** (R71): write paths relative to the repo or with the placeholders defined in `binding.md`. The repo is public.
- **Owner decisions** live in `tracker/rulings.md`, which only records the owner's explicit answers and is append-only. Technical calls inside an approved scope are written on the issue.

## How work is done

One issue → one branch → `tracker/prs/PR-<n>.md`. The implementer writes a design note on the issue and stops for answers, then builds. A tech lead reviews with the spec lens and/or the quality lens (R55) and merges into `main` with `--no-ff`. Commits use the role's identity, `<role> agent <role>@commers.local` (R20), and end with a `Co-Authored-By` line. Agents never push; the coordinator pushes `main`. A hunt runs every 5 merges. Details: `binding.md`, `docs/rules/build-process.md`.

## Gotchas

- Run `tools/regen.sh` before the catalogue tests in a fresh checkout (they need `re/image.bin`).
- `tools/stand/tests/early_kill.rs` is load-sensitive (KOM-224). If it fails under load, rerun it alone.
- Never wait on a background `cargo test` with `pgrep -f "cargo test…"`: the waiting shell matches itself. Wait on the PID.
- Scratch copies for planted faults get their own `target/` and are deleted right after. The disk filled up once.
- A stand recording needs the machine to itself (nothing else running cargo).
