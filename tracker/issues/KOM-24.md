# KOM-24 — AR1 — Remake architecture and spec/departures.md

- **Status:** Done — merged by PR-24 (merge commit af7f622); follow-up KOM-58
- **Wave:** 3
- **Depends on:** KOM-3 (GL1), KOM-7 (DC1), KOM-8 (DC2), KOM-9 (DC3), KOM-10 (DC4), KOM-11 (DC5), KOM-12 (DC6), KOM-13 (DC7), KOM-14 (DC8), KOM-15 (DC9), KOM-16 (DC10), KOM-17 (DC11), KOM-18 (DC12); Gate 1 ruling on B — met by R8 (Rust)
- **Branch:** `kom-24-ar1-remake-architecture-and-spec-departures`
- **Source:** DR-1 revision 4 § 9, task AR1, approved by R8 (2026-11-22)

## What it builds

`docs/architecture.md`: layers per `standards` S1, domain capabilities (the S5.1 list), use cases, ports including a clock port (F11), adapters, composition root, crate layout in the workspace, which tool crates the domain may depend on (S-4), terminal-or-window choice with its library, and the build checks for the dependency rule (DR-1 § 4, checks a–c). **And `spec/departures.md` (R7):** for each item in DR-1 § 7's list, either "reproduced" or a departure entry with the original's `seg:off`, the remake's behaviour, and why the core gameplay is unchanged. A departure it cannot justify that way is not made, and AR1 asks the owner in `tracker/milestones/M1.md` instead.

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. `docs/architecture.md` has a section for each of: layers, domain capabilities (every S5.1 capability), use cases, ports (including a clock port), adapters, composition root (S7.2).
2. It gives the crate layout, which tool crates the domain may depend on, and the terminal-or-window choice with its library.
3. It states how the dependency rule is enforced in the build: checks (a) a planted outward `use` from the domain crate into an adapter crate fails `cargo build`; (b) a planted `use std::fs` in the domain fails; (c) the `extern crate std` grep and the domain dependency pin fail on a planted violation (S7.2; DR-1 § 4).
4. `spec/departures.md` has an entry or a "reproduced" line for each of: F6 clock seeding; F11 (a) the tick; F11 (b) the pause screen's draws; F11 (c) elapsed time; F11 (d) the date; Unicode in the UI; the grid size; box widths; terminal or window; number representation (DR-1 § 7, § 8 R7).
5. Every departure entry has the original's `seg:off`, the remake's behaviour, and why the core gameplay is unchanged — or a question for the owner is open in `tracker/milestones/M1.md` (DR-1 § 8).

## Traces to (M1, quoted from `tracker/milestones/M1.md`)

*Scope: with `spec/departures.md`, which R7 requires; no criterion added (DR-1 § 9 traceability).*

- **S7.2** — `docs/architecture.md` gives the layers per `standards` S1: domain capabilities, use cases, ports, adapters, composition root, and how the dependency rule is enforced in the build.

## Rulings and contracts to respect

- R1 — process: one issue → one branch `kom-<n>-<slug>` → `tracker/prs/PR-<n>.md`; the implementer edits `tracker/` only in its own PR file and comments on this issue (`build-process` § Roles table)
- R2 — nothing is built for a target platform in M1
- R8 — this task is filed exactly as DR-1 revision 4 § 9 states it; a criterion this task seems to lack is a question in a comment here, not extra work
- R7 and `project-rules` § Value 1 (departures)
- `standards` S1 (layers), S2, Anti-patterns
- `project-rules` § Values 3, 6 (cited)
- R8 (Rust); DR-1 § 4 reopen conditions for B2 if an own window has no maintained Rust library
- DR-1 § 7 gives the CTO's reading as an input, not a decision
- `organization-rules` 2 (question form)

## Approved writes

- `docs/architecture.md`
- `spec/departures.md`
- `tracker/milestones/M1.md` — only to append an owner question under R7, as DR-1 § 9 directs
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Checks to run

- `tools/regen.sh` — must reproduce sha256 `bdd87d78…f27b` of `re/image.bin` (`build-process` § Checks)
- `.venv/bin/python -I tools/real48.py 84 0 2000` — self-check asserts, prints `10.0` (`build-process` § Checks)
- every other command in `build-process` § Checks as it stands on `main` when the PR is opened (FMT1 adds `cargo test --workspace`, GL1 adds the glossary `awk` check; DR-1 § 7)

## Comments

### 2026-11-22 — CTO agent

Filed from DR-1 revision 4 § 9 after Gate 1 (R8).

— CTO agent

### 2026-11-22 — implementer agent (design)

**Pre-flight.** The tree matches the issue. `docs/architecture.md` and `spec/departures.md` do not exist. Workspace members are `tools/rec` and `tools/catalogue` only. `rec::parse(&[u8])` is a pure CP866 record reader; `catalogue` is a build-time tool. Two small mismatches, none blocking: (1) DR-1 F11 (c) cites the play-time subtraction at `0DB6:1A08`; DC10 puts it in `0DB6:19E6` (ElapsedPlaySeconds, linear 0F59D = `0DB6:1A3D`); I cite the routine. (2) `build-process`'s glossary awk list has no `casino` (R10 added it to S5.1); architecture uses all 15 S5.1 capabilities incl. casino, and KOM-37 owns the glossary row. Addresses use R13 notation; globals are cited as `DS:OOOO` only, never by name, so X1 (KOM-21) renaming does not touch my files.

