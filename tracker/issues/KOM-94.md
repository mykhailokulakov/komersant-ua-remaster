# KOM-94 — PT1 — Ports, their fakes and adapter-clock

- **Status:** Done
- **Wave:** 2
- **Depends on:** KOM-58 (SK1)
- **Branch:** `kom-94-pt1-ports-their-fakes-and-adapter-clock`
- **Source:** DR-2 revision 3 § 4, task PT1, approved by R26 (2026-11-23)

## What it builds

Ports `Presenter`, `PlayerInput`, `HighScoreRepository`, `Messages` and `Clock`, their fakes, and `adapter-clock`.

### Spec rules it implements

`docs/architecture.md` § 4, § 5; `test-strategy.md` § 1.

### Test cases (DR-2's text; no criterion added or dropped)

1. Each fake's contract (the `Clock` fake's `sleep` does not move `now()`, and the `PlayerInput` fake fails when keys run out).
2. `adapter-clock`'s `now()` has hundredths, and `sleep(ms)` waits at least `ms`.

## Traces to (M2, quoted from `tracker/milestones/M2.md`)

- **S3** — Every rule DR-2 § 4 assigns to a skeleton task has a unit test with fakes that cites the rule; every test that draws uses the scripted `Rolls` fake (S3.1). Game start makes the draws of § Game start in order and no others (S3.2). The first month end and year end make the draws of rules 14 to 17 in order, with the charges skipped (S3.3).

## Rulings and contracts to respect

- R1, R20 — process: one issue → one branch → `tracker/prs/PR-<n>.md`; commits as `<role> agent <role>@commers.local`
- R22 item 4, R23 — code: design note, two-lens review rounds, each lens a separate reviewer; hunts every 3 merges (R9)
- R16, R18 — improvements that keep core gameplay need no ruling; faults of the original stay reproduced
- R24 — this Mac is the only build target
- R26 — this task is filed exactly as DR-2 § 4 states it; a criterion it seems to lack is a question in a comment here, not extra work
- `docs/architecture.md` (layers, ports, § 9 checks), `docs/test-strategy.md`, `standards` S1, S2, S4, S5

## Approved writes

- `remake/app/src/ports/**`, `remake/app/tests/support/**`, `remake/adapter-clock/**`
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

Pre-flight: tree matches the issue (main 6729bd5). `app`, `domain` and `adapter-clock` are empty stubs (`#![no_std]`, `extern crate alloc`); `adapter-clock` depends on `app` only. No `ports/` or `tests/` exist yet.

**Changes, file by file** (all in `app`, no_std + alloc; types are plain, no `std`)
- `remake/app/src/ports/mod.rs`, `clock.rs`, `input.rs`, `presenter.rs`, `messages.rs`, `high_scores.rs`.
- `Clock` (architecture § 4, § 5, F11): `trait Clock { fn now(&self) -> Timestamp; fn sleep(&mut self, ms: u32); }`. `Timestamp { year: u16, month: u8, day: u8, hour: u8, minute: u8, second: u8, hundredths: u8 }`, defined in `ports/clock.rs`, not in `domain` (domain has no clock; time enters as seconds). Serves Tick (second of day), Play time (time of day minus origin), Date label (`D-MM-YY`), Delays (nominal ms). `now` takes `&self`, `sleep` takes `&mut self` so a fake can record.
- `PlayerInput` (§ 4): `enum Key { Char(char), Enter, Esc, Backspace, F(u8), Home, Del, ... }`; `fn next_key(&mut self, wait_ms: u32) -> Option<Key>` (None after timeout; 0 = poll); `fn read_line(&mut self, max: usize) -> String` returning raw text (use case applies the range rules). The original's F1-F10/Home/Del are the keys the adapter must map (§ 6).
- `Presenter` (§ 4): `fn show(&mut self, view: View)`, `fn cue(&mut self, cue: SoundCue)`. `View` is a minimal enum carrying `MessageId` plus `Vec<Param>`; real view models arrive with the use cases (UC1 on). Kept minimal on purpose (no layout, no sentences).
- `Messages` (§ 4, MS1): `fn text(&self, id: MessageId, params: &[Param]) -> Result<String, MessageError>`. `MessageId(u16)`, `Param::{Int(i64), Text(String)}` here until MS1 decides where they live.
- `HighScoreRepository` (§ 4, HS1): `fn load(&self, year: u16) -> Result<ScoreTable, ScoreError>`, `fn save(&mut self, year: u16, table: &ScoreTable) -> Result<(), ScoreError>`. `ScoreTable` is a placeholder type for 15 rows (`ScoreRow { name, score, date }`); HS1 moves it into `domain::high_scores` (its approved write).
- `RandomSource` is not here (RN1). `app/src/lib.rs` gets `pub mod ports;`.
- Fakes in `remake/app/tests/support/` (`mod.rs`, one file per port), used by `remake/app/tests/ports.rs`:
  - `FakeClock`: time set by test (`set`, `advance`), `sleep` pushes onto `slept: Vec<u32>` and leaves `now()` alone.
  - `FakeInput`: queue of keys and lines; `next_key` returns the next; **panics with the count consumed when the queue is empty** (test failure); `assert_done()` fails on unused keys.
  - `FakePresenter`: records `Vec<View>` and cues. `FakeMessages`: returns `"{id}:{params}"`. `FakeScores`: in-memory map by year.
