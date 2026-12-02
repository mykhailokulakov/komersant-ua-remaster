# PR-9 — KOM-9 DC3: decompile MAIN 298c-4398 (market and exchange buying)

Branch: `kom-9-dc3-decompile-main-298c-4398`

## What changed

Adds `re/decomp/dc3.pas`, `dc3.notes.md`, `dc3.globals.tsv`, `dc3.calls.tsv` and nothing else outside this file.
The range holds three procedures: `MAIN.proc_298c` (market: buy a car or a house, insurance offer),
`proc_31b5` (broker "panic calmed" message, closes the exchange until the month changes) and `proc_33a2` (exchange: price
table, buy land or oil, price panic). Bytes `412d-4398` are the string and set constants of `proc_4399` (DC4)
and hold no code. Real48 constants are decoded with `tools/real48.py`; the set constants (`cs:2947`, `32af`,
`3354`) are decoded from `re/image.bin`.

## Why

`tracker/issues/KOM-9.md` (DC3), DR-1 revision 4 § 9, approved by R8; traces S3.1-S3.4 and S1.3 of M1.
Names use `spec/glossary.md` terms (market, exchange, broker, oil, house, land, car, insurance agency).

## Where the design left a choice

- Range size: 2,120 listing lines to the end of `proc_33a2`, about 1,700 of them instructions, so the full range
  was done and the ~2,000-line stop rule was not triggered (the design note's 2,091 counted the `proc_4399`
  string and set bytes as code).
- Names with `?` are guesses and are in the notes' Open questions; names without it are read from a string or a
  contract. Real arrays are named by their effective address `ds:BASE + 6*index` as the code uses it, not by the
  Pascal lower bound, which the code does not show.
- U0DB6 far targets are proposals in `dc3.calls.tsv`; `re/symbols.tsv` is not edited (X1, KOM-21, reconciles).
- Crt/System targets are not repeated: they are in `re/symbols.tsv` and `re/decomp/rtl.md`.

## How it was tested (checks and coverage; the scripts stay uncommitted, as `tracker/issues/KOM-9.md` instructs)

Checks, run in the worktree:
- `tools/regen.sh`: `bdd87d783fa092f267e3d12ab95fcd1ef3c559844108a0409c5c4cb0b380f27b  re/image.bin`, matches.
- `.venv/bin/python -I tools/disasm.py --selfcheck`: `disasm self-check ok: 154f6  b42c           mov ah, 0x2c`.
- `.venv/bin/python -I tools/real48.py 84 0 2000`: `10.0`.
- Glossary `awk` from `build-process` § Checks: exit 0.
- `cargo test --workspace` (PATH=/opt/homebrew/opt/rustup/bin:$PATH): see Fix round 1 for the run; nothing here touches Rust.

Coverage (ad-hoc Python over `re/asm/0000.asm` lines 3674-5866, run as `.venv/bin/python -I <script>`;
scripts in the scratch directory, not committed):
- Procedures: `re/procs.tsv` rows with MAIN offset in `298c..4398` are `proc_298c`, `proc_31b5`, `proc_33a2`;
  all 3 appear with a header comment in `dc3.pas` (check printed `[True, True, True]`).
- Real48 immediates: 17 distinct triples (every immediate loaded before a `RealMul/Div/Add/Sub/Cmp` or pushed as an
  argument to `proc_02d8`, including 0.0); all 17 appear in `dc3.pas` with their `R48` value; each decoded with
  `.venv/bin/python -I tools/real48.py AX BX DX`: 4.0, 10.0, 100.0, 70.0, 38.0, 1.0, 8.0, 0.08000000000004093,
  0.010000000000005116, 2.0, 9.99999999999859e+26, 1.0000000000007597e+28, 2.099999999998545, 500000.0,
  100000.0, 3.0, 0.0. Script output: `real48 triples checked 17 missing 0`.
- Operation counts in the range (listing vs `dc3.pas`): `RandomReal` 9 vs 9 `Random_real`; `RealRound` 7 vs 7
  `Round(`; `Random(N)` 1 (`$2710`, `+$7D0`) present; `RealMul 18, RealDiv 19, RealAdd 17, RealSub 9, RealCmp 14`
  are covered by the formulas in the notes, counted by eye, not by script.
- DS variables: 73 distinct addresses (every `ds:` operand, `[di+base]` and pointer-to-DS use) all fall inside a
  row of `dc3.globals.tsv` (39 rows; Real48 rows cover base..base+5): `not covered by a globals row: []`.
