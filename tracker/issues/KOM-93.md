# KOM-93 — RL1 — Real48 number type in the domain

- **Status:** Done
- **Wave:** 2
- **Depends on:** KOM-58 (SK1)
- **Branch:** `kom-93-rl1-real48-number-type-in-the-domain`
- **Source:** DR-2 revision 3 § 4, task RL1, approved by R26 (2026-11-23)

## What it builds

`Real48` in `domain`: byte constructor, `to_f64`, add, subtract, multiply (`u128`), divide, compare, `Round`, `Sqr`, `Ln`, `LongToReal`, as the RTL does.

### Spec rules it implements

`docs/architecture.md` § 2; `re/decomp/rtl.md` (`Ln` `1462:0B66`, `LongToReal` `1462:09B8`, the other Real routines).

### Test cases (DR-2's text; no criterion added or dropped)

1. The six rows of `test-strategy.md` § 6.3.
2. Each operation against values decoded by `tools/real48.py`.
3. `Ln` and `Sqr` on the game-start BC formula (`bank.md` 20).
4. `Random(n) + k` through `LongToReal`.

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

- `remake/domain/src/real48.rs`, `remake/domain/src/lib.rs`, `remake/domain/tests/**`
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

### 2026-11-22 — implementer agent (design)

**Pre-flight.** Matches the tree, with three path mismatches: (1) `re/asm/1462.asm` does not exist (`tools/regen.sh` writes only 0000, 05d0, 0ab6, 0db6, 13f2); I disassembled SYSTEM straight from `re/image.bin` at lin `14620+off` with capstone (one-off, not committed). (2) the RTL table is `re/decomp/rtl.md`, not `re/rtl.md`. (3) "bank.md 20" is `spec/bank.md` rule 20. Real routines are `1462:068A..09CB` and `0B66..0BEA`, helpers `09DE..` and `0DE7`.

**Files.** `remake/domain/src/real48.rs` (new; `pub mod real48;` in `lib.rs`); `remake/domain/tests/real48.rs`. `no_std`, no floats in any arithmetic path; `to_f64` is the only f64 and is used by tests and display only. Type: `Real48 { b: [u8; 6] }`, `Copy`, `Eq` on bytes, plus `from_regs(ax,bx,dx)` and `from_bytes`. Overflow and invalid are `Result<_, Real48Error>` (`Overflow` = rtl error 205, `DivZero` = 200, `Invalid` = 207), never panics.

