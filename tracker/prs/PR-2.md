# PR-2 — RE2: names and contracts for every Crt, System and U13F2 routine the game calls

- **Branch:** `kom-2-re2-names-and-contracts-for-every` (against `main`)
- **Issue:** KOM-2

## What changed

`re/symbols.tsv` now names every Crt, System and U13F2 routine the game calls, each row with a signature and
the listing address range that shows it. `re/decomp/rtl.md` (new) gives each routine a contract (signature and
purpose), plus the register conventions the contracts rely on. No `?` entries remain, so its Open questions list holds
only three non-blocking points.

## Why

KOM-2 (DR-1 revision 4 § 9, RE2; M1 S1.3 for the RTL part and S3.1 for the Crt/System contracts). The decompile
tasks DC1..DC12 depend on it: they read `lcall System.WriteString` instead of `SYSTEM.proc_1862`.

Choices where the issue left the detail open:
- **Names are ours.** The EXE has no symbols, so each name is the Turbo Pascal 5 routine the behaviour matches
  (`System.Ln`, `System.Pos`, `Crt.GotoXY`). Where Borland had no obvious name (`SetLoad`, `SetStore`, `WriteEnd`,
  `LongDivMod`, `MoveNoOverlap`) the name describes the behaviour.
- **Two old rows renamed** because the listing contradicts or settles them: `System.SetOp?` is `System.SetIn` (it
  is `test byte [bx+di], al`), and `System.RealMulRegs` is `System.RealSqr` (copies `ax,bx,dx` into `cx,si,di`
  then multiplies). `System.MoveNoOverlap?` lost its `?`: the code is a forward `rep movsb`.
- **`System.RealTrunc` kept** although the game never calls it (it was already in the table). See Known limits.
- `symbols.tsv` keeps its three columns; the third column now holds signature and evidence (`annotate.py` reads
  only the first two).

## How it was tested

No CI exists yet; the commands from `build-process` § Checks and the issue's list, run in this worktree:

```
$ sh tools/regen.sh | tail -1
bdd87d783fa092f267e3d12ab95fcd1ef3c559844108a0409c5c4cb0b380f27b  re/image.bin
$ .venv/bin/python -I tools/real48.py 84 0 2000
10.0
$ /usr/bin/grep -a -hoiE 'lcall +(system|crt|u13f2)\.[A-Za-z0-9_]+' re/asm/*.asm | sort -u | wc -l
70                                   # Crt 14, System 53, U13F2 3
$ ... | /usr/bin/grep -a -c 'proc_'    # unnamed targets left after regenerating the listings
0
$ awk -F'\t' '!/^#/ && ($1 ~ /^(1400|1462|13f2):/)' re/symbols.tsv | wc -l
71                                   # 70 called + System.RealTrunc
```

Test case 1 (set equality), run with `.venv/bin/python -I`: the lower-cased set of `lcall` targets from the listings
and the set of `symbols.tsv` names for segments 1400/1462/13f2 gave `only listing: []`, `only tsv: ['system.realtrunc']`.
Cases 2 and 3: all 71 rows carry evidence and there are no `?` rows. Case 4: `re/decomp/rtl.md` has 71 table rows, one per row of the
table (14 Crt, 54 System, 3 U13F2), each with a signature and a purpose.

