# KOM-97 — RL2 — Real48 text: StrReal and ValReal

- **Status:** Done
- **Wave:** 3
- **Depends on:** KOM-93 (RL1)
- **Branch:** `kom-97-rl2-real48-text-strreal-and-valreal`
- **Source:** DR-2 revision 3 § 4, task RL2, approved by R26 (2026-11-23)

## What it builds

Real48 text: `StrReal` and `ValReal` as the RTL does, for money output and amount entry.

### Spec rules it implements

`re/decomp/rtl.md` (`StrReal` `1462:13B8`, `ValReal`; the weak points at `rtl.md:126`).

### Test cases (DR-2's text; no criterion added or dropped)

1. `Str(x:6:0)` and `Str(x:0:1)` widths and rounding on panel values (43375, 8.0, -9001.29).
2. `Val` accepts what `ReadRealInRange` accepts and rejects the rest.

## Traces to (M2, quoted from `tracker/milestones/M2.md`)

- **S2.1** — The Real48 test of `docs/test-strategy.md` § 6.3 passes for all six rows.
- **S3** — Every rule DR-2 § 4 assigns to a skeleton task has a unit test with fakes that cites the rule; every test that draws uses the scripted `Rolls` fake (S3.1). Game start makes the draws of § Game start in order and no others (S3.2). The first month end and year end make the draws of rules 14 to 17 in order, with the charges skipped (S3.3).

## Rulings and contracts to respect

- R1, R20 — process: one issue → one branch → `tracker/prs/PR-<n>.md`; commits as `<role> agent <role>@commers.local`
- R22 item 4, R23 — code: design note, two-lens review rounds, each lens a separate reviewer; hunts every 3 merges (R9)
- R16, R18 — improvements that keep core gameplay need no ruling; faults of the original stay reproduced
- R24 — this Mac is the only build target
- R26 — this task is filed exactly as DR-2 § 4 states it; a criterion it seems to lack is a question in a comment here, not extra work
- `docs/architecture.md` (layers, ports, § 9 checks), `docs/test-strategy.md`, `standards` S1, S2, S4, S5

## Approved writes

- `remake/domain/src/real48_text.rs`, `remake/domain/tests/**`
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Follow-ups it absorbs

- none

## Checks to run

- every command in `build-process` § Checks as it stands on `main` when the PR is opened (checks 1–6 of `docs/architecture.md` § 9 once KOM-58 is merged; `cargo test --workspace`)

## Comments

### 2026-11-23 — CTO agent

Filed from DR-2 revision 3 § 4 after R26.

— CTO agent

### 2026-11-23 — implementer agent (design)

Pre-flight: tree matches the issue (RL1 `real48.rs`, `tests/gen/rtl_emu.py`, `rtl_vectors.txt` on main at 252beaf; `real48_text.rs` does not exist; `lib.rs` lists `real48`, `rolls`). Two mismatches in Q1 and Q2. Everything below is from the listing (linear = `1462:xxxx` + 0x14620), read, not yet executed.

**Routines to port** (`remake/domain/src/real48_text.rs`, no_std + alloc; callers `real48::{mul,div,add,from_i32}` and the `mul_core`/`div_core` of RL1, `1462:0751`/`0856`):

| addr | routine | what it is |
|---|---|---|
| `13B8` | `StrReal(x, width, decimals, maxlen)` | wrapper: builds the text, `len := max(width, textlen)` capped at maxlen, text cut at maxlen, left-padded with spaces. A width below the text never truncates. |
| `0FF5` | format core (`1462:15615`) | `decimals` clamped to [-11, 11]; `>= 0` fixed, `< 0` exponent form. |
| `10ED` | digit generator (`1570D`) | 12 ASCII digits + decimal exponent `e` of the leading digit. Zero gives 12 `0` and `e = 0`. |
| `1262` | `Pow10Scale` (`15882`) | x * 10^n or x / 10^n through the table at `1462:12B2` and RL1's mul/div cores; fails for n outside [-38, 38]. |
| `12EE` | `Mul10` (`1590E`) | mantissa * 10 with carry out (overflow flag). |
| `141B` | `ValReal(s) -> (value, code)` | wrapper. |
| `1178`, `122C`, `0F5D` | `ValReal` core, digit run, signed-int exponent (`15798`, `15844`, `1557D`) | parse. |

