# Architecture of the remake

Status: M1 deliverable of AR1 (KOM-24), bound by DR-1 revision 4 and R8 (Rust). Nothing here is built in M1 (R2). The rules
come from `docs/rules/standards.md` S1 and the Values in `docs/rules/project-rules.md`. Departures from the original are in
`spec/departures.md`. Addresses use R13 notation. Game state is cited by capability and by `DS:OOOO` address, never by a
proposed variable name, because KOM-21 (X1) renames them.

## 1 Layers

Dependencies point inward only (standards S1, Value 3).

1. **Domain** (`remake/domain`): entities, value objects and game rules. No I/O, no text, no randomness source, no clock.
2. **Use cases** (`remake/app`): application actions. They orchestrate the domain and own the ports (section 4).
3. **Adapters** (`remake/adapter-*`): terminal, message catalogues, high-score storage, the original-compatible random
   generator, the system clock, the sound output.
4. **Composition root** (`remake/komersant`): the only crate that names concrete adapters.

The domain and use cases emit message ids with parameters, never sentences. Text lives in the catalogues (S1).

## 2 Domain capabilities

One module per capability of M1 S5.1 (with casino, R10). The decompile notes fix the rules; SP1 to SP5 write them down in
`spec/`. Every rule carries an `// orig: SSSS:OOOO` trace (S2).

| capability | domain module holds | where the original's rules are (decompile notes) |
|---|---|---|
| turn/calendar | days, months, weekday, year end, the player's turn order, `PlayClock` (section 5) | dc1, dc2, dc4 |
| bank | loans and deposits per month slot, maturity, borrow and lend limits, interest rates | dc2, dc1 |
| market | goods, prices, car and house offers | dc3 |
| exchange | land and oil dealing, broker, exchange panic | dc3, dc4 |
| estate | houses, land, rooms | dc3, dc4 |
| car | ownership, breakdown, repair | dc2, dc6 |
| events | the daily event arms (a chain of independent arms, DR-1 F12) | dc5, dc6, dc7 |
| mafia | the mafia encounters | dc7 |
| restaurant | restaurant visit | dc5 |
| races | racetrack: odds, lanes, mishaps, payout | dc11 |
| casino | slot machine payout, roulette wins, visit count (R10) | dc11 |
| taxes | income tax, house and land fees, rates | dc1, dc6 |
| bankruptcy | the bankruptcy and poor-player rules | dc2, dc10 |
| high-scores | the score formula, ranking, the 15-row table | dc10, dc11 |
| intro/credits | **no domain module**: no rule. A use case plus message ids; the credit lines are catalogue entries kept verbatim (Value 2) | dc8, dc9, dc12 |

Shared domain types: `Real48` (software Turbo Pascal Real: add, subtract, multiply through `u128`, divide, compare, `Round`,
`Sqr`, `Ln` as at `1462:0B66`), the original's integer widths with explicit `wrapping_*` where the original wraps, and player
and money types. No `Game` god object: a capability owns its state and rules (anti-pattern list).

Randomness: the original draws lazily inside rules (the events procedure `05D0:19CE` has 242 jumps), so rolls cannot be passed
in ahead. Rule functions take `&mut impl Rolls`, a two-method trait declared in the domain (`random(n)`, `random_real()`) with no
implementation there. The app's `RandomSource` port extends `Rolls`. The domain still holds no source.

Time: the domain has no clock. Time enters as values (seconds) given by a use case.

## 3 Use cases

Each is a function of ports plus domain state; names follow the glossary. Start game (players, names, intro), run the main
screen (the idle loop and the day cycle, section 5), take a visit (bank borrow and lend, market, exchange, estate, car,
restaurant, mafia, races, casino), pause, toggle tick speed, end of month, end of a player's year (score, record, show high
scores), quit and bankruptcy, show intro and credits. One use case calls one capability's rules in the original's order of
draws, so a seeded game replays.

## 4 Ports

Owned by `remake/app`.

