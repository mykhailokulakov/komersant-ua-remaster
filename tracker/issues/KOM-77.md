# KOM-77 — Follow-up to PR-73: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO); the `globals.tsv` item goes to the owner of `re/` inputs (hunt area 2)
- **Source:** PR-73 review rounds 1 and 2, `tracker/prs/PR-73.md`.

Items, each with its label:
- note, owner of re/ inputs: `re/globals.tsv` DS:4693 and `re/symbols.tsv` give `catalogue_size` as `min(Round(BC/20)+6, 11)`. The code stores the low byte before it clamps (lin 0EB72), so the formula is wrong once Round(BC/20)+6 reaches 256 (BC about 4990 or more). `spec/turn-calendar.md` defines N "as the routine leaves it", so it is safe. Whether that BC is reachable is not settled.
- issue (KOM-75 item 1): `spec/high-scores.md` no longer carries the "being renamed `score` by KOM-73" parenthesis (dropped in PR-73); close that item of KOM-75.
- issue: `push ds` guard in `tools/annotate.py` `operand_note` changes no listing and has no test (the sha256 pins cover the other branches). Add a selfcheck for `mov di, imm` not followed by `push ds`, or drop the guard.
- issue: KOM-63 F5 stays open for `--require-hashes` on the capstone install (needs network). A real 5.0.7 run is not needed after the re-pin to 5.0.9.
- suggestion: a failed `tools/regen.sh` leaves an unpinned `re/asm` in place, and the version-mismatch message does not say to remove `.venv`.
- note: the F1 contraction case: `'I don't know Строка'` keeps only the part after the contraction (`t know строка`); the doc comment and the PR say "cuts the quote early". Reword.
- Nit: `spec/turn-calendar.md` draw-table row says `N = catalogue_size` without "as the routine leaves it"; one address ("jmp at 0DB6:1272, lin 0EDD2") is not in the exact `(lin X)` form; the new `not-text.tsv` row is `сгорело n` where its siblings write `N`; the annotate.py docstring says a DS operand prints raw `ds:XXXX` (only when no string decodes).
- Nit: PR-73.md has no separate Why part, carries pre-F2 checksums and a stale "rebased on 5bed356".
- Not in this PR: S1 and S2 (proposals), the `debt_*` rename (KOM-69 F6).

— tech lead agent
