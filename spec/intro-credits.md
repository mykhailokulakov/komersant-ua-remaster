# Intro and credits

Capability **intro/credits** (M1 S5.1). The spec describes the original game. Where the remake departs from it, the
departure is linked here, not described (R7, R16). Addresses use the R13 notation. Game state is named as in
`re/globals.tsv`, and terms come from `spec/glossary.md`. Credit texts are quoted verbatim (`project-rules` Value 2;
`standards` S6).

## Overview

The game opens with an animated intro, then draws the frame of the main screen. A title screen with the
non-commercial notice and contact details follows, then the welcome message, the number of players and each
player's name. At each player's year end a year-change screen shows the price charts and a greeting. During play,
the key A opens the copyright box, and Enter there shows the author's name. A normal game end shows an advert for
the authors' programming toolkit before the program exits.

Routines covered: Intro `0AB6:084D`, ScreenTransition `0AB6:0097` (its use here), DrawCreditsAndKeyBar `0AB6:0C5C`,
TitleAndRegistration `0AB6:1C3A`, NewYearScreen `0AB6:191C`, ShowAuthorCredits `0DB6:57AE`, ShowToolkitAdvert
`0DB6:61CC`, and the MAIN sites `0000:5AC1`..`0000:5B33` (start), `0000:5BF4`..`0000:5C11` (the A key) and
`0000:5CD1`..`0000:5CED` (normal end).

## State

| global | name (`re/globals.tsv`) | type | use here |
|---|---|---|---|
| `DS:469E` | `sound_on` | Byte (Boolean) | gates tones; written by MAIN, Intro and TitleAndRegistration |
| `DS:4694` | `player_count` | Byte | set by TitleAndRegistration, 1..5 |
| `DS:4695` | `current_player` | Byte | registration loop index |
| `DS:483C` | `player_name` | array[1..5] of string[10] | player names (code base `DS:4831 + 11*p`) |
| `DS:46A1` | `comcase_open` | Byte (Boolean) | the music file `COMCASE.CMR` was opened |
| `DS:469C` | `restaurant_active` | Byte (Boolean) | cleared at the intro's start, so the music step draws nothing |
| `DS:4699` | `intro_boxes_colored` | Byte (Boolean) | set while the intro boxes are drawn |
| `DS:469D` | `advert_screen_mode` | Byte | picks the advert's line colours |
| `DS:4874` | `intro_tick` | Word | counts animation frames, held at 500 |
| `DS:468C` | `loop_i` | Byte | loop counter, also the banner letter index |
| `DS:03A8` | `year` | Word | the year-change greeting |
| `DS:4552` | `play_time_origin` | LongInt | the 1999 greeting adds 2 s ([high scores](high-scores.md) rule 7) |
| `DS:455A`, `DS:45A2` | `oil_price_history`, `land_price_history` | array[1..12] of Real48 | year-change charts |
| `DS:1D1A` | `screen_backdrop` | array[1..2000] of Word | the DOS screen saved at start, restored by the end wipe |
| `DS:1D0F` | `last_key` | Byte | last key |
| `DS:03A0` | `quit_flag` | Byte (Boolean) | set by Esc on the main screen, replaced by the answer (rule 17) |
| `DS:04DE` | `player_out` | array[1..6] of Byte (code uses 1..5) | the player has left (rule 17) |
| typed constants | `DS:00FC` notes, `DS:0108` box words, `DS:011E`/`DS:0136` key bar, `DS:0354` author rows | — | `spec/ds-typed-constants.md` tables 6, 7, 16 and the key-bar tables |

## Rules

### Start-up order

1. MAIN hides the cursor (`0000:5AC1`). It saves the 4000-byte DOS screen from `B800` (colour adapter) or `B000` to the
   backdrop at `DS:1D1A` (`0000:5ADF`..`0000:5B15`). Then `sound_on := 0` (`0000:5B1A`), Intro (`0000:5B1F`), DrawCreditsAndKeyBar
   (`0000:5B24`), TitleAndRegistration (`0000:5B29`), InitRandomGameData (`0000:5B2E`, the starting state, owned by
   [turn/calendar](turn-calendar.md) "Game start") and the main screen (`0000:5B33`).

