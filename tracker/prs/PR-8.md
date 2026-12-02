# PR-8 — DC2: decompile MAIN 11c9–298b (real-time tick)

- **Branch:** `kom-8-dc2-decompile-main-11c9-298b-real` (against `main`)
- **Issue:** KOM-8

## What changed

New files `re/decomp/dc2.pas` (pseudo-Pascal for the 7 procedures in MAIN `11c9–298b`), `dc2.notes.md`
(routines, the exact behaviour of the real-time tick for AR1, mechanics, Real48 constants, Open questions),
`dc2.globals.tsv` (47 rows) and `dc2.calls.tsv` (17 rows: 13 U0DB6/U05D0 far targets and 4 MAIN near routines
outside the range). Nothing else is touched.

## Why

KOM-8 (DR-1 revision 4 § 9, DC2; M1 S3.1 pseudo-code, S3.2 exact constants, S3.3 globals input, S3.4 Open
questions, S1.3 far-call names). The range holds the day tick (F11 a, F13), so `dc2.notes.md` records what one
tick does and how often, with addresses, for AR1's decision under R7.

Choices where the issue left the detail open:
- **Whole range done**, not split (ruling R11, item 1: the ~2,000-line limit applies only when a task cannot finish; the range has 2,103 listing lines).
- **Far-target names are proposals from what each body does**; `re/symbols.tsv` is not edited and the game or
  library classification of U0DB6 routines is left to DC10 (ruling R11, item 2).
- **Players are taken as 1..5** (arrays addressed as `base + stride*p`), argued in the notes' "Array layout".
- **A second operand's Real48 immediate is `cx:si:di` with the exponent in `cl`** (`re/decomp/rtl.md`), so
  `mov cx,0x91 / xor si,si / mov di,0x4350` is passed to `real48.py` as `91 0 4350`.

## How it was tested

No CI exists yet. Commands from `build-process` § Checks and the issue, run in this worktree:

```
$ tools/regen.sh | tail -2
re/image.bin.new: OK
bdd87d783fa092f267e3d12ab95fcd1ef3c559844108a0409c5c4cb0b380f27b  re/image.bin
$ .venv/bin/python -I tools/disasm.py --selfcheck
disasm self-check ok: 154f6  b42c           mov ah, 0x2c
$ .venv/bin/python -I tools/real48.py 84 0 2000
10.0
$ awk ... spec/glossary.md   # the glossary check of build-process; exit status 0
```

Each Real48 constant was decoded with `real48.py` (table in `dc2.notes.md`); for example `91 0 4350` prints `100000.0`,
`cd7d cccc 4ccc` prints `0.10000000000002274`, `37e1 7d7 218f` prints `1.0000000000003994e+29`.

Completeness checks, two ad-hoc scripts kept out of the repository (`/private/tmp/claude-502/scratch/r48scan.py`,
`check.py`; they read `re/asm/0000.asm`, `re/procs.tsv`, `re/decomp/dc2.*`), command
`.venv/bin/python -I check.py` from the worktree root:

```
procs in range 7 ['11c9', '1a62', '1b21', '1c73', '1d0d', '1d4b', '1f4c'] missing header: []
Real48 immediate triples 19 with decoded value not in dc2.pas: []
Real48 RTL call sites in range 32
ds operands 75 rows 47 not covered: []
far targets 13 [...] without a calls.tsv row: []
notes has Open questions: True
```

- Test case 1: the 7 `near call, prologue` rows of `re/procs.tsv` between `11c9` and `298b` each have a header comment with address, signature, purpose.
- Test case 2: 19 immediate triples (three consecutive loads into ax,bx,dx or cx,si,di) all appear decoded in `dc2.pas`; the 32 Real48 call sites (Add 8, Sub 5, Mul 4, Div 4, Cmp 9, LongToReal 2) were each read: 13 take a Real48 immediate as an operand (12 as second operand, 1 as first, `0228b`), the rest operate on variables; the other 6 triples are arguments pushed to `proc_0000` and `proc_02d8`.
- Test case 3: every DS operand the scan finds (75 offsets, including the words of each Real) is covered by a row.
- Test case 4: `dc2.notes.md` has an Open questions section with 12 entries, each with its reason.
- Test case 5: all 13 far targets have a proposed name; none is `?`; there is no U0AB6 target in range.

## Known limits

- Several meanings are guesses and carry a `?` or an Open question: `asset_4510`, `bc_rating`, `car_price_a`,
  `start_capital`, the odd "Вы бедны" message for the cash > 50000.0 half of the bank's refusal rule (Open question 3).
- `U0DB6.proc_0b1e` (money formatting) and `U0DB6.proc_1b34` (rating) are described from their frames and main arithmetic, not traced to the last instruction.
- The two data blocks inside the range listing (`01ea1`, `02947`) are set constants shown as code by the disassembler.

---

## State: changes requested (review round 1, tech lead agent)

Tech lead's checks (run in the worktree): `tools/regen.sh` reproduces bdd87d78...f27b; disasm self-check ok; `real48.py 84 0 2000` prints 10.0; glossary awk exit 0; `PATH=/opt/homebrew/opt/rustup/bin:$PATH cargo test --workspace`: 3 passed, 0 failed (the Known limit "cargo test was not run" is stale, a process nit).

