# Test strategy and the M2 walking-skeleton plan

Status: M1 deliverable of AR2 (KOM-25), bound by DR-1 revision 4 (§ 4, § 8 B, § 9) and R8. Nothing here is built in M1 (R2).
It applies `docs/rules/standards.md` S2 and S4 to the layers, ports and crates of `docs/architecture.md`, and the stand of
`docs/rules/build-process.md` § Stand (R4, R19). Addresses use R13 notation. The coordinator's answers to the design note's
three questions, and the skeleton scope after review round 1, are recorded on KOM-25 under "2026-11-23 — coordinator (R21):
answers to the design note". The scope after review round 2 is recorded under "2026-11-23 — coordinator (R21): scope after
review round 2 (B7, B8)" (commit `b9ed392`). They are applied in § 2, § 3 and § 5. In headings, S-numbers such as S4, S5.3
and S7.3 are M1 stories (`tracker/milestones/M1.md`); a section of `standards` is always written with that word, as above.
The KOM-79 items are answered in § 1, § 2.5, § 3 and § 6 (KOM-98).

## 1 Unit tests with fakes (S4, S7.3)

- **Domain.** Rules are tested without a terminal, files, a clock or real randomness. A rule takes `&mut impl Rolls`
  (`docs/architecture.md` § 2), so its tests pass a **scripted `Rolls` fake**: it returns the listed values in order and fails the
  test on a draw it has no value for, and on values left unused at the end. Each entry is (method, n, value): a draw by the
  other method or with another `n` fails, and so does a `Random(n)` value not below `n` or a `RandomReal` value the generator
  cannot return (`remake/domain/tests/support/mod.rs`, R28). Draw order and count are behaviour: a seeded game
  replays only if they match the original (for example the month end's draws, in the order `spec/turn-calendar.md` rule 17
  gives). Time enters the domain as values (seconds), so the domain needs no clock fake.
- **Use cases.** Each use case is tested with a fake for every port it uses, all eight of `docs/architecture.md` § 4 (`GameLog` through `NoLog` where a test does not look at the notes):
  `RandomSource` (the scripted fake above), `Presenter` (records view models and message ids), `PlayerInput` (hands out a list of
  keys and line entries), `HighScoreRepository` (one scripted table or refusal per table number), `Messages` (returns the id and its parameters as text), and
  **`Clock`** (time set by the test; `sleep` is recorded and does not move `now()`, see § 3). `Speaker` (KOM-143) has a recording fake, `FakeSpeaker`, which logs each `sound(hz)` and `no_sound()`, with the scripted
  clock's milliseconds when it is given one; `Speaker` returns nothing and its adapters take every call, so R28 gives it
  nothing to refuse.
- **Adapters** are tested at their own seam: `adapter-random` against the original generator (§ 3), `adapter-highscores` against the
  10 original `.REC` files through `tools/rec`, and against the failure cases of `spec/high-scores.md` rule 16.1: a missing file,
  a short or long file, a length byte over its field, a directory, a symlink to `/dev/zero`, and a name with a terminal escape
  (`remake/adapter-highscores/tests/read.rs`). `adapter-messages` is tested against `spec/catalogue/`. `adapter-sound` is tested
  without an audio device: its pure core renders events into samples (`remake/adapter-sound/src/synth.rs`); the device itself is
  opened by hand with `cargo run -p adapter-sound --example probe`.
- **Expected values** come from the original, never from the code under test (S2): a value from the spec with its `seg:off`, a
  constant decoded by `tools/real48.py`, or a value read off a recorded stand screen. Each test is shown red before it counts.

## 2 Golden scenarios (S4, S5.3)

A golden scenario is a recorded session of the original, inputs plus seed plus expected outputs, replayed against the use cases.

1. **Source.** One golden scenario per scenario of the S5.3 checklist (`spec/checklist.md`, written by CL1, KOM-32). Each checklist
   scenario names its inputs, the clock and seed it starts from, and the result the spec predicts. Until the checklist exists,
   the recorded run `spec/stand/runs/bank-seed-78563412/` is the only one, and it is the skeleton's first scenario (§ 5).
2. **Recording.** The scenario's `run.in` is run with `cargo run -q -p stand -- run run.in OUTDIR` on a quiet host (one stand run
   at a time), with a `final` screen; `OUTDIR/record/` is kept as `spec/stand/runs/<name>/`. Two runs with the same seed and key
   script give identical screens; concurrent runs diverge, so a `final` mismatch is re-run alone before it is filed against the
   spec (build-process § Stand).