- Far targets: 9 distinct `U0DB6.proc_*` targets (`01e4 02d8 0458 0662 0909 0b1e 15e3 19c0 4796`), all 9 in
  `dc3.calls.tsv`; no U05D0 or U0AB6 targets in the range. 5 MAIN near targets outside the range also listed.
- Open questions: Q1-Q9 in `dc3.notes.md`, each with its reason.

Not verified by running the original: DOSBox is not installed (`build-process` § Stand), so every behaviour
claim is from reading the listing; Q3 and Q4 in particular should be confirmed on the stand.

## Findings worth the owner's eye

- Two apparent faults of the original, recorded as Open questions rather than fixed: house number stored before the
  affordability check (Q4); insurance flags `ds:4697`/`ds:4698` both tested after one question (Q3).
- Q1: the exchange's dress-code test reads a Real at `ds:44d4 + 6*p` (p = 1..5: `ds:44da..44f7`); its
  meaning is unresolved and needs the writers in other ranges.
- Nothing in the ruled design was found wrong.

## What was not done

No change to `re/symbols.tsv`, `re/decomp/rtl.md`, `re/procs.tsv`, or any tool; U0DB6 bodies were read only as far as
needed (heads of `proc_0662`, `0909`, `0b1e`, `4796`).

— implementer agent

## Review record — tech lead, round 1 (head f30b220)

**State: changes requested.**

Checks run by the tech lead in the worktree: `tools/regen.sh` sha `bdd87d78…f27b` ok; `disasm --selfcheck` ok; `real48.py 84 0 2000` prints `10.0`; `cargo test --workspace` (PATH with rustup) 3 passed, 0 failed; glossary awk exit 0. Range check: `ret` at `0412c`, `412d` starts `str_412d` data; the implementer's claim holds. Both lenses ran in fresh contexts. Spec lens confirmed Q3 and Q4 as real faults of the original, faithfully recorded, and all five test cases met. Both lenses found the same false statements below; I judge them blocking because they state something false about the original in the deliverable, and each is a one-line fix.

### Blocking Findings (all class (a): false statement about the original)

1. **First car is wrong** (QUAL 1, SPEC 15). `dc3.notes.md:73` says the car table at `ds:16f8` starts at `Москвич-412`; entry 1 is `ЛуАЗ-969`, entry 2 `Москвич-412` (decode of `ds:16f8+13*i` from `re/image.bin`; `dc3.globals.tsv` already has it right). Also correct "car 1: 0.5 %" if it rests on the wrong model.
2. **Holiday date wrong** (QUAL 2, SPEC 17). `dc3.calls.tsv` row `0000:0052` says "3.8"; the code tests month 3, day 8 (`00089 cmp ax,3`, `0008e cmp [3a4],8`), so in the row's day.month order it is `8.3`.
3. **Exchange-closed rule is wrong** (QUAL 3, SPEC 14). `dc3.notes.md:83-84` says the exchange closes for the day "after any closing or panic (flag `ds:469b`, reset outside DC3)". `ds:469b` is written only at `031d1` (declined panic, via proc_31b5) and `03721` (random closing); an accepted panic (`03ae2`, `03f7c`) and the hospital/Sunday/holiday/dress-code/no-car/breakdown exits never set it. Say "after a random closing or a declined panic price"; "reset outside DC3" cites no address and goes to Open questions.
4. **`Write` where the original has `WriteLn`** (SPEC 13). `dc3.pas:35` writes each market row with `Write`; `02ae5 lcall System.WriteLn` ends each row inside the loop before `02af7 jmp 0x2a20`.

### Non-blocking items (carried to the follow-up issue after merge; fix now if convenient)