### Blocking

**F1 (class a; SPEC 1). The bank's refusal test is decompiled the wrong way round.** `dc2.pas` (borrow refusal, ~line 286), the notes' borrow bullet and Open question 3 say refusal when `bc_rating[p] < asset_4510[p]`. Listing `0000.asm`: `02327-0232f` loads `[di+44d4]` (bc_rating) and pushes it; `02345-0234d` loads `[di+4510]` (asset_4510) into ax/bx/dx = first operand; `02351-02353` pops bc_rating into cx/si/di = second operand; `02354 RealCmp`; `02359 jae 0239a` skips the refusal. RealCmp sets carry when first < second (rtl.md; tick uses at `014e7` and `022a7` agree). So the refusal needs asset_4510 < bc_rating, i.e. `bc_rating > asset_4510`, and cash > 50000.0 (`0237e` RealCmp(cash, 50000.0), `jbe 239a`, correct in the PR). I re-read the listing lines myself and confirm. Scenario: bc_rating 5, asset_4510 10, cash 60000: the original lends; dc2.pas refuses. A remake built from it would be wrong (project-rules Value 1, standards S5).
Correction wanted: fix the comparison in `dc2.pas`, the notes' Mechanics bullet and Open question 3 (restate it on the corrected reading: with `bc_rating > asset_4510` the "мало земли" half can fit; the message "Вы бедны" for cash above 50000 is as compiled), and the PR's Known limits line that repeats it. Also search every other compare in `dc2.pas` for the same operand-order slip (the lens checked the rest of `1f4c` and the tick and found them sound).

### Settled by the lenses, for the record (spec lens, reasoned from the listing unless marked)

- **ds:4672 is the tick divisor and nothing else (SPEC 14, high confidence).** References in all listings: `011f6` div; `05bd4/05bdb/05be3` toggle on key 0xC7; `0ab6:0bb81` sets 2 at start; `[2p+4672]` reads at `05484` and `05d0:076f9`; writes `[2p+4672]` at `0ab6:0be07/0be22` in a player loop starting at 1. The birthday-day array is `array[1..5] of Word` with element p at 4672+2p (4674..467c), so 4672 is the word just before it. p is never 0, so no birthday element aliases 4672. PR-11's suspicion is refuted; PR-8's use of 4672 as the divisor is right.
- **Tick (SPEC 10-13), correct:** one day per qualifying second change (remainder 0 of seconds by ds:4672 and second != ds:1d14), so 1 s or 2 s; current player only, no catch-up; step order as claimed; only caller `05b51` (grep and raw E8/9A scan of image.bin).
- **Open question 2 (SPEC 3):** not a fault in practice. ds:03a4 is written only at `0121c` (+1) and three `:=1` resets; due day is today-1 (1..30), February capped at 28; the current player changes only at year end (`proc_148b` via MonthEnd month 13, quit, bankruptcy), so every date recurs in each player's year and no loan is lost. One small gap in the original: after a quit or bankruptcy the date is set to 1 Jan outside the tick, then the next tick makes it day 2, so a 1 Jan due date is not tested that year.
- **Open question 3 (SPEC 15):** a fault of the decompile (F1), not of the original.

### Non-blocking, to go to the follow-up issue at merge
- SPEC 2 (issue): ds:4672 is set to 2 at `0ab6:0bb81` inside `U0AB6.proc_0d4d`, called from MAIN at `05b2e` before the first tick; the game starts at one day per 2 s. Notes (tick section, Open question 1, globals row, Known limits) say it is unset or "for DC4"; AR1 needs the default.
- SPEC 3 (issue): notes' Open question 2 premise (day skips) and "cannot be settled" are answerable as above.
- SPEC 4 / QUAL 6 (note/issue): the "coordinator's answer" cited twice in "Why" is not in the KOM-8 thread.
- QUAL 1 / SPEC 18: `dc2.pas:146` `PoverShortTip` vs `PoorPlayerTip` in notes and calls.tsv.
- QUAL 2 (issue): names vs glossary (`account` for ds:44f2 at `1106`, `interest` vs `rate`; loan/borrow and deposit/lend mixed).
- QUAL 3 (issue): `car_suffix`, `weekday_names`, `month_names` vs main's `spec/ds-typed-constants.md` (`suffix_broken_car`, `weekday_name`, `month_abbr`).
- QUAL 4 (issue): globals.tsv keys are base constants, so ten keys fall inside another row's storage (0564, 4018, 401e, 4186, 430c, 4348, 437e, 43f6, 44f2, 4510); `ds:44d4` is a separate scalar per row 32's own evidence.
- QUAL 5 (issue): `dc2.pas:47-49` comment on `U05D0.proc_0000` wrong for positive spread (calls.tsv states it correctly).
- SPEC 19-21, QUAL 19-27 (Nit/Nits): s_title/s_text labels; "has just drawn the screen" true on first pass only; Open question 6 can be narrowed (borrow_count halved at month end `00953-00965`, zeroed at `05ada`); FormatMoney signature; restating comment at `dc2.pas:44`; "probably MonthEnd"; callers lists incomplete (`1b21` also at `037a3`, `0471f`; `1d0d` at `02b3b`, `035ed`, `04652`); `0ab6:0b95d` mixes segment and linear (`0ab6:0dfd`); uncertain names not marked `?`; `check.py` command path as written fails; stale cargo limit; `amount`/`rating` generic names.
- Limitations of the review: RTL bodies other than RealCmp, and contracts of U0DB6 02d8/00e9/0b1e/1b34/0909, not traced; yearly turn rotation not run on the stand.

