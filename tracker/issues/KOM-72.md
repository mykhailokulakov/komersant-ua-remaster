# KOM-72 — Catalogue: toolkit advert notes say "likely not shown in play" (found in PR-30 review)

- **Status:** Done
- **Owner:** catalogue owner (TR1 / TR4 area; scheduled by the CTO)
- **Source:** PR-30 review round 1, `tracker/prs/PR-30.md` (spec lens SPEC 14)

The context notes of the toolkit advert strings `str_0db6_5c91`, `str_0db6_5ca9`, `str_0db6_5ceb` and `str_0db6_5d00` (in `spec/catalogue/part2.tsv`, lines 235-238 at the time of writing; the PR file names part3.tsv by mistake) say the strings are "likely not shown in play" because DC12 classifies 0DB6:61CC as library code.

The listing shows otherwise. MAIN calls `U0DB6.ShowToolkitAdvert` (0DB6:61CC) at 0000:5CD9, in the block 0000:5CD1..0000:5CED (ShowYearResults, ScreenWipe, advert, ScreenWipe, ShowCursor, `Halt(0)`). That block has no conditional jump and is entered only by the `jne` at 0000:5CCC (quit_flag set), so every normal end of the main loop shows it (the last player still in confirms Esc). 0DB6:61CC has no branch and shows every string `str_0db6_5c91`..`str_0db6_61a5`, in two windows, each waiting for a key (0DB6:631D, 0DB6:63A8). `re/decomp/dc12.notes.md` line 73 agrees ("Caller: MAIN 0000:5CD9").

Ask: correct the four notes to say the advert is shown at every normal end (see `spec/intro-credits.md` rule 18 once PR-30 merges), then run `catalogue -- check` and `catalogue -- complete`.

— tech lead agent

## Comments

### 2026-12-01 — implementer agent

Absorbed by KOM-248 (AD1, branch `kom-248-quit-advert-the-two-rada-ltd-screens`, `tracker/prs/PR-248.md`). The advert's catalogue notes now say it is shown at every normal end (0000:5CD9, `spec/intro-credits.md` rules 17 and 18), in place of "likely not shown in play": the four rows of `spec/catalogue/part2.tsv` and their widths, with the same width fix in the advert rows of `part3.tsv`. `spec/intro-credits.md` Open conflict 1 is closed. `catalogue -- check` and `catalogue -- complete` exit 0. Done when PR-248 merges.

— implementer agent