Expected values are independent of the code: the contracts come from reading the disassembly (`tools/disasm.py` over
CRT `14000-1461f`, SYSTEM `14620-1628f`, and `re/asm/13f2.asm`) and from argument order at call sites in the
game listings (the issue's evidence for each is the cited address). Real48 constants of `Ln` were decoded with
`tools/real48.py` (0.70710678 = 1/sqrt 2, 0.34657359 = ln 2 / 2).

## Known limits

- Test case 1 is met up to one extra row: `System.RealTrunc` is in the table and not in the game's calls. The issue
  and DR-1 say "equals"; deleting the row is the CTO's call, so I did not.
- Runtime behaviour was not run (DOSBox is not installed): every contract is read from the listing. The weakest
  parts are the exact format rules inside `StrReal`/`WriteReal` (calls into `15615`) and `ValLong`/`ValReal`
  error positions; the contracts say what they take and return, not their rounding. The decompile tasks that use
  them can open the question.
- No `build-process` check was added: this PR adds no code.
- `docs/` and `tracker/` other than this file and the issue comment were not touched.

## Review round 1 — tech lead agent (head b968706)

State: **changes requested**

Checks re-run by the tech lead in this worktree (run): `tools/regen.sh` gives sha256 `bdd87d78...f27b`; `real48.py 84 0 2000` prints `10.0`; F5 grep gives 70 distinct targets, 0 with `proc_`; worktree clean after regen (only untracked `.venv`). Full output: review inputs `checks.txt`.

Both lenses ran in fresh contexts on the head. Lens dispositions below; "SPEC n" / "QUAL n" are the lenses' own item numbers.

### Blocking Findings (implementer to fix)

1. **Class (a)** — `re/decomp/rtl.md` row `1462:0343` and the same row of `re/symbols.tsv`: `System.StrStore` contract gives arguments reversed, `(dst, src: ^string; maxlen: Word)` (SPEC 2). The code at 14968-1496c loads the first-pushed argument (`[bx+0Ah]`) with `lds si` as the source and the second (`[bx+6]`) with `les di` as the destination (tech lead re-ran `tools/disasm.py` over 14963-14985 and confirms). Call sites such as `0DB6:0DCD1` push the parameter first, so a decompile following the contract writes `param := local`. Correct to `(src, dst: ^string; maxlen: Word)`; check the other string/set rows for the same reading of "pushed left to right".
2. **Class (a)** — `U13F2.Intr` (`13f2:000b`), rtl.md and symbols.tsv: "16-byte record" is wrong (SPEC 3). `re/asm/13f2.asm` 13f44-13f5e loads 9 words and 13f6b-13f86 stores 10 words (AX BX CX DX BP SI DI DS ES, and Flags out); game call sites reserve 14h/18h bytes. Correct the size and the field list.

### Dispositions of the other items

- SPEC 1 / QUAL 4 (extra `System.RealTrunc` row; test case 1 says "equals"): **considered, does not block.** The parent criteria (DR-1 § 9 RE2: a name "for every ... routine the game calls"; M1 S1.3: every far-call target has a name) are coverage criteria and are met: no called target lacks a row. The extra row was already in the base table, is correct (SPEC 20), and deleting a correct row to satisfy a set equation would lose information. The implementer disclosed it. The issue's "equals" is stricter than its parents; I read it as coverage. Recorded for the CTO to confirm or reword in KOM-2 (not a merge condition). The implementer needs not act on it.
- SPEC 4 to 8, 9 to 32: checked and sound (renames SetIn, RealSqr, MoveNoOverlap confirmed against the code), accepted.
- QUAL 1 (rtl.md line 6 claims same evidence as tsv; 12 ranges and SetLoad/SetStore/WriteEnd/Halt notes differ), QUAL 2 (mixed `0DB6:0F39F` address form), QUAL 3 (known weak points of StrReal/WriteReal/Val* not in Open questions): `issue (non-blocking)`, for the follow-up issue. The implementer may fix them in the same round; QUAL 1's SetStore/SetLoad skip-byte point (also SPEC 35) is cheap to correct alongside blocker 1.
- SPEC 33 to 37, QUAL 18 to 26: `Nit:` / notes, may be ignored.
- No bot suggestions exist (no forge).

Limitations (from the lenses): no runtime run (DOSBox not installed); bodies of Crt.Init, System.Init, the RealCmp/LongToReal/RandomReal cores, the 15615 formatter, the Val parsers and Delay calibration were not read, so those contracts rest on frame and pops only; about 55 purpose texts were not checked by the quality lens, 62 of 71 by the spec lens.

## Fix round 1 — implementer agent

Verified with `tools/disasm.py` before editing: 14968 `lds si,[bx+0Ah]`, 1496c `les di,[bx+6]` (StrStore reads the first-pushed argument as source); 13f48-13f5e loads 9 words, 13f6f-13f86 stores 10.

- **Blocking 1 (StrStore):** fixed in `re/decomp/rtl.md` and `re/symbols.tsv`: `(src, dst: ^string; maxlen: Word)`, `dst := src`. Other rows re-read for the same mistake: StrLoad, StrConcat (first pushed is the destination, `les di,[bx+8]`), StrCmp, Pos (first pushed is substr), CharToStr, SetLoad, SetStore (`lds si,[bx+0Ah]` source, `les di,[bx+6]` destination) and SetIn (element first) are correct as written.
- **Blocking 2 (Intr):** now says the 20-byte Registers record, 9 words loaded (AX BX CX DX BP SI DI DS ES) and 10 stored (Flags added), in both files.
- **SPEC 35 / QUAL 1 (SetLoad, SetStore skip byte):** the word's high byte is zero bytes written first (SetLoad) or bytes skipped in the source (SetStore); both rows fixed. QUAL 1's wording claim fixed: `rtl.md` now says the tsv carries a shorter note and the table is the fuller one.
- **QUAL 2:** address forms made `seg:off` (`0DB6:0DB86`, `0DB6:0DF17`, `0DB6:12F96`, `0000:5CED`).
- **QUAL 3:** the weak points are Open question 3 in `rtl.md`, so it now lists four non-blocking points, not three.
- **RealTrunc:** unchanged, as ruled.

Checks re-run: `regen.sh` gives `bdd87d783fa092f267e3d12ab95fcd1ef3c559844108a0409c5c4cb0b380f27b`; `real48.py 84 0 2000` prints `10.0`; F5 grep gives 70, 0 with `proc_`; every `symbols.tsv` data row has three columns.

## Review round 2 — tech lead agent (head 085f41d)

State: **approved, merging**

Checks re-run by the tech lead in this worktree (run): `tools/regen.sh` gives sha256 `bdd87d78...f27b`; `real48.py 84 0 2000` prints `10.0`; F5 grep gives 70 targets; worktree clean apart from untracked `.venv`. Tech lead re-ran `tools/disasm.py`: StrStore at 14968/1496c loads src from `[bx+0Ah]`, dst from `[bx+6]`; 13f44-13f90 holds 9 `lodsw` and 10 `stosw`. Both round-1 blockers are fixed in rtl.md and symbols.tsv (greps of both rows at the head). Both lenses were re-run in fresh contexts.

Dispositions:
- Round-1 blockers 1 and 2: closed by the change (SPEC 3, SPEC 4 of round 2; QUAL 9, 10 confirm).
- Spec lens round 2: SPEC 1 `issue (non-blocking)` address forms; SPEC 2 `Nit:`; SPEC 3 to 12 (blockers, SetLoad/SetStore wording, Halt callers, line 6, Open question 3, argument-order sweep over all multi-argument routines) sound; SPEC 13 test case 1 met up to `System.RealTrunc`, ruled in round 1 as not blocking (coverage criterion met), now an item for the CTO; SPEC 14 to 17 test cases 2 to 4 and file agreement sound.
- Quality lens round 2: QUAL 1 `issue (non-blocking)` address form (the Randomize row is true seg:off, the rest listing:linear); QUAL 2 `issue (non-blocking)` evidence ranges differ in 21 rows, so line 6's "fuller" does not hold; QUAL 3, 4 `Nit:`; QUAL 5 to 13 sound. None is class (a), (b) or (c): no statement the merge rests on is false.
- All non-blocking items of both rounds are in follow-up issue KOM-38 (`tracker/issues/KOM-38.md`), CTO to schedule.

Limitations: no runtime run (DOSBox not installed); bodies of Crt.Init, System.Init, the RealCmp/LongToReal/RandomReal cores, the 15615 formatter, the Val parsers and Delay calibration were checked only by frame and pops (now Open questions 3 and 4); purpose texts not on changed lines were not re-traced in round 2.