**Files (approved writes only).**
- `docs/architecture.md`: sections for layers (S1); domain capabilities (table: 15 capabilities to domain module and the DC note that fixes its rules; intro/credits has no domain module, it is a use case plus message ids, credits kept per Value 2); use cases; ports; adapters; composition root (S7.2); crate layout; tool-crate rule; terminal-or-window; build enforcement.
- Layout (M2, not created now, R2): `remake/domain` (`#![no_std]`, empty `[dependencies]`; holds `Real48`, the rules, `PlayClock`), `remake/app` (use cases and ports, `#![no_std]`, depends on domain only), adapters `remake/adapter-{terminal,messages,highscores,random,clock}`, binary `remake/komersant` (composition root, the only crate naming concrete adapters). Tool crates: the domain and `app` depend on none (`rec` pulls `encoding_rs` and `std`; `catalogue` is a generator). `adapter-highscores` may use `rec`. `Messages` reads `spec/catalogue/*.tsv` as data.
- Ports: `RandomSource`, `Presenter` (view models and message ids, sound cues, no layout), `PlayerInput` (`next_key(wait)`, line and number entry), `HighScoreRepository`, `Messages`, `Clock` (`now() -> date + time-of-day with hundredths`, `sleep(ms)`). Detail I took, to flag in the PR: the original draws lazily inside rules (242-jump `05D0:19CE`), so rolls cannot be passed in ahead; domain rules take `&mut impl Rolls`, a two-method trait declared in the domain (no source, no impl), and the app's `RandomSource` extends it. Time enters the domain only as values (`PlayClock` takes seconds), so the domain has no clock trait.
- Enforcement text (DR-1 § 4 a to c): (a) an outward dependency or `use` from domain to an adapter fails `cargo build` (cycle or unresolved crate); (b) `use std::fs` in a `no_std` crate fails; (c) `grep` for `extern crate std` and a missing `#![no_std]` in `domain` and `app`, plus a test pinning `domain`'s `[dependencies]` as empty and `app`'s as `domain` only. The commands go in the doc; adding them to `build-process` § Checks is the M2 skeleton's job (not an approved write).
- Terminal or window: **terminal, crossterm 0.29** (DR-1 B1; `KeyCode::F(n)`, `Home`, `Delete` exist, docs.rs). The original reads F1 to F10 (`0xBB`..`0xC4`), Home `0xC7`, Del `0xD3` (DC4). Own window is a later adapter behind the same ports; no B2 reopen is triggered because none is chosen. Risk to name, not a departure: terminals may swallow F-keys (macOS media keys) or need 80x25 or more; the M2 skeleton tests key mapping on both OSes.
- `spec/departures.md`: one entry per row below, each with the original's `seg:off`, the remake's behaviour and why gameplay is unchanged, plus a short section "Not departures: faults of the original" (pause.md list and later confirmations). Faults stay reproduced until stand confirmation and an owner ruling; R7 covers technical limits, not bugs, and silent fixes are an anti-pattern.

