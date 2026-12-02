# KOM-96 — RN1 — Rolls, RandomSource and the original LCG

- **Status:** Done
- **Wave:** 3
- **Depends on:** KOM-93 (RL1), KOM-94 (PT1)
- **Branch:** `kom-96-rn1-rolls-randomsource-and-the-original-lcg`
- **Source:** DR-2 revision 3 § 4, task RN1, approved by R26 (2026-11-23)

## What it builds

`Rolls` in `domain`, `RandomSource` in `app`, and the original LCG in `adapter-random`.

### Spec rules it implements

`test-strategy.md` § 3; `re/decomp/rtl.md` (`1462:0E4F`, `1462:0E65`); `departures.md` Clock seed.

### Test cases (DR-2's text; no criterion added or dropped)

1. From `12345678h` the seeds `CB5B9059h`, `79FFB5BEh`, `D9A484B7h`.
2. `Random(15) = 1` and `Random(7) = 3`.
3. `RandomReal` about 0.794 as exact Real48.
4. `Random(0) = 0`.
5. The scripted fake fails on an extra draw and on an unused one.

## Traces to (M2, quoted from `tracker/milestones/M2.md`)

- **S2.2** — `adapter-random` seeded with `12345678h` gives the seeds `CB5B9059h`, `79FFB5BEh`, `D9A484B7h` in that order, and `Random(15) = 1` and `Random(7) = 3` on the last two.
- **S3** — Every rule DR-2 § 4 assigns to a skeleton task has a unit test with fakes that cites the rule; every test that draws uses the scripted `Rolls` fake (S3.1). Game start makes the draws of § Game start in order and no others (S3.2). The first month end and year end make the draws of rules 14 to 17 in order, with the charges skipped (S3.3).

## Rulings and contracts to respect

- R1, R20 — process: one issue → one branch → `tracker/prs/PR-<n>.md`; commits as `<role> agent <role>@commers.local`
- R22 item 4, R23 — code: design note, two-lens review rounds, each lens a separate reviewer; hunts every 3 merges (R9)
- R16, R18 — improvements that keep core gameplay need no ruling; faults of the original stay reproduced
- R24 — this Mac is the only build target
- R26 — this task is filed exactly as DR-2 § 4 states it; a criterion it seems to lack is a question in a comment here, not extra work
- `docs/architecture.md` (layers, ports, § 9 checks), `docs/test-strategy.md`, `standards` S1, S2, S4, S5
- `spec/departures.md` Clock seed — seed injected at the `0AB6:0C42` point

## Approved writes

- `remake/domain/src/rolls.rs`, `remake/domain/tests/support/**`, `remake/app/src/ports/random.rs`, `remake/adapter-random/**`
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

Pre-flight: tree at 9d60f8a, worktree and branch cut, `tools/regen.sh` run (1462.asm OK). RL1 (`domain::real48`) and PT1 (`app::ports`, which names RN1 as pending) are on main. `adapter-random/src/lib.rs` is empty. The issue matches the tree, with the four mismatches below.

**Changes, file by file**
- `remake/domain/src/rolls.rs` (+ `pub mod rolls` in `lib.rs`, no_std): `trait Rolls { fn random(&mut self, n: u16) -> u16; fn random_real(&mut self) -> Real48; }`, and nothing else. architecture.md § 2 and § 8 keep every implementation out of the domain. The LCG goes in `adapter-random`; the task text "LCG in domain" and the issue disagree (Q1).
- `remake/app/src/ports/random.rs` (+ `mod.rs` line): `pub trait RandomSource: Rolls {}` with `impl<T: Rolls> RandomSource for T {}`, so one scripted fake serves the domain and the use-case tests (Q2).
- `remake/adapter-random/src/lib.rs`: `OriginalRandom { seed: u32 }`, `new(seed)`, one private `step()` (`seed := seed * 0x08088405 + 1`, wrapping). `random(n)`: step, then `(seed >> 16) % n`, 0 when n = 0 (`1462:0E4F`-`0E62`: `xor ax,ax`; `or bx,bx; je`; `div bx`). `random_real()`: step, then build the Real48 (below). `no_std` is not needed there.
- `remake/domain/tests/support/scripted_rolls.rs`: `ScriptedRolls::new(&[Draw])`, `Draw::Random { n, value }` and `Draw::Real(Real48)` (KOM-79 QUAL 4). Panics on: an extra draw, a different method, a different n, `value >= n` (when n = 0, only 0 is valid). `finish()` panics on unused entries. `Drop` calls it unless the thread is already panicking, so a test cannot forget it.
- `remake/adapter-random/tests/`: `lcg.rs` and `vectors.txt` (Q3 on the generator).

**RandomReal, traced from the listing** (linear = 14620h + offset; `re/asm/1462.asm`)
- `1462:0E65` (15485) calls the step at `1462:0E9E` (154BE), which leaves the new seed with the low word in AX and the high word in DX (`mov [1D08],ax; mov [1D0A],dx` at 154EC-154EF).
- 15488 `xchg bx,ax`: BX = low word, DX = high word. 15489 `mov ax,0080h` makes AL = 80h the exponent and AH = 0. 1548C `mov cx,32`.
- 1548F-1549A loop: if bit 7 of DH is set, leave. Otherwise `shl bx,1; rcl dx,1; dec al; loop` (shift the 32-bit seed left, exponent down by 1).
- 1549C: after 32 shifts, which only a zero seed reaches, `xor al,al` gives exponent 0, so the value is ZERO.
- 1549E `and dh,7Fh` clears bit 31, which is the hidden leading 1, so the sign is positive. `retf` returns AX = exp and m0 (always 0), BX = m1 m2, DX = m3 m4.
- So with k the shift count, `Real48::from_regs(0x0080 - k, (seed << k) low word, ((seed << k) >> 16) & 0x7FFF)`, and the value is seed / 2^32 exactly (32-bit mantissa, low byte 0).
- Checks: `CB5B9059h` has k = 0 and gives bytes `80 00 59 90 5B 4B` = 0.7945, which matches the "about 0.794" of DR-2. Seed 0 gives ZERO.
- The unsigned seed (not signed) is used because DH bit 7 is tested before the shift.
- This closes rtl.md open question 3's `RandomReal` (the update to rtl.md goes in with the PR if the writes list allows, Q4).