3. **Aligning dumps with keys.** In a typed run, dumps are timed in seconds, keys are typed at the `pace`: key k is typed at `wait + (k-1) * pace`.
   A golden recording sets `dump every` equal to `pace` and starts its dumps half a pace after a key, so the dump taken at time T
   follows `floor((T - wait) / pace) + 1` keys consumed. **Confirmed** (KOM-95, `spec/stand/runs/bank-seed-78563412-aligned/`,
   `wait 5`, `pace 10`, `dump start 30 every 10`): dump i follows i + 3 keys. The name `a` (key 6) is absent from the dump after 5 keys
   and present in the dump after 6; the bytes of `oil_price_bc[1]` (`memdump DS:44DA 6 bc`) change from zero to a value between the
   dumps after 6 and 7 keys; the 1999 box shows after 9 keys, the main screen after 10 and the bank after 11. A second run alone gives
   identical dumps. The intro's first two keys are not dumped (the animation's timing varies). A `memdump` line in `run.in` takes
   memory bytes with each dump (`DS` is the game's data segment, read once at the first Randomize stop).
   **Feed runs** (`feed`, build-process § Stand) are not timed: dump k is taken at the read of key k + 1, so it follows k keys,
   and `dumps/NN.keys` holds that count as VCLOCK counted it; `expect.tsv`'s keys column is the dump number. Dump 0 is the screen
   at the first key read: the opening picture (`spec/intro-credits.md` rule 2), as `screens/00.txt` of
   `tools/stand/window/kom164-feed-78563412/` shows.
4. **Expected values.** The scenario author adds `expect.tsv` beside `run.in`, one row per value read off a decoded screen:
   dump number, keys consumed, field, value, and the screen line it was read from (`screens/NN.txt:LINE`, or `mem SEG:OFF` for a memdump row, whose value is the bytes in hex). Tab separated; a first line starting with `#` names the columns; an empty value is written `<empty>`. The field is a glossary term where one exists
   (for example account, `spec/glossary.md`), otherwise the spec's name (for example `house_fee_rate`, `spec/taxes.md` rule 12), and for a text the catalogue id (for example `str_0000_1e29`);
   the missing glossary terms (cash and fee among them) are pending in KOM-71. Values are transcribed from `screens/NN.txt`, never
   computed.
5. **Replay.** `remake/komersant/tests/golden.rs` replays each scenario. It lives in the composition root because only that crate
   may name `adapter-random`; a dev-dependency of `app` on it would fail check 3 of `docs/architecture.md` § 9. It reads `seed` and
   `keys` from `run.in`, runs the game loop the binary runs (`komersant::play`, KOM-272) on the real `adapter-random`, the replay fake
   of § 3 and a recording `Presenter`, and
   asserts each `expect.tsv` row against the view model shown after that many keys. Keys are counted as the original read
   them, from the first key of `run.in`: the intro's two key reads come first (§ 3). One `#[test]` per stage replays the first
   K keys, K being the stage's last key, and checks the rows of its key range. A text row passes when a view with its catalogue
   id was shown after that many keys; another field needs a lookup that the stage's task adds. The `mem` rows have their own
   stage, which checks the values the use cases note with the key count (KOM-98, Q2). The reader rejects a row the recording
   does not back: a wrong field count, a dump not taken, keys unlike the dump rule of § 2.3, a screen other than the row's own
   dump (`screens/NN.txt`, or the `final` file for the last dump), a value that is not a whole field of its cited line (after the
   line's start, a blank or a label's colon, and before a blank or the end), `<empty>` on a line with no empty field (a label's
   colon followed only by blanks up to the box border), or bytes unlike `dumps/NN.<file>`.
   **Which values are compared byte for byte (KOM-79, QUAL 9).** A Real48 that stays in game state and feeds later draws or
   decisions (for example `oil_price_bc`, `spec/bank.md` rule 19) is compared as its six bytes, in unit tests and `mem` rows. A
   value only shown is compared as printed, as `expect.tsv` gives it. This answers `spec/taxes.md` open question 3 for the
   tests; the stand has measured no tax amount.
6. **Values now, whole screens later.** Golden tests compare the values of `expect.tsv`. A whole-screen comparison waits until the
   remake renders the same text as the original: the remake's UI is Ukrainian and Unicode (`spec/departures.md`, Unicode), so its
   screens cannot equal the recorded Russian CP866 screens today. It is a later step, once a Russian catalogue rendering through
   `adapter-terminal` exists.

## 3 Replaying `Random`, its seed and the recorded clock (ST0, ST1, S7.3)

- **Generator.** `adapter-random` reproduces the original's generator behind `RandomSource` (S2): `seed := seed * 08088405h + 1`;
  `Random(N)` (`1462:0E4F`) advances the seed and returns the high word of the new seed mod N; `RandomReal` (`1462:0E65`) also
  advances the seed (`re/decomp/rtl.md`).
- **Seed.** The `run.in` line `seed 78563412` is the 4 bytes written in that order to `DS:1D08` at every `Randomize` return
  (`Randomize` is `1462:0ED6`, its return `1462:0EE2`, `re/decomp/rtl.md`; called at `0AB6:0861` and `0AB6:0C42`; `meta.txt` of each run). As a LongInt that is `12345678h`. The remake
  seeds `adapter-random` once, at the point where `0AB6:0C42` ran (`spec/departures.md`, Clock seed), so it starts gameplay in the
  state the stand does.
- **The draws after the reseed** (settled in PR-25 review round 1, from the listing). Two draws follow `0AB6:0C42` before the land
  fee: first an unconditional `RandomReal` at `0AB6:1DD2` (`TitleAndRegistration`, the welcome test, `spec/intro-credits.md`
  rule 9), then `Random(15)` at `0AB6:0D64` (`InitRandomGameData`). From `12345678h` the seeds are `CB5B9059h` (`RandomReal`
  about 0.794, so no extra welcome box), `79FFB5BEh` (high word mod 15 = 1, so `house_fee_rate` 8.0%) and `D9A484B7h` (`Random(7)`
  = 3, so the land fee 4.0%). Screen 14 of `bank-seed-78563412` shows "Плата за дом :8.0%" and "Плата за землю :4.0%", which
  confirms the generator and the seed byte order. The start-game use case takes that `RandomReal` from `RandomSource` and keeps
  the two-welcome-messages fault (`spec/intro-credits.md` fault 1, R18).
- **Recorded clock.** The recording's clock is VCLOCK's rule, not a list of timestamps (R19, the owner's decision on VCLOCK as
  built, including the fixed step per key read): the time starts at 12:00:00.00 on 1991-09-27 and advances 37 hundredths at each
  key read (INT 16h AH=00h). `KeyPressed` (AH=01h) and `Crt.Delay` (a calibrated loop, `1400:029E`) do not move it.
- **Replay fake.** One test fake implements both `PlayerInput` and `Clock`: it hands out the script's keys, and its `now()` is the
  start time plus 37 hundredths per key handed out, each key of a line or number entry included. `sleep` does not move it. The
  remake's tick then fires on the same key as the original's: the original polls `GetTime` and `KeyPressed` in a loop
  (`0000:11EC`..`0000:1A4E`, `spec/turn-calendar.md` rule 1) and its time moves only between key reads. So every wait for a key
  ends with the next key of the script, whatever its timeout. In the test, the fake is three handles on one key count
  (`remake/komersant/tests/support/replay.rs`), because a use case takes the input and the clock as separate arguments.
- **When the keys run out (KOM-79, QUAL 5).** A read after the last key panics with `replay: keys ran out after N keys`. A
  golden stage hands out only its first K keys, so that panic with N = K is its normal end. The stage then checks its rows
  against the views recorded so far, each tagged with the keys read when it was shown. A use case that returns with keys
  unread, or any other panic, fails the stage.
- **The intro's key reads.** The intro reads two keys before the reseed: one after the opening picture (`0AB6:0898`,
  (lin 0B3F8), `spec/intro-credits.md` rule 2) and one at the end of the animation loop (`0AB6:0BCC`, (lin 0B72C), rule 6, which also
  sets `sound_on` from it). In `bank-seed-78563412` these are `enter` and `2`. The start-game use case reads both through
  `PlayerInput` and the replay fake hands them out from the script, so the clock fake stands at 12:00:00.74 (2 × 37 hundredths)
  when gameplay is seeded, as VCLOCK did. `meta.txt` agrees on the order: with `wait 5` and `pace 10` the two keys are typed at
  about 5 s and 15 s, and "randomize hit 2 at 17.1 s" comes after both. Only the intro's two key reads and the `sound_on` rule are
  needed for replay; the picture and the animation are drawn in full (KOM-232) but are not compared.

