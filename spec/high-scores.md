# High scores

Capability **high scores** (M1 S5.1). The spec describes the original game. Where the remake departs from it, the
departure is linked here, not described (R7, R15, R16). Addresses use the R13 notation. Game state is named as in
`re/globals.tsv`, and terms come from `spec/glossary.md`. `p` is `current_player` (`DS:4695`, 1-based).

## Overview

The game keeps one high-score table per game year in the files `COMERSnn.REC`. Each table has 15 rows, ordered by
score. At the end of each player's year, the game computes that player's score, inserts a row if the score is high
enough, shows the table and writes it back to its file. The table can also be viewed with F8 during play, and every
year's table is shown when the game ends. The file layout itself is in `spec/formats.md` § .REC and is not repeated
here.

Routines covered: ComputeScore `0DB6:1B34`, InsertHighScore `0DB6:1EF8`, TodayString `0DB6:1E2E` (nested in
`0DB6:1EF8`), ShowHighScores `0DB6:40CB`, LoadScoreTable `0DB6:1783` with ZeroPad2Nested `0DB6:16F0`, ZeroPad2
`0DB6:167B`, FormatHMS `0DB6:1A80`, ElapsedPlaySeconds `0DB6:19E6` (its use here only), the year-end block
`0000:0977`..`0000:0A59`, the year-end load `0000:0B0A`..`0000:0B11`, the F8 key `0000:5B9F`..`0000:5BAF`, the end-of-game
loop `0000:5748` (ShowYearResults), and the one-player call `0DB6:541B`.

## State

| global | name (`re/globals.tsv`) | type | use here |
|---|---|---|---|
| `DS:3D60` | `high_score_table` | array[1..15] of 44-byte rows | the table loaded in memory; the code addresses row k as `DS:3D34 + 2Ch*k` |
| `DS:3CE0` | `score_file` | TP file record, 44-byte records | file variable for read and write |
| `DS:03A1` | `high_score_rank` | Byte | row of the last insertion, 0 = not placed |
| `DS:03A3` | `year_number` | Byte, year − 1999 | picks the file and the title year |
| `DS:03A8` | `year` | Word | calendar year, starts at 1999 |
| `DS:4876` | `score` | Word | the last computed score |
| `DS:04CA` | `play_seconds` | array[1..5] of LongInt | the player's total time, in seconds; code base `DS:04C6 + 4*p` |
| `DS:4552` | `play_time_origin` | LongInt | origin for `0DB6:19E6`; owned by [turn/calendar](turn-calendar.md) |
| `DS:44F8` | `player_money` | array[1..5] of Real48 | score input; row field grobl (code base `DS:44F2`) |
| `DS:4516` | `player_land` | array[1..5] of Real48 | score input; row field land (code base `DS:4510`) |
| `DS:4534` | `player_oil` | array[1..5] of Real48 | score input; row field oil (code base `DS:452E`) |
| `DS:4000` | `lent_total` | array[1..5] of Real48 | owed to you: money owed TO the player, code base `DS:3FFA` |
| `DS:401E` | `credit_total` | array[1..5] of Real48 | you owe: money owed BY the player, code base `DS:4018` |
| `DS:44C2` | `car_value` | Real48 | current player's car value |
| `DS:44C8` | `house_value` | Real48 | current player's house value |
| `DS:44CE` | `land_price` | Real48 | price of one acre |
| `DS:44D4` | `oil_price_bc` | array[0..5] of Real48 | [0] = oil price; [1..5] = the player's value printed after «BC:» (`0000:1929`) |
| `DS:4879` | `player_car` | array[1..5] of Byte | car number, 0 = none (code base `DS:4878`) |
| `DS:487F` | `house_rooms` | array[1..5] of Byte | rooms, 0 = none (code base `DS:487E`) |
| `DS:483C` | `player_name` | array[1..5] of string[10] | row field name (code base `DS:4831 + 11*p`) |
| `DS:469E` | `sound_on` | Byte | gates the jingle |
| `DS:1D0F` | `last_key` | Byte | last key |
| `DS:468C`, `DS:468E` | `loop_i`, `scratch_c` | Byte | loop counters |

