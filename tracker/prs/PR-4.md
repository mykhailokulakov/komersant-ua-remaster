# PR-4 — KOM-4 FMT1: .REC format spec, Cargo workspace, tools/rec reader

Branch: `kom-4-fmt1-rec-format-spec-cargo-workspace`

## What changed
Rust toolchain installed (Homebrew `rustup`, stable rustc/cargo 1.100.0). Cargo workspace at the root with crate `tools/rec` (CP866 via `encoding_rs`) and a test that parses all 10 `original/COMERS0*.REC` files and finds "roma", "BORIS" and "24-12-92". `spec/formats.md` specifies the `.REC` format field by field with `seg:off` of the reading and writing code, including the date built from GetDate at `0DB6:1E5A`. `cargo test --workspace` is added to `build-process` § Checks and the Rust row to `component-versions`. `.gitignore` gets `/target/`.

## Why
KOM-4, story S4.1 of M1; filed from DR-1 revision 4 § 9 (R8).

## How it was tested
Run in the worktree:
- `tools/regen.sh`: `bdd87d783fa092f267e3d12ab95fcd1ef3c559844108a0409c5c4cb0b380f27b  re/image.bin`
- `.venv/bin/python -I tools/real48.py 84 0 2000`: `10.0`
- `cargo test --workspace`: `parses_all_ten_files_and_finds_known_names_and_dates`, `decodes_cp866_names`, `rejects_wrong_size_and_bad_string_length` all ok; `3 passed; 0 failed`
- `sha256` of `original/*.REC` identical before and after the test run (criterion 4).

Criteria: 1 `spec/formats.md`; 2 and 3 the first test; 4 the test only reads (`std::fs::read`); 5 `docs/component-versions.md` row.

## Known limits
- Meaning of the three Real48 fields and the unit of the LongInt are not settled; recorded as open questions in the spec (they belong to the scoring spec). Addresses of the writer were taken from the listing, not from a run in the stand (DOSBox is not installed).
- The existing row "Remake language/runtime: not decided" in `component-versions` is left as it was, since the issue asks only to add the language row; it is now stale and the tech lead may want it removed.
- `build-process` § Checks was edited from `main` as it is; GL1 and ST0 may need a rebase on those two files.
- `.venv` is a symlink in this worktree and is not committed.

— implementer agent

## Review record — tech lead, round 1 (head 375ebc3)

Blocking Findings: none. Both lenses ran in fresh contexts. Outcome: merge.

Checks (run by tech lead in the worktree; full output in the review inputs):
- `tools/regen.sh`: `bdd87d783fa092f267e3d12ab95fcd1ef3c559844108a0409c5c4cb0b380f27b  re/image.bin` (matches)
- `.venv/bin/python -I tools/real48.py 84 0 2000`: `10.0`
- `cargo test --workspace`: 3 passed, 0 failed (tests/original_files.rs); `original/*.REC` hash unchanged, `git status` shows only untracked `.venv`.
- Quality lens also ran `cargo clippy`: one warning (QUAL 9).

Spec lens: all 5 test cases satisfied; offsets, reader/writer seg:off and GetDate `0DB6:1E5A` verified against files and listings. SPEC 1 to 7 non-blocking, SPEC 24 to 26 nits. No coverage report exists in the repo (none claimed).
Quality lens: QUAL 1 to 6 non-blocking, QUAL 7 to 9 nits; S1/S3/S4 sound.

Non-blocking dispositions (none is class a, b or c; the open-question list states the unit and Real48 meanings honestly, and "vita" in an example does not change the stated rule or the reader):
- issue (non-blocking): SPEC 1 = QUAL 4 stale "not decided" row in component-versions
- issue (non-blocking): SPEC 2 spec says "vita", stored name is "vit"
- issue (non-blocking): SPEC 3 Time is seconds of play time (H:MM:SS at 0DB6:1A80, computed 0DB6:19E6, F11 (c)); mark for AR1
- issue (non-blocking): SPEC 4 Score routine 0DB6:1B34 paraphrase understates it
- issue (non-blocking): SPEC 5 "untyped file" claim uncited; call pattern suggests typed file
- suggestion (non-blocking): SPEC 6 file-number builder differs for reader (0DB6:16F0), nn = ds:03A3 - 1; SPEC 7 cite display routine 0DB6:40CB
- issue (non-blocking): QUAL 1 no test for score/time/Real48 decoding (add sorted-descending assert and one known value)
- issue (non-blocking): QUAL 2 and 3 naming (`long_value`, `reals`; Entry/record/row)
- issue (non-blocking): QUAL 5 / SPEC 25 PATH hint: put `/opt/homebrew/opt/rustup/bin` in build-process or component-versions
- note: QUAL 6 keep `rec::Entry` out of the domain in AR1
- Nit: SPEC 24 (System.MoveNoOverlap), SPEC 26, QUAL 7, 8, 9 (clippy, Display for RecError)
All go to one follow-up issue, KOM-35, filed on main after the merge.