## 4 Departures that touch the `Random` stream or the clock (S-6)

From `spec/departures.md`. "Avoided" means no golden scenario contains it; "replayed through the port" means scenarios may
contain it and replay it through `RandomSource` or `Clock`.

| entry in `spec/departures.md` | touches | golden scenarios |
|---|---|---|
| Pause screen draws: F11 (b) (`0000:57B9`) | `Random`, clock | **avoided**: the number of draws follows wall time, even on the stand |
| Clock seed: F6 (`1462:0ED6`) | `Random` seed | **replayed through the port**: the seed is injected at the `0AB6:0C42` point; the intro's draws (`0AB6:088B`, `0AB6:0B88`) are presenter-local, so intro screens are not compared |
| Sound, blink and monochrome | `Random` | **replayed through the port**: `PlayMusicStep`'s draws during play (`05D0:0417`, `05D0:04D9`, `05D0:0813`, `05D0:09B1`) stay on `RandomSource`; only the tones change. A note draws 4 times per pass and makes `DS:3CDD div 8` passes (4 to 408 draws for the shipped COMCASE.CMR) from its record, only when `DS:469C` is not 0, so the remake keeps the file's record and read position as game state (R22.4; `spec/comcase-cmr.md` rule 2), or the scenario avoids restaurant visits |