| port | purpose |
|---|---|
| `RandomSource` | `random(n)`, `random_real()` (extends the domain's `Rolls`) |
| `Presenter` | view models and message ids; the `Beep` cue (`Write(#7)`, a terminal bell); no layout, no sentences |
| `PlayerInput` | `next_key(wait)` returning a key or none after a timeout; line and number entry returns raw text, and the use case applies the original's range rules; `input_line()` is `Input`'s one buffer (`CrtLine`), which the name editor and every line entry share for Ctrl-D and Ctrl-F (KOM-237) |
| `HighScoreRepository` | `load` a year's table (`ScoreProblem` when a file is refused, then the empty table); `save` it at the year end (`SaveProblem::BadText` for a name or date the reader would refuse, `Unwritable` when the disk refuses; the app drops a failed save) |
| `Messages` | id plus parameters to text, per language; `param` gives one parameter alone, for a text that starts with a number (KOM-169) and for a message box, which prints it without its width padding (KOM-207); `text(id, ps)` is `text(id, [])` plus each `param` |
| `Clock` | `now()` returns date and time of day with hundredths; `sleep(ms)` (F11, DR-1 section 7) |
| `Speaker` | `sound(hz)` and `no_sound()`, Crt's PC speaker; how long a tone runs is the use case's `Clock::sleep` or key wait (KOM-143, R34) |
| `GameLog` | `note(Note)`: the debug mode's notes (KOM-263, R53): a day, each check of the daily chain with its end, a player's money, debt, deposit and oil, the month, year and game ends. Values only; `NoLog`, the default, drops them. Use cases call it, the domain never does |

## 5 Time (F11, F13)

- **Day cycle.** The use case "run the main screen" reads `Clock::now()` while waiting for a key (`PlayerInput::next_key` with a
  timeout of at most 20 ms per slice). A game day passes when the second of the day differs from the last tick's second (`DS:1D14`, compared at `0000:1205`) and is
  divisible by the divisor (2 at start, toggled 1 or 2 by Home, `0000:5BD4`). The divisor, the last-tick second and the "new
  day" test belong to turn/calendar in the domain; the use case only supplies the seconds. The pause use case writes the last-tick
  second as the original does (zero on entry, `0000:580F`; the current second on each change, `0000:586E`), so no day fires in the
  second the pause is left. No catch-up: seconds spent in a blocked tick are
  lost. It runs only on the main screen. A day runs the daily charges and the events procedure (`0000:11EC`..`0000:1A45`).
- **Play time** feeds the score (`0DB6:1B34`). `PlayClock` (domain) holds an origin as seconds; it is set at game start and
  **reset at every player's year end** (hunt 4 F4 in `tracker/hunts.md`, `0000:0A83` in MonthEnd's month-13 branch, `0000:0968`), and the elapsed seconds are added
  to that player's total at year end (DC1). Pause seconds (`0000:59AE`), waits (`0DB6:1919`, called for example from `05D0:03AE`, `05D0:1A89`, `05D0:3F74`), race and slot estimates
  (`0DB6:2954`, `0DB6:381C`), the restaurant (`05D0:09EB`), the parcel bomb (`05D0:4060`) and the 1999 greeting credit
  (`0AB6:19F6`) move the origin as in the original. Elapsed time is computed as the original does: time of day minus the origin, plus 86400 once if negative, so a player-year over 24 h gives the original's result. The roulette's opposite sign
  (`0DB6:3DD6`) is reproduced (a fault pending a ruling).
- **Tests** feed a fake `Clock` the recorded times; golden replay uses the same port (AR2).

## 6 Adapters

| crate | role | may depend on |
|---|---|---|
| `adapter-terminal` | `Presenter`, `PlayerInput` on crossterm; receives `Messages` from the composition root; draws the opening picture from `spec/catalogue/img_0ab6_205b.bin` (KOM-232) | `app`, `domain` (types), crossterm, `tools/screen` (decodes the picture) |
| `adapter-messages` | `Messages` from `spec/catalogue/*.tsv` (data, not code), Ukrainian and Russian | `app`, `domain` (message id types) |
| `adapter-highscores` | `HighScoreRepository`: reads `COMERSnn.TXT`, its own UTF-8 file with a signature line, else the original `COMERSnn.REC` through `rec` (never written); writes `COMERSnn.TXT` through a temp file renamed over it, after setting a refused file or a symlink aside as `.bad` (R15, R29, `spec/formats.md` § .TXT) | `app`, `domain` (the table type), `rec`, libc |
| `adapter-random` | the original LCG (`seed * 08088405h + 1`, S2); seed given by the composition root | `app`, `domain` (`Rolls`) |
| `adapter-clock` | `Clock` from the system | `app` |
| `adapter-debuglog` | the debug mode (KOM-263): `GameLog`, and decorators of `PlayerInput`, `Clock`, `RandomSource` and `Presenter` that forward every call and write one UTF-8 line per key, line read, key poll answered yes, new clock second, draw and message box; the replay's `PlayerInput` and `Clock`, which answer from a recorded log while each line the game writes is compared with it | `app`, `domain` |
| `adapter-sound` | `Speaker` on the default audio output: square waves at the PC timer's pitch, each call played at its own sample a fixed latency later; after a stream error it hands calls to a fallback `Speaker` | `app`, cpal |

