# DR-1 — How M1 is built, the remake's language, the stand, and where tooling lives

**Status: Draft, revision 4, 2026-11-22.** Waits for the architect's round-3 check of N1 and N2,
then Gate 1. The CTO recommends; the owner decides. Nothing in here is decided until a ruling in
`tracker/rulings.md` says so.

Revision history: revision 1 (2026-11-22, first draft); revision 2 (2026-11-22, R4 and R5);
revision 3 (2026-11-22, the architect's round-1 challenge and R6); revision 4 (2026-11-22, R7 and
the architect's round-2 challenge).

## Revision 4 — what changed and why (R7, architect round 2)

- **R7 is carried out (N1, accepted).** AR1 now also writes `spec/departures.md` in `project-rules`
  Value 1's form. It holds one entry for each 1991-limit behaviour the plan touches: clock seeding (F6),
  each clock use F11 (a)–(d), CP866 and Unicode, the 80×25 grid and box widths, terminal or own window,
  and number representation. Each entry says whether the remake reproduces the behaviour or departs
  from it. AR1 asks the owner where it cannot show that the core gameplay is unchanged (§ 7).
  § 7 no longer decides that the remake reproduces the tick. It now cites R7, and it gives my reading
  as an input to AR1 (new fact F13: the tick is the game's day cycle). AR1 moves to wave 3, because
  it must read the decompiled tick and pause code first. AR2 says how golden scenarios handle each
  departure that touches the `Random` stream (S-6).
- **Decisions B and C re-checked under R7. Neither changes** (§ 4 and § 5 say why). Requirement 5 is
  loosened to what R7 allows, and B gains one reopen condition for an own window. C records a
  reference, and R7 does not apply to a reference.
- **Decision D has one threshold (N2, accepted).** A Python tool may be extended inside the job it
  already does. A new job is a new tool, and a new tool is a crate. The "about a day" size bar is
  gone. RE1 stays in `annotate.py` and drops the two lists that would have been a new job. GL1's
  check is a single command in § Checks.
- **Non-blocking items.** § 4 no longer charges C# alone with needing a Windows machine. ST0 runs the
  fifth check with fixed emulator cycles. § 2 and the inputs line cite R7.
- **Count and path.** Still **34 tasks**. The critical path is unchanged: **6 agent-days after Gate
  1**, or 7–9 if a decompile task overruns. AR1 and AR2 move off wave 2, but they still have slack.

## Revision 3 — what changed and why (architect round 1, R6)

- **The game runs on the wall clock (architect R1, accepted, and wider than raised).** New fact F11:
  the game's calendar ticks on real seconds (`0000:11EC`), the F10 pause screen draws random numbers
  for as long as it runs (`0000:585D`), and elapsed real time is kept (`0000:0A83`, `0DB6:1A08`).
  Decision C's requirement 4 becomes: control the DOS clock and date, and the seed. St0 (now ST0)
  gets a fifth check, the DOS-side fallback becomes a virtual clock, and the architecture task names
  a clock port. Decision C itself is unchanged.
- **Decision B's deciding reason was overstated (architect F1, accepted).** Go's spec forbids import
  cycles, and `no_std` still allows `extern crate std`. All three options need one check a diff could
  weaken. Re-weighed in § 4: **Rust is still recommended, but as a close call**, decided by
  requirement 3 and the smallest check, against C#'s lead on requirement 7. The owner's real choice
  is stated there.
- **Decision D changes to D2 (architect T-1, accepted).** Revision 2's reason for D1, "two Real48
  implementations", confused decoding (what `real48.py` does) with Real48 arithmetic (what M2 needs
  whatever D says). Without it, D1 spends a task and a byte-identity risk on no M1 criterion. **W1's
  port and P1 are dropped**; the Rust workspace is now created by the first task that needs it (FMT1).
- **S3.1 and S1.2 gaps closed (architect F2, accepted).** RE2 (was T3) writes contracts for every
  Crt, System and Dos routine the game calls. RE1 (was T2) adds the `disasm.py` self-check.
- **`proc_19ce` is split at its arm edges, not by line count (architect R2, accepted in its
  conclusion, with one correction).** New fact F12: the procedure is a chain of independent arms
  that all exit to one epilogue, so it has edges to cut at. The critical path now says it waits
  for **all** decompile tasks.
- **Translation follows R6.** TR2–TR4 and the glossary load the `ukrainian` skill as `standards` S6
  binds it. TR1 records the speaker of each string so the translator can apply ти/Ви.
- **Task sizes and IDs.** SP1 and CL2 are split (SP5, CL3). Tasks are renamed so no task ID equals a
  fact or option ID (mapping in § 9). The task count stays **34**: W1 and P1 out, SP5 and CL3 in. The
  critical path is **6 agent-days after Gate 1 if every decompile task fits its day**, and 7–9 if
  one of them does not (R-a).

**Inputs for this record:** `binding.md`, `docs/rules/` (organization-rules, project-rules incl.
Values, build-process, standards incl. S6 as amended by R6), `docs/component-versions.md`,
`tracker/README.md`, `tracker/rulings.md` (R1–R7), `tracker/milestones/M1.md`, `tools/*`,
`re/asm/*.asm`, `re/DECOMPILING.md`, and the architect's round-1 and round-2 challenges below.
`docs/architecture.md` and `spec/` are still gaps (binding), so no earlier architecture binds this record.

---

## 1 · Context and problem

M1 (approved, R3) asks for seven stories: a reproducible reverse-engineering base (S1), the
original running on a stand (S2), decompiled game logic (S3), file formats (S4), a behaviour
specification (S5), a Ukrainian catalogue (S6), and the remake's architecture (S7). No platform
build (R2). This record decides how the work is split and ordered (A), which language the remake
uses (B, S7.1), which emulator the stand uses (C, R4), and where tooling lives (D, R5.2).

### Facts about the material (*run* on 2026-11-22 unless marked; F1–F9 in revision 1, F10 in revision 2, F11–F12 in revision 3, F13 in revision 4)

`seg:off` is a segment:offset address in the original. "Linear" is the offset in `re/image.bin`, and
it is what the listings `re/asm/<seg>.asm` print in their first column.

| # | fact | how it was obtained |
|---|---|---|
| F1 | `re/image.bin` sha256 is `bdd87d78…f27b`, matching S1.1. `regen.sh` prints the hash but **does not fail on a mismatch**. | *run*: `shasum -a 256 re/image.bin`; read `tools/regen.sh` |
| F2 | Listings and procedures, as `annotate.py` detects them (prologue `55 89 e5` only): MAIN 8,145 lines / 19 procs; U05D0 6,411 / 4; U0AB6 4,968 / 8; U0DB6 8,873 / 56; U13F2 136 / 0 (its routines use another prologue encoding). | *run*: `wc -l`, `grep -c '^; ----'` on `re/asm/*.asm` |
| F3 | **Procedure detection is incomplete and data is decoded as code.** `U05D0.proc_19ce` is 5,152 lines with one `retf` at its end. `U0AB6.proc_1c3a` returns at `0cbba` (line 421 of 2,422). The 4,000 bytes from `0AB6:205B` to the segment's end are a text-screen image (character/attribute pairs) that `proc_084d` copies at `0AB6:0866` (the architect's check, round 1). | *run*: `awk`/`grep` over the listings |
| F4 | 519 inline string literals are referenced by code (`str_*`: MAIN 155, U05D0 164, U0AB6 46, U0DB6 154). Strings outside this pattern (DS typed constants, *reasoned*) were not counted. | *run*: `grep -c ' str_'` |
| F5 | 88 distinct far-call targets have no name: SYSTEM 32, CRT 12, U0DB6 34, U0AB6 5, U13F2 3, U05D0 2 (S1.3). With the named ones, game code calls 70 distinct Crt, System and U13F2 routines (Crt 14, System 53, U13F2 3). | *run*: `grep -ho 'lcall <unit>.proc_…' \| sort -u`; revision 3: `grep -hoiE 'lcall (system\|crt\|u13f2)\.…' \| sort -u` |
| F6 | **The game seeds its generator from the DOS clock.** `SYSTEM.proc_0ed6` (linear `154f6`) is `mov ah,2Ch; int 21h; mov [1d08],cx; mov [1d0a],dx; retf`, i.e. TP `Randomize`, called at `0AB6:0861` and `0AB6:0C42`. The seed step at `1462:0E9E` is consistent with `seed := seed * 0x08088405 + 1` (*reasoned* from the listing). | *run*: `tools/disasm.py` over `154be–154f0` and `1546f–154c0`; byte read at `14620+0ed4` |
| F7 | `COMERSNT.EXE` and `re/image.bin` contain `COMCASE` once; the code builds `Comers` + `.rec` file names at `0000:09d9` and `0DB6:1798/17d7`. | *run*: `grep -a` |
| F8 | Host: macOS 27.0.1, arm64; Homebrew present. (Installed toolchains are no longer a driver, R5.1.) | *run*: `uname -m`, `sw_vers`, `which` |
| F9 | Derived artefacts (`re/image.bin`, `re/asm/`) are git-ignored; only tools and hand-written files are tracked. So parallel tasks conflict only on tracked files. | *run*: `git ls-files`, `.gitignore` |
| F10 | The Python tools total 180 lines: `annotate.py` 109, `unlzexe.py` 33, `real48.py` 31, `disasm.py` 7. Only `annotate.py` and `disasm.py` depend on a library (capstone). Only `real48.py` has self-checks (three asserts). | *run*: `wc -l tools/*.py`, `grep import`, `grep assert` |
| F11 | **The game reads the wall clock and date for its rules, not only for the seed.** U13F2 is TP's Dos unit: `proc_006c` (linear `13f8c`, AH=2Ah) is GetDate and `proc_00a2` (`13fc2`, AH=2Ch) is GetTime; SetDate/SetTime (`proc_008e`, `proc_00c7`) are never called. GetTime results land in `ds:1d10` hour, `1d12` minute, `1d16` second, `1d18` hundredths. Uses: **(a)** `0000:11EC` in `MAIN.proc_11c9`: when the second has changed and is divisible by `ds:4672`, it calls `U0DB6.proc_1b34`, increments `ds:03a4`, and steps `ds:03a2` through 1–7. `ds:4672` toggles between 1 and 2 at `0000:5BD4` on key code `0xC7`. So game time advances one step every 1 or 2 real seconds (*reasoned*: that `03a2` is the weekday is inferred from its 1–7 cycle). **(b)** `0000:585D` in `MAIN.proc_57b9` (entered on key code `0xC4` at `0000:5BEF`): saves the screen, then loops until a key is pressed, drawing `Random(2000)`, `RandomReal` and more on every pass and counting changed seconds in `[bp-0xfa4]`, which it then adds to `ds:4552`. So how many random numbers are drawn depends on wall time. **(c)** `0000:0A83` sets `ds:4552` to hours×3600 + minutes×60 + seconds, and `0DB6:1A08` subtracts it from the current time: elapsed real play time. **(d)** `0DB6:1E5A` (GetDate) turns the year into two digits, for the high-score date (*reasoned*). Also, `Randomize` runs twice in `U0AB6.proc_084d`, with `Random(10)` drawn between (`0AB6:088B`). | *run*: `grep -a 'ah, 0x2c\|ah, 0x2a'`, `grep 'U13F2.'`, `sed -n` around each call site (confirming the architect's round-1 evidence) |
| F12 | **`U05D0.proc_19ce` is a chain of independent arms.** One frame (`sub sp, 0x700`), 15 distinct `[bp-…]` locals, 242 jumps. 34 jumps go to the epilogue at `0AB59` (32 of them `jmp`). Cut into thirds by line count, only 24 jumps cross a cut: 21 go to the epilogue, and 3 do not (`086d8→08923`, `098df→09a2a`, `0991d→09a2a`). So cuts placed after an arm's exit jump leave each part self-contained apart from the shared locals. | *run*: a Python scan of listing lines 1259–end for jump targets (`.venv/bin/python -I -`) |
| F13 | **The real-time tick is the game's day cycle.** `MAIN.proc_11c9` is the wait-for-a-key loop. GetTime runs at `011EC`, KeyPressed (`CRT.proc_02fa`) at `01A45`, and `01A4E jmp 0x11d8` loops while no key is pressed. When the tick fires, the body from `01230` to `01A45` charges a treatment bill (`"Cчет за лечение"`, `012BA`) and calls `U05D0.proc_19ce`, the events procedure (F12). It also calls `RandomReal`, and does `RealDiv`, `RealMul`, `RealAdd` and `RealSub` on per-player values. It draws a panel that starts with `"Сегодня :"` (`0165C`) and lists the account, debts, profit, house and land fees, loan and debt interest, and income tax (`01729–018F2`). So game days, with their events and charges, pass at one per 1 or 2 real seconds while the player has not pressed a key. *Reasoned*: that the panel is a daily statement is inferred from its labels. | *run*: `awk` over `re/asm/0000.asm` for string notes and `lcall` targets between `01230` and `01A45`; `/usr/bin/grep -a -n '^01a4'` |

