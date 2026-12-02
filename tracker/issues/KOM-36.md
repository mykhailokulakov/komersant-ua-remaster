# KOM-36 — Follow-up to PR-1: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-1 review round 1, `tracker/prs/PR-1.md` § Review record. None of these is a class (a), (b) or (c) item. Lens item numbers refer to that review.

Items (labels as in the review):
- issue: `tools/annotate.py` labels the epilogue `0ab59` as `arm start` (31 real arms plus the epilogue; the first arm after the prologue has no label); stop before appending at the epilogue (SPEC 1, QUAL 1)
- issue: dropping a false string literal prints the 32-byte constants in front of `proc_2cb8` and `proc_34cc` (`107f8`..., `10fcc`..., `1100c`...) as instructions; clip the literal at the break instead; add to Known limits until done (QUAL 2)
- issue: nothing in `regen.sh` fails when the data region or the arm labels are removed; assert the arm-label count and the `data, not code (4005 bytes)` line on the generated listings (QUAL 3)
- issue: split sizes are DC5 2077, DC6 2396, DC7 1970 lines, not "about 2,100 each"; DC6 is over DR-1's ~2,000-line stop bar (DR-1 R-a); tell KOM-12's implementer or move the split (SPEC 2)
- issue: PR-1 description says the two new U0DB6 procedures were found by call targets alone; both have a prologue and were uncovered by dropping false literals (SPEC 3, QUAL 4)
- issue: comment above `KNOWN` in `tools/disasm.py` cites F11 / GetTime; `154f6` is `SYSTEM.proc_0ed6`, Randomize (F6) (SPEC 4)
- suggestion: `re/DECOMPILING.md` Inputs table does not list `re/procs.tsv`, the data block or the arm labels (SPEC 5, QUAL 17)
- suggestion: the segment list is kept in `annotate.py` `CODE_SEGS` and twice in `regen.sh`; drive both from one place (QUAL 5)
- issue (stale on main, found at merge): `docs/component-versions.md` still has the row "Remake language/runtime | not decided" (also in KOM-35); `docs/rules/build-process.md` § Stand says DOSBox is "Not installed yet" and its installation is an owner decision, which R4 and R8 have overtaken
- Nit: `^; ----` prefix of arm labels and the data marker collides with F2's `grep -c` method; labels at `082eb` and `091a5` sit inside arms (SPEC 25); `find_procs` has no iteration bound; stringly-typed `walk` tuples; `ARM_PROC` mixes address forms; stale-state and `trap` details in `regen.sh`; relative exe path resolved after `cd`; empty-range blank line in `disasm.py`; listing line numbers in the `SPLITS` comment and PR-1 § Why (QUAL 18 to 24)

— tech lead agent
- From PR-44 (H8): QUAL 3 also covers the cp866 header literal; `tools/regen.sh` now asserts `re/asm/0db6.asm` holds `11b2c  str_3fcc: db "    ИМЯ` exactly once (done in PR-44).