**Terminal or own window: terminal, crossterm 0.29** (DR-1 B1: MIT, Windows and UNIX terminals, colours;
`KeyCode::F(n)`, `Home`, `Delete` exist per docs.rs). The original's commands are F1 to F10 (`0xBB` to `0xC4`), Home (`0xC7`) and
Del (`0xD3`) (DC4). The other keys `ReadKeyExt` returns that a terminal reports (arrows, Ins, End, PgUp, PgDn, Ctrl, Alt and Shift chords) are
`Key::Other` with the same byte, which any-key reads take and only the market's cursor tests (the arrows, `spec/market.md` rule 4, KOM-243); Crt's line editor acts on 01h, 04h, 06h and
13h (`app::ports::CrtLine`, KOM-237). An own window would be another adapter behind the same ports, so no DR-1 B2 reopen condition applies. Risks,
not departures: terminals may take F-keys (macOS media keys) and need at least 80x25; the M2 skeleton tests the key mapping on
this Mac only (R24).

**Terminal filter (`tools/printable`, KOM-90 F3, KOM-63 F4, KOM-115 F5).** External text never reaches a terminal raw.
`printable(&str)` shows C0 (0x00-0x1F), 0x7F and C1 (U+0080-009F) as `\xNN`, and the invisible set as `\u{202e}`: every
`Bidi_Control` code point of Unicode 17.0.0 (`PropList.txt`, sha256 `130dcddc…8c64dd`: U+061C, U+200E-200F, U+202A-202E,
U+2066-2069) and U+200B-200D, U+2028-2029, U+2060 and U+FEFF. The set is the generated table `tools/printable/src/invisible.rs`.
`glyphs(&str)` is for game text decoded from CP866: C0 and 0x7F become the CP866 pictures (0x00 is U+2400, not blank), C1 and
the invisible set are escaped as above. `rec` decodes names and dates through `glyphs`; `catalogue` and `stand` print their errors through
`printable`; `adapter-terminal` and `adapter-highscores` use the same two functions.

## 7 Composition root

`remake/komersant` (the binary, with the game loop `play` in its library) builds the concrete adapters, takes the seed from the platform and gives it to `adapter-random`
(`spec/departures.md`, clock seed), and passes the ports to the use cases. It opens `adapter-sound` and, when no output device opens, uses `adapter-terminal`'s bell as the `Speaker`; it reads the music file `COMCASE.CMR` from the current directory, then from `original/` (read only), and runs without music when neither is found. Tests build the same use cases with fakes (S4). With `KOMERSANT_DEBUG=1` or `--debug` it
wraps the ports in `adapter-debuglog`'s decorators and writes `komersant-debug-YYYYMMDD-HHMMSS.log`; `--replay FILE` runs the same game
loop (`komersant::play`) headless on the replay ports (KOM-263). Its `build.rs` gives the log the git commit.

## 8 Crate layout and tool crates

Created in M2, not now. The workspace `Cargo.toml` gains `remake/*`.

```
remake/domain            #![no_std]; [dependencies] empty
remake/app               #![no_std]; depends on domain only
remake/adapter-terminal  adapter-messages  adapter-highscores  adapter-random  adapter-clock  adapter-sound  adapter-debuglog
remake/komersant         composition root
tools/rec  tools/catalogue   (existing)
```

**Tool crates the domain may depend on: none** (DR-1 S-4: a tool crate used by the domain would join the inner ring). `rec`
pulls `encoding_rs` and `std`; `catalogue` is a generator. `adapter-highscores` may use `rec`. The domain's `Real48` has its own
byte constructor, so DR-1 decision D's reopen condition (a second Real48 decoder) is met in M2; that task ports `real48.py`.