### Intro (`0AB6:084D`)

2. **Opening picture.** `restaurant_active := 0` (`0AB6:085C`), then `Randomize` (`0AB6:0861`). The 4000-byte text picture at
   `0AB6:205B` is shown with ScreenTransition, mode `Random(10) + 1` (`0AB6:088B`; patterns 1..10, `re/decomp/dc8.notes.md`)
   and a 50 ms step. ScreenTransition always ends with `Sound(60)`, `Delay(2)`, `NoSound` (`0AB6:081F`..`0AB6:0831`), whatever
   `sound_on` is (it is 0 here, rule 1). The intro waits for a key (`0AB6:0898`) and opens the music file (`0AB6:08A0`,
   `spec/comcase-cmr.md`). The seeding and this draw are the [Clock seed departure](departures.md#clock-seed-f6). The remake keeps
   the picture as data, `spec/catalogue/img_0ab6_205b.bin`; its one row of letters is the catalogue entry `img_0ab6_205b`. It
   is drawn in the original's colours, exempt from R33 ([Opening picture colours](departures.md#opening-picture-colours-r50), R50).
3. **Boxes.** It sets a cyan background (`0AB6:08A5`) and `intro_boxes_colored := 1` (`0AB6:08B2`). Then for `i = 1..12`
   (`0AB6:08BE`..`0AB6:09BA`):
   - for `i < 8`, it draws box `(4i, i+1, 80−4i, 24−2i)` with DrawWindow (`0AB6:08F7`..`0AB6:092F`); boxes 1..3 carry the words
     « Rada », « (c) », « 1991 » (`DS:0108`, `DS:010F`, `DS:0116`). Every one of these boxes has x2 ≤ 76 and y2 ≤ 22, so
     DrawWindow takes its shadow branch (x2 < 4Fh, y2 < 18h, `0DB6:06F2`..`0DB6:0701`) and its `Delay(50)` (`0DB6:07A3`);
   - it waits `Delay(10·i)` for `i < 8`, else `Delay(160)` (`0AB6:0934`..`0AB6:0951`);
   - `NoSound` and `Delay(10)`;
   - if `sound_on`, it plays a note `Round(semitone_ratio[intro_tune_notes[i]] × note_freq[3])` Hz, `note_freq[3]` = `DS:1C60` = 130.8127826503478 (`0AB6:096B`..`0AB6:09A5`);
   - after `i = 12`, a further `Delay(160)`.

   MAIN cleared `sound_on` at `0000:5B1A`, so none of these notes sound.
4. **Banner.** `intro_boxes_colored := 0` and `NoSound` (`0AB6:09C4`). Then for `i = 1..15`: `TextColor(i)`,
   `WriteAt(3, 1, Copy('    КОММЕРСАНТЪ', 16−i, 15))`, `Delay(100)` (`0AB6:09E9`..`0AB6:0A37`).
5. **Animation loop.** `sound_on := 1` (`0AB6:0A4C`). Then, until a key is pressed (`0AB6:0A51`..`0AB6:0BC4`):
   - the letter index goes 4, 5, …, 15, 4, …, and letter `i` is drawn at `(i+2, 1)` in colour `(i−4) mod 6 + 1`;
   - with `sound_on`, `Delay(80)`;
   - if `i < 8` and `sound_on`, a note from `intro_tune_notes[i−3]` (index `i−3` at `0AB6:0ACC`, table read at `0AB6:0AD1`), else `NoSound`. Only
     elements 1..4 (values 1, 3, 5, 3) can sound, and only while `sound_on = 1`. Elements 5..12 are used only by the
     silent box phase (rule 3);
   - if `i = 13` and `sound_on`, `Sound(Round(note_freq[tune_pos] × 1.1224620483098988))` (`note_freq` `DS:1C54`, array[1..9]; the code base is `DS:1C4E`) with `tune_pos` 5, 4, 3, 2, 5, …
     and `Delay(40)` (`0AB6:0B10`..`0AB6:0B68`);
   - `intro_tick` is incremented (`0AB6:0B6D`). When it is above 499 (`0AB6:0B74`) and `comcase_open` is set (`0AB6:0B7C`), then
     `sound_on := 0` (`0AB6:0B83`), PlayMusicStep (`0AB6:0B88`) and `intro_tick := 500`. With `sound_on = 0`, PlayMusicStep
     skips `Sound` (`0DB6:55FE`) and draws nothing (`restaurant_active = 0`). So **when `COMCASE.CMR` was found**, the intro is
     silent from frame 500 on and the music records only pace the loop. Without the file, `sound_on` stays 1 and the frame
     notes go on until the key;
   - the letter is redrawn in colour 0.

   The remake runs this loop, and rule 4's slide-in, over the translated banner's own letters, with no empty step
   ([Translated banner](departures.md#translated-banner-kom-232)), in the original's colours
   ([Intro colour animation](departures.md#intro-colour-animation-r47)).

6. **End of intro.** `NoSound`, read the key (`0AB6:0BCC`), `sound_on := (key <> D3h)` (Del, `0AB6:0BD4`..`0AB6:0BE1`). Boxes close
   for `i = 10` down to 1 as `(3i, i+1, 80−3i, 24−i)` with an empty title (`0AB6:0BE4`..`0AB6:0C2A`), each with DrawWindow's
   shadow `Delay(50)` (x2 ≤ 77, y2 ≤ 23; `0DB6:07A3`), 500 ms in all. Then `Window(1, 1, 80, 25)`
   and `Randomize` (`0AB6:0C42`). The game's random stream starts here
   ([Clock seed departure](departures.md#clock-seed-f6)).

### Frame and key bar (`0AB6:0C5C`)

7. Black screen, `TextColor(7)`, «Rada Ltd.» at (2, 1) and «1991» at (75, 1) (`0AB6:0C80`..`0AB6:0C9B`). On row 25, with
   `TextBackground(15)` and red text, the key names « F1», « F2», « F3», « F4», « F9», «Esc» go at column `key_col + 7`, with
   `key_col` = 1, 9, 18, 27, 40, 54 (`0AB6:0CB0`..`0AB6:0CE5`). Then in black, `'-'` plus «Банк », «Рынок », «Биржа »,
   «Хозяйство », «Секретарь », «Выход » at `key_col + 10` (`0AB6:0CF4`..`0AB6:0D47`).

### Title and registration (`0AB6:1C3A`)

8. **Notice box.** Window (11, 3, 69, 10) on a cyan field filled by FillWindowChars(24h) (`0AB6:1C72`). It shows, verbatim:
   «КОММЕРСАНТЪ -» « является не коммерческой программой,» «свободной для тиражирования.» «Будем благодарны Вам за Ваши
   предложения и замечания» «<<  Телефон для связи  >>» «(044) 443-01-54» «  Rada Ltd.  КИЕВ» (`0AB6:1CDB`..`0AB6:1D86`).
   If `sound_on`, a siren plays: `Sound(5020 − 20·i)`, `Delay(8)`, for `i = 1..250` (`0AB6:1D8B`..`0AB6:1DC2`). Then `Delay(300)`
   and `NoSound`. The remake adds the remaster credit after the original's lines in a box two rows taller ([Remaster credit](departures.md#remaster-credit-r46-r51)).
9. **Welcome.** If `RandomReal < 0.05000000000001137` (Real48 `CD7C CCCC 4CCC`, `0AB6:1DD2`..`0AB6:1DE5`), a message box
   «Rada» / «ДОБРО ПОЖАЛОВАТЬ В НЕСЧАСТНЫЙ БИЗНЕС!» appears (`0AB6:1DE7`). Then, in every case, «Rada» / «ДОБРО ПОЖАЛОВАТЬ В
   ЧАСТНЫЙ БИЗНЕС!» (`0AB6:1DF9`..`0AB6:1E08`). `sound_on := (key <> D3h)` from the key of that second box (`0AB6:1E0B`..`0AB6:1E18`),
   replacing the intro's setting (rule 6). The draw comes after the reseed (`0AB6:0C42`) and before InitRandomGameData, so it
   is part of the seeded game stream.
10. **Number of players.** The message box «Коммерсантъ» / «Количество игроков [1..5]» repeats until the key is `'1'..'5'`
    (`0AB6:1E1B`..`0AB6:1E3B`, set at `0AB6:1BA2`). Then `player_count := key − 30h` (`0AB6:1E45`).
11. **Names.** For each player `p = 1..player_count`, a window (15, 10, 65, 16) titled «Бюрократ» opens (the remake opens it two rows lower, [Remaster credit](departures.md#remaster-credit-r46-r51); DrawWindow takes its
    shadow branch and its `Delay(50)`, `0DB6:07A3`, called at `0AB6:1E72`), with `Sound(30)`
    if `sound_on`. It shows «Игрок » p « Вам необходимо зарегистрироваться» (field width 40), then `Delay(700)` if `sound_on`
    and `NoSound` (`0AB6:1ECA`..`0AB6:1EE2`), and «Имя [10 букв] :». With
    `sound_on`, the tone `Sound(10·k)` holds until a key is pressed, with `k = 1` on the first try and +1 for each empty entry
    (`0AB6:1F15`..`0AB6:1F2E`); `KeyPressed` does not consume the key. The name is read at (17, 2) into `player_name[p]`
    (string[10]) by `Read(Input, name)` and `ReadLn` (`0AB6:1F40`..`0AB6:1F65`), and the entry repeats while it is empty
    (`0AB6:1F6A`..`0AB6:1F7F`). The line comes from Crt's input routine (`1400:0391`), which reads one key at a time with
    `Crt.ReadKey`:
    - Backspace (08h) erases the last character (`1400:03B3`, `1400:03EB`..`1400:03FF`); Esc (1Bh) erases the whole line
      (`1400:03C0`, the same loop with `cx = 0`); Enter (0Dh) ends the line (`1400:03D0`, `1400:0423`).
    - Any other code below 20h is dropped (`1400:03D4`). The remake drops, as it is typed, every character outside the one
      name rule of R29 (`domain::high_scores::is_name_char`, shared with the score reader and writer): it keeps a space, ASCII
      letters, digits, punctuation and symbols, the one-column Latin, Greek and Cyrillic letters (the full Ukrainian alphabet,
      І і Ї ї Є є Ґ ґ included) and the apostrophes U+2019 and U+02BC, and drops control, bidi, invisible and wide characters
      ([departures: Remake score file](departures.md#remake-score-file-r29)). The bank's amount and term line, the same Crt
      editor, keeps characters by the same rule (`app::ports::is_line_char`, KOM-148). A dropped character does not count toward the
      limit below. A character is stored and echoed while the line is shorter than
      `BufSize − 2` = 126 (`1400:0397`..`1400:039C`, `1400:03D8`); Input's `BufSize` is 80h, set by AssignCrt (`1400:033A`).
      Further characters are dropped.
    - An extended key (F1..F10, Home, Del, the arrows, Ins, End, PgUp, PgDn, Alt chords) gives #0, which is dropped, and its scan code is never read: the loop clears the
      pending scan code `DS:48FB` before every `Crt.ReadKey` (`1400:03A7`; `Crt.ReadKey` returns it from there,
      `1400:030C`..`1400:030F`). So these keys change nothing. This is from the listing, not yet seen on the stand.
    - Ctrl-S (13h) erases one character as Backspace does (`1400:03B7`), and Ctrl-A (01h) the whole line as Esc does
      (`1400:03C4`). Ctrl-D (04h) re-types one character and Ctrl-F (06h) the rest from Input's buffer (`1400:03BB`,
      `1400:03C8`, `1400:0403`..`1400:0414`): the character at the cursor, while the cursor is short of SI and the character
      is not below 20h. SI starts at `BufPos` (`1400:039D`), which the previous `ReadLn` left past that line's CR LF
      (`1400:0426`; `System.ReadLn`, `1462:1771`), and grows as characters are typed past it (`1400:03E3`..`1400:03E7`). So
      Ctrl-F after a new start brings back the previous line, and after Backspace the erased characters. Ctrl-Z (1Ah) ends
      the line only when `CheckEOF` (`DS:48EB`) is set (`1400:0416`); Crt sets it to 0 (`1400:0059`) and the game never
      writes it, so Ctrl-Z is dropped. Input's buffer is one for every line read, so Ctrl-F at the first bank, race or
      casino line brings back the last name typed. The remake reproduces these arms and the one buffer in every line read
      (`app::ports::CrtLine`, kept by the input port, `PlayerInput::input_line`; KOM-237, KOM-149 F2).

    `Read` keeps the first 10 characters of the line (`System.ReadString`, `1462:182A`, maxlen 10) and `ReadLn` drops the rest
    (`1462:1771`). Then the underline, a sweep (`Sound(20040 − 100·i)` then `Sound(100·i)`, 5 ms each,
    `i = 1..200`, if `sound_on`), `Delay(200)`, the name + «   Приступайте к работе», and `Delay(1500)` (`0AB6:1F81`..`0AB6:2047`).

### Year-change screen (`0AB6:191C`)

12. Called at each player's year end (`0000:0972`), before the high-score steps ([high scores](high-scores.md) rule 15).
    It saves the screen and shows the price chart (`0AB6:1327`) of `oil_price_history` titled «нефть», then `ClrScr` and the
    chart of `land_price_history` titled «землю» (`0AB6:1944`..`0AB6:1962`). The histories are [market](market.md) state.
    Then `year_text := Str(year + 1 : 4)` (`0AB6:1965`..`0AB6:197A`).
    - If `year = 1999` (`0AB6:197F`): with `sound_on`, PlayNote (1,5,2), Delay 50, (1,5,2), Delay 50, (1,5,2), Delay 50, (1,1,8)
      (`0AB6:1991`..`0AB6:19DF`); the message box «Вперед» / «К сияющим вершинам Бизнеса!»; and `play_time_origin += 2`
      (`0AB6:19F6`..`0AB6:1A05`).
    - Otherwise the message box «Анонимка» / «С Новым » + year_text + « Годом!» (`0AB6:1A0B`..`0AB6:1A39`).

    Then it restores the screen and sets `Window(2, 3, 79, 23)` (`0AB6:1A3C`..`0AB6:1A61`).

### Copyright and author (`0000:5BF4`, `0DB6:57AE`)

13. On the main screen, the key code 41h (`'A'`, `0000:5BF4`) opens the message box «(c) 1991, Rada Ltd.» / « *** Commersant
    V1.0  ***   Kiev, tel. 443-01-54 » (`0000:5BF8`..`0000:5C02`). If its key is Enter (0Dh, `0000:5C0A`), ShowAuthorCredits
    runs (`0000:5C11`). The remake also opens it on `Ф`, the same key with Shift on a Ukrainian layout
    ([Ukrainian-layout letters](departures.md#ukrainian-layout-letters-at-the-exchange-and-the-main-screen-r49-item-4)).
14. **Author box text.** ShowAuthorCredits builds four 19-character rows from `DS:0354` (character = stored byte + column,
    columns 1..19; `0DB6:57BD`..`0DB6:5857`) into a local array `lines[1..4]` of string[19] (stride 14h, at `bp−92h + 14h·r`). The rows
    are, verbatim: `'       Автор       '`, `'   Харченко В.А.   '`, `'  тел.  443-01-54  '`, `'    КИЕВ   1991    '`.
15. **Colour adapter** (`0DB6:5861`, `0DB6:03A1`): a box of 20 × 5 cells with a drop shadow rises one row per `Delay(100)`
    (`0DB6:59E1`). Its position is its bottom row `b` (`[bp−3]`), from 30 (`0DB6:585C`) down to 16: cell `i, j` (i = 1..20,
    j = 0..4) is screen cell (29 + i, b − j) (`CellIndex`, `0DB6:03DC`). The text rows `lines[1..4]` fill columns 30..48 of rows
    b − 4 .. b − 1; the shadow is row b, columns 31..49, and column 49, rows b − 3 .. b; column 30 of row b and column 49 of
    row b − 4 are left alone (`0DB6:58D6`..`0DB6:592A`). Each step keeps the cells it covers (`0DB6:58B8`..`0DB6:58D2`), draws,
    waits `Delay(100)` and puts them back (`0DB6:59F3`..`0DB6:5A58`). Only cells above row 26 are drawn or put back
    (`0DB6:588B`), so the step at b = 30 draws nothing. At b = 16, with the box on rows 12..16, it waits for a key after the
    delay, with no flush (`0DB6:59E6`..`0DB6:59ED`). The loop ends at b = 15 (`0DB6:5A6B`), the box taken off: it rises and
    goes, it does not fall. Digits are white on blue (1Fh) and other characters green on blue (12h) (digit test at
    `0DB6:5987`); shadow cells keep their character and take 07h (`re/decomp/dc12.notes.md` § `57ae`). The remake draws it
    with R33's readable colours ([Readable colours](departures.md#readable-colours-r33), R49 item 5), and widened, nine rows
    tall, with the remaster credit after the original's rows ([Author box with the remaster credit](departures.md#author-box-with-the-remaster-credit-r59), R59).
16. **Monochrome adapter** (`0DB6:5868` → `0DB6:5A76`): `WriteAt(30, r + 10, lines[r])` for `r = 1..6` (`0DB6:5A76`..`0DB6:5AA5`,
    bound tested at `0DB6:5AA1` (lin 13601)), with no key wait. See fault 2.

### Normal end (`0000:5CD1`)

17. **How the game ends.** Esc on the main screen asks «Коммерсантъ» + name + «, Вы действительно хотите выйти [1 - Да]?»
    (`0000:5C2B`..`0000:5C57`). Esc sets `quit_flag` (`0000:5C1C`), and the answer replaces it (`0000:5C75`). On a confirm, the
    player is marked out (`player_out[p] := 1`, `0000:5C86`) and NextPlayer runs (`0000:5C9D`); how NextPlayer passes the turn
    is [turn/calendar](turn-calendar.md) rule 18. The three ends:
    - **Someone is still in:** play goes on with the next player.
    - **Everyone is out and `quit_flag` is set** (`0DB6:14DE`), that is, the last player still in has confirmed Esc: the main
      loop ends (`0000:5CC7`). MAIN then runs ShowYearResults (`0000:5CD1`,
      [high scores](high-scores.md) rule 21), the screen wipe that restores the DOS backdrop (`0000:5CD4`),
      ShowToolkitAdvert (`0000:5CD9`), the wipe again (`0000:5CDE`), ShowCursor (`0000:5CE3`) and `Halt(0)` (`0000:5CED`). This is
      the only path to the advert.
    - **Everyone is out and `quit_flag` is 0** (the last one went bankrupt; [bankruptcy](bankruptcy.md)): the message box
      «Коммерсант» / «Увы, Вы обанкротились, прощайте!», the wipe and `Halt(1)` (`0DB6:14E8`..`0DB6:1500`).

    In a one-player game, bankruptcy ends at `0DB6:5436` (`Halt(1)`) after ShowHighScores and the wipe, without
    NextPlayer. Neither `Halt(1)` path shows the game-end tables or the advert.
18. **Advert.** ShowToolkitAdvert sets `advert_screen_mode := 1` (`0DB6:61D6`) and `Window(1, 1, 80, 25)`, fills the screen
    with B2h on green (`0DB6:6205`) and opens the window (4, 2, 76, 22) «Rada Ltd. Предлагает...» (`0DB6:621A`). It writes the
    lines about «SoftMaker Tools!» with WriteStyledLine `0DB6:5B45`. In this mode digits (30h..39h) are colour 0 (`0DB6:5C01`); the bytes 41h..7Ah and `!`
    are colour 2 (`0DB6:5C13`..`0DB6:5C1D`, `0DB6:5C26`); every other byte, including all Cyrillic letters, is colour 14
    (`0DB6:5C41`). The contact line «                Rada Ltd., Kiev  (044) 443-01-54» (`0DB6:6014`) is not styled: it is
    written after `TextColor(0)` (`0DB6:62FB`) with a plain Write (`0DB6:630D`). Then it waits for a key (`0DB6:631D`). Then it sets `advert_screen_mode := 0` (`0DB6:6323`), `DS:48E6 := 3`, `DS:48E7 := 4`, and
    opens the window (3, 3, 77, 12) «КРОМЕ ТОГО» / «ПРОГРАММЫ:» with the lines about RadaUtil, ScreenMaker and Dr. GoodBye
    (`0DB6:6344`..`0DB6:63A4`). In this mode WriteStyledLine uses colour 6 for 41h..7Ah and `!` (`0DB6:5C30`) and 0 for
    every other byte except digits (`0DB6:5C4B`). A final key wait follows (`0DB6:63A8`). The texts are `0DB6:5C91`..`0DB6:61A5` and are kept verbatim.
    `DrawWindow` leaves the window `(x1 + 1, y1 + 2, x2 - 1, y2)` (`0DB6:0822`..`0DB6:083D`), so screen 1 has 19 rows inside (screen
    rows 4 to 22), filled by its 18 `WriteLn`s and the contact line, and screen 2 has 8 (rows 5 to 12) for 8 lines, each ending in
    `WriteLn`: the eighth scrolls the window up, and «ПРОГРАММЫ:» goes off its top. The remake draws both screens with R33's
    readable colours ([Readable colours](departures.md#readable-colours-r33), R49 item 5), and screen 2's window one row
    taller, so every line stays in view ([Quit advert shows every line](departures.md#quit-advert-shows-every-line-r63), R63).

## Screens and texts

Catalogue ids (`spec/catalogue/`):
- intro: `str_0ab6_083c`, `str_0ab6_084c`, `ds_0108`, `ds_010f`, `ds_0116`;
- key bar: `str_0ab6_0c4b`, `str_0ab6_0c55`, `str_0ab6_0c5a`, `ds_011e`..`ds_0132`, `ds_0136`..`ds_016d`;
- title and registration: `str_0ab6_1a6a`..`str_0ab6_1c22` (`str_0ab6_1a6c`, `_1a7a`, `_1aa0`, `_1abd`, `_1af2`, `_1b0c`, `_1b1c`,
  `_1b2e`, `_1b33`, `_1b59`, `_1b7c`, `_1b88`, `_1bc2`, `_1bcb`, `_1bd2`, `_1bf5`, `_1c05`, `_1c22`);
- year change: `str_0ab6_18d3`..`str_0ab6_1914`;
- copyright box: `str_0000_5a14`, `str_0000_5a28`;
- quit question and game end (rule 17): `str_0000_5a5a`, `str_0000_5a66`, `str_0db6_143d`, `str_0db6_1448`;
- author box: `ds_0354`, `ds_0367`, `ds_037a`, `ds_038d`;
- advert: `str_0db6_5c91`..`str_0db6_61a5`.

Credit lines («(c) 1991, Rada Ltd.», the Commersant V1.0 line, the author rows, «Rada Ltd.», «1991», the contact
lines) are never altered (Value 2). The translation credit is added beside them (`standards` S6).

Glossary terms: game title, copyright line, player, number of players, to register, bureaucrat, non-commercial
program, business, welcome, year, oil, land.

## Random draws

| where | draw | decides | stream |
|---|---|---|---|
| `0AB6:088B` | `Random(10) + 1` | transition pattern 1..10 | before the reseed at `0AB6:0C42` ([Clock seed](departures.md#clock-seed-f6)) |
| `0AB6:1DD2` | `RandomReal < 0.05000000000001137` | the extra «НЕСЧАСТНЫЙ БИЗНЕС» welcome | the seeded game stream |

## Faults of the original

1. **Two welcome messages.** When `RandomReal < 0.05000000000001137`, the «НЕСЧАСТНЫЙ БИЗНЕС» box is shown, and then the
   «ЧАСТНЫЙ БИЗНЕС» box is shown too, because the code has no else branch (`0AB6:1DE5` `jae` skips only the first box;
   `0AB6:1DF9` runs in both cases). Only the second box's key sets `sound_on`. Fault of the original (R18), reproduced.
2. **Six rows from a four-row table** (monochrome path). `0DB6:57AE` builds `lines[1..4]`, but its monochrome branch loops
   `r = 1..6` (bound `cmp [bp−2], 6` at `0DB6:5AA1`, (lin 13601)). Rows 5 and 6 read the uninitialised stack bytes at
   `bp−2Eh` and `bp−1Ah` as strings[19], whose length byte is arbitrary. The branch has no key wait. MAIN's screen
   restore after the key (`0000:5CAF`..`0000:5CC2`) writes segment B800 (`0000:5CB4`), not the monochrome screen at B000
   that WriteAt writes to here, so it does not remove the text (Open question 1). This is a fault of the original. It is not reached in the
   remake, which has no monochrome path
   ([departures: Sound, blink and monochrome](departures.md#sound-blink-and-monochrome-found-in-the-decompile-beyond-dr-1-section-7)).
   R18 keeps faults in the paths the remake has.
3. **The wipe's tone ignores the sound switch.** `ScreenWipeOut` (`0DB6:4454`) ends with `Sound(2000)`, `Delay(3)`, `NoSound`
   (`0DB6:4540`..`0DB6:4552`) and never reads `sound_on`, so every wipe of rule 17 (twice at the normal end, `0000:5CD4` and
   `0000:5CDE`) sounds even with the sound off. Fault of the original (R18), reproduced.

## Open questions

1. What rows 5 and 6 print (fault 2) depends on the stack contents at the call, and what later covers the text on a
   monochrome screen is not traced. The stand has a colour adapter and cannot show either.
2. A chart whose 12 prices are all equal divides by zero (`0AB6:14E5`, `0AB6:151B`, runtime error 200;
   `re/decomp/dc9.notes.md` Open question 10). Whether the [market](market.md) price walk can produce a flat year is not
   settled here.
3. Closed (KOM-247): the A key matches only the code 41h (`0000:5BF4`), and `ReadKeyExt` (`0DB6:01E4`) returns
   `Crt.ReadKey`'s byte with no case change, so a lowercase `a` (61h) does nothing; Shift or Caps Lock gives 41h. The remake
   reads `A` and, on a Ukrainian layout, `Ф` only (R49 item 4).
4. Closed (KOM-232): the transition picture at `0AB6:205B` is block art of «CONTRACT» and «HOUSE» under the row «CONTRACT
   HOUSE», the publisher's name, kept verbatim (entry `img_0ab6_205b`). The whole picture is kept as data,
   `spec/catalogue/img_0ab6_205b.bin`, written by `catalogue generate`.

## Open conflicts (R17)

1. Closed (KOM-248, absorbing KOM-72): the catalogue notes on the advert strings said the advert is "likely not shown in
   play"; they now say it is shown at every normal end (`0000:5CD9`, rule 17).