---

## Fix round 1

- **F1 (blocking):** the borrow refusal in `dc2.pas`, the notes' bank bullet and Open question 3 now read `bc_rating[p] > asset_4510[p]` and cash > 50000.0 (`RealCmp` first operand `asset_4510` at `02345-0234d`, second `bc_rating` at `02351-02353`, `jae 239a` skips). I re-read every other compare in `dc2.pas` for operand order (cash < 0, cash < 1000.0, `RandomReal` < 0.1, `RandomReal` < 0.01/(k*k+1), `cash*2.0 > amount`, `cash > amount`, the two `loan/deposit` slot tests): first operand matches the code in each.
- **Settled, recorded in the notes:** `ds:4672` is the tick divisor only and is set to 2 at linear `0bb81` (`0ab6:1021`) before the first tick, so the game starts at one day per 2 seconds (tick section, globals row, Open question 1). Open question 2 is replaced by the review's finding that no loan is lost, with the 1 Jan gap after a quit or bankruptcy.
- **Non-blocking items fixed:** `PoverShortTip` renamed `PoorPlayerTip` everywhere; the `U05D0.proc_0000` comment in `dc2.pas` now states the spread rule correctly; DS names `suffix_broken_car`, `weekday_name`, `month_abbr` follow `spec/ds-typed-constants.md`; caller lists of `1b21` and `1d0d` completed; `0ab6:0b95d` written as linear `0b95d` (`0ab6:0dfd`); Open question 6 narrowed to the review's facts; "has just drawn the screen" corrected to the first pass; the note that globals keys are base constants added to "Array layout"; the stale "cargo not run" and "coordinator's answer" lines removed.
- **Left for the follow-up issue:** glossary naming of `cash`/`account` and rate/interest, the unmarked-`?` names, the `FormatMoney` signature wording, `amount`/`rating` generic names, and the `s_title`/`s_text` labels.
- **Rebased onto `main`** without conflict. Checks rerun: `tools/regen.sh` reproduces `bdd87d78…f27b`; disasm self-check ok; `real48.py 84 0 2000` prints `10.0`; `PATH=/opt/homebrew/opt/rustup/bin:$PATH cargo test --workspace`: 3 passed, 0 failed; the completeness script prints the same counts as above.

---

## State: approved, no blocking Finding open (review round 2, tech lead agent)

Checks re-run at head 3fe9a11 (run): `tools/regen.sh` reproduces bdd87d78...f27b; disasm self-check ok; `real48.py 84 0 2000` prints 10.0; glossary awk exit 0; `cargo test --workspace` 3 passed, 0 failed.

**F1 (class a): fixed.** Spec lens round 2 re-read 02318-02397: refusal is `bc_rating > asset_4510` and cash > 50000.0 in dc2.pas, the notes' borrow bullet, Open question 3 and the PR text. The lens checked all 9 RealCmp sites (014e7, 019f5, 01a26, 01a3b, 022a7, 02354, 0237e, 0241f, 026a3) and every integer compare and conditional jump in 11c9-298b against the listing, with operand order, branch and written condition for each: no other slip, so the implementer's claim holds (SPEC 5-7). ds:4672: set to 2 at `0ab6:1021` (linear 0bb81), same address (SPEC 8); R11 items 1 and 2 cited correctly for the line limit and calls.tsv (SPEC 9, QUAL 1 for the DC10 half). Open question 2 replacement matches the writes of ds:03a4 and ds:4695 (SPEC 10). Test cases 1-5 still met (SPEC 19-21). Quality lens round 2: no blocking point; nothing outside approved writes touched.

Non-blocking, all to the follow-up issue: QUAL 1 (issue) R11 item 2 does not rule the DC10 deferral, cite KOM-8 design note for it; QUAL 2 (note) `check.py` command path in PR-8.md still fails as written and `dc2.pas:44` restating comment remains; QUAL 3 (note) round-1 QUAL 4 was answered by a note, keys still base constants (X1 settles key rule; hunt 2 H2-5); QUAL 16 / SPEC 22 (Nit) notes:37 names `PoorPlayerTip` twice; QUAL 17 (Nit) the new address is written three ways; QUAL 18 / SPEC 23 (note) Open questions 1 and 2 are marked Settled but remain in the list; QUAL 19 / SPEC 24 (Nit) Open question 6 "not traced by me" hedge can go. Limits: RTL bodies other than RealCmp and the full U0DB6 bodies not traced; yearly turn rotation settled in round 1, not re-traced; R11 has no State line (read to its end).