The "Reproduced" entries that use the clock (Tick F11 (a), Play time F11 (c), Date F11 (d), Delays) are not departures; they
are replayed through the replay fake of § 3. The Unicode, Terminal or window, and High-score files entries touch neither.

## 5 M2 walking skeleton (S7.4) — scope proposed for Gate 2

Planned, not built in M1 (R2). The owner approves M2's scope at Gate 2.

- **Crates** (`docs/architecture.md` § 8): `remake/domain`, `remake/app`, `adapter-terminal`, `adapter-messages`, `adapter-random`,
  `adapter-clock`, `adapter-highscores` (read side only, R15: it reads the original `COMERSnn.REC` through `tools/rec`; writing
  waits for the high-score task), `komersant`.
- **Smallest playable core**, one player, widened to what any game start of the original passes through:
  - the intro, as far as replay needs it: its two key reads and the `sound_on` rule (`0AB6:0898`, `0AB6:0BCC`,
    `spec/intro-credits.md` rules 2 and 6; § 3);
  - start a game: the title and registration with the non-commercial notice and the credit lines kept visible (Value 2), the
    welcome test with its `RandomReal` and the two-welcome-messages fault, the player-count prompt and name entry
    (`TitleAndRegistration` `0AB6:1C3A`, `spec/intro-credits.md`);
  - the start-of-game initialisation with every draw it makes, in the original's order: rates, per-player values and the oil
    and land price histories (`InitRandomGameData` `0AB6:0D4D`, `spec/turn-calendar.md` "Game start");
  - the first month end and year end with every draw they make (`spec/turn-calendar.md` rules 14 to 17): the charges skipped
    on the first call (`month_number = 0`); the year-change screen with the oil and land price charts and, for 1999, the
    «Вперед» box that adds 2 to `play_time_origin` (`NewYearScreen` `0AB6:191C`, `spec/intro-credits.md` rule 12); the year-end
    steps of rule 16 (with `year_number = 0` the score steps of 16.2 do not run), including `LoadScoreTable` (`0DB6:1783`,
    `spec/high-scores.md` rule 11) through the read-only `adapter-highscores`; then rule 17: interest, the new credit and debt
    rates, and the market and price updates `UpdateCarHouseMarket` (`0DB6:0FD1`) and `UpdateMarketPrices` (`0DB6:12F1`) with
    the month entries of the price histories (`spec/market.md`, `spec/bank.md`). Of SP2 and SP3 the skeleton takes only these
    updates and the state they write, not the market, exchange, estate or car visits;
  - the main-screen panel and the tick: days, weekday, the speed toggle (turn/calendar, `spec/turn-calendar.md`);
  - the daily charges and bankruptcy (taxes, bankruptcy: `spec/taxes.md`, `spec/bankruptcy.md`);
  - one visit, the bank: borrow and lend (`spec/bank.md`, SP2, KOM-27);
  - Esc quits.
- **Left out, later M2 tasks:** the daily events (`05D0:19CE`, tick step 4.8), the market and exchange visits (SP2), the estate,
  car and restaurant visits (SP3, KOM-28), mafia, races, casino (SP4, KOM-29), and the high-score table's insert, display and
  write (SP5, `spec/high-scores.md`). Without events the skeleton's golden replay stops before day 2: daily events run only when
  `day_of_month > 1` (`0000:1979`).