- Names differ between files: `ReadKey`/`ReadKeyExt` (also clashes with `Crt.ReadKey`), `NoVisitHospital`/`TreatmentBlocksVisit`, `qty,thr`/`trade_qty,trade_threshold`; `?` dropped on `Frame`, `FormatMoney`; `dc3.pas:28` cites nonexistent "notes Q-U0DB6" (is Q7).
- `exchange_closed_today?` and `treatment_left` carry `?` with no Open question.
- `dc3.calls.tsv` rows 2-10 write `0DB6:<linear>`; repository form is `seg:off` or an unprefixed linear address.
- Q1: p runs 1..N (`current_player` reset to 1), so the "aliases `oil_price` for p = 0" framing is unsupported; "five Reals 44da..44ec" is four start addresses (p = 5 reads `ds:44f2`).
- Q2: the `proc_15e3` refusal table can be decoded (`ds:015e+48*i`); use 4-digit `ds:015e`.
- `money` is not a glossary term (`money`).
- `dc3.calls.tsv` row `01e4` says "12 calls in range"; it is 2 (the 12 belongs to `proc_0909`).
- Owner's reply to Q1/Q2 is not recorded in `tracker/issues/KOM-9.md`.
- PR text: "per R5.2" misattributes the uncommitted-scripts practice (it is the issue's ruling); "40 rows" is 39 plus header; the `cargo test` line is stale (it passes); missing signature.
- Nits: R48 shown for some constants and not others; some literals lack `str_` address; Q8 title says "price constants" for probabilities.

Please fix 1-4, re-run the checks, and push; round 2 re-runs both lenses on changed lines.

— tech lead agent

## Fix round 1 (implementer)

Each blocking Finding was checked against the listing first; all four were right.
1. **Car table: fixed.** `ds:16f8+13*i` entry 1 is `ЛуАЗ-969`, entry 2 `Москвич-412` (decoded from `re/image.bin`); `dc3.notes.md` now says so. The "car 1: 0.5 %" figure rests on car number 1 (`0.01/(1*1+1)`), not on a model.
2. **Holiday: fixed.** `dc3.calls.tsv` row `0000:0052` now says 1.1, 7.1 and 8.3 in day.month (`00089 cmp ax,3`, `0008e cmp [3a4],8`).
3. **`ds:469b`: fixed.** Written only at `031d1` and `03721` (grep of the range: two writes, one test at `036ce`). Notes now say so and list the exits that do not set it; the unknown reset is Q9, with `treatment_left`'s unit.
4. **`WriteLn` at `02ae5`: fixed** in `dc3.pas` (market row loop).

Non-blocking items fixed: file names agree (`ReadKeyExt`, `TreatmentBlocksVisit`, `trade_qty`, `trade_threshold`; the pas no longer says `ReadKey`); `?` restored on `Frame?` and `FormatMoney?` and added to `treatment_left?`; `Q-U0DB6` now `Q7`; `calls.tsv` targets are `seg:off` (`0db6:01e4`) and evidence addresses are unprefixed linear; `cash` is `money` (glossary) throughout; `01e4` row says 2 calls; Q1 reworded (p runs 1..N: the reads are `ds:44da..44f2`, the last being the first `money` cell); Q2 resolved (table decoded at `ds:015e+48*i`); Q8 title; PR text slips (R5.2 attribution, 39 rows, cargo, signature). The owner's reply to Q1/Q2 is recorded in the issue.
Not changed: R48 is shown on every Real constant used in an expression, and where a string literal has no `str_` label in the listing the address is cited in a comment.

Re-run: `tools/regen.sh` sha `bdd87d78…f27b`; `disasm --selfcheck` ok; `real48.py 84 0 2000` prints `10.0`; glossary awk exit 0; `PATH=/opt/homebrew/opt/rustup/bin:$PATH cargo test --workspace`: 3 passed, 0 failed. Coverage script re-run: 3/3 procedures, 17/17 Real48 triples, 73 DS addresses covered by 39 rows, 9/9 U0DB6 targets in `calls.tsv`.

— implementer agent

## Review record — tech lead, round 2 (head 3e614c3)

**State: changes requested.**

Checks re-run by the tech lead in the worktree (output in review-pr-9-r2/checks-round2.txt): regen sha `bdd87d78…f27b` ok; disasm self-check ok; `real48.py 84 0 2000` prints `10.0`; `cargo test --workspace` 3 passed, 0 failed; glossary awk exit 0.
Both lenses ran in fresh contexts. The four round-1 blocking points are fixed and verified against the listing and image by both lenses (car table, 8.3, ds:469b notes and Q9, WriteLn). Remaining blocking points, all class (a), each a false statement about the original and each a one-line fix:

1. **`dc3.calls.tsv` row `0db6:01e4`** (QUAL 1, SPEC 1; changed line): evidence says "0 then second ReadKeyExt", which makes the routine call itself. `re/asm/0db6.asm` 0dd52 and 0dd60 both call `Crt.ReadKey`. Write "second Crt.ReadKey" (the rename in round 1 hit this occurrence).
2. **`dc3.notes.md` Q1 (line ~92)** (SPEC 2; changed line): says p = 5 at `ds:44f2` "is the first `money` cell" and asks for writers of `ds:44da-44ec`. The money array base is `ds:44f2` for index 0 (globals), so `money[1]` = `ds:44f8` (stride 0x1e from `land_acres` `ds:4510`), and p = 5 reads `ds:44f2..44f7`, no player's money. Correct to: five Reals `ds:44da..44f7`, one per player 1..5, ending just before `money[1]`; writers unknown. Also drop "aliases `oil_price` for p = 0" in PR-9.md "Findings worth the owner's eye" (p never 0).
3. **`dc3.pas` line 108 (BrokerCalmPanic header)** (QUAL 2, SPEC 3; class (a)): says the flag closes the exchange "for the rest of the day". The only clear of `ds:469b` in `0000.asm` is `00939`, beside day := 1 and month + 1 (month rollover); the daily tick at `0121c`/`01220` does not clear it. So the exchange stays closed until the month changes. Fix `pas:108`; make Q9 and Mechanics 5 cite `00939` (clear found at month rollover; other segments' block moves untraced) rather than "(day change?)"; rename `exchange_closed_today?` (globals, pas, notes:42) to a name that does not claim a day, for example `exchange_closed_flag?` or `exchange_closed_this_month?`.

Non-blocking (go to the follow-up issue after merge): `notes:43` / Mechanics 5 "declined" also covers the forced `'0'` answer when the player cannot afford the panic price (`03ab8`), and the sell-side `proc_31b5` caller at `04b1a` is DC4; calls.tsv `0db6:0458` row lists 2 of 4 call sites (`02b7c`, `02b90`, `02c44`, `02c58`); "R48 on every Real constant" in Fix round 1 is not literally true (`pas:95-96`, `180`, `211`, `225` repeat constants); misalignment in `dc3.pas` after the renames; KOM-9.md coordinator entry has no signature and PR "nothing else outside this file" is stale; earlier-round PR text items.

Per conventions §3 round 3 runs no lens: the tech lead checks only points 1-3 against the next head and raises nothing new.

— tech lead agent

## Fix round 2 (implementer)

Each Finding checked against the listing first; all three were right.
1. **`0db6:01e4` evidence: fixed.** `0dd60` calls `Crt.ReadKey` a second time; the row now says so, not that the routine calls itself.
2. **Q1: fixed.** The reads for p = 1..5 are the five Reals `ds:44da..44f7`, directly below `money[1]` (`ds:44f8`); the "p = 0" and "first money cell" statements are gone from `dc3.notes.md` and from the PR description (the review record above still quotes them as findings).
3. **`ds:469b`: fixed.** The only clear is `00939` (`mov byte ptr [0x469b], 0`, next to `ds:03a4 := 1` and `Inc(ds:03a6)`: month rollover); also tested at `04658` (DC4). Renamed `exchange_closed_this_month` in `dc3.pas`, `dc3.notes.md`, `dc3.globals.tsv`; the `?` is dropped because the set and clear sites are both read. Header of `BrokerCalmPanic`, Mechanics 5 and Q9 corrected.

Re-run: `tools/regen.sh` sha `bdd87d78…f27b`; `disasm --selfcheck` ok; `real48.py 84 0 2000` prints `10.0`; glossary awk exit 0; `cargo test --workspace` (PATH=/opt/homebrew/opt/rustup/bin:$PATH) 3 passed, 0 failed. Nothing else changed.

— implementer agent

## Review record — tech lead, round 3 (head bae0100)

No lens run (conventions §3). Checked the three open blocking points against the head with `/usr/bin/grep -a` on the listing: (1) calls row `0db6:01e4` now says a second `Crt.ReadKey (0dd60)`, matching `0db6.asm` 0dd52/0dd60; (2) Q1 now names the five Reals `ds:44da..44f7` for p=1..5, below `money[1]` = `ds:44f8` (money base `ds:44f2`, `array[p]`, stride 6); no p=0 claim left in the dc3 files; (3) `exchange_closed_this_month` in globals, pas and notes, cleared only at `00939` (`grep -a 469b re/asm/0000.asm`: 00939 clear, 031d1 and 03721 set, 036ce and 04658 test), beside `[3a4]:=1` and `inc [3a6]`. `git diff 3e614c3..HEAD --stat`: only the four dc3 files and this PR file changed. All three closed; no new point raised.

Blocking Findings: none. Outcome: merge. Non-blocking items go to the follow-up issue.

— tech lead agent