---

## 2 · Decision drivers

- Values 1, 3, 4, 5 and 6 of `project-rules` § Values (cited, not restated).
- `standards` S1 (layers, dependency rule enforced in the build), S2 (Real48 and `Random`
  semantics, replay against a DOSBox recording), S4 (tests with fakes, golden scenarios), S5
  (derived vs hand-written), S6 (catalogue, natural Ukrainian by R6).
- R2: nothing is built for a target platform in M1. R4: the emulator choice rests on what the stand
  needs. R5: language on merit; installed toolchains do not count; Python is not kept by default,
  nor removed by default. R6: the `ukrainian` skill, with the original's ти/Ви and register first.
  R7: a behaviour that exists only because of 1991 technical limits may be remade if the core
  gameplay does not change, with each departure recorded in `spec/departures.md` (Value 1).
- Tasks of about one agent-day; parallel only where files do not collide (F9).
- Every criterion S1.1–S7.4 traced by at least one task, no task adds a criterion.

---

## 3 · Decision A — how the work is split and ordered (S1–S6)

*Unchanged in substance. The `proc_19ce` split now follows its arms (F12).*

### Options

| | option | pros | cons |
|---|---|---|---|
| **A1** | **Tool fixes first, then decompile by address range in parallel, then spec by capability.** | Ranges are known now (F2, F12), so tasks are sized before anyone reads code. No two agents edit the same file. Naming conflicts are settled once, at the merge. | Spec authors read several decomp files per capability; one serial merge day, which waits for every decompile task. |
| A2 | Decompile by capability (bank, market, mafia…) from the start. | Spec follows decomp directly. | We only learn which routine belongs to which capability by reading the code; `proc_19ce`'s arms (F12) span unknown capabilities. Tasks can be neither sized nor kept apart. |
| A3 | One segment at a time, one agent. | No naming conflicts. | Serial: ~12 agent-days on the critical path instead of ~1–2. |

### Outcome

**Recommend A1.** It is the only option whose tasks can be sized from evidence today (F2, F3, F12).
A2 lost because the capability-to-routine map is the output of S3, not an input. A3 lost on time.
The conflict it would avoid is handled by one merge task (X1) and by writing the glossary first (GL1).

**Reopen A2 if** the procedure map (RE1) shows that the game code is already grouped by capability
in address order.

### Sub-decision A′ — the `.REC` reader is tooling, not remake code

S4.1 asks for a reader that parses the 10 files. R2 forbids a platform build, and the
architecture (S7.2) is not ruled yet. **Recommend:** the reader is a tool crate, written in the
language ruled for B, not in Python (R5.2), with tests. The format lives in `spec/formats.md`. In
M2 the remake's `HighScoreRepository` adapter may reuse the parsing crate, and the architecture
task AR1 decides that. Lost option: write the remake's adapter now, which would be remake code
before its architecture is ruled. **Reopen if** the owner reads S4.1's "As the remake" as asking
for remake code in M1.

---

## 4 · Decision B — the remake's language/runtime (S7.1) — reopened by R5.1, re-weighed in revision 3, re-checked under R7 in revision 4

### Requirement first

1. **S1 enforced by the build:** an outward dependency between layers fails the build, and the
   domain cannot reach I/O, files, the clock or a randomness source.
2. **Testable with fakes** for every port (`standards` S4), including a clock port (F11).
3. **Faithful numerics:** 32-bit wrap-around for TP's `Random` (F6), and a software Real48 whose
   products need an intermediate wider than 64 bits (`standards` S2).
4. **Text:** read CP866 for the `.REC` files (S4.1) and the original's strings (S6.1). The UI uses
   Unicode/Ukrainian, which is an R7 departure from CP866 that AR1 records.
5. **A colour text-grid UI** with box drawing and function keys, native on Windows 11 and macOS,
   in a terminal or in its own window. Under R7 the grid may be larger than 80×25 and boxes may be
   wider. Each such choice is a departure that AR1 records.

**Re-checked under R7 (revision 4).** R7 touches requirements 2, 4 and 5. None of them separates
the three options. Requirement 2 still needs a clock port, whether the remake reproduces the tick or
departs from it, because Value 3 keeps the clock out of the domain. Requirement 3 is unchanged: R7
may change where the seed comes from, but `standards` S2 still binds the original's generator behind
`RandomSource`, and golden replays need it. Requirement 4 still needs CP866 decoding for S4.1 and
S6.1, and each option has it. Requirement 5 is loosened, which helps no option more than another on
what was checked. One thing does move: R7 makes an own window a likelier choice for AR1. I have not
checked a windowing library in any of the three languages, so this gives B2 a new reopen condition
below. It does not change the ranking.
6. **Packaging later:** a single native artefact per platform, with no runtime for the player to install.
7. **Long-term maintainability** (Value 4): code agents write well and a reviewer can read.

### Research limit (stated before research)

Revision 2: about 25 page fetches across Decisions B and C, primary sources only, nothing about
the project sent out (organization-rules 4). **Spent: 22.** Revision 3 set a limit of 5 more fetches,
to re-check the two sources the architect's F1 rests on. **Spent: 3** (the Go spec twice, because
the first answer was cut off before the section; the Rust reference's preludes page once). Claims
marked *(memory, not checked)* rest on nothing fetched. Claims marked *(revision 1)* or *(revision 2)*
were fetched in that session and not again. Every fetched claim is per the fetch tool's answer,
dated 2026-11-22.

### The field, and why it narrows to three

Requirement 3 does not separate the candidates: each of Rust, C#, Go, Kotlin, C++ and Zig has
fixed-width unsigned integers and a way to multiply wider than 64 bits *(memory, not checked)*.
The shortlist was decided by requirements 1, 5 and 6. Dropped without a fetch, on knowledge I
did not check:
**TypeScript** (numbers are doubles, so Real48 and the `Random` generator need BigInt or bit tricks; it needs a JS runtime; layering is only a lint),
**Kotlin/JVM** (a JVM runtime to bundle; terminal support on Windows is weaker),
**C++** (no layer boundary beyond the build system's include paths; signed overflow is undefined),
**Zig** (not yet 1.0, so the language still breaks between releases).
Reopen any of them only if all three shortlisted options fail.

### Requirement 1, corrected (revision 3)

Requirement 1 has two halves, and revision 2 claimed both for Rust alone. It was wrong.

- **Layer direction.** In all three options an inward import that closes a cycle fails the build.
  Go: per the fetch tool's answer, the Go spec (go.dev/ref/spec, Import declarations) makes it
  illegal for a package to import itself, directly or indirectly. Rust: Cargo refuses cyclic crate
  dependencies *(memory, not checked)*. C#: project references cannot form a cycle *(memory, not
  checked)*. Since adapters import the domain, a domain-to-adapter import fails in each.
- **Domain purity** (no files, I/O, clock, randomness). Per the fetch tool's answer, the Rust
  reference's preludes page says `no_std` stops `std` being linked automatically but does not
  prevent it: `extern crate std` is still valid. So in every option one check is needed that a
  diff could weaken. In Rust: a grep for `extern crate std` plus a test that pins the domain crate's
  declared dependencies. In Go: a test over `go list -deps` of the domain packages that allows only
  listed standard packages. In C#: a `BannedSymbols.txt` banning namespaces such as `N:System.IO`
  *(revision 2)*.
- **What is left of Rust's margin:** with `no_std`, the standard library is off by default, so a
  plain `use std::fs` fails with no other change, and reaching it takes a line or a manifest entry
  that the check names exactly. The check is the smallest of the three. That is a real but small
  margin, not "the only option".

### Options

| | option | pros | cons |
|---|---|---|---|
| **B1** | **Rust** (crossterm for a terminal UI) | **Req 1:** cycles fail the build; `no_std` makes the domain's standard library opt-in, so the purity check is one grep and one dependency pin (see above). **Req 3:** integer overflow panics in debug builds, so a test catches an overflow the spec did not decide on; `-C overflow-checks` controls it (doc.rust-lang.org/reference/expressions/operator-expr.html, *revision 2*). The LCG uses explicit `wrapping_mul`; `u128` holds Real48 products *(memory, not checked)*. Enums with data give message ids with parameters, matched exhaustively *(memory, not checked)*. **Req 4:** `encoding_rs` 0.8.44 has `IBM866` *(revision 2)*. **Req 5:** crossterm 0.29.0, MIT, UNIX and Windows terminals down to Windows 7, colours *(revision 2)*. **Req 6:** `aarch64-apple-darwin` and the Windows MSVC targets are Tier 1 *(revision 1)*. Tool crates share the language. | **Req 1's purity half needs a check, as in B2 and B3.** Cargo passing only declared direct dependencies to `--extern` is not confirmed. Crossterm reading function keys is not confirmed. Tier 1 says nothing about building the Windows binary on macOS; cross-compiling it is not checked. The language is steeper than Go and C#, and compiles are slower *(memory)*. |
| B2 | **C# / .NET 10 (LTS)** | .NET 10 supports Windows 11 and macOS on Arm64 and x64 *(revision 1)*. **Req 1:** project references give layer direction *(memory)*; BannedApiAnalyzers bans whole namespaces through `BannedSymbols.txt` (github.com/dotnet/roslyn-analyzers, *revision 2*). **Req 4:** code page 866 after registering `CodePagesEncodingProvider` *(revision 2)*. **Req 6:** Native AOT gives a self-contained native binary on Windows and macOS *(revision 2)*. **Req 7:** mature tooling, easy to read, the best of the three for a reviewer. | **Req 1:** the domain always sees the whole base library, so the purity check bans namespaces one by one, a longer list than B1's. **Req 3:** no closed sum types for message ids, so exhaustiveness rests on analyzers *(memory, not checked)*. **Req 6:** Native AOT does not cross-compile across operating systems, so the Windows binary needs a Windows machine *(revision 2)*. Console keys in macOS terminals not checked. |
| B3 | **Go** (tcell) | The simplest language for agents and readers. Cycles fail the build (Go spec, above). Single binary; tcell supports Windows and POSIX, Apache-2.0 *(revision 1)*. `charmap.CodePage866` *(revision 2)*. Cross-compiling is one environment variable *(memory, not checked)*. | **Req 1:** every standard package, `os`, `time` and `math/rand` included, is one import line away, so the purity check must allow-list standard packages. **Req 3:** silent wrap-around on every fixed-size integer, so an overflow in money code is not caught, and no sum types for message ids *(memory)*. |

### Outcome

**Recommend B1 (Rust), as a close call.** On requirement 1 all three enforce layer direction in the
build and all three need one weakenable purity check; Rust's is the smallest. Rust is ahead on
requirement 3 (overflow caught in tests, sum types for message ids). C# is ahead on requirement 7.
Revision 2 said Rust was "the only option where the compiler itself enforces". That was wrong,
and it was the deciding reason. What decides it now is narrower: the smaller purity check and
requirement 3, weighed against readability.