**Str rules** (core `0FF5`):
- Digits: e = ((exp - 0x80) * 0x4D + 5) >> 8 (signed high byte; -0x27 becomes -0x26). x is scaled by 10^-e with `Pow10Scale`; if the exponent byte is below 0x81 it is multiplied by 10 once more and e decreases. Then 12 digits come from the mantissa shifted right by 0x84 - exp bits (44-bit fraction, truncated, so the last digits are the original's, not exact decimal). A Rust port must use `Real48::mul`/`div` for the scaling, never `f64`.
- Rounding: keep `si = decimals + e + 1` digits (exponent form: `-decimals`), `si < 0` gives "0", `si > 11` is 11; round half up on the next digit (`>= '5'`), carry up the digits; a carry out of the first digit gives "1" and e + 1. So `Str(0.5:1:0) = "1"`, `Str(9.995:1:2) = "10.00"`.
- Fixed (`decimals >= 0`): `-` if the sign bit is set (also for `-0.001:1:2`, giving `-0.00`, and for signed zero); integer part is one `0` if e < 0, else e + 1 digits (missing ones are `0`); if decimals > 0, `.` then `min(-1 - e, decimals)` zeros, then digits, zero-padded. decimals 0 has no point.
- Exponent form (`decimals < 0`): the wrapper sets `d = min(6 - width, -2)`, the core clamps to -11. First char is ` ` or `-` (not empty for positives), 1 digit, `.`, then `-d - 1` digits, `E`, `+` or `-`, two digits of |e|. So `Str(x:17:-1)` is `" 1.0000000000E+15"` (17 chars, `E` at position 14 for positives, 15 for negatives); width 17 and decimals -1 is what `FormatMoney` uses (rule 24).
- The `-1` is the Pascal marker only; the digit count comes from the width.

**ValReal rules** (core `1178`, wrapper `141B`):
- Wrapper skips leading spaces only (`0x20`). Core: optional one of ` `, `+`, `-`; digits accumulate as acc = acc * 10 + d with Real48 ops (`Mul10` then `add`; a `Mul10` carry is an error); `.` and fraction digits (each counted as 10^-1); `E` or `e` then a signed Integer; scale by 10^(exp - fraction digits) with `Pow10Scale`, which fails outside [-38, 38]; the exponent itself must lie in (-64, 64); `-` sets the sign only if the value is not zero.
- Bad input: the result is 0.0 and `code` = the 1-based position of the byte where the parse stopped (trailing garbage, e.g. `12x` gives 3; a failed scaling restores the position of the number's end). The exact position on each failure path comes from the executed listing, not from my reading. In Rust: `Result<Real48, ValError { position }>`, with position equal to the Pascal `code`.
- Looks like faults of the original (to be confirmed by the vectors, R18 = reproduce): `.` and `.e5` seem to be accepted as 0 (no digit required); `+` or `-` alone; an empty string is accepted as 0 (wrapper `jcxz`). The vectors decide; I will list the confirmed ones in the PR.
- "`Val` accepts what `ReadRealInRange` accepts": `ReadReal` (`0DB6:0234`) is ReadLn + `ValReal`, repeating while `code != 0`; `ReadRealInRange` then compares with `RealCmp`. So the test is: every string `ValReal` takes (`code = 0`) is accepted and the rest rejected; range is RealCmp of the result (RL1), not RL2.

**Vectors** (new script `remake/domain/tests/gen/str_val_emu.py`, RL1's file untouched; output `remake/domain/tests/str_val_vectors.txt`, committed; tests never run Python):
- The script loads `rtl_emu.py` by path (`-I` drops the script's directory from `sys.path`) and reuses `Cpu`, `decode`, `COND`, `ERR`. RL1's `run()` is one loop that aborts on unknown instructions, so the script adds its own loop for the missing ones: `les`, `lds`, `stosb/w`, `rep movsb/stosb/stosw`, `lea`, `jcxz`, `cld`, `imul`, `idiv`, `cwde`, an overflow flag with `jl/jle/jg/jge`, segment pushes. Memory: ES, DS and SS are one array (every buffer is on the stack), so `es:` needs no change. Acceptance: a refactored loop must reproduce all 2,297 lines of `rtl_vectors.txt` byte for byte, else the new loop is wrong.
- StrReal runs through the wrapper `13B8` (frame built as the game builds it). Sets: panel values 43375, 8.0, 4.0, -9001.29, 0.0 and signed zero, 1e-5; every (width, decimals) pair the game uses (all `Str(x:w:d)` in `re/decomp/*.pas`, among them 6:0, 6:3, 17:-1, 1:2, 2:1, 2:0, 0:1) plus a grid decimals -13..13 x width 0..20; rounding carries (0.5, 9.995, 99999.5, 0.0004 at 1:3); maxlen below the text; the thresholds 1.0E6, 1.0E9, 1.0E12, 1.0E15, each with its neighbours (mantissa +-1) at 6:0, 6:3, 17:-1; exponents 0x01 and 0xFF; about 1,500 random values. Format: `strreal <hex6> <w> <d> <maxlen> <text as hex>` or `E<code>`.
- ValReal through `141B`: strings from the grammar above and its breaks (every failure path of the core, empty, spaces only, `.`, `1.`, `.5`, `1e`, `1e+`, `1e64`, `1e-64`, `1e40`, `1e-40`, `1e39`, 30 digits, 255 bytes, tabs, a lowercase `e`, trailing space), the strings of the game's screens (`1`, `1.0E29`, `9.99999999999859E26`, `100`, `-5`), plus about 1,500 random strings. Format: `valreal <string hex> <value hex6 | -> <code>`.
- Rust: a vector test beside `tests/real48.rs` (`tests/real48_text.rs`) reads both files with `include_str!` and compares every line.

**Tests, red first** (each written before the code, run once failing for the right reason, e.g. a stub returning an empty string, quoted in the PR):
1. `FormatMoney` thresholds, as `Str` outputs that `FormatMoney` rule 24 consumes: 1.0E6 at `6:3` and the value below it (999999) at `6:0`; 1.0E9 and 1.0E12 at `6:3`; 1.0E15 at `17:-1` (`" 1.0000000000E+15"`, `Pos('E') = 14`), and its negative (15). Each named after the threshold and the rule. I do not write `FormatMoney` itself (UC4/UC6, `money.rs`).
2. Screen 14: 43375 at `6:0` is `" 43375"` (checklist S1); 8.0 and 4.0 at `2:1`; -9001.29 at `6:0` is `" -9001"` (S11 «-  9001 Гробль»); `Str(x:0:1)`, `Str(x:6:0)` widths and rounding.
3. Val: the accepted and rejected strings with positions; every vector line.
4. A Rust-side invariant: `str_real` never panics for any input and any width/decimals (the clamps).
Standards: S1/S2 no I/O, no `f64` in the paths; a small `Digits` value, `format_fixed` and `format_exponent` as separate functions; each magic constant named with its address; every function doc cites its address (R13 notation).

**Questions**
- Q1 (mismatch): `re/asm/1462.asm` ends at `158F1` (the listing stops inside the table at `12B2`). The Str/Val wrappers, `Mul10` and `ValReal` are not in the pinned listing; I read them with capstone from `re/image.bin`. Extending `tools/regen.sh` (and its sha256) is outside my approved writes. May I do it, or does the CTO? Without it, the design cannot cite listing lines.
- Q2 (mismatch): the issue's wording "Str(x:0:1)" has no `FormatMoney` use in the tree (`0:1` I found only in dc4); the pairs actually used are above. I test both.
- Q3: the table at `1462:12B2` (powers of ten, 6 bytes each) is data the Rust code must hold. Is a copy in `real48_text.rs`, with the vector test pinning it, acceptable (it is an original constant, not a game rule)?
- Q4: error type. Runtime errors inside scaling (`E205`) are unreachable in my reading for exponents in [-38, 38]; I return `Result<_, Real48Error>` from `str_real` like RL1, and the random vectors check that none occurs. Say if you prefer a panic-free total function.
- Q5: R18 faults. If `.`, an empty string or a bare sign are accepted as 0, I reproduce them and add a line to `spec/departures.md` or the spec? That file is outside the approved writes.
- Q6: the one-line `rtl.md:126` weak points: after RL2 I will strike `StrReal` and `ValReal` from open question 3 (outside approved writes; propose to do it in the PR together with KOM-114's strike of `RealCmp`/`LongToReal`).
- Q7: scale. The emulator extension is the larger part of the task (about 15 instructions, one new interpreter loop); estimate 1 agent-day, vectors included. Not yet proved end to end: I did not run `0FF5` in the emulator.

— implementer agent

### 2026-11-23 — coordinator (R21): answers to the design note
- Q1: this task extends tools/regen.sh so that 1462.asm covers the whole SYSTEM segment (Str/Val and the powers-of-ten table), and re-pins its sha256 (approved write). The port is read from the pinned listing.
- Q2: test the pairs the game uses plus the issue's case.
- Q3: a copy of the powers-of-ten table in real48_text.rs, pinned by the vector test.
- Q4: Result<_, Real48Error>, no panics.
- Q5: faults the vectors confirm (`.`, a bare sign, "" accepted as 0) are reproduced (R18), marked in the cited rule file, and added to spec/departures.md's review list (approved writes).
- Q6: strike StrReal/ValReal and KOM-114's RealCmp/LongToReal from rtl.md's weak points in this PR, and note it on KOM-114.
- Q7: the emulator extension must reproduce all 2,297 rtl_vectors lines byte for byte.

### 2026-11-23 — coordinator (R21): Hunt 13 F1 folded into this task
disasm.py emits the segment's known data ranges (at least the powers-of-ten table) as data and resumes after them. It fails loudly if decoding stops before the requested end, and it prints cbw/cwd. The 0ED6 self-check is re-verified. All changed listing digests are re-pinned and named in the PR (approved writes).

### 2026-11-23 — coordinator (R21): fix round 1
- B1: Pos('E') is always 14 (the sign shares the leading cell, 1462:10A1). The PR text and the test comment are fixed, and spec/bank.md rule 24 says the `pos < 10` branch is dead (approved write).
- B2: val_real rejects input over 255 bytes with a ValError (or counts in usize); tests use 40,000 and 255 bytes.
- The comments, departures attribution and emulator cleanups are fixed, and `str_val_emu.py --check` is added to build-process § Checks (approved write).
- Follow-up: F-6 also lets casino AskBet take `.` as a bet of 0. Record it with the casino spec when that task comes.