## Rules

### Score

1. **Play-time floor.** ComputeScore first tests `play_seconds[p]` as a signed LongInt: if it is below 370 (`172h`),
   it is set to 800 (`320h`) (`0DB6:1B4D`..`0DB6:1B6F`). The floor is written back, so it stays. Because
   `play_seconds[p]` starts at 0 and only grows at year end (rule 9), the first call for each player sets it to 800.
2. **Wealth S.** `S = ((((((player_money[p] + lent_total[p]) − credit_total[p]) + car_value) + house_value) +
   player_oil[p] × oil_price) + player_land[p] × land_price)`, in Real48, added in this order (`0DB6:1B84`..`0DB6:1C67`):
   `T1 = player_land[p] × land_price` (`0DB6:1B9C`), `T2 = player_oil[p] × oil_price_bc[0]` (`0DB6:1BCB`); then money + owed to you
   (`0DB6:1C2D`), − you owe (`0DB6:1C35`), + car value (`0DB6:1C46`), + house value (`0DB6:1C57`), + T2 (`0DB6:1C5F`),
   + T1 (`0DB6:1C67`). `car_value` and `house_value` are scalars of the current player, not per-player arrays.
3. **BC value.** If `S < 1.0` then `oil_price_bc[p] := 1.0` (`0DB6:1C85`, `0DB6:1C9B`), else
   `oil_price_bc[p] := Sqr(Ln(S) / 3.0)` (`0DB6:1CB8`, `0DB6:1CC5`, `0DB6:1CCA`, stored `0DB6:1CE4`). Constants are Real48
   `1.0` (`81 0 0`) and `3.0` (`82 0 4000`). This write is a side effect of every score computation.
4. **Score.** With `Q = oil_price_bc[p]` (the new value) and `t = play_seconds[p]` (after rule 1):
   `score = Round( 10.0 × Q × (100.0 / (t / (year_number + 1)) + 1.0) + Ln(player_land[p] + 1.0)
   + Ln(player_oil[p] + 1.0) + player_car[p]² + house_rooms[p]² )`.
   The order is exact. `year_number + 1` is converted with LongToReal (`0DB6:1D7E`). `t / (year_number+1)` is at
   `0DB6:1DA6`, `100.0 / that` at `0DB6:1DB9`, `+ 1.0` at `0DB6:1DC5`, `Q × 10.0` at `0DB6:1DF0`, the product at `0DB6:1DF8`.
   Then `+ Ln(land+1)` (`0DB6:1E00`, Ln at `0DB6:1D76`), `+ Ln(oil+1)` (`0DB6:1E08`, Ln at `0DB6:1D47`), `+ car²`
   (`0DB6:1E10`, square at `0DB6:1D0F`), `+ rooms²` (`0DB6:1E18`, square at `0DB6:1CF7`). `RealRound` is at `0DB6:1E1D`, and the
   low word is the result. The constants are Real48 `10.0` (`84 0 2000`), `100.0` (`87 0 4800`) and `1.0`. The squares are
   16-bit `imul` of the zero-extended byte, sign-extended by `cwd` before LongToReal (`0DB6:1CFD`, `0DB6:1D15`).
5. **When the score is computed.** It is computed at every game-day tick (`0000:120E`, result stored to `score` at
   `0000:1213`; the tick itself is [turn/calendar](turn-calendar.md)) and once more in InsertHighScore (`0DB6:1F38`, stored
   at `0DB6:1F3B`). So rules 1 and 3 run every day.