**Tests, each shown red first** (`todo!()` stubs make them fail, then the code goes in)
1. Seeds from `12345678h`: `CB5B9059h`, `79FFB5BEh`, `D9A484B7h` after `random_real()`, `random(15)`, `random(7)`, with results 1 and 3 (S2.2).
2. `random(0) = 0` still advances the seed. `random(1)` always returns 0.
3. `random_real()` from `12345678h` is exactly `800059905B4B`. Seed 0 gives ZERO, the lone-bit seed 1 gives exp 0x60, and `Real48::to_f64` is about 0.794.
4. Vectors: `adapter-random/tests/vectors.txt` is generated by running `1462:0E4F` and `1462:0E65` in the RL1 interpreter, with DS memory and `div` added (Q3), over about 300 seeds and n values (edge cases: 0, 1, 15, 65535; seeds 0, FFFFFFFF, one-bit). It checks the new seed and the result per draw.
5. Game start chain (S3.2 groundwork): the adapter steps 76 draws from `12345678h` with the (method, n) table of `spec/turn-calendar.md` § Game start and `market.md` 11-14, and must give: BC 0.88500 (draw 6), land 244 (draw 4, per the money sum), Random(50)=34, Random(150)=27, Random(20000)=2879 (draws 37-39, money 43375), land 230 and oil 16 (draws 70-74), month 12 and day 14 (draws 75-76), the fees 8.0% and 4.0% (draws 2-3), and credit 9 and debt 7 at the first month end (draw 77+, rule 17). The test count is checked against 75 draws after the welcome draw, plus a step 77 check.
6. `ScriptedRolls`: tests for extra draw, wrong method, wrong n, value >= n, unused entries at `finish()` (5 `#[should_panic]`, plus one passing script, each red before the fake is written).

**Facts and sources**
- LCG and Random: test-strategy § 3; `rtl.md` (`1462:0E4F`, step `0E9E`-`0ED3`); the listing bytes above.
- Seeds 1-3: test-strategy § 3, confirmed by screen 14 (house 8.0%, land 4.0%) and by hand: 0x79FF mod 15 = 1, 0xD9A4 mod 7 = 3.
- 75 draws at 21 sites: `turn-calendar.md` § Game start. Seed injected at the `0AB6:0C42` point: `departures.md` Clock seed.

**Questions and mismatches**
- Q1: the brief puts the LCG in domain (no_std). architecture.md § 2/§ 8/§ 9 and the issue put it in `adapter-random`. I follow the architecture. Confirm.
- Q2: the scripted fake sits in `domain/tests/support/**` (approved), but the use-case tests of UC1+ in `app/tests/` need a `RandomSource` fake, and `app/tests/support/**` is not on the approved list. The blanket impl plus a `#[path]` include avoids a second copy. Confirm, or allow a copy.
- Q3: `rtl_emu.py` (RL1) cannot run Random as it is. It has no DS memory (`put` asserts `seg == 'ss'`), no `div`, and it runs `game()` and `main()` at import. Writes needed: a `__main__` guard plus DS memory and `div`, in `remake/domain/tests/gen/rtl_emu.py` (outside the list), or a new `remake/adapter-random/tests/gen/rand_emu.py` that reuses it by `exec`. I propose the new file, with no edit to RL1's. Confirm. KOM-114 touches the same file, so a merge conflict is avoided.
- Q4: `re/decomp/rtl.md` open question 3 is outside the writes list. Either allow the strike of `RandomReal` there (and in KOM-114's item), or I leave it to KOM-114.
- Q5: n for draws 42-69 (28 draws) comes from `market.md` 11-14, which UC2 owns. The chain test (item 5) takes them from there and checks the end values (draws 70-76). If they are wrong, the checkpoints at 70-76 fail. Confirm that this belongs in RN1, or the test stops at draw 41 plus a jump to the known seed at draw 70.
- The issue's test case 3 reads "about 0.794 as exact Real48". I read it as the bytes `800059905B4B` (above) and no extra criterion.

— implementer agent

### 2026-11-23 — coordinator (R21): answers to the design note
1. The LCG lives in adapter-random and the Rolls trait in domain, as docs/architecture.md says.
2. A small scripted RandomSource fake goes in app/tests/support (approved write). No blanket impl and no #[path] include. Both fakes fail on an extra draw and check the method and N.
3. remake/adapter-random/tests/gen/rand_emu.py reuses rtl_emu.py without editing it. The vectors are committed, and tests never run Python.
4. The rtl.md update stays in KOM-114.
5. RN1 checks n-specific draws through draw 41, plus a raw seed-stream test for steps 1–76 from 12345678h. Draws 42–76 with their n belong to UC2 and UC3.