## 9 Enforcing the dependency rule in the build

Every check below was run in a scratch workspace with this layout (`domain`, `app`, an adapter, the binary; the target
`x86_64-unknown-none` installed with `rustup target add`); commands and output are in `tracker/prs/PR-24.md`. They catch the
planted cases listed there and no others. They do not prove the domain is pure.

Checks 1 to 6 are in `docs/rules/build-process.md` § Checks, each as `tools/check_arch.sh N`; the script is the one place that
holds the commands, and `remake/komersant/tests/layering.rs` calls it, so the tests and § Checks cannot drift. KOM-58 (SK1) added
them, installed the target (`rust-toolchain.toml` `targets`) and repeated the planted cases P2, P5 and P8 in the real workspace.

Checks:

1. `cargo build` (host): an outward dependency in a manifest is a `cyclic package dependency` error; an outward `use` without a
   manifest edit is `E0432`. (a)
2. `RUSTFLAGS='-F unsafe_code' cargo build --all-features --target x86_64-unknown-none -p domain -p app`. This target has no
   `std`, so a `std` path, `extern crate std` and a `#[path]` or `include!` file that uses `std` fail (`E0463`, `E0432`) in the
   configuration this build compiles. The flag is on the command line, so deleting `#![forbid(unsafe_code)]` from the source does
   not weaken it: `unsafe`, `asm!` and a called `extern "C"` (libc time) fail with "usage of an `unsafe` block". (b), (c)
3. The resolved dependency graph, not the manifest text, with every feature on:
   `cargo tree -p domain -p app -e normal,build,dev --target all --all-features --prefix none --format '{p}' | sed 's/ (.*//' | sed '/^$/d' | sort -u`
   must print exactly `app v0.1.0` and `domain v0.1.0`. It sees target tables, `[dependencies.x]` tables, dev-dependencies and
   optional dependencies behind a feature.
4. Every `lib.rs` of `domain` and `app` has the line `#![no_std]` at the start of a line:
   `grep -L '^#!\[no_std\]' remake/domain/src/lib.rs remake/app/src/lib.rs` must print nothing. A commented line or a
   `cfg_attr(..., no_std)` does not match.
5. No build script: the `cargo metadata --no-deps` count of `custom-build` targets whose path is under `remake/domain/` or
   `remake/app/` must be 0. The no-std build does not catch a build script, because it runs on the host.
6. A word-level grep over `remake/domain/src` and `remake/app/src` that must print nothing once the one allowed line is
   removed (`domain` and `app` may use `alloc`, DR-2 § 3):
   `grep -rnE 'cfg_attr|target_|\b(unix|windows|feature)\b|\binclude|\bpath\b|\bextern\b' remake/domain/src remake/app/src --include='*.rs' | grep -vxE '[^:]+:[0-9]+:extern crate alloc;'`.
   Only `src/` is scanned: the fakes in `tests/` are integration tests, separate std crates that the no-std build never
   compiles, and they may use these words.
   It matches the words, so `include !(...)` with a space, two spaces in `extern  crate` and a split line are all hits. A hit in a
   comment is a false positive that review clears.

Not caught, so review must cover them:
- Any check lives in the repository, so the diff that plants a violation can edit the check. Review reads every change to
  § Checks, to the two crates' `Cargo.toml` files and to the workspace `Cargo.toml` as security-relevant.
- Code gated by `cfg` (target, feature or `cfg_attr`) compiles only in the configuration that enables it, and check 2 compiles
  one. Checks 4 and 6 are what stand in for it, and they are text matches: a macro that builds the words from pieces, or a
  `cfg_attr(feature, no_std)` written some other way, was reasoned, not run.
- A proc macro. It would be a dependency, so check 3 shows it; this was reasoned, not run.
- Code that only needs `core` and `alloc` but is not pure game logic (a `Rolls` implementation hidden in the domain, a global
  `static` counter used as a clock). The compiler cannot tell; review reads the domain for hidden state.
- A new crate in the inner ring, or a `[lints]` or `[patch]` entry that changes how the checks compile.
- The scratch workspace is a model of the layout. The real workspace gets the same planted cases in the issue that adds the checks.