6. **Real48 exactness.** Every operation in rules 2–4 is a Real48 runtime call (`RealAdd`, `RealSub`, `RealMul`,
   `RealDiv`, `Ln`, `RealSqr`, `RealRound`; `0DB6:1B9C`..`0DB6:1E1D`). The remake reproduces them with the Real48 type
   ([departures: Number representation](departures.md#number-representation)). A score test takes its expected value from
   a stand run (Open question 3).

### Time

7. **Unit and format.** Time is in seconds. `0DB6:19E6` returns `hour × 3600 + minute × 60 + second −
   play_time_origin`, plus 86400 if negative (`0DB6:1A1D`..`0DB6:1A61`). FormatHMS (`0DB6:1A80`) prints it as
   hours, minutes and seconds joined by `':'`: `q = secs div 60` (`0DB6:1A99`), `h = q div 60` (`0DB6:1AAE`), then
   `ZeroPad2(h) + ':' + ZeroPad2(q mod 60) + ':' + ZeroPad2(secs mod 60)` (`0DB6:1AE0`, `0DB6:1B08`; `':'` at `0DB6:1A7E`).
   Hours are not reduced modulo 24, and they show three or more digits from 100 hours on. This matches H2-4 and the time field
   of `spec/formats.md` § .REC (H:MM:SS, H zero-padded to two digits).
8. **ZeroPad2.** `Str(n)`, with a leading `'0'` if the text is one character long (`0DB6:169E`..`0DB6:16CF`; nested copy
   `0DB6:1713`..`0DB6:1744`).
9. **Accumulation.** At the end of a player's year, when `year_number > 0`, `play_seconds[p] += ElapsedPlaySeconds`
   (`0000:0981`..`0000:09B9`). How the origin is reset and moved is [turn/calendar](turn-calendar.md) and
   [departures: Play time](departures.md#play-time-f11-c).

### Table: load, insert, write

10. **File name.** `'Comers' + ZeroPad2(n) + '.rec'` (`0DB6:1798`..`0DB6:17BC`; MAIN builds the same name at
    `0000:09D9`..`0000:0A04`). `n` is the table number. Table `n` holds the year `2000 + n`. DOS stores an 8.3 name in upper
    case, so the file on disk is `COMERSnn.REC`, as are all ten shipped files.
11. **Load.** LoadScoreTable(n): if the file exists (`0DB6:17C2`), it is opened with 44-byte records (`0DB6:180E`) and rows
    1..15 are read (`0DB6:1818`..`0DB6:184C`, read at `0DB6:183A`), with `IOCheck` after each read (`0DB6:1842`). Otherwise
    each row is filled with name `'**********'` (`0DB6:176F`), zeros, and date `'DD-MM-YY'` (`0DB6:177A`) (`0DB6:1860`..`0DB6:190E`).
    The table is loaded only at `0000:0B11` and `0000:5773`. There is no load at game start, so the table starts as
    zero bytes (uninitialised data).
12. **When it is loaded during play.** At each player's year end, after the year may have advanced, `year_number :=
    year − 1999` (`0000:0B01`..`0000:0B07`) and then LoadScoreTable(`year_number − 1`) (`0000:0B0A`..`0000:0B11`). The argument
    is pushed as a Word and read as a Byte. `year_number` is set from the new year before the call, so the load never runs with
    `year_number = 0` (after the first tick it is 1 or more, `turn-calendar.md` rule 16.7). The F8 key (`0000:5B9F`..`0000:5BAA`)
    pushes `year_number − 1` the same way, and before the first tick `year_number = 0` gives table 255 (see fault 2).
13. **Insert.** InsertHighScore (`0DB6:1EF8`): formats `play_seconds[p]` (`0DB6:1F26`), computes the score (rule 5), then
    finds the first row `k` in 1..15 whose score field is below the new score, with an unsigned compare (`0DB6:1F3E`..`0DB6:1F5D`,
    `jae` (lin 0FABD)). Equal scores keep the old row above the new one. `high_score_rank := 0` (`0DB6:1F5F`). If `k <= 15`,
    then `high_score_rank := k` (`0DB6:1F71`), rows `k..14` move down one (`j` from 15 down to `k+1`: row j := row j−1,
    MoveNoOverlap 2Ch bytes at `0DB6:1FAA`), and row k gets name (`0DB6:1FE5`, max 10), grobl, land and oil (`0DB6:1FF9`..`0DB6:2064`),
    time = `play_seconds[p]` (`0DB6:2073`), score (`0DB6:2084`) and date (`0DB6:2095`, max 8 at `0DB6:20A5`). The old row 15 is lost.
    If `k = 16`, nothing changes.
14. **Date.** TodayString (`0DB6:1E2E`) reads the DOS date (`0DB6:1E5A`). Year `< 2000` gives `year − 1900`, else
    `year − 2000` (`0DB6:1E79`..`0DB6:1E92`). The text is `Str(day) + '-' + ZeroPad2(month) + '-' + ZeroPad2(year)`
    (`0DB6:1EBF`, `0DB6:1EDC`), so `D-MM-YY` or `DD-MM-YY`. It is the real date, not the game date
    ([departures: Date](departures.md#date-f11-d)).
15. **Year-end sequence.** At each player's year end (month 13, `0000:0968`), after NewYearScreen
    ([intro/credits](intro-credits.md) rule 12): if `year_number = 0`, skip to `0000:0A6F` (`0000:0977`). Otherwise
    accumulate the time (rule 9), InsertHighScore (`0000:09BD`), ShowHighScores(`year_number − 1`) (`0000:09C9`), then write
    the table: Assign (`0000:0A04`), Rewrite with 44-byte records (`0000:0A12`), rows 1..15 (`0000:0A25`..`0000:0A49`, write at
    `0000:0A3C`), Close (`0000:0A54`), each followed by `IOCheck`. Every year end writes the file, whether or not a row was inserted.
16. **Remake file format.** The remake reads `COMERSnn.REC` (`0DB6:1783`) and writes its own UTF-8 format (instead of `0000:0A04`..`0000:0A54`)
    ([departures: High-score files (R15)](departures.md#high-score-files-r15)). The rules above stay the same.
16.1. **Reading a file (remake, KOM-90 F4).** For `COMERSnn.REC`, the remake's reader:
    - opens exactly `COMERSnn.REC` (upper case, `nn` zero-padded to two digits, rule 10). It does not search for other
      spellings, so on a case-sensitive volume a file saved as, for example, `comers00.rec` is a missing file;
    - takes a missing file as rule 11 does: the empty table (name `'**********'`, zeros, date `'DD-MM-YY'`);
    - refuses anything that is not a regular file. A symlink is followed and checked as its target, so a link to a FIFO or a
      device is refused without being read;
    - reads at most 661 bytes, and refuses any size other than 660 (`spec/formats.md` § .REC);
    - refuses the whole file when a name length byte is over 10 or a date length byte is over 8;
    - decodes names and dates from CP866 through `glyphs` (`docs/architecture.md` § 6), so no control byte reaches a terminal.
    A refused file is shown as the empty table, and the reason is returned to the caller.
    The differences from the original are in [departures: Damaged high-score files](departures.md#damaged-high-score-files-kom-90-f4).
    The remake's own file `COMERSnn.TXT` (`spec/formats.md` § .TXT) is read first, opened and type-checked the same way and read
    to at most 4097 bytes; only when it is missing is `COMERSnn.REC` read. A refused `.TXT` is refused, with no fall-back to the
    `.REC`. Its names and dates may hold the R29 name characters and every character a `.REC` gives, so old rows read back as
    they were written (KOM-149 Q1).
16.2. **Writing a file (remake, KOM-175).** At the year end (rule 15) the table is written as `COMERSnn.TXT`, `nn` =
    `ZeroPad2(year_number − 1)`; a `.REC` is never written. The writer:
    - refuses a table with a name or date the reader would refuse, and writes nothing;
    - sets aside whatever is at the name when the reader refuses it, or when it is a symlink, by renaming it to the first free
      `COMERSnn.TXT.bad`, `.bad.1`, `.bad.2` …, never over an earlier one, so the old table is kept and a link is never written
      through;
    - writes a new temp file in the same directory (created exclusively, so never through a symlink), syncs it, and renames it
      over the name, so a failed write leaves the file that was there whole. A write that fails after a refused file was set
      aside leaves no `COMERSnn.TXT`, so the next load falls back to `COMERSnn.REC` (or the empty table). The temp file is
      always `.COMERSnn.TXT.tmp`; a run ended during the write (a signal, KOM-205) leaves it, and the next write first removes
      whatever is at that name, a symlink itself and never its target. An entry it cannot remove, such as a directory, is set
      aside to the first free `.COMERSnn.TXT.tmp.bad`, `.bad.1` … and the write goes on.
    A failed write is dropped and play goes on ([departures: Failed score write](departures.md#failed-score-write-kom-175)).

### Viewing

17. **ShowHighScores(n)** (`0DB6:40CB`): saves the screen to `screen_save` (`0DB6:40DA`..`0DB6:40ED`), opens a window
    (3, 2, 78, 21) titled `'Лучшие коммерсанты ' + Str(2000 + n : 4) + ' года'` (`2000 + n` at `0DB6:40F7`, where `n` is the Byte
    argument). It prints the header line (colour 15) and the underline (colour 14). Then for rows 1..15
    (`0DB6:418B`..`0DB6:4325`) it prints: name width 10, grobl, land and oil with FormatMoney in plain mode, width 13 each
    (`0DB6:4230`, `0DB6:4255`, `0DB6:427A`), time with FormatHMS width 9 (`0DB6:42B5`), date width 9, and score width 6 (`0DB6:430A`).
18. **Highlight.** A row is highlighted when `high_score_rank = row` and `n = year_number − 1` (`0DB6:4196`..`0DB6:41B6`).
    A highlighted row prints in colour 4 from name to date. Other rows use 3 (name), 2 (amounts), 14 (time) and 7 (date).
    The score is always in colour 15.
    The remake shows only the rows that hold an entry, and highlights the lit row at its place among them
    ([departures: Score table without placeholder rows (R40 item 2)](departures.md#score-table-without-placeholder-rows-r40-item-2)).
19. **Jingle.** If `sound_on`, the routine plays PlayNote (octave, semitone, duration): (2,1,2) (2,3,2) (2,5,4), Delay 200,
    (3,1,8) (3,5,2) (3,3,2) (3,1,4), Delay 200, (2,1,8) (`0DB6:4336`..`0DB6:43AD`). Each duration is `× 100` ms
    (`0DB6:194F`). The remake will play it through the sound adapter when the high-score screen is built (KOM-143)
    ([departures: Sound, blink and monochrome](departures.md#sound-blink-and-monochrome-found-in-the-decompile-beyond-dr-1-section-7)).
20. **Key.** It waits for a key (`0DB6:43B0`). On Space (20h) it shows the message box «Правило подсчета очков в конце
    игры» / «Учитывается стоимость всего имущества, отношения с кредиторами и время.» (`0DB6:43BE`..`0DB6:43CC`). It then
    restores the screen (`0DB6:43CF`). The key is left in `DS:1D0F`.
21. **Callers.**
    - Year end: `0000:09C9` with `year_number − 1`.
    - F8 on the main screen (key code C2h, `0000:5B9F`..`0000:5BAA`), with `year_number − 1`, on the table currently in memory.
    - Game end: ShowYearResults `0000:5748`. For `i := 0` to `year_number − 1` (Byte arithmetic, `0000:5756`..`0000:5764`), it
      calls LoadScoreTable(i) (`0000:5773`) and ShowHighScores(i) (`0000:577C`), and stops early when the key was Esc (1Bh,
      `0000:5781`). It runs at `0000:5CD1` only when the main loop ends normally: the last player still in the game
      confirms Esc (`0000:5C1C`..`0000:5C75`), and NextPlayer (`0DB6:148B`) finds every player out with `quit_flag` set
      (`0DB6:14DE`) and returns. The end conditions are in [intro/credits](intro-credits.md) rule 17.
    - Bankruptcy with one player (`player_count = 1`, `0DB6:540F`): ShowHighScores(`year_number`) at `0DB6:541B`, then
      `Window(1, 1, 80, 25)`, the screen wipe and `Halt(1)` (`0DB6:5436`). ShowYearResults does not run. The flow
      around it belongs to [bankruptcy](bankruptcy.md).

## Screens and texts

Catalogue ids (`spec/catalogue/`):
- table: `str_0db6_3fb2`, `str_0db6_3fc6`, `str_0db6_3fcc`, `str_0db6_4015`;
- scoring rule box: `str_0db6_405f`, `str_0db6_4083`;
- empty row: `str_0db6_176f`, `str_0db6_177a`;
- file name: `str_0db6_1763`, `str_0db6_176a`, `str_0000_0202`, `str_0000_0209`;
- separators: `str_0db6_1a7e`, `str_0db6_1e2c`.

Glossary terms: best businessmen, score (the ИТОГО field), scoring rule, time, name, date, grobl, money, land, oil, owed to you, you owe, assets.

## Random draws

None. No routine in this capability draws from `Random` or `RandomReal`.

## Faults of the original

1. **Stale highlight after a year change.** `high_score_rank` is set only by InsertHighScore and is never cleared when
   another table is loaded (rule 12). The F8 view always passes `n = year_number − 1`, so the highlight test
   (rule 18) is true. Take a year in which the last player's insertion set rank r, after which the year advanced
   (`0000:0AF8`) and the next year's table was loaded (`0000:0B11`). F8 then highlights row r of the new table, a row that
   belongs to another result. The same applies to the last table of ShowYearResults. Fault of the original (R18), reproduced.
2. **F8 before the first tick shows 2255.** The year-end load at `0000:0B11` never runs with `year_number = 0` (the game sets
   `year_number := year − 1999` at `0000:0B07` first, rule 12). The only reachable case is F8 pressed before the first tick,
   while `year_number` is still 0: the handler (`0000:5B9F`..`0000:5BAA`) calls ShowHighScores with `0FFFFh` (read as the
   Byte 255), which shows the title «Лучшие коммерсанты 2255 года» (rule 17) over the table that was never loaded (zero
   bytes, rule 11). Fault of the original (R18), reproduced.
3. **Game end in the first year shows 256 tables.** If the game ends while `year_number = 0`, ShowYearResults' upper bound
   `year_number − 1` is the Byte 255 (`0000:575B`), so it loads and shows tables 0..255 one after another, unless the
   player presses Esc (`0000:5781`). Fault of the original (R18), reproduced.
4. **One-player bankruptcy view is labelled one year ahead.** `0DB6:541B` passes `year_number`, not `year_number − 1`.
   The title reads `2000 + year_number` (the next calendar year) over the table loaded for the current one, and no row
   can be highlighted (rule 18). Fault of the original (R18), reproduced.

## Open questions

1. Which run-time error a short or damaged `.REC` file raises at the `IOCheck` after the read (`0DB6:1842`); not run on the
   stand. The remake's reader is the R15 departure.
2. The score compare is unsigned (`jae`), while `RealRound` can give a negative or larger-than-65535 value whose
   low word is stored (rule 4). Whether a reachable game state gives a score outside 0..65535 is not settled.
3. A stand recording of one year end (inputs, clock, seed) is needed to fix the expected Real48 score for a test
   (`standards` S2). This belongs to CL1 and CL2.
4. Whether F8 is reachable before the first tick in a normal game (fault 2's zero-byte table) depends on the
   start date, 31 December 1999 (`spec/ds-typed-constants.md`). The stand should confirm it.

