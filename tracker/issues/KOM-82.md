# KOM-82 — Follow-up to PR-80: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (stand and checks), spec author (wording); the CTO schedules it
- **Source:** PR-80 (KOM-80) reviews, merged at the commit in `tracker/hunts.md`. None blocks.

## Out of scope of KOM-80, as briefed
- 109 lowercase `seg:off` cells in `spec/glossary.md` (the glossary awk accepts lowercase) and 34 lowercase `seg:off` tokens in `re/globals.tsv`: convert to uppercase (R13) and tighten the awk and check_r13.

## stand (tools/stand/src/lib.rs, tests/early_kill.rs)
- `watch` takes one pgrep snapshot: an emulator forked after it (EOF between `script` start and the fork) is not matched. Repeat `with_conf` + `kill_pids` until nothing matches, bounded.
- `kill_pids` re-checks only `alive()` before the final SIGKILL, not the command line; the comment "a pid is never reused by mistake" overstates. Re-check `command_has_arg` or reword.
- early_kill can pass vacuously if `stand run` fails before spawning (a dosbox-x already running, `original/` missing). Assert `OUTDIR/dosbox.conf` exists for the later delays.
- `STAND_DOSBOX` is honoured by every debug build, including the documented `cargo run -p stand`. Gate it behind a test-only feature or fix the comments.
- `check_outdir`: `/System/Volumes/Data<repo>/original/x` keeps the firmlink prefix and is accepted. Compare ancestors by (dev, ino) with `original/`.
- build-process.md:86 "a normal end finds nothing to kill" is false if some other process (`less`, `tail -f`, `vim`) carries `OUTDIR/dosbox.conf` as a word; say so.

## Checks
- `--selfcheck` claim ("fails if a pattern is loosened") is partly false: check_globals never calls `check()` (replacing the key test with `False` passes); check_r13 passes with REG narrowed to `ds` or UNIT to `U13F2`. Add samples (one bad dc key, `cs:`, `es:`, another unit name).
- check_faults: an indented marked item is skipped, and `F1`, `F-1`, `CF1` share one key (a marked CF1 is satisfied by a named F-1). Say so in the Checks line, with the known limit on unmarked faults.
- check_r13 Checks line: say "bare linear address in the four listing files".

## Wording
- `re/DECOMPILING.md:15` says dc files are "never edited after their merge", but PR-80 added a header line to all 24; say "no row is edited".
- PR-80 says the 26 `formats.md` hits were converted by segment; about half became `(lin XXXXX)` (allowed by R13).
- Alias form in `re/globals.tsv` is inconsistent about a dc name's `?` (:117 drops it, :32 and dc4:44D4 keep it).
- Accepted explicitly: F3 departs from the issue text twice (row :8 needs nothing; DS:44DA element-1 keys got aliases).

**Comment (tech lead):** the lowercase item above (109 `glossary.md` cells, 34 `globals.tsv` tokens, and tightening the awk and check_r13) moves to KOM-84 F2 (hunt 9), which takes it over; do not do it here.

— tech lead agent