| item (original) | plan | why core gameplay is or is not unchanged |
|---|---|---|
| F11 (a) tick: `0000:11EC`, `DS:4672`=2 set at `0AB6:1021`, Home toggles at `0000:5BD4`; only on the main screen (`WaitForKey` called from `0000:5B51`); each tick runs the day cycle and events (`05D0:19CE`) | **Reproduced** through `Clock`: exact rule (second changed, second mod divisor = 0, no catch-up, start divisor 2, Home toggle). Busy loop becomes a timed key wait of at most 20 ms slices | Departing (a turn-based day) would remove time pressure: idling would stop costing days, charges and events. I cannot show that unchanged, so not made. The slice makes a tick fire up to 20 ms late; period and rules are identical. Recorded as a note on the reproduced entry |
| F11 (b) pause: `0000:57B9`/`0000:585D`; draws `Random(2000)` and two `RandomReal` per pass until a key; count depends on CPU speed and wall time | **Departure**: decoration comes from a presenter-local generator, not `RandomSource`. Kept: look, text, the seconds counter, no days pass, and the counted seconds are added to the play-time base as in the original | Reproducing is impossible in principle: the count depends on machine speed. No rule, probability or event order changes; the original's stream shift after a pause is unpredictable to the player, so removing it gives no new knowledge or advantage. Golden scenarios avoid pauses (AR2, S-6) |
| F11 (c) play time: `0000:0A83` origin in `DS:4552`; `0DB6:19E6` reads; wait `0DB6:1919`; adds at `0DB6:2954` (race), `0DB6:381C` (slot), `0000:59AE` (pause), `0AB6:19F6` | **Reproduced**: `PlayClock` in the domain with the same adds. Midnight uses a monotonic count (original adds 86400 once) | Play time feeds the score and ranking (`0DB6:1B34`: `100/(time/(years+1))`), so it is core. Midnight differs only for sessions over 24 h |
| Roulette subtracts from the origin: `0DB6:3DD6` (race and slot add) | **Reproduced**, listed as a fault pending ruling (DC11 Q3) | A change would alter the score; needs stand check and R-level ruling, not R7 |
| F11 (d) date: `0DB6:1E5A`, `D-MM-YY` | **Reproduced** via `Clock`; the score table stores it | Real date, ranking unaffected |
| `Crt.Delay` (`1400:029E`), calibrated busy wait | **Reproduced at nominal ms** via `Clock::sleep` (pacing, race, casino). The play-time credits use the original's estimate formulas, not measured time | Delay is calibrated to ms; no rule depends on drift |
| F6 clock seed: `1462:0ED6` called at `0AB6:0861`, `0AB6:0C42` | **Departure**: composition root seeds the original LCG (`seed*08088405h+1`, S2) from platform entropy; tests inject a seed. Generator stays | Seed is time of day at the end of an interactive intro; the player cannot predict either. Distribution and draw order are unchanged. Draws whose count is deterministic (casino `SpinAnimation` at `0DB6:2B53`, intro) stay on the stream, so seeded replay holds |
| Unicode vs CP866 (UI text, `DS:0178` frames, `DS:00E4` shades, `☼`/heart glyphs) | **Departure**: Unicode UI, Ukrainian | Text and glyphs are not inputs to any rule |
| Grid 80x25 and box widths (`0000:1A62`, `0DB6:08B1` message box `(76-w) div 2+1`) | **Reproduced**: 80x25 logical grid and the original box geometry as data. A box widens only where TR2 to TR4 mark a line that cannot fit; that PR adds an entry for the screen. No larger grid in M2: the pause paints 2000 cells and screen saves are 4000 bytes | Layout is not a rule input. Message boxes already size to the text |
| Terminal or window | **Departure**: terminal (above) | Adapter choice; domain and use cases unchanged |
| Number representation | **Reproduced**: `Real48` software type in the domain (add, sub, mul via `u128`, div, compare, `Round`, `Sqr`, `Ln` from `1462:0B66`), TP integer widths and wrapping where the original wraps (e.g. rate byte `0000:25C2`, lap Byte). Paths that end in TP runtime errors 200 or 207 stay explicit domain errors, never clamped | `f64` would change displayed amounts above about 5.5e11 and some Real48 thresholds (0.1 is stored as 0.10000000000002274); outcomes could change, so not departed. `StrReal` rounding (`1462:13B8`) is a weak point in rtl.md and needs a stand value |
| Beyond DR-1 § 7, found in the decompile: sound (`Sound` 34 sites; `COMCASE.CMR` music), blink attribute (`0x8F`, `0000:585D`), monochrome path (`0DB6:03A1`) | **Departures** in the entry list: terminal bell and optional tones only by a later adapter; blink shown bold or not at all; no monochrome path (its 6-line loop reads stack beyond a 4-line table, DC12) | Sound and blink carry no rule. Dropping monochrome removes a 1991 adapter |

**Tests.** (1) Scratch awk/grep (uncommitted, per R11 D4, commands in the PR): headings present, each of 15 capabilities in the table, each DR-1 § 7 item in `departures.md`, each departure entry has an `SSSS:OOOO` address and the three parts, no address outside R13 notation. (2) A scratch Cargo workspace in the scratchpad with the planned layout: it builds clean, then each of (a), (b), (c) is planted and seen failing for the right reason; output quoted in the PR. This replaces the DR-1 "memory, not checked" claims. (3) All checks in § Checks on this branch (`regen.sh`, `real48.py`, `cargo test --workspace`, `catalogue check`, glossary awk).

**Questions for the owner (organization-rules 2).**
- **Question:** Must the remake's high-score files stay byte-compatible with the original's `COMERSnn.REC`?
- **Why it blocks:** CP866 has no І, і or Ґ, and the name field is 10 bytes, so Ukrainian names such as "Ігор" cannot round-trip. I cannot show a departure from the layout leaves the ranking capability unchanged without a ruling. It blocks only the `departures.md` entry for the file format (the other rows go ahead).
- **Options:** (1) read original `.REC`, write the remake's own UTF-8 format, 10 characters per name; cost: DOS and remake no longer share files. (2) Write original-compatible `.REC`; cost: І, і, Ґ become `?`, so names are corrupted. (3) Write CP1125 `.REC`; cost: the original reads it with wrong glyphs and an unverified assumption about CP1125.
- **Recommendation:** option 1; `rec` already reads the originals (S4.1), and nothing is lost.

If you do not rule, I will write option 1 in the entry and mark it "pending ruling" in `tracker/milestones/M1.md`. Also for the PR, not questions: the `Rolls` trait choice above; D1's reopen condition (a second Real48 decoder) is met in M2, which I will note, not act on.

— implementer agent