**The call the owner is making (the architect's T-2):** a small enforcement and numerics margin
(Rust) against readability and maturity (C#). A ruling for B2 is defensible on Value 4, and would
cost a longer ban list. B2 needs a Windows machine for the Windows build later. B1 may need one too,
because building Rust's Windows binary on macOS is not checked. So that cost does not separate them
until it is checked (revision 4).

- **B2 lost** narrowly, on the purity check (a namespace ban list instead of an opt-in standard
  library) and on requirement 3. It is better than B1 on requirement 7.
- **B3 lost** on requirement 3 (silent wrap, no sum types) and on the size of its purity check.

**Checked first in M2**, as the walking skeleton's first checks (AR2): (a) a planted outward `use`
from the domain crate into an adapter crate fails `cargo build`; (b) a planted `use std::fs` in the
domain fails; (c) the `extern crate std` grep and the domain dependency pin run in the checks and
fail on a planted violation.

**Reopen B2 if** (a) fails and cannot be made to fail by workspace configuration, or if the M2
walking skeleton overruns its plan by more than half and the overrun is attributed to the language
(borrow checker or compile times) in the CTO's milestone report. Reopen B2 also if AR1 chooses an
own window and finds no maintained Rust library that draws a colour text grid with box drawing and
reads function keys on both Windows 11 and macOS (revision 4, R7). **Reopen B3 if** both Rust and C#
fail crossterm's or `System.Console`'s key-and-box-drawing test in Windows Terminal on Windows 11
and tcell passes it.

**Terminal or own window** is an adapter choice, not a language choice. AR1 decides it in
`docs/architecture.md`, names the library, and records the choice in `spec/departures.md` (R7). The
domain and use cases do not change either way.

**Consequence for `component-versions`:** after the ruling, FMT1 adds the language row with the
version it installs. Installing the toolchain is allowed by R5.1. I install nothing.

---

## 5 · Decision C — the reference stand's emulator (S2) — under R4

### Requirement first

The stand must (1) run the original from a copy of `original/`; (2) take **scripted input**;
(3) **capture screens** as text or image; (4) **control the DOS clock and date to the hundredth,
and the `Random` seed** (revision 3). The seed comes from INT 21h AH=2Ch at `SYSTEM:0ED6` (F6), but
game time, the pause screen's random draws and elapsed play time also read the clock (F11). A
recording replays only if every clock read returns the same value on every run, which the host's
real time does not give.

**Re-checked under R7 (revision 4): no change.** R7 lets the remake depart from the original. The
stand runs the original itself, which is the reference the remake and its departures are judged
against. The remake may seed from another source, or may not draw on the pause screen. Even so, a
golden scenario still needs the original's clock and seed fixed in order to record what the original
does. Requirement 4 and the reason for C1 stand.

### Options and evidence (fetched 2026-11-22, revision 2)

| | option | evidence | gaps |
|---|---|---|---|
| **C1** | **DOSBox-X** (`brew install dosbox-x`, 2026.10.01) | **(4)** The Homebrew formula configures `--enable-debug=heavy` (Formula/d/dosbox-x.rb). The debugger has `BPINT <int> <ah>`, `SR <reg> <value>`, `SM`, `D` and `MEMDUMPBIN` (README.debugger). `DEBUGBOX <program>` breaks at the program's entry. README.debugger also documents an MCP control channel whose `EXEC` runs one debugger command without a person; it is off by default (`mcp_server=` in `[dosbox]`) (the architect's fetch, master branch, not checked against tag 2026.10.01). **(2)** `AUTOTYPE [-list] [-w WAIT] [-p PACE] button…`. **(3)** `MEMDUMPBIN B800:0000 4000` dumps the 80×25 text screen with attributes (*reasoned*). `TIME` and `DATE` set the clock. | On macOS the debugger needs DOSBox-X started from a terminal. `BPINT 21 2C` also stops in GetTime (`13FC5`), not only in `Randomize` (`154F6`), so the seed must be set at the `Randomize` break, found by its address. `TIME` cannot set hundredths *(memory, not checked)*. Whether DOSBox-X's emulated clock can run independently of host time is not known. |
| C2 | DOSBox Staging (`brew install dosbox-staging`, 0.83.1) | **(2)** `AUTOTYPE`, `DATE`, `TIME`, `CLIP` (dosbox-staging.org/0.83/manual). **(4)** The Homebrew build has no debugger (Formula/d/dosbox-staging.rb; `OPT_DEBUGGER` OFF in CMakeLists.txt). | Clock control would rest on the DOS-side fallback alone. |
| C3 | No emulator in M1 | — | Excluded by R4: S2.1, S2.2 and S5.3 would fail. |

### Outcome

**Recommend C1 (DOSBox-X).** Only its Homebrew build carries a debugger, which is a way to read
and set both the seed and the clock values. On requirements 1–3 the two are equal on what I could
fetch. C2 lost on requirement 4 alone.

**What the sources did not settle goes to spike ST0, run first**, with five checks: an `AUTOTYPE`
script drives the game's menus, including Enter and the function keys; a `MEMDUMPBIN` dump decodes to
the text shown; the seed is read and set at the `Randomize` break; the debugger can be driven
without a person (the MCP `EXEC` route first, a terminal multiplexer second); and **(new)** one
script run twice gives identical screens, and run at two `AUTOTYPE` paces shows whether pace changes
the outcome (F11 predicts it does).

**Fallback for the clock** if the fifth check fails: a small DOS-side resident program that answers
INT 21h AH=2Ah and AH=2Ch from a virtual clock that advances a fixed step per call, so every run sees
the same times. It leaves `original/` untouched and works in either emulator (*reasoned*, untested).
A fixed step per call is still not enough alone. GetTime runs once per pass of the key-wait loop
(F13) and of the pause loop, so the virtual time depends on how many passes run before a key arrives.
ST0 therefore runs the fifth check, with or without the fallback, with the emulator's CPU cycles
fixed. If runs still differ, ST0 stops and asks, as below. It does not build key delivery tied to the
virtual clock without a ruling (architect round 2, revision 4).
It is written as bytes by a tool crate and checked by disassembling it with `tools/disasm.py`, so no
assembler is installed. The recording then carries the clock's start and step, and the remake's clock
port replays them. **ST0 stops and asks the owner** if scripted input fails, or if neither the
debugger nor the fallback gives identical repeated runs.

**Reopen C2 if** ST0 shows the DOSBox-X debugger cannot set the seed or the clock and the fallback
works, since the debugger would then no longer be the reason to choose DOSBox-X. Reopen it also if
DOSBox-X's `AUTOTYPE` fails on this game and Staging's works.

---

## 6 · Decision D — where tooling lives (R5.2) — changed in revision 3, threshold fixed in revision 4

### Options

| | option | pros | cons |
|---|---|---|---|
| D1 | One Cargo workspace; the Python tools are ported with byte-identical output, then Python is removed. | One toolchain. | Two tasks (W1's port, P1) and a byte-identity risk that depends on the capstone engine version (architect S-1), for no M1 criterion. Revision 2's main reason, one Real48 implementation, does not hold: `real48.py` only decodes six bytes, and the Real48 *arithmetic* with TP rounding that `standards` S2 needs is M2 domain code whatever D says. |
| **D2** | **New tools are crates in the language ruled for B. A Python tool may be extended in Python inside the job it already does. A task that needs it to do a new job ports it first.** | No port work and no byte-identity risk in M1. `re/DECOMPILING.md` stays valid. R5.2 is kept: no new tool is written in Python, and Python is not kept as a commitment. | Two toolchains for now; `.venv` stays in the checks. |
| D3 | Port everything first, before RE1. | No Python edits at all. | Adds ~1–2 days to the critical path: RE1 would wait for the port. |

**Recommend D2.** D1's remaining advantage is one toolchain, which no M1 criterion asks for, at the
cost of two tasks and the S-1 risk. D3 lost on time. **Reopen D1 if** a task needs a Python tool to
do a new job, or if the M2 domain needs a Real48 decoder of its own, so that two decoders would
exist. Then that task ports the tool and removes the Python one.

**The one threshold (revision 4, N2).** It is the job, not the size, because R5.2 is about where
new tooling is written, not how big an edit is. The jobs are: `unlzexe.py` unpacks, `disasm.py`
disassembles a range, `real48.py` decodes a constant, and `annotate.py` writes the annotated listing,
labelling code, procedures, strings and data. Adding more labels to the listing, or a table of what
it labelled, is `annotate.py`'s job. An analysis that reads the listing and reports on it is a new
job. A check that fits on one command line in `build-process` § Checks (a `shasum`, a `grep` or an
`awk` over a file) is a command, not a tool.

---

## 7 · Consequences

- RE1 changes how listings look (procedure map, data regions, `proc_19ce` arms). Every decompile
  task waits for it, and it is what makes S3.1's every-procedure criterion countable.
- The glossary (GL1) is drafted before decompiling starts, so the parallel agents name things one way.
- FMT1 creates the Cargo workspace (`Cargo.toml` at the root, tool crates under `tools/`). AR1 places
  the M2 remake crates and decides which tool crates remake crates may depend on; a tool crate that
  the domain depends on joins the domain's inner ring (architect S-4), so AR1 says whether that is
  allowed.
- **Game time is real time in the original (F11, F13). Whether the remake reproduces each clock use
  is decided under R7, by AR1, in `spec/departures.md`** (revision 4; revision 3 had decided
  "reproduces" before R7). Either way the domain takes time as input through a clock port (Value 3),
  and golden scenarios feed that port the recorded times. AR1 names the port, and AR2 says how a
  recording's clock is replayed. The rule AR1 applies is this. Reproducing is always allowed (Value 1)
  and needs no entry. A departure needs an entry with the original's `seg:off`, the remake's
  behaviour, and why the core gameplay is unchanged. A departure whose entry cannot show that is not
  made: AR1 asks the owner in the question form (`organization-rules` 2), as R7's last sentence
  requires. My reading, as an input to AR1 and not a decision:
  - **F11 (a), the tick:** reproduce the pace, one game day per 1 or 2 real seconds with the toggle.
    The tick runs the day's events and charges (F13), so the pace is the game's speed and its time
    pressure, which I read as core gameplay. How the second boundary is detected (polling GetTime in
    the key loop) is not visible to the player, so the remake may detect it differently.
  - **F11 (b), the pause screen's draws:** their count depends on CPU speed and wall time, so they are
    a 1991-limit effect and a departure candidate. The departure moves the `Random` stream after
    every pause (S-6), and AR2 must handle that in the golden scenarios.
  - **F6, clock seeding:** a departure candidate (a seed from the platform), because the player
    cannot predict the seed either way. The generator itself stays (`standards` S2).
  - **F11 (c) and (d), elapsed time and the date:** reproduce, unless the `.REC` date field needs
    a change. FMT1's format spec will show that.
  - **Text and screen:** Unicode in the UI, the grid size, box widths and terminal or window are
    departures AR1 records once it has chosen them.
  - **Number representation:** which Real48 cases must be exact is settled per rule by the SP tasks
    (`standards` S2). AR1 records the general choice as one entry.
- `build-process` § Checks gains `cargo test --workspace` (FMT1) and the glossary `awk` check (GL1), and keeps `tools/regen.sh` and the
  `real48.py` check. `component-versions` gains the language row (FMT1) and the stand row (ST0). Each
  task that changes a check edits those files itself. I do not.

## 8 · How the decision will be confirmed

- A: every task below merges with its criteria met. The critical path is 6 agent-days after Gate 1
  if every decompile task fits its day; a slip of more than 3 days is reported as at risk in the
  pulse update.
- B: the M2 walking skeleton's first checks are the three planted-violation tests (§ 4) and a
  Real48 test against values recorded in S3 (AR2 plans them).
- C: ST0 merges with a yes/no for each of its five checks; ST1 merges with a recorded run (S2.2)
  whose clock and seed are stated.
- D: no confirmation needed in M1; the reopen condition is checked by any task that changes a
  Python tool.
- R7: AR1 merges with `spec/departures.md` holding an entry, or a "reproduced" line, for each item
  in § 7's list. Every departure entry has Value 1's three parts, or a question for the owner is
  open in `tracker/milestones/M1.md`.

## 9 · Proposed task list (filed as `tracker/issues/KOM-<n>.md` only after Gate 1)

Each task is about one agent-day. Every task respects R1 (process), R2 (no platform build) and
`standards`. Tool tasks respect R5 and the ruling on B and D, ST0/ST1 respect R4 and the ruling on
C, translation tasks respect R6, and AR1/AR2 respect R7. Decompile tasks write only `re/decomp/<name>.*`, per
`re/DECOMPILING.md`. Where a task says Rust, read it as the language the owner rules for B.

**Renamed in revision 3** so no task ID equals a fact or option ID: T2→RE1, T3→RE2, G1→GL1,
F1→FMT1, F2→FMT2, St0→ST0, St1→ST1, D1–D12→DC1–DC12, A2→AR1, A3→AR2. W1 and P1 are dropped
(Decision D); SP5 and CL3 are new. X1, TR1–TR4, SP1–SP4 and CL1–CL2 keep their IDs.

### Wave 1 — after Gate 1, no other dependencies (parallel)

| id | builds | traces to | depends on |
|---|---|---|---|
| RE1 | Extends `annotate.py` in Python, inside the job it already does (Decision D2's threshold, R5.2). Procedure map in `re/procs.tsv`, generated by `regen.sh` through `annotate.py` from near and far call targets as well as prologues, so U13F2's routines are found (F2). Known data regions (`0AB6:205B` to the segment's end, F3) are printed as data. In `U05D0.proc_19ce` each arm start is labelled in the listing (the instruction after a `jmp` to the epilogue `0AB59`), and `re/procs.tsv` gives the split points for DC5–DC7 at arm edges. The 15 locals and the 3 cross-arm jumps are not generated: F12 records them, and DC5–DC7 read them there. `regen.sh` runs `annotate.py` with `-I`, and fails on a sha256 mismatch (test: corrupt one byte of a copy, expect non-zero exit) and on procedure counts that differ from the expected values written in the script. `disasm.py` gets a self-check: a known instruction at a known address (`154f6  mov ah, 0x2c`). | S1.1, S1.2; enables S3.1 | — |
| RE2 | For every Crt, System and U13F2 routine the game calls (70, F5): a name in `re/symbols.tsv` with evidence, or `?` with a reason in an Open questions list, **and a contract (signature + purpose)** in `re/decomp/rtl.md`. | S1.3 (RTL part), S3.1 (Crt/System contracts) | — |
| GL1 | Glossary `spec/glossary.md`: each S5.1 capability's domain terms in English, Russian and Ukrainian, the Russian taken from a game string whose address is cited. Ukrainian per `standards` S6 (R6). Done when every row has all three terms and a source address, checked by one `awk` command that GL1 adds to `build-process` § Checks (Decision D2: a command, not a tool; it needs no workspace). | S5.2 (draft) | — |
| FMT1 | Installs the Rust toolchain (R5.1) and creates the Cargo workspace at the root; adds `cargo test --workspace` to `build-process` § Checks and the language row to `component-versions`. `.REC` format in `spec/formats.md`, field by field with `seg:off` of the code that reads and writes it (F7), including the date from GetDate at `0DB6:1E5A` (F11). Crate `tools/rec` (CP866 via `encoding_rs`) with a test that parses all 10 files and finds "roma", "BORIS", "24-12-92". | S4.1 | Gate 1 ruling on B |
| FMT2 | `COMCASE.CMR` purpose and format, or an Open question with evidence. DS typed-constant tables (holiday greetings, horse names, dishes, greetings, titles, …) with their structure. | S4.2, S4.3 | — |
| ST0 | **Spike, first:** installs DOSBox-X with Homebrew (R4). Answers yes or no, with a transcript, to the five checks in § 5. Sets the seed at the `Randomize` break (`SYSTEM:0ED6`), found by address, not at the first AH=2Ch break. Tries the debugger's MCP `EXEC` route before a terminal multiplexer. If repeated runs differ, builds the virtual-clock fallback (§ 5) and runs the fifth check again. Stops and asks the owner as § 5 says. Adds the stand row to `component-versions`. | S2.2 (feasibility) | — |

### Wave 2 — decompile (12 parallel), stand, translation extraction

All DC tasks depend on RE1, RE2 and GL1. Each produces pseudo-code (S3.1), exact constants with
Real48 decoded by `tools/real48.py` (S3.2), its own `globals.tsv` (input to S3.3), Open questions
(S3.4), and names for the U05D0/U0AB6/U0DB6 far targets in its range (S1.3). Ranges are listing
lines from F2, and RE1 may move boundaries to procedure or arm edges.

| id | range | approx. lines | traces to |
|---|---|---|---|
| DC1 | MAIN `0000–11c8` | 1,550 | S3.1–S3.4, S1.3 |
| DC2 | MAIN `11c9–298b` (incl. the real-time tick, F11 a) | 2,110 | same |
| DC3 | MAIN `298c–4398` | 2,190 | same |
| DC4 | MAIN `4399–end` (incl. main body and the pause screen, F11 b) | 2,270 | same |
| DC5 | U05D0 `0000–19cd` + `proc_19ce`'s prologue and first arms, to RE1's first split | ~2,100 | same |
| DC6 | `proc_19ce`, arms between RE1's first and second split | ~2,100 | same |
| DC7 | `proc_19ce`, arms from RE1's second split to the epilogue | ~2,100 | same |
| DC8 | U0AB6 `0000–1326` | 1,820 | same |
| DC9 | U0AB6 `1327–end` (code only, data per RE1) | ~1,150 | same |
| DC10 | U0DB6: classify all 56 procedures as game or library, with evidence; contracts for `0000–1e2d` | ~2,900, mostly contracts | S3.1, S1.3 |
| DC11 | U0DB6 `1e2e–40ca` | ~2,900 | S3.1–S3.4, S1.3 |
| DC12 | U0DB6 `40cb–end` | ~2,900 | same |

DC11 and DC12 do not wait for DC10. Each classifies its own range by the rule DC10 writes first in
its notes. DC5–DC7 name `proc_19ce`'s 15 locals in their own notes, from F12, and X1 settles
them as it settles globals. If a range holds more than ~2,000 lines of game code, the agent stops at
a procedure or arm edge and reports the rest to me as a follow-up task.

| id | builds | traces to | depends on |
|---|---|---|---|
| ST1 | Stand: one documented command that runs the original from a copy of `original/`, and an input script format for `AUTOTYPE`. Crate `tools/screen` decodes a B800 dump into CP866→UTF-8 text plus attributes, tested on ST0's dump. Clock and seed procedure as ST0 found it. One sample recorded run (inputs, clock and seed or "unknown", screens). | S2.1, S2.2 | ST0, FMT1 |
| TR1 | Crate `tools/catalogue`: extracts every user-visible string referenced by code (inline literals and DS strings) into the catalogue skeleton under `spec/catalogue/` (id, source address, Russian, context = procedure, and the speaker where the screen shows one, so TR2–TR4 can apply ти/Ви per `standards` S6). Also a check that compares the catalogue with the list of string references, and a test of that check. | S6.1, S6.4 (tool) | RE1, FMT2, FMT1 |

### Wave 3

| id | builds | traces to | depends on |
|---|---|---|---|
| X1 | One merged globals table `re/globals.tsv`: one name and type per DS offset, conflicts settled with evidence, glossary terms; `proc_19ce`'s locals settled the same way. Final S1.3 check, with names fed back to `re/symbols.tsv`. | S3.3, S1.3 | DC1–DC12 (all) |
| TR2 | Ukrainian for the first third of the catalogue, written with the `ukrainian` skill as `standards` S6 binds it (R6): ти/Ви and register follow the original line, the skill's native test is applied to each string, and each line fits the original's box (S6's exception, a screen the architecture gives more room, applies once `spec/departures.md` records it; a line that cannot fit naturally is marked in its context). Credits block kept unchanged, translation credit added beside it, adaptations noted. | S6.2, S6.3 | TR1, GL1 |
| TR3 | Ukrainian for the second third, same rules as TR2. | S6.2 | TR1, GL1 |
| AR1 | `docs/architecture.md`: layers per `standards` S1, domain capabilities (the S5.1 list), use cases, ports including a clock port (F11), adapters, composition root, crate layout in the workspace, which tool crates the domain may depend on (S-4), terminal-or-window choice with its library, and the build checks for the dependency rule (§ 4, checks a–c). **And `spec/departures.md` (R7):** for each item in § 7's list, either "reproduced" or a departure entry with the original's `seg:off`, the remake's behaviour, and why the core gameplay is unchanged. A departure it cannot justify that way is not made, and AR1 asks the owner in `tracker/milestones/M1.md` instead. | S7.2 | **Gate 1 ruling on B**, GL1, DC1–DC12 (the tick, pause and clock code must be decompiled before it is judged) |

### Wave 4 — specification (5 parallel), last translation, test strategy

| id | builds | traces to | depends on |
|---|---|---|---|
| AR2 | Test strategy (unit tests with fakes; golden scenarios from S5.3; how `Random`, its seed and the recorded clock are replayed, per ST0/ST1; for each departure in `spec/departures.md` that touches the `Random` stream or the clock, whether scenarios avoid it or replay it through the port, S-6) and the M2 walking-skeleton plan, whose first checks are those in § 8 B. | S7.3, S7.4 | AR1, ST1 |

All SP tasks depend on X1 and GL1. Each writes `spec/<capability>.md`, where every rule cites
`seg:off` and uncertain points are Open questions, and each may extend the glossary.

| id | capabilities | traces to |
|---|---|---|
| SP1 | turn/calendar (including the real-time tick and speed toggle, F11), taxes, bankruptcy | S5.1, S5.2 |
| SP2 | bank, exchange, market | S5.1, S5.2 |
| SP3 | estate, car, restaurant | S5.1, S5.2 |
| SP4 | events, mafia, races | S5.1, S5.2 |
| SP5 | high scores, intro/credits | S5.1, S5.2 |

| id | builds | traces to | depends on |
|---|---|---|---|
| TR4 | Ukrainian for the last third, same rules as TR2. Glossary terms checked across the catalogue. TR1's check run against the string references in all `re/decomp/*.notes.md`, with the output in the PR. | S6.2, S6.4 | TR1, GL1, DC1–DC12 |

### Waves 5–6 — checklist

| id | builds | traces to | depends on |
|---|---|---|---|
| CL1 | `spec/checklist.md`: at least 10 scenarios, each with inputs, the clock and seed it starts from, and the result the spec predicts, citing the rules it exercises. | S5.3 (scenarios) | SP1–SP5 |
| CL2 | Scenarios 1–5 of CL1 run on the stand as scripted input files, with the observed result recorded beside the predicted one. Mismatches are filed against the spec. Run by QA. | S5.3 (verification) | CL1, ST1 |
| CL3 | Scenarios 6 to the last, as CL2. | S5.3 (verification) | CL1, ST1 |

### Count, critical path, parallelism

- **34 tasks:** RE1, RE2, GL1, FMT1, FMT2, ST0 (6); DC1–DC12 (12); ST1, TR1 (2); X1, TR2, TR3,
  AR1 (4); AR2, SP1–SP5, TR4 (7); CL1–CL3 (3). S7.1 has no task: this record, once ruled, is its
  deliverable. S2.3 is met by R4 together with the Gate 1 ruling on C.
- **Critical path: RE1 → DC1–DC12 (all) → X1 → SP (all) → CL1 → CL2 ∥ CL3.** That is **6
  agent-days after Gate 1** if every DC task fits its day, and **7–9** if one overruns (R-a), because
  X1 waits for all twelve. DC5–DC7 are the likeliest to overrun; cutting at arm edges (F12) is what
  keeps them to a day. The stand branch ST0 → ST1 ends on day 2 and has slack to day 5 before CL2
  waits for it; the clock fallback in ST0 uses that slack. The architecture branch AR1 (day 3) →
  AR2 (day 4) feeds no task on the path and ends two days before it. A question AR1 raises under R7
  waits for the owner without holding the path, unless it is still open at Gate 2.
- Peak parallelism is 14 in wave 2 (DC1–DC12, ST1, TR1). Shared files: RE1 and RE2 both write
  `re/` files but not the same ones, apart from RE2 and X1 editing `re/symbols.tsv` in sequence;
  FMT1 and ST0 both add one row to `component-versions` in wave 1, so whichever merges second
  rebases; FMT1 and GL1 both add a command to `build-process` § Checks in wave 1, which is the same
  case, and RE1 edits `regen.sh`. Every other task writes its own files (F9).

### Traceability check (every criterion has a task, no task adds one)

S1.1 RE1 · S1.2 RE1 (plus the existing `real48.py` asserts) · S1.3 RE2, DC1–DC12, X1 · S2.1 ST1 ·
S2.2 ST0, ST1 · S2.3 R4 + Gate 1 ruling on C · S3.1 DC1–DC12, RE2 (Crt/System contracts) ·
S3.2 DC1–DC12 · S3.3 DC1–DC12, X1 · S3.4 DC1–DC12 · S4.1 FMT1 · S4.2 FMT2 · S4.3 FMT2 ·
S5.1 SP1–SP5 · S5.2 GL1, SP1–SP5 · S5.3 CL1, CL2, CL3 · S6.1 TR1 · S6.2 TR2–TR4 · S6.3 TR2 ·
S6.4 TR1, TR4 · S7.1 this record · S7.2 AR1 (with `spec/departures.md`, which R7 requires and S7.2's
adapters and layers decide; no criterion added) · S7.3 AR2 · S7.4 AR2.

## 10 · Risks

- **R-a: decompile tasks are bigger than a day.** Evidence: `proc_19ce` is a single procedure of
  5,152 lines (F3), though its arms give edges (F12). Cost: +1–3 days on the critical path, since
  X1 waits for all DC tasks. Handling: the stop-at-an-edge rule, and RE1's arm list.
- **R-b: the debugger cannot be driven without a person** (§ 5 gap). Cost: each golden recording
  needs an interactive seed step, which slows CL2/CL3 and M2's golden scenarios. Handling: ST0 tries
  the MCP `EXEC` route; the virtual-clock fallback removes the debugger from the loop.
- **R-c: neither the debugger nor the fallback makes repeated runs identical.** Then golden scenarios
  in M2 compare hand-picked outcomes, not exact replays, and ST0 asks the owner. Cost: weaker S7.3 tests.
- **R-d: strings outside the literal pattern** (F4). TR1 must find DS strings too, and TR4's check
  is what catches a miss.
- **R-e: Rust's learning curve slows implementers.** No evidence yet either way. Handling: the B2
  reopen condition in § 4 measures it in the M2 skeleton rather than guessing now.
- **R-g: the real-time tick (F11) leaks into the domain as a clock call.** Cost: a domain that cannot
  be replayed. Handling: AR1's clock port and the purity check of § 4.
- **R-h: a departure under R7 is made in M2 without an entry, or with an entry that does not show
  the core gameplay unchanged** (architect N1, S-5). Cost: a silent change to the game that Value 1
  forbids, or golden scenarios that diverge after a pause (S-6). Handling: AR1's `spec/departures.md`
  is the list the spec lens judges M2 against, and AR1 asks the owner instead of departing where it
  cannot show the gameplay unchanged.

— CTO agent

---

## Challenges and answers

### Architect challenge — round 1 (revision 2) — 2026-11-22

**Shape:** 4 Risks / Findings that block (R1, F1, F2, R2), 9 Non-risks, 4 Sensitivity points,
2 Tradeoff points, 4 non-blocking issues, 4 Nits.

**Research limit, set before the fetches:** at most 15 fetches, primary sources only, and nothing
about the project sent out (organization-rules 4). I used 10. Two gave no answer: which capstone C
engine version `capstone-sys` bundles, and whether `f64::powi` exists in `core`. **I did not
check:** the Homebrew DOSBox Staging formula, the DOSBox-X wiki pages on `AUTOTYPE` and
`DX-CAPTURE`, any .NET claim, `encoding_rs`, or Rust's platform tiers. For those I rely on the
CTO's citations and claim nothing myself. Every fetched claim below comes from the fetch tool's
answer, dated 2026-11-22. Repository results are marked *run* with the command, or *reasoned*.

Identifiers used below: `seg:off` is a segment:offset address in the original. "Linear" is the
file offset in `re/image.bin`. The listings are `re/asm/<seg>.asm`, made by `tools/regen.sh`.

#### Risks and Findings that block

**R1 (Risk). The game reads the wall clock and date for its rules, not only for the `Random`
seed, and the stand plan does not cover that.** F6, Decision C requirement 4 and St0's four checks
all treat the clock as the seed source and nothing more.
- *Source it fails:* M1 S5.3 and S7.3 (golden scenarios replayed against the stand); `standards`
  S2, the last bullet ("a seeded game can be replayed against a DOSBox recording"); Values 1 and 5.
- *Evidence (run):* `/usr/bin/grep -a -n 'ah, 0x2c\|ah, 0x2a' re/asm/*.asm`, plus a byte search
  of `re/image.bin` for `B4 2C CD 21`, `B4 2A CD 21` and `CD 1A`. INT 21h AH=2Ch (get time) is
  called at linear `154f6` (`Randomize`, F6) **and also at `13fc5`**, and AH=2Ah (get date) at
  `13f8f`. Unit U13F2 is Turbo Pascal's Dos unit: `proc_006c` is GetDate and `proc_00a2` is
  GetTime, judged from the `2A`/`2B`/`2C`/`2D` bodies (*reasoned*). GetTime is called from game
  code at `0000:0A83`, `0000:11EC`, `0000:585D` and `0DB6:1A08`, and GetDate at `0DB6:1E5A`.
- *What the code does with it (reasoned, source-backed, from `re/asm/0000.asm`):*
  - At `0000:11EC` it takes the seconds and divides them by `ds:4672`. When the remainder is 0
    and the seconds differ from `ds:1d14`, it calls `U0DB6.proc_1b34`. So a branch of the game
    depends on real seconds passing.
  - At `0000:585D`, inside a loop, it counts changes of the seconds value in `[bp-0xfa4]`, then
    draws `Random(2000)` and `RandomReal` on each pass. So how many random numbers are drawn
    depends on wall time.
  - At `0000:0A83` it computes hours×3600 (`0xe10`) + minutes×60, which is elapsed real time.
  - Also, `Randomize` runs twice in `U0AB6.proc_084d` (`0AB6:0861` and `0AB6:0C42`), and
    `Random(10)` is drawn between the two calls at `0AB6:088B`.
- *Failure scenario:* St0 passes all four of its checks. `BPINT 21 2C` stops at `154f6`, and `SR`
  sets the seed. CL2 then runs one `AUTOTYPE` script twice with that seed. Between the runs the
  emulator's speed or the typing pace differs slightly. The loop at `0000:585D` makes a different
  number of passes before the seconds change, so it draws a different number of random numbers,
  and from there the two runs show different events. The recording cannot be replayed (S5.3, S7.3),
  and nothing in DR-1 has predicted this. A second way to fail: `BPINT 21 2C` also stops at
  `13fc5`, so a seed procedure that sets registers on "the first 2Ch break" writes the seed into
  GetTime's result instead.
- *Simplest correction:*
  1. Restate requirement 4 as: fix the DOS date and time (to the hundredth), and the seed.
  2. Add one check to St0 rather than a new task: the same seed and the same script, run at two
     `AUTOTYPE` paces, give identical screens. If they do not, golden scenarios need emulated time
     that does not depend on the host, and St0 stops and asks.
  3. The resident-program fallback answers AH=2Ah as well as AH=2Ch.
  4. A2 names a clock/calendar port, which the domain needs under Value 3 and which `standards`
     S1's list of ports does not name.
  This adds no part. Without it, CL2 and every golden scenario in M2 can fail with no diagnosis.

**F1 (Finding). Decision B's deciding reason is overstated, and B3's stated reason for losing is
wrong on one point.**
- *What the record says:* "Rust is the only option where the compiler itself enforces S1 … In the
  other two the rule is a check that a diff can weaken." B3's cons say "packages in one module may
  import each other freely".
- *Source it fails:* M1 S7.1 and S7.2, and the architect's duty to check each option's stated
  reason for losing. The primary sources say otherwise:
  - **Go:** the Go spec, Import declarations, says it is illegal for a package to import itself,
    directly or indirectly (go.dev/ref/spec, fetched 2026-11-22). Adapters import the domain, so
    a domain-to-adapter import is a cycle and fails `go build`, just as Rust's Cargo refuses a
    cyclic dependency. That last point is from memory and was not fetched.
  - **Rust:** the reference's preludes page says `no_std` does not prevent the standard library
    from being linked, and that writing `extern crate std` in the crate is still valid
    (doc.rust-lang.org/reference/names/preludes.html, fetched 2026-11-22).
  - **All three:** a crate's dependency list is a `Cargo.toml` file, which is configuration of
    the same kind as .NET's `BannedSymbols.txt`.
- *Failure scenario:* in one diff, an implementer adds a randomness or time crate to the domain
  crate's `Cargo.toml` (or writes `extern crate std;` and then `std::time::SystemTime::now()`),
  and `cargo build` passes. In each of the three languages, the domain-to-adapter cycle fails the
  build, and "the domain reaches only allowed dependencies" holds only through a check a diff can
  weaken.
- *What is still true:* Rust's real margin is that the standard library is off by default
  (`no_std`), so a `use std::fs` with no further change fails. That margin is smaller than "only
  option", and the owner should rule on the real one.
- *Simplest correction:* restate the margin in § 4 and in the Outcome. Name the one check every
  option needs (a test that pins the domain crate's declared dependencies, plus the
  `extern crate std` grep already planned) as part of A2. Then re-weigh B1 against B2/B3 on
  requirement 7 and R-e with that margin. It adds no part, because the grep is already planned.

**F2 (Finding). The task list drops part of S3.1, and one named branch leaves S1.2 untraced.**
- *Source it fails:* M1 S3.1 ("Library/UI routines of 0DB6, Crt and System have a contract
  (signature + purpose)") and S1.2; § 2's driver "every criterion … traced".
- *Evidence:* no task writes contracts for the Crt and System routines. T3 gives *names* with
  evidence and traces only S1.3. D10–D12 cover U0DB6 only. Also, `disasm.py` has no self-check
  today, and its first test arrives in P1 ("a known instruction at a known address"). R-f's branch
  (no capstone binding, so P1 stops and D2 is reopened) then leaves that decoder with no task that
  meets S1.2, while R-f says "No other task depends on P1".
- *Failure scenario:* every task merges. A Gate 2 check of S3.1 finds the 44 Crt/System far
  targets named but without contracts. Or P1 stops under R-f, and S1.2 is unmet for `disasm.py`
  (and for `annotate.py`, apart from T2's procedure counts).
- *Simplest correction:* add "signature + purpose" to T3's output and trace T3 to S3.1. Move the
  `disasm.py` known-instruction assert into T2, which already adds the sha256 and count checks.
  No task is added.

**R2 (Risk). D5–D7 split one 5,152-line procedure by line count, and the stop-at-a-procedure-edge
handling for R-a cannot apply inside it.**
- *Evidence (run):* `awk 'NR>=1259' re/asm/05d0.asm`. It has one stack frame
  (`sub sp, 0x700`), one `retf` at `0ab5c`, and no near `ret`. It has 94 references to `[bp - …]`
  locals, 114 jumps and 609 far calls.
- *Source it fails:* § 9's own rule ("stops at a procedure edge"); `re/DECOMPILING.md`, Output
  item 3, because each agent names locals and globals alone; the § 9 critical path ("D (any)").
- *Failure scenario:* D6 starts mid-procedure. Its jumps go back into D5's part, and the locals
  `[bp-0x…]` were named by D5 in a separate worktree, in a different way. There is no edge to stop
  at, so R-a's +1–3 days fall on X1, which waits for *all* D tasks (not "any"). The critical path
  becomes 7–9 days with nothing in the record that notices.
- *Simplest correction:* make T2 emit the jump targets and a list of the frame's locals for
  `proc_19ce`, and make D5's output for those locals the shared input that D6 and D7 read (D6 and
  D7 then depend on D5's locals table only). Or say plainly that the critical path runs through
  D5–D7. The CTO chooses. Either way, correct "D (any)" to "all D".

#### Non-risks (checked and sound) — 9

1. F1: `shasum -a 256 re/image.bin` gives `bdd87d78…f27b` (*run*). `tools/regen.sh` (11 lines)
   does not fail on a mismatch (*run*: `cat`).
2. F2 and F4: `wc -l` and the `^; ----` and ` str_` counts match the record for all five listings
   (*run*).
3. F3: `proc_19ce` starts at listing line 1259 of 6,411 and has one `retf` (*run*).
   `U0AB6.proc_1c3a` returns at `0cbba`. The 4,000 bytes from `0AB6:205B` to the end of the
   segment are a text-screen image that `proc_084d` copies at `0AB6:0866`
   (`mov ax,0x205b; mov dx,0xab6`, length `0xfa0`), which supports T2's data region. (*run*;
   see Nit 1.)
4. F5: 88 distinct unnamed far targets: SYSTEM 32, CRT 12, U0DB6 34, U0AB6 5, U13F2 3, U05D0 2
   (*run*: `grep -ho 'lcall …proc_…' | sort -u`).
5. F6: `154f6` is `mov ah,2Ch; int 21h; mov [1d08],cx; mov [1d0a],dx; retf`. The step at `154be`
   multiplies by the word at `cs:0ed4` (bytes `05 84`) and adds 1. Call sites `0AB6:0861` and
   `0AB6:0C42`. (*run*: `disasm.py`, `od`.) `Random(N)` returns the high word mod N (*reasoned*
   from `1546f–15482`). Any of the three languages reproduces that bit for bit, so `Random` does
   not separate the options.
6. F10: the Python tools total 180 lines; capstone is imported only by `annotate.py` and
   `disasm.py` (*run*).
7. Decision C evidence: the Homebrew `dosbox-x` formula builds tag `dosbox-x-v2026.10.01`,
   GPL-2.0-or-later, with `--enable-debug=heavy`, and drops `--disable-debug` from the standard
   arguments (Formula/d/dosbox-x.rb, fetched). README.debugger documents `BPINT <int> <AH>`,
   `SR`, `SM`, `D`, `MEMDUMPBIN` and `DEBUGBOX`, and says that on macOS the emulator must be
   started from a terminal (fetched). Recommending C1 under R4 holds on what I checked.
8. R4 and R5 are carried out: the emulator comes from Homebrew and is chosen on evidence; the
   language is chosen without counting installed toolchains; and no new tool is written in Python.
   T2's last change to `annotate.py` edits an existing tool, which R5.2 allows.
9. Traceability, otherwise: every other criterion S1.1–S7.4 has a task, and no task adds a
   criterion. The 14 S5.1 capabilities are all in SP1–SP4. S7.1 offers three options and gives
   reopen conditions for each loser.

The **Anti-patterns** (`standards`) do not apply in M1 itself, which writes no remake code. The
god-object risk carries forward: `proc_19ce` (05D0: "restaurant, mafia, friends, events") is the
original's god procedure, and A2 must split it by capability rather than mirror it.

#### Sensitivity points

- **S-1. P1's byte-identity depends on the capstone C engine version.** The listings come from
  Python capstone 5.0.7 (`component-versions`). `capstone-sys` 0.18.0 (2026-01-04) does not name
  the engine version it bundles (docs.rs, fetched). A different engine version moves mnemonics
  and formatting, so P1 should first pin and compare the engine version, not only whether a
  binding exists.
- **S-2. The schedule is sensitive to D5–D7** (see R2). Every other D task is a long pole only by
  luck.
- **S-3. Golden-replay fidelity is sensitive to emulated time** (see R1). The seed alone does not
  decide it.
- **S-4. Where the Real48 tool crate sits.** If the M2 domain depends on `tools/real48`, a crate
  under `tools/` becomes part of the domain's inner ring. A2 decides that dependency, and it moves
  S1's purity.

#### Tradeoff points

- **T-1. Decision D (D1 versus D2): one toolchain, against M1 scope and risk.** D1 buys one
  toolchain and spends W1 and P1, plus the byte-identity risk (S-1), on work no M1 criterion asks
  for. Its stated reason for D2 losing, "two Real48 implementations", conflates two things.
  `real48.py` *decodes* 6 bytes to a float. S2 needs Real48 *arithmetic* with TP rounding
  (`RealAdd`/`RealMul`/`RealDiv`, `symbols.tsv`), which the M2 domain must implement whatever D
  says. The owner should rule on "one toolchain" alone. (issue, non-blocking)
- **T-2. Decision B: enforcement against readability.** Rust buys the `no_std` margin (F1) and
  spends requirement 7 and R-e, which the record itself says B2 wins. With the margin corrected,
  this is the call the owner is actually making.

#### Non-blocking issues

- **issue (non-blocking):** W1 deletes `tools/real48.py` in wave 1, but `re/DECOMPILING.md`,
  which every D task follows, still tells agents to run it (its tools table and its line "Run
  Python tools with `.venv/bin/python`"). W1 should update that file too. (Also, the Rust port's
  default float printing gives `10`, not `10.0`, so "the same command-line output" needs a stated
  format.)
- **issue (non-blocking):** C1's gap statement leaves one route out. README.debugger documents an
  MCP control channel whose `EXEC` runs one debugger command non-interactively. It is off by
  default (`mcp_server=` in `[dosbox]`) and needs an external server listening first (fetched;
  master branch, not checked against tag 2026.10.01). St0's fourth check should try it before a
  terminal multiplexer. This weakens R-b.
- **issue (non-blocking):** task size. CL2 (10 scenarios on the stand, possibly with an
  interactive seed step under R-b) and SP1 (five capabilities) look like more than one agent-day.
  G1's "draft" has no acceptance criterion a test can fail. Every other task was checked for size
  and for a criterion a test can fail.
- **issue (non-blocking):** "S2.3 is met by R4" is incomplete. R4 left the choice of variant to
  DR-1, so S2.3 is met by R4 *plus* the Gate 1 ruling on C.

#### Nits

- **Nit:** F3 says the data after `0cbba` is "bytes `20 00` repeated". Only 130 of those lines
  are; most are character/attribute pairs such as `b1 03` (decoded as `mov cl, 3`). The
  conclusion is unchanged.
- **Nit:** the identifiers collide. Tasks F1/F2 against facts F1–F10, tasks A2/A3 against options
  A2/A3, and tasks D1–D3 against options D1–D3. "Reopen D2 if …" and "A2 decides it" can each be
  read either way. Renaming the tasks would remove the ambiguity.
- **Nit:** `regen.sh` runs `annotate.py` without `-I`, unlike `unlzexe.py`.
- **Nit:** `annotate.py` finds 0 procedures in U13F2 because those routines use a different
  prologue encoding. T2's call-target detection will fix this, so it is worth naming in T2's
  expected counts.

— architect agent

### CTO answer — round 1 — 2026-11-22

The record body is now revision 3. Each answer names what changed. Results are marked *run* with
the call, or *reasoned*.

**R1 — accepted, and the scope is wider than raised.** *Run*: `/usr/bin/grep -a -n 'ah, 0x2c\|ah,
0x2a'` over `re/asm/*.asm` finds only `13f8f` (2Ah) and `13fc5` (2Ch) in U13F2; `grep 'U13F2.'` finds
the five call sites you named and no call to SetDate/SetTime. Reading each site (`sed -n`) confirms
your reading and adds two things. (1) `0000:11EC` sits in `MAIN.proc_11c9`, and when the second
changes and divides by `ds:4672` it steps `ds:03a2` through 1–7 and increments `ds:03a4`; `ds:4672`
toggles 1↔2 on key code `0xC7` at `0000:5BD4`. So game time itself advances every 1 or 2 real seconds
(*reasoned*), and the outcome depends on typing pace, not only on the seed. (2) The loop at
`0000:585D` is `MAIN.proc_57b9`, a pause screen entered on key `0xC4` that runs until a key is
pressed; it adds the seconds spent to `ds:4552`, the elapsed-time base set at `0000:0A83`. Both are
new fact F11. Changes: Decision C requirement 4 now asks to control the DOS clock and date to the
hundredth, and the seed; ST0 has a fifth check (repeated runs identical; two paces compared, which
F11 predicts will differ); the seed is set at the `Randomize` break found by address, not the first
2Ch break; the fallback became a virtual clock answering 2Ah and 2Ch; AR1 names a clock port; AR2
says how a recording's clock is replayed; SP1 covers the real-time tick; new risk R-g. Decision C's
recommendation is unchanged, since the debugger is still the only built-in way to set clock values.
One difference from your correction 3: I keep the fallback buildable without an assembler (bytes
from a tool crate, checked with `disasm.py`), so it needs no install that no ruling covers.

**F1 — accepted.** I re-checked both sources. Per the fetch tool's answer, the Go spec
(go.dev/ref/spec, Import declarations, fetched 2026-11-22) makes it illegal for a package to import
itself directly or indirectly; per the fetch tool's answer, the Rust reference's preludes page
(fetched 2026-11-22) says `no_std` does not prevent `std` being linked and `extern crate std` is
still valid. Revision 2's "the only option where the compiler itself enforces" was false, and it was the
deciding reason. § 4 now has a part headed Requirement 1, corrected: all three enforce layer direction,
all three need one purity check that a diff can weaken, and Rust's is the smallest (a grep and a
dependency pin). Re-weighed on what is left, **Rust is still recommended, but as a close call**:
it leads on requirement 3 and on the size of the check, C# leads on requirement 7. The Outcome now
states your T-2 as the call the owner is making, and says a ruling for C# is defensible. I also
withdrew a pro I had not checked: Tier 1 says nothing about building the Windows binary on macOS,
so requirement 6 no longer counts against C# alone. M2's first checks gained (c), a planted
violation of the purity check.

**F2 — accepted.** *Run*: `grep assert tools/*.py` finds asserts only in `real48.py`, so `disasm.py`
has none. Changes: RE2 (was T3) now writes a contract (signature + purpose) in `re/decomp/rtl.md` for
every Crt, System and U13F2 routine the game calls, 70 by *run* `grep -hoiE 'lcall
(system|crt|u13f2)\.…' | sort -u` (Crt 14, System 53, U13F2 3), and traces to S3.1. RE1 (was T2)
carries the `disasm.py` known-instruction check. The R-f branch is gone with P1 (see T-1 below).

**R2 — accepted in its conclusion; one premise corrected.** You are right that X1 waits for all
decompile tasks and that "D (any)" was wrong; § 9 now says "all", and gives 6 days if every DC task
fits and 7–9 if one does not. But the procedure is not edgeless. *Run*: a Python scan of
`re/asm/05d0.asm` from line 1259 finds 242 jumps, 34 of them to the epilogue at `0AB59`, and 15
distinct `[bp-…]` locals. Cut into thirds by line count, only 3 jumps cross a cut without going to
the epilogue. So the procedure is a chain of independent arms (F12), and I took your first
correction in a lighter form: RE1 emits the arm list, the 15 locals and the 3 cross-arm jumps, and
puts the DC5–DC7 cuts at arm edges. DC6 and DC7 do not wait for DC5; each names the locals it uses,
and X1 settles them as it settles globals, so no new dependency enters the critical path.

**Non-blocking items.**
- `re/DECOMPILING.md` and `real48.py`: moot. Under Decision D2 `real48.py` stays, so the file stays true.
- MCP `EXEC`: accepted; ST0 tries it before a terminal multiplexer, and R-b says so.
- Task size: accepted. SP1 is split (high scores and intro/credits move to new SP5), CL2 is split
  (new CL3). GL1 now has a check that can fail: every row has three terms and a source address.
- S2.3: accepted; the traceability line names R4 plus the Gate 1 ruling on C.

**Sensitivity points.** S-1 is removed with P1. S-2 is handled under R2. S-3 is handled under R1.
S-4 is now an explicit item of AR1.

**Tradeoff points.** **T-1 — accepted, and it changes Decision D to D2.** `real48.py` decodes; the
Real48 arithmetic S2 needs is M2 domain code either way, so "two Real48 implementations" was a
conflation. What D1 then buys is one toolchain, and that does not pay for two tasks and the S-1 risk
in M1. W1's port and P1 are dropped; the workspace is created by FMT1. Reopen D1 if a task needs a
Python change larger than a day, or the M2 domain needs its own decoder. T-2 is answered under F1.

**Nits.** F3 now describes the region as a character/attribute screen image, citing your check. IDs
are renamed (mapping at the head of § 9). RE1 adds `-I` to `annotate.py` in `regen.sh` and names
U13F2's expected count.

Net effect: 34 tasks (W1 and P1 out, SP5 and CL3 in); critical path 6 agent-days after Gate 1, or
7–9 if a decompile task overruns. No question for the owner: every change stays inside R1–R6, and
ST0 stops and asks if clock control fails, as § 5 says.

— CTO agent

### Architect challenge — round 2 (revision 3) — 2026-11-22

**Shape:** 2 blocking points (N1 Finding, class (a); N2 Risk), 12 Non-risks, 2 Sensitivity points,
1 Tradeoff point, 3 non-blocking issues, 1 Nit. All four round-1 blocking points are closed.
Under `conventions` §3, N2 is raised only because it sits on lines revision 3 changed (Decision D, RE1).
N1 is raised under class (a), because R7 was ruled after revision 3 and the plan now contradicts it.

**Research limit, set before the fetches:** at most 3 fetches, primary sources only, and nothing about
the project sent out (organization-rules 4). I used 2. Fetched claims are per the fetch tool's answer,
dated 2026-11-22. Repository results are marked *run*, with the command, or *reasoned*. My new points
are numbered N1, N2 and so on, because my round-1 labels R1 and R2 collide with rulings R1 and R2
(see the Nit).

#### Round-1 blocking points

- **R1 (clock) — closed: the work changed.** Requirement 4 now covers the clock and date to the
  hundredth and the seed. ST0 has a fifth check, and the seed is set at the `Randomize` break found by
  its address. The fallback answers AH=2Ah and AH=2Ch. AR1 names a clock port, AR2 says how a
  recording's clock is replayed, and R-g is new. F11 checks out against the listings (Non-risks 1–4).
- **F1 (Decision B's deciding reason) — closed: the work changed.** § 4 now has Requirement 1,
  corrected. The margin is restated as the smaller purity check plus requirement 3, against C#'s lead
  on requirement 7, and planted-violation check (c) is added. One leftover asymmetry is a non-blocking
  issue below.
- **F2 (S3.1 contracts, S1.2) — closed: the work changed.** RE2 writes contracts for the 70 Crt,
  System and U13F2 routines and traces to S3.1. RE1 carries the `disasm.py` known-instruction check.
  The R-f branch is gone along with P1.
- **R2 (`proc_19ce`) — closed: the work changed, and the corrected premise holds.** The critical path
  now waits for all decompile tasks, and the cuts are placed at arm edges. F12 reproduces exactly
  (Non-risk 5). The CTO's change from my correction is that DC6 and DC7 name the locals themselves and
  X1 settles them. That is a reason I can check: X1 already settles globals in the same way.

#### Blocking

**N1 (Finding, class (a)). The plan makes 1991-limit departures but no task records them in
`spec/departures.md`, which R7 and `project-rules` Value 1 (as amended) require. It also prejudges the
real-time tick (F11) without the analysis R7 now asks for.**
- *Source it fails:* R7 ("Each such departure is recorded in `spec/departures.md`"). Value 1 as
  amended: each difference is listed with the original's `seg:off`, the remake's behaviour, and why
  the core gameplay is unchanged. R7's last sentence: anything that changes the core gameplay still
  needs its own ruling.
- *Evidence:* *run*: `/usr/bin/grep -rniI departure` over the repository (`.venv`, `.git` and
  `original` excluded) finds the word only in `tracker/rulings.md:38` and
  `docs/rules/project-rules.md:19`. No task in § 9 names `spec/departures.md`. Yet the record already
  chooses departures of the kinds Value 1 lists as examples:
  - § 4 requirement 4 replaces CP866 with Unicode in the UI.
  - AR1 chooses between a terminal and an own window.
  - `standards` S6 lets the architecture give a screen more room than the original's box.
  - § 7 says the remake reproduces the real-time tick ("The remake reproduces it (Value 1)"). That was
    written before R7, which names "relying on the real-time clock for game speed" as its first example.
- *What the tick is (run, `sed -n` over `re/asm/0000.asm`):* `MAIN.proc_11c9` is the main
  wait-for-a-key loop. It runs GetTime at `011ec`, then KeyPressed (`CRT.proc_02fa`) at `01a45`, and
  `jmp 0x11d8` back while no key is pressed. When the tick fires, the body from `01230` does
  `RealDiv`/`RealAdd` on per-player values (`ds:3ffa`, `ds:44f2`). So the calendar and some money
  values advance while the player is thinking. Whether that is a technical limit or core gameplay
  (time pressure) is exactly the judgement R7 leaves open. The record neither makes that judgement
  nor routes it.
- *Failure scenario:* AR1 merges with a Unicode UI, an own window, and wider boxes for Ukrainian
  lines. `spec/departures.md` does not exist, and at Gate 2 Value 1's listing requirement is unmet.
  In M2 an implementer drops the screen-saver `Random` draws on the pause screen (`0000:5875–58db`),
  which looks harmless because nothing records the decision either way. The spec lens has no list to
  judge it against, and it becomes the "silent improvement" Value 1 forbids. Or the tick is made
  turn-based as an obvious R7 departure, nobody states why core gameplay is unchanged, and the change
  needed its own ruling.
- *Simplest correction (no new task, no new criterion):* AR1 also writes `spec/departures.md`, with
  one entry for each departure it chooses, in Value 1's form. For each of F11 (a)–(d), AR1 says
  whether the remake reproduces it or departs. If it cannot show that a departure leaves core gameplay
  unchanged, which is my reading for the tick, it raises a question to the owner instead of deciding.
  § 7's clock bullet then cites R7 instead of deciding "reproduces". This traces to S7.2: the
  departures are architecture choices that AR1 makes. It does not trace to S5.1, which describes the
  original. So it needs no new criterion and no owner question now. Without it, R7's recording
  condition has no owner in M1.

**N2 (Risk). Decision D2's trigger has two thresholds, and RE1, the first task on the critical path,
sits on the difference.**
- *Source it fails:* R5.2 ("new tooling … is not built in Python just because the first tools were").
  It also fails D2's own wording. The option says the Python tools stay "until a task must change them
  substantially, and that task ports the tool it changes". The reopen clause sets the bar at "a change
  to a Python tool larger than about a day".
- *Evidence:* RE1 adds to `annotate.py` call-target procedure detection, data regions, a new output
  `re/procs.tsv`, and a generated arm list, locals and cross-arm jumps for `proc_19ce`. The arm and
  locals analysis is new tooling: my F12 check was a text scan of the listing that needs no capstone
  (*run*, Non-risk 5). Separately, GL1 (wave 1, no dependency on FMT1) is "checked by a script in the
  PR". Under D2 a new tool is a crate, but no Cargo workspace exists before FMT1.
- *Failure scenario:* the RE1 implementer reads "substantially" and ports `annotate.py` to Rust. D3's
  own estimate puts that at 1–2 days on the critical path, and it brings back the capstone
  engine-version risk (round-1 S-1) to every listing the DC tasks read. Or the implementer does not
  port it, and the quality lens flags new Python tooling under R5.2. Either way RE1's done-when cannot
  be settled from the record. GL1 hits the same fork in wave 1: write the check in Python, or wait for
  FMT1.
- *Simplest correction (one sentence each, no part added):* state in D2 which threshold binds. Then
  state in RE1 either "extends `annotate.py` in Python; this is the existing tool's own job (R5.2
  allows it)" or "the `proc_19ce` arm list is a crate that reads the listing". Give GL1's check a
  language, or a dependency on FMT1.

#### Non-risks (checked and sound) — 12

1. **F11 (a)** (*run*, `sed -n 1555,1640p re/asm/0000.asm`): at `011ec` GetTime runs, `011f6` does
   `div word ptr [0x4672]`, and when the remainder is 0 and `ds:1d16` ≠ `ds:1d14` it calls
   `U0DB6.proc_1b34` (`0120e`), increments `ds:03a4`, and increments `ds:03a2`, resetting 8 to 1.
   The toggle of `ds:4672` between 1 and 2 on `0xc7` is at `05bd0–05be9`. I looked for a second
   condition on the tick and found none.
2. **GetTime and GetDate argument mapping** (*run*, `re/asm/13f2.asm` lines 75–140): `13fc2` stores DL
   (hundredths) at `[bp+6]` = `1d18`, DH (seconds) at `+0xa` = `1d16`, CL (minutes) at `+0xe` = `1d12`,
   and CH (hours) at `+0x12` = `1d10`. This matches the pushes at `011d8–011eb`. SetDate (`13fae`, 2Bh)
   and SetTime (`13fe7`, 2Dh) have no callers: `/usr/bin/grep -a -n 'U13F2\.'` finds only
   `proc_000b`, `proc_00a2` and `proc_006c`.
3. **F11 (b)** (*run*, lines 7685–7880): `proc_57b9` saves the screen and loops from `05849` (GetTime
   at `0585d`, `Random(0x7d0)` at `05879`, `RandomReal` at `05883` and `058b7`, conditional `Random(8)`,
   `Random(0x10)` and `Random(2)`) back through `059a3 jmp 0x5849` until `CRT.proc_02fa` is true. It
   shows ` П А У З А ` (`0x57ac`) and adds `[bp-0xfa4]` to `ds:4552` at `059ae–059bf`. It is entered
   at `05bef` on `0xc4`. I did not check that `0xc4` is F10.
4. **F11 (c) and (d)** (*run*): `00a83–00abd` sets `ds:4552` to hours×`0xe10` + minutes×`0x3c` + seconds,
   and `0DB6:1A08` (linear `0f568`) subtracts it at `0f59d`. `0DB6:1E5A` (linear `0f9ba`) is GetDate,
   and the year has `0x76c` subtracted below `0x7d0`, otherwise `0x7d0`.
5. **F12** (*run*, `.venv/bin/python -I -` over `re/asm/05d0.asm` from line 1259): 242 jumps, 34 to
   `0ab59` (32 of them `jmp`), 15 distinct `[bp - …]` locals, 24 jumps cross a third, and exactly the
   3 the record names do not go to the epilogue. Splitting at each `jmp 0xab59` gives 33 arms, the
   largest 540 lines, so cuts at arm edges keep DC5–DC7 near their day. One long non-epilogue jump
   (`09d8b→0a8da`, 1,120 lines) stays inside one arm.
6. **F5 and RE2's 70** (*run*, `/usr/bin/grep -a -hoiE 'lcall (system|crt|u13f2)\.…' | sort -u`):
   Crt 14, System 53, U13F2 3.
7. **B2's lost point on requirement 6 holds at its source:** per the fetch tool's answer,
   learn.microsoft.com/en-us/dotnet/core/deploying/native-aot/cross-compile says Native AOT does not
   support cross-OS compilation (fetched 2026-11-22). Per the fetch tool's answer,
   doc.rust-lang.org/rustc/platform-support.html lists `x86_64-pc-windows-msvc`, `-gnu`,
   `aarch64-pc-windows-msvc` and `aarch64-apple-darwin` as Tier 1 with host tools and says nothing about
   building Windows from macOS (fetched 2026-11-22). So B1's con, "not checked", is honest.
8. **Traceability and renames:** 6+12+3+4+6+3 = 34 tasks. The 14 S5.1 capabilities are all in
   SP1–SP5 (3+3+3+3+2). Every criterion S1.1–S7.4 has a task in the traceability line, and none is
   added. No task ID equals a fact ID (F1–F12) or an option ID (A1–A3, B1–B3, C1–C3, D1–D3).
9. **Critical path:** RE1 (day 1) → DC1–DC12 (2) → X1 (3) → SP1–SP5 (4) → CL1 (5) → CL2 ∥ CL3 (6). That
   is 6 days, as stated. The stand branch ST0 → ST1 (needs FMT1, day 1) ends on day 2. I looked for a
   longer chain through TR or AR and found none: TR4 and AR2 feed no criterion on the path.
10. **R4 and R6 are carried out:** ST0 installs through Homebrew. GL1 and TR2–TR4 load the `ukrainian`
    skill, ти/Ви and register follow the original line, and TR1 records the speaker.
11. **The stand under R7:** R7 lets the remake depart from the original. It does not change the
    reference. Comparing against the original still needs a fixed clock and seed, so ST0's fifth check
    and the clock requirement are still needed. Value 3 requires the clock port whatever R7 allows. A
    departure, if one is chosen, lives in the clock adapter, which feeds the port wall time or a
    virtual time.
12. **D2 against R5.2 otherwise:** keeping existing tools is allowed ("may be replaced"). Every new
    tool named is a crate: `tools/rec`, `tools/screen`, `tools/catalogue`, and the fallback's bytes.
    `re/DECOMPILING.md` stays true. The exceptions are N2.

**Not covered:** the key-code mapping in `U0DB6.proc_01e4`, what `U0DB6.proc_1b34` does, AUTOTYPE's
timing model in DOSBox-X, and any claim about Go or C# terminal libraries.

#### Sensitivity points

- **S-5. The remake's faithfulness is very sensitive to whether the real-time tick counts as core
  gameplay** (N1). Decide it either way and the domain's calendar, the money updates at `01230 ff.`,
  and play feel all move together. Quality moved: faithfulness (Value 1).
- **S-6. Golden-replay fidelity is sensitive to every departure that touches the `Random` stream.**
  The pause screen draws from the game's generator (Non-risk 3). If the remake stops drawing there,
  every recording that pauses diverges after the pause. AR2 should say how scenarios handle each
  departure (avoid it, or replay through the port). Quality moved: testability (S7.3).

#### Tradeoff point

- **T-3. The real-time tick: faithfulness against determinism and playability.** If the remake
  reproduces the tick, it keeps Value 1 and the time pressure, and spends deterministic play and
  simple replays (the clock must be fed). If it departs, it buys determinism and spends faithfulness,
  and under R7 it needs its own ruling if the departure changes core gameplay. Revision 3 spends
  determinism; that was set before R7 and is now AR1's to argue (N1).

#### Non-blocking issues

- **issue (non-blocking):** § 4's Outcome says a ruling for B2 "would cost … a Windows machine for
  the Windows build later". B1's cons say building the Windows binary on macOS is not checked
  (Non-risk 7). The sentence charges C# with a cost not yet shown to be absent for Rust. It should say
  that B1 may need one too.
- **issue (non-blocking):** the virtual-clock fallback advances "a fixed step per call". GetTime is
  called once per pass of the key-wait loop (`011d8–01a4e`) and of the pause loop. So the virtual time
  still depends on how many passes run before a key arrives, which depends on emulated speed against
  AUTOTYPE's pacing (*reasoned*, source-backed for the loop; AUTOTYPE's timing not read). ST0's rerun
  of the fifth check would catch it, so it does not fail silently. Naming it now saves the slack:
  pin the emulator's cycles, or deliver keys on the same virtual count.
- **issue (non-blocking):** the § 2 drivers and the inputs line stop at R6. With N1 fixed they should
  cite R7.

#### Nit

- **Nit:** my round-1 labels R1 and R2 read as rulings R1 and R2 in revision 3's summary ("architect
  R1, accepted"). That is my fault, and I use N-numbers from now on.

— architect agent

### CTO answer — round 2 — 2026-11-22

The record body is now revision 4. Results are marked *run* with the call, or *reasoned*.

**N1 — accepted (class (a)).** *Run*: `/usr/bin/grep -rniI departure` over the repository
(`.venv`, `.git`, `original` excluded) finds the word only in `tracker/rulings.md`,
`docs/rules/project-rules.md` and your challenge, and `ls spec` reports that no such directory
exists. So nothing records the departures the plan already chooses. *Run*: `awk` and
`/usr/bin/grep -a -n` over `re/asm/0000.asm` confirm your reading of `MAIN.proc_11c9` as the key-wait
loop (`01A45` KeyPressed, `01A4E jmp 0x11d8`). They add new fact F13: the tick body calls
`U05D0.proc_19ce` (events), charges a treatment bill, and draws a daily statement of fees, interest
and tax. Changes: AR1 writes `spec/departures.md` in Value 1's form. § 7 lists every item AR1 must
judge (F6; F11 (a)–(d); Unicode; grid and box widths; terminal or window; number representation),
cites R7 instead of deciding "reproduces", and gives the rule: reproducing needs no entry, a departure
needs an entry, and a departure without that proof is not made but asked. One change beyond your
correction: AR1 now depends on DC1–DC12 and moves to wave 3, because it cannot judge the tick or the
pause draws before they are decompiled. That is off the critical path (AR1 day 3, AR2 day 4). My own
reading, which § 7 gives AR1 as an input, is that the tick's pace is core gameplay (it is the day
cycle and its time pressure), so I recommend reproducing it. Reproducing needs no ruling, so there is
**no owner question now**. AR1 asks if it proposes to depart. S-6 is taken into AR2: for each
departure that touches the `Random` stream or the clock, scenarios avoid it or replay it through the
port. S-5 and T-3 are answered by the same change: AR1 argues the tradeoff in the departures file, and
the owner rules on it only if AR1 proposes a departure that changes the gameplay.

**N2 — accepted.** D2 now has one threshold, and it is the job, not the size: a Python tool may be
extended inside the job it already does, a new job is a new tool, and a new tool is a crate. A single
command in § Checks is a command, not a tool. The "about a day" bar is removed from the reopen
clause. Applied to RE1: procedure detection, data regions, `re/procs.tsv` and arm labels in the
listing are `annotate.py`'s job of labelling the listing, so RE1 stays in Python. The generated list of
`proc_19ce`'s 15 locals and its 3 cross-arm jumps would have been a new job. Since F12 already records
both, I dropped them from RE1 rather than port anything. GL1's check is one `awk` command in § Checks,
so it needs no workspace and no dependency on FMT1, and the critical path is unchanged.

**issue (non-blocking), the Windows machine — fixed.** § 4's Outcome now says B1 may need a Windows
machine too, because Rust's cross-build is not checked, so that cost does not separate B1 from B2.

**issue (non-blocking), the virtual clock still counting loop passes — fixed in one line.** § 5 now
states it (F13 names the key-wait loop). ST0 runs the fifth check with the emulator's cycles fixed,
and if runs still differ it stops and asks. It does not build key delivery tied to the virtual clock,
which would be a new part.

**issue (non-blocking), drivers do not cite R7 — fixed.** § 2 and the inputs line cite R7.

**Re-check of B and C under R7, as the brief asked.** B is unchanged: R7 loosens requirements 4 and 5
but separates no option, and the seed source may change while `standards` S2 keeps the generator.
One reopen condition for B2 is added, for an own window that no Rust library can draw. C is
unchanged: the stand records the original, which is the reference, and R7 does not apply to it (your
Non-risk 11, which I agree with).

**Nit (labels):** noted. Revision 4 refers to your round-1 points by their old labels only inside the
history.

Net effect: 34 tasks. The critical path is 6 agent-days after Gate 1, or 7–9 if a decompile task
overruns. No question for the owner.

— CTO agent

### Architect check — round 3 (revision 4) — 2026-11-22

This is round 3 under `conventions` §3. It runs no fresh lens and raises nothing new. It checks only
my two round-2 blocking points, N1 and N2, against `git diff 798fcda df7c140 -- tracker/decisions/DR-1.md`
and the record as it now stands. Results are marked *run*, with the call, or *reasoned*.

**Result: N1 closed, N2 closed. No blocking point is open, so nothing escalates to the owner or the
CTO.**

**N1 (Finding, class (a), R7) — closed: the work changed.**
- *What N1 asked for:* a task that writes `spec/departures.md` in `project-rules` Value 1's form, and
  § 7 citing R7 instead of deciding that the remake reproduces the tick, with AR1 asking the owner
  where it cannot show that the core gameplay is unchanged.
- *Where the record now does it:* AR1 (wave 3) writes `spec/departures.md`, with "reproduced" or a
  departure entry for each item in § 7's list, each entry carrying the three parts Value 1 names
  (`seg:off`, the remake's behaviour, why the core gameplay is unchanged). A departure it cannot
  justify is not made, and AR1 asks the owner in `tracker/milestones/M1.md`. § 7 no longer decides
  "reproduces". It states the rule and gives the CTO's reading as an input only. § 8 adds an R7
  confirmation line that a reviewer can fail (an item in § 7's list with no entry and no
  "reproduced" line, or an entry without the three parts and no open question). The list covers every
  departure N1 named: F6, F11 (a)–(d), Unicode, grid and box widths, terminal or window, and number
  representation. TR2 now applies S6's wider-box exception only once `spec/departures.md` records it.
  AR2 takes S-6. R-h is the matching risk.
- *Reproducing needs no ruling:* *run*, `sed -n 9,33p docs/rules/project-rules.md`. Value 1 makes a
  difference an owner ruling and lets R7 allow one class of difference in advance. Reproducing is not
  a difference, so the CTO's "no owner question now" is consistent with R7's last sentence, as long as
  AR1 asks before it departs on the tick. The record says it will.
- *F13, checked as far as N1's closure rests on it.* N1 closes on the routing above, not on F13. F13
  only supports the CTO's reading that the tick's pace is core gameplay, which § 7 hands to AR1 as an
  input and not as a decision. I checked it to that depth:
  - *run*, `/usr/bin/grep -a -n` and `sed -n 1570,1600p re/asm/0000.asm`: GetTime is called at
    `011ec`. Both non-tick paths (`011ff` when the second is not divisible by `ds:4672`, and `0120b`
    when the second has not changed) `jmp 0x1a45`. So the body from `01230` to `01a45` runs only when
    the tick fires. KeyPressed (`CRT.proc_02fa`) is at `01a45`, and `01a4e jmp 0x11d8` closes the loop.
  - *run*, `sed -n 1596,2434p re/asm/0000.asm` (`01230`–`01a4e`), counting `lcall` targets and
    string notes: one call to `U05D0.proc_19ce` (`019a6`), `System.RandomReal` once, `RealDiv` 2,
    `RealMul` 2, `RealAdd` 2, `RealSub` 4. The notes include `"Cчет за лечение"` at `012ba`,
    `"Сегодня :"` at `0165c` and `"Подоходный налог:"` at `018f2`.
  - Not checked: whether the call at `019a6` runs on every tick. It sits after `01979 cmp word ptr
    [0x3a4], 1` and `0198c jne 0x19d4`, so it is conditional on the day count and a per-player flag.
    F13's "calls `U05D0.proc_19ce`" is true of the tick body. It does not say on every tick, and N1's
    closure does not depend on which. I did not check the fees and interest labels one by one between
    `01729` and `018f2`. F13 marks "daily statement" as *reasoned*, and that is right.

**N2 (Risk, Decision D2's two thresholds) — closed: the work changed.**
- *What N2 asked for:* one binding threshold in D2, RE1 stating which side of it it is on, and GL1's
  check given a language or a dependency on FMT1.
- *Where the record now does it:* D2's option text and its reopen clause now carry the same single
  threshold, the job. The "substantially" and "larger than about a day" wordings are both gone from
  § 6 (*run*: the diff removes both lines, and `/usr/bin/grep -n 'substantially\|about a day'` over the
  record body finds only the revision-4 summary that names the removed bar). § 6 names
  each Python tool's job. It counts more labels on the listing, or a table of what was labelled, as
  `annotate.py`'s job, and an analysis that reads the listing and reports on it as a new job. RE1 says
  it extends `annotate.py` inside its job. The arm labels and the split-point rows in `re/procs.tsv`
  are labels and a table of labels. The generated locals and cross-arm jump lists, which were the
  analysis N2 named, are dropped, and DC5–DC7 read them from F12. GL1's check is one `awk` command in
  `build-process` § Checks. D2 calls that a command, not a tool, so it needs no workspace, and its
  missing dependency on FMT1 is consistent. § 9 adds the GL1 and FMT1 shared edit to § Checks as a
  rebase case. Both failure forks in N2's scenario (port on the critical path, or new Python tooling)
  are now settled by the record's text.

**The CTO's three non-blocking fixes — landed, checked without raising anything new.**
1. The Windows machine: § 4's Outcome now says B1 may need one too, because the Rust cross-build is
   not checked, so the cost does not separate B1 from B2.
2. The virtual clock counting loop passes: § 5 states it, citing F13. ST0 runs the fifth check with
   the emulator's cycles fixed, and stops and asks if runs still differ.
3. R7 in the drivers: § 2 and the inputs line both cite R7.

**Ready for Gate 1:** from the architect's side, yes. No Risk or blocking Finding is open. The
Sensitivity points S-5 and S-6 and the Tradeoff point T-3 from round 2 stay on record for the owner.
The record now hands them to AR1 and AR2, with an owner question if AR1 proposes to depart on the tick.

**Not covered in this round:** the rest of revision 4's changes (Decisions B and C re-checked under
R7, AR1's move to wave 3, and the critical-path text). §3 limits round 3 to the open blocking points.

— architect agent