- `remake/adapter-clock/src/lib.rs`: `SystemClock` implements `Clock` with local time: `SystemTime` for seconds and sub-second, `localtime_r` for the fields; `sleep` is `std::thread::sleep`, then loops until `Instant` shows at least `ms` elapsed. Depends on `app` plus `libc` (see Q1). `Cargo.toml` gains `libc`.

**Tests** (each shown red first)
1. `FakeClock`: `sleep(500)` leaves `now()` unchanged and records 500. `FakeInput`: two keys then a third call fails (`#[should_panic]`, message holds the count); leftover keys fail `assert_done`; the line entry returns raw text. One round-trip test per other fake (records, id+params text, save then load).
2. `adapter-clock`: `now().hundredths < 100` and, over ~200 samples, at least two distinct values (so it is not stuck at 0); the fields are in range (month 1-12, hour < 24, year >= 2026); `sleep(30)` takes `>= 30 ms` by `Instant`. Local-timezone correctness is checked against `date` on this Mac (R24), reasoned in the test comment, not run in CI.
3. Checks 1-6 (`tools/check_arch.sh`) and `cargo test --workspace`; `adapter-clock` has no adapter dependency (checked by hand: manifest lists `app`, `libc`).

**Facts it rests on**: `docs/architecture.md` § 4 (port table), § 5 (slices of at most 20 ms), § 6 (adapter-clock may depend on `app` only); `docs/test-strategy.md` § 1 (fake list), § 3 (Replay fake: `sleep` does not move `now()`; the 37/100 s per key is RP1's own fake, not PT1's, R19); `spec/departures.md` F11 (a)-(d), Delays.

**Questions**
- Q1: local time needs the time zone. `std` has none. I propose `libc` (`localtime_r`, `unsafe` allowed in the adapter only; the `forbid(unsafe_code)` is on `domain`/`app`) over `chrono`. A new dependency: is it approved? `docs/component-versions.md` has no entry; I would add one.
- Q2: `app/src/lib.rs` and `adapter-clock/Cargo.toml` are not in the approved writes (only `src/ports/**`, `tests/support/**`, `adapter-clock/**`). `lib.rs` needs `pub mod ports;`. May I touch it?
- Q3: MS1's approved write is `app/src/messages.rs`, PT1's is `ports/**`. I put the `Messages` trait in `ports/messages.rs` and expect MS1 to add `MessageId`/`Param` elsewhere or move them. Confirm.
- Q4: the issue gives no criterion for the `Presenter`, `Messages`, `HighScoreRepository` signatures beyond "each fake's contract". I kept them minimal placeholders (R26: no extra work). Are placeholder `View` and `ScoreTable` acceptable until UC1 and HS1?
- Q5: does `Key` use `crossterm`-free own enum (my choice, app has no deps), with the adapter-terminal mapping later?
- Q6: no check catches an adapter depending on another adapter (KOM-111); kept true by hand here.

### 2026-11-23 — coordinator (R21): answers to the design note

1. (Replaces the first version, which said UTC.) The clock does not feed the seed (departures "Clock seed: F6"); it feeds the tick, play time and the Date on high-score rows (high-scores rule 14, F11 (d)). So `adapter-clock` reads local time through `libc::localtime_r`: `libc` is a dependency of `adapter-clock` only, one `unsafe` block confined to that call with a SAFETY comment, `#![deny(unsafe_code)]` elsewhere in the crate; `domain` and `app` keep `forbid(unsafe_code)`. `libc` goes into `docs/component-versions.md`. No departure is recorded.
2. `pub mod ports;` in `app/src/lib.rs` and the `adapter-clock` `Cargo.toml` change are allowed; both are listed in the PR.
3. `MessageId` and `Param` live in `app/src/ports/messages.rs` next to the trait; KOM-100 is told.
4. Placeholder `View` and `ScoreTable` are the smallest types; KOM-101 and KOM-99 are told they replace them.
5. `Key` is an own dependency-free enum in `app`.
6. Correct: no check catches adapter-to-adapter dependencies (KOM-111); kept by hand.

The design note above is superseded where it says: `now` taken from `SystemTime` and `localtime_r` is now the plan as written, `View` is a struct (message id plus params), `FakeClock` has no `set`/`advance` (the test builds it with a time), and the `year >= 2026` assertion was not written.