- **Its first golden scenario** is the recorded run `bank-seed-78563412`. The table maps each screen to the scope above; the
  "shows" column is the output of `grep -aoE` for the listed texts over `screens/00.txt` to `screens/17.txt`:

  | screens | shows | scope item |
  |---|---|---|
  | (none) | the intro's two key reads (`enter`, `2`) happen before the first dump | the intro |
  | 00 to 01 | the non-commercial notice and «ДОБРО ПОЖАЛОВАТЬ В ЧАСТНЫЙ БИЗНЕС!» | start a game (welcome) |
  | 02 to 03 | «Количество игроков [1..5]» | start a game (player-count prompt) |
  | 04 to 08 | «Имя [10 букв] :», then the name `a` | start a game (name entry) |
  | 09 | «Изменение цен на нефть» | first year end: year-change screen (oil history from the initialisation) |
  | 10 to 11 | «Изменение цен на землю» | first year end: year-change screen (land history) |
  | 12 to 13 | the land chart under «Вперед» | first year end: the 1999 box |
  | 14 | the main screen on «1-Jan-2000»: account 43375, house and land fees 8.0% and 4.0%, «Процент под кредит:   9» | panel. The fees come from the initialisation draws (§ 3). The credit rate is set to `Random(10)+8` by the initialisation (lin 0BBAF) and overwritten by the first month end's rule 17 (lin 0100A), so 9 is rule 17's value |
  | 15 to 17 | «Банк Ivanov» over the main screen | the bank visit |

  The intro animation is not dumped (dumps start after it), so the presenter-local intro draws are not compared. The run's
  `f1` keys are counted as the original read them: the replay hands them to the year-change screen and the panel in the same
  order, so the bank opens on the key that opened it on the stand.
- The key mapping (F1 to F10, Home, Del) is tried on this Mac only (R24; `docs/architecture.md` § 6).

## 6 First checks and the first M2 tasks (DR-1 § 8 B)

1. **First stand recording.** Re-record `bank-seed-78563412` (or a scenario like it) with the dump rule of § 2.3 and confirm that
   each dump follows a known key count. Writes `expect.tsv` for that run.
2. **The three planted-violation tests** of DR-1 § 4, in `remake/komersant/tests/layering.rs`, with the checks of
   `docs/architecture.md` § 9 added to build-process § Checks in the same PR. Each test copies the workspace to a temporary
   directory with its own target directory, plants one fault, runs the check and asserts the error it names; the same check on
   the unplanted copy must pass, so a test fails for the right reason:
   - (a) an outward `use` from `domain` into an adapter crate gives `E0432`, and an outward manifest dependency gives
     `cyclic package dependency` (check 1);
   - (b) `use std::fs` in `domain` gives `E0463` or `E0432` in the no-std build (check 2);
   - (c) a planted `extern crate std` fails check 2 (`E0463`) and is a hit of check 6, and a planted dependency of `domain`
     changes the output of the dependency pin (check 3).
3. **The Real48 test** in `remake/domain`: `Real48` built from the three register immediates and converted to `f64` equals each
   value that `tools/real48.py` recorded in the S3 decompile files. The Rust decoder follows the same format, so `real48.py`
   is not wholly independent of it (KOM-79, QUAL 6). The independent checks are values read off a recorded screen: account 43375
   and the fees 8.0% and 4.0% (`remake/komersant/tests/start_stream.rs`), and the `oil_price_bc[1]` bytes of
   `bank-seed-78563412-aligned` (`expect.tsv`, KOM-127 F3):

   | immediates (ax bx dx) | value | recorded in |
   |---|---|---|
   | `84 0 2000` | 10.0 | `re/decomp/dc7.pas` (lines 112, 123, 235) |
   | `cd7d cccc 4ccc` | 0.10000000000002274 | `re/decomp/dc2.notes.md` constants table |
   | `717a a3d 23d7` | 0.010000000000005116 | `re/decomp/dc2.notes.md` constants table |
   | `85 0 a000` | -20.0 | `re/decomp/dc2.notes.md` constants table |
   | `37e1 7d7 218f` | 1.0000000000003994e+29 | `re/decomp/dc2.notes.md` constants table |
   | `0 0 0` | 0.0 | `re/decomp/dc2.notes.md` constants table |

4. Then the skeleton's use cases in the order of § 5, each with its unit tests (§ 1), and the golden scenario of § 5.