**Operations and listing source** (working form: 40-bit mantissa with hidden bit in `dx:bx:ah`, `al` = guard byte; I port the 16-bit steps on a `u64`/`u128`):
- `add` `1462:0992` -> core `068E`. `cl==0` returns a; `al==0` returns b; exponent gap >= 0x28 returns the larger-exponent operand unchanged; the smaller is shifted right (bits lost go through `al`, no sticky bit); same signs add, else subtract and renormalise by left shifts (`0740`-`074C`, each `dec cl`; exponent hitting 0 gives zero at `084F`). Exact-zero result gives all-zero bytes.
- `sub` `0998` -> `068A`: `xor di,8000h` (flip b's sign) then add. Core order: a is the first operand.
- `mul` `09A4` -> `0751`. Either exponent 0 gives zero (`074E`). Product sign = xor, exponent = ea+eb-0x80 (+1 later if no renormalise). 40x40-bit product (my `u128`) takes the high 40 bits; the listing computes partial products, dropping low terms in the general path (`07A7`-`081B`), so I will port its exact partial-product set, not a full product, and prove it by exhaustive-style random cross-check against a full `u128` product (they may differ in the last bit: that is the point to settle). Normalise by 0 or 1 left shift (`0825`-`082F`).
- `sqr` `099E`: copy to `cx:si:di`, fall into `mul`.
- `div` `09AA` -> `0856`: divisor exponent 0 -> error 200; dividend exponent 0 -> zero. Restoring long division, 8-bit by 40-bit steps in `0877`-`08A8`, quotient in `dx:bx:ax`, then `not`/`xor` (`08B6`-`08C5`) and exponent `+0x8080`, joins the common tail `0834`.
- `cmp` `09B4` -> `08CD`: different signs: negative < positive (zero's sign bit is 0 as stored); both negative inverts; equal needs equal exponent, mantissa and (exp != 0). Returns `Ordering`; zero with a nonzero sign byte or exponent 0 with junk mantissa handled as the listing does (`08E8`).
- `from_i32` (`LongToReal`) `09B8` -> `08F7`: 0 gives zero; magnitude normalised from exponent 0xA0 (32 bits) down, sign into bit 7 of `dh`; exact, no rounding.
- `round` `09C4`/`trunc` `09BC` -> `0936`: exponent `ex`; shift count `0x9F-ex`; `ex>0x9F` or count>0x1F gives overflow flag (`098B`, error 207); count 0x20 and above gives 0; Round adds 1 to magnitude when the last bit shifted out was 1 (`096D`-`0979`: ties away from zero), Trunc does not; result > 2^31-1 magnitude gives 207 (`js 098B`). `trunc` is not used by the game, kept as it costs a flag (rtl.md open question 2).
- `ln` `0B66`: x<=0 (exp 0 or sign set) gives 207. Algorithm: e = exp-0x81; m = mantissa in [1,2) scaled by `1/sqrt2` (`80FB33F30435` = 0.70710678...) ... s = (m-1)/(m+1) via `09DE`/`068E`/`0856`, then `0DE7` (`s*s` polynomial of 6 coefficients at `0BEB`: 1/13, 1/11, 1/9, 1/7, 1/5, 1/3, decoded and checked), plus `0.5*ln2`-style constants (`1/sqrt2`, `0.34657359...`, `ln2`) and `LongToReal(e)*ln2`; final `al<0x67` gives zero. I will port instruction for instruction using only the above primitives, so Ln is exact because the primitives are.

**Rounding rules** (all from the listing, none assumed): add/mul/div round by adding 0x80 to the guard byte `al` (`06FB`, `0834`), i.e. half-up on the 8 guard bits, carry out of `dx` renormalises with `rcr` and `inc cl`; no sticky, no round-to-even; add's alignment shift truncates. `Round` is ties away from zero; `Trunc` toward zero.

**Bit-exactness proof.** (1) The six rows of `test-strategy.md` § 6.3, plus dc7.pas 112/123/235 (all `84 0 2000`). (2) Each op vs `tools/real48.py`: decoded operands; since `real48.py` decodes only, I add expected results from an independent exact-rational Python model of the listing (own script, committed under `tests/` data as a table of hex triples, generated once and pinned, not at test time). (3) Round-trips: `from_i32` then `round` is identity over a spread of i32 incl. +-1, 2^31-1, -2^31; `to_f64` on all bytes decodes as `real48.py` does. (4) Edges: zero (exp 0, mantissa junk ignored), sign flips, add of x and -x gives 0, exponent gap 0x27/0x28, mul overflow (exp 0xFF) and underflow to zero, div by zero (200) and 0/x, `Round` at .5 / -.5 / 2^31 / out of range, `Ln` of 0, negative, 1.0 (gives 0), tiny. "Denormal": Real48 has none; exp 0 is zero and an underflow gives zero (`084F`), tested. (5) Game: `Sqr(Ln(x)/3.0)` for the BC formula (spec/bank.md 20 and 19, `x = r*50000+50000`) and `Random(n)+k` via `from_i32` and `add`, against fixed hex triples.

**Needs a stand recording.** Pure arithmetic needs none. But expected values for `Ln`, `Sqr`, `mul`, `div` in (2) come from my model, which is not independent of my reading of the listing. For an independent anchor I need recorded game values: the BC figure shown after game start (`oil_price_bc` as «BC:», `0000:1923`) for a known seed with scripted player state, and one Real that passes through `RealDiv` (e.g. the hospital charge X/…). Ask QA for one run with seed `78563412` showing BC at day 1 (probably existing `bank-seed-78563412-aligned` after KOM-95). Without it, Ln/Div exactness rests on the disassembly only.

**Test list** (about 40): Real48 test rows 1-6; ops 2-5 table cases (add, sub, mul, div, cmp, sqr) with golden triples; `from_i32` edges; `round`/`trunc` edges; Ln table plus BC formula; `Random(n)+k`; error cases 200/205/207; no_std checks 1-6 (`tools/check_arch.sh`) and `cargo test --workspace`.

**Open questions.**
1. Mul partial products (`07A7`-`081B`) may differ from a full 40x40 product in the last bit: DR-2 says "multiply (`u128`)". I will test both and port the listing if they differ, and record that in the PR. OK?
2. `re/asm/1462.asm` is missing: may I add `1462` to `tools/regen.sh` (outside approved writes) or keep the RTL listing out of the tree? I assume the latter and cite lin addresses.
3. Is a stand recording for BC (above) wanted before the PR, or is a post-merge follow-up acceptable?
4. `Real48Error` type name and `Result` returns for overflow are my choice; the original raises a runtime error and halts.

— implementer agent

### 2026-11-23 — implementer agent (build)

Built as approved; PR in `tracker/prs/PR-93.md`. DR-2's wording "multiply (`u128`)" is superseded by the listing: the original multiplies by a full 40 x 40 product only when neither mantissa has zero low 24 bits; otherwise (`1462:0773`-`0788`) it drops part of one partial product, and the result differs from the full product in the last mantissa bit in about 3 of 10 such cases (example `88000000338b * 7645cfed923f`: listing `7dd5c9e255d0`, full product `7dd6c9e255d0`). The remake keeps the listing's result; `fast_multiply_keeps_the_listings_result` pins it. Also done by answer: `1462.asm` added to `tools/regen.sh` with its digest; one line in `spec/departures.md` (error reporting); KOM-95 comment about the stand values.

— implementer agent

### 2026-11-23 — coordinator (R21): answers to the design note (recorded after merge, KOM-114)
1. Port the listing's multiply exactly. If it differs from a full 40×40 product in the last bit, the listing wins; DR-2's "u128" wording is superseded.
2. Add 1462 (SYSTEM) to tools/regen.sh, with its asm digest pinned. This widens the approved writes by that file.
3. No stand anchor is needed for this PR. The model-derived vectors are marked as such, and KOM-95 (ST3) dumps oil_price_bc and one RealDiv value.
4. Real48Error returned as Result. spec/departures.md gets one line (original halts with 200/205/207). This widens the approved writes by that file.
