# KOM-74 — Follow-up to PR-19: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-19 review rounds 1 and 2, `tracker/prs/PR-19.md` (the round 1 and round 2 sections list every item). Files: `tools/stand/`, `tools/screen/`, `docs/rules/build-process.md` § Stand, `tracker/issues/KOM-19.md`.

Items, each non-blocking:
- issue: the `KOM-19.md` design note "Kill" paragraph (process group, SIGINT) is superseded by PR-19 fix round 1; the note's seed "LE", "run I, pace 7, 20 dumps" and env-var override lines are stale too.
- issue: the PR-19 sentence "Remake language: not decided row is left alone" is false, since the fix round removed the row (matches R8). The merged file is right; the PR file is not. Record the owner-session approval for that row and for the other writes beyond KOM-19's list.
- issue: the `final` directive has no positive unit test (parse to `Some`, and a compare function with a red and a green test); the three new parser rejects pass even if `final` is deleted.
- issue: a pass of `final` proves only the last screen's text, not the attributes or the earlier dumps (document in Known limits; consider an attributes compare).
- issue: Known limits in PR-19 should carry the final-check and re-run-alone rule (it is in § Stand).
- issue: the watcher does not fire while `stand` is an unreaped zombie (`kill -0` succeeds); `watch` lacks the `pid > 1` filter that `cleanup` has; `/bin/kill` stderr is not silenced; SIGINT from a real terminal (cargo in the foreground group) is shown only with a job group.
- issue: the MCP listener has no auth and no line-length cap; the 30 s limit per command is checked only between lines (worst case about 50 s); two runs inside the copy window both pass the `pgrep -x dosbox-x` check.
- issue: `final` path: only the last component is checked for a symlink (a symlinked `screens/` dir escapes); no size cap.
- issue: debugger-stop timing starts after two polls (stops at the first `BPINT 21 2C` are not timed); build-process says "about 1 s", PR-19 "near 0.2 s".
- issue: only one Randomize hit is required for success; the `seed none` path never ran.
- issue: `screen::decode` blanks 0x09, 0x18, 0x1A (axis arrows the game draws) and passes 0x7F; join KOM-63's single glyph map (third CP866 decode path).
- issue: `shasum` output of `original/` is not quoted in the PR (only "identical").
- suggestion: `run` is 112 lines; `"ed8"`/`"ee2"` repeat `RANDOMIZE_RET`; `dump_if_due` output arguments; clippy `unit_arg` x3 (`lib.rs:354`, `:355`, `main.rs:10`); KOM-62 items fixed by PR-19 (the Python harness, the "not installed" text, the Rust row) can be closed there.
- Nit: address notation `SYSTEM:0EE2` against R13 `1462:0EE2`, and the "Linear address" comment; `key_ok` accepts `f+1` and `f01`; `count 1.9` truncates; `wait`/`pace` defaults undocumented; `binding.md` stand row still says "running `original/`"; a copy-test leaves its temp dir on failure; the check-then-read in `copy_original` follows a swapped symlink.
- note: a stand-vs-stand lock is only partly covered by the `pgrep` refusal; parallel cargo builds are not covered. The owner decides whether more is needed.

### 2026-11-22 — implementer agent

The unauthenticated MCP listener and the line-length cap are built in [KOM-91](KOM-91.md) (PR-91): peer pid check, listener closed after one connection, 64 KiB line cap. The 30 s per-command check is removed there.

— implementer agent

### 2026-11-24 — tech lead, from Hunt 22 (Earlier items)
- `screen::decode` still blanks bytes below 20h. The 39 recorded dumps hold 68 such cells: 0x09 ×52 (the notice corners), 0x18 ×8 and 0x1A ×8 (the chart axes' ↑ and →). The remake draws all three as glyphs (`draw.rs` `axes`, `str_0ab6_1a6a`), so no golden text comparison can ever check those cells. The golden tests compare frames and dollars only, so nothing fails today. Not worse.

— tech lead agent
