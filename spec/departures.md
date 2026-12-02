# Departures from the original (R7)

Each entry follows `docs/rules/project-rules.md` Value 1: the original's behaviour with its address, the remake's behaviour, and
why the core gameplay is unchanged. "Reproduced" lines are not departures and are listed so every DR-1 section 7 item has an
answer. Addresses use R13 notation; game state is cited by `DS:OOOO`. Reproducing is always allowed; a departure whose
justification cannot be shown is not made and goes to the owner. R16 lets an improvement that keeps core gameplay be
made without a ruling; it is cited where it applies.

## Reproduced

### Tick: F11 (a)
Original: `0000:11EC` polls the DOS time in a loop with no wait. A game day passes when the second changed and the second is
divisible by `DS:4672`. `DS:4672` is set to 2 at `0AB6:1021` and toggled 1 or 2 by Home (`0000:5BD4`). It runs only inside the
wait for a key on the main screen (called from `0000:5B51`); a day runs the charges and the events procedure
(`05D0:19CE`). Seconds lost while a message box waits are not caught up.
Remake: reproduced through the `Clock` port with the same rule. The pause screen's two writes of the last-tick second (`DS:1D14`, `0000:580F`, `0000:586E`) are reproduced too, so no day fires in the
second the pause is left (see the pause entry). Implementation note: the busy loop becomes a key wait in slices
of at most 20 ms, so a tick can fire up to 20 ms after the second changes.
Why unchanged: the day period, the divisor, the start value, the main-screen-only rule and the lost seconds are identical. A
turn-based day would remove the time pressure (idling costs days, charges and events), which cannot be shown to leave the
gameplay unchanged, so it is not made.

### Play time: F11 (c)
Original: `DS:4552` is set from the time of day at `0000:0A83` and is reset at every player's year end (hunt 4). `0DB6:19E6` returns
now minus it, plus 86400 if negative. Waits (`0DB6:1919`), the race (`0DB6:2954`), the slot machine (`0DB6:381C`), the pause
(`0000:59AE`), the restaurant (`05D0:09EB`), the parcel bomb (`05D0:4060`) and the 1999 greeting (`0AB6:19F6`) add to it; the roulette subtracts (`0DB6:3DD6`). The result goes to the player's
total at year end and into the score (`0DB6:1B34`).
Remake: reproduced (`PlayClock`), including the roulette sign, the per-player-year reset and the midnight rule (time of day minus
the origin, plus 86400 once if negative). A player-year over 24 h gives the original's result, so nothing here is changed.
Why unchanged: play time is part of the score, so it is core. The roulette sign is a fault of the original, kept until the
stand confirms it and the owner rules.

### Date: F11 (d)
Original: `0DB6:1E5A` reads the DOS date and builds `D-MM-YY` (year minus 1900, or minus 2000 from 2000).
Remake: reproduced through `Clock`.
Why unchanged: it is a label on a score row.

### Delays
Original: `Crt.Delay` (`1400:029E`) is a busy wait calibrated at start-up to milliseconds.
Remake: reproduced at nominal milliseconds through `Clock::sleep`. The play-time credits keep the original's estimate formulas
(for example `0DB6:381C`), not measured time.
Why unchanged: no rule depends on drift.
In the intro's animation (`spec/intro-credits.md` rule 5) each frame's delays are waits for the key, so a key ends the
intro at once; the original tests `KeyPressed` only at the frame's end (`0AB6:0BBB`). The intro ends up to one frame sooner:
120 ms before frame 500, and up to the longest record's delays (614 ms with the shipped `COMCASE.CMR`) after it (KOM-143).
The opening picture's ScreenTransition steps (`Delay(50)`, `0AB6:0881`..`0AB6:0895`) are slept by the terminal adapter, not
through `Clock::sleep`, because the mode that sets their number is drawn presenter-locally ([Clock seed](#clock-seed-f6), KOM-232).
`DrawWindowBox`'s `Delay(50)` in its shadow branch (`0DB6:07A3`, taken when x2 < 4Fh and y2 < 18h, `0DB6:06F2`..`0DB6:0701`)
is slept by the terminal adapter too, because the geometry that decides it is the presenter's. The original sleeps it between
the frame and the title, and so does the remake: the terminal shows the screen as it stood at the delay (frame and shadow over
what was there), waits 50 ms, then shows the title and the cleared inside. MessageBox draws three such boxes, `CenterMessageBox`
with `w = 4`, then the full one, and after the key the small one again (`0DB6:09AB`, `0DB6:09CF`, `0DB6:0A5D`), so 150 ms
while its texts are at most 71 characters
(KOM-133 r2 SPEC 1, KOM-232).

### Grid size and box widths
Original: 80x25 text (`0000:1A62`; message box left edge `(76 - w) div 2 + 1`, `0DB6:08B1`).
Remake: reproduced: an 80x25 logical grid and the original geometry as data. A box widens only where translation (TR2 to TR4)
marks a line that cannot fit; the PR that widens it adds an entry here for that screen. No larger grid in M2: the pause paints
2000 cells and screen saves are 4000 bytes.
Why unchanged: layout is not an input to any rule. Message boxes already size to their text.

### Number representation
Original: Real48 for amounts and probabilities, Word, Byte and Integer fields that wrap (for example the rate byte at
`0000:25C2`), runtime errors 200 and 207 on a zero divide or a bad `Ln` or `Round`.
Remake: reproduced. `Real48` is a software type with the original's operations, `Ln` as at `1462:0B66`; integers use the
original's widths with explicit wrapping; paths that end in a runtime error stay explicit domain errors, never clamped.
Why unchanged: `f64` would change displayed amounts above about 5.5e11 and thresholds such as 0.1, stored as
0.10000000000002274. `StrReal` (`1462:13B8`) is ported with its truncated 12-digit rounding (`remake/domain/src/real48_text.rs`, vectors executed from the listing; a value recorded on the stand is KOM-95's).
Error reporting: the original halts with runtime error 200 (divide), 205 (overflow) or 207 (`Round`, `Trunc`, `Ln` out of range); the remake's `Real48` returns a `Real48Error`, and the app decides what to do (later tasks).

## Departures

### Pause screen draws: F11 (b)
Original: `0000:57B9`, with the draw loop at `0000:585D`, writes the tick's last-second variable `DS:1D14` (zero before the loop,
`0000:580F`; the current second on each change, `0000:586E`; the tick compares it at `0000:1205` and writes it at `0000:1219`), and draws `Random(2000)` and two `RandomReal` per pass (and more at about
0.002 probability) until a key is pressed. Passes per second depend on the machine, so the number of draws is not repeatable.
Remake: the decoration uses a presenter-local generator, not `RandomSource`: the intro's own clock-seeded generator (Clock seed), which the composition root hands to the terminal after the intro. The terminal runs 20 of the original's passes per frame of the 20 ms key wait, about 1000 a second (coordinator, KOM-246). «П А У З А» blinks (8Fh). The shade cells keep the original's attributes, exempt from the readable colours (owner, R58, as R50 for the opening picture); the texts follow R33. Kept: the look, the texts, the seconds counter,
that no day passes, the two writes of the last-tick second (so no day fires in the second the pause is left), and that the
counted seconds are added to the play-time origin. Cleanup of what the original did only incidentally, R16.
Why unchanged: no rule, probability or event order changes: with the `DS:1D14` writes kept, the tick fires exactly when it would in the original. In the original the pause shifts the game's random stream by an
amount the player cannot know; removing that gives no knowledge and no advantage. Golden scenarios avoid pauses (AR2).

### Clock seed: F6
Original: `1462:0ED6` (`Randomize`) copies the DOS time into the seed (`DS:1D08`, `DS:1D0A`), called at `0AB6:0861` (start of the intro) and `0AB6:0C42` (its end),
with the intro's transition mode `Random(10) + 1` drawn between (`0AB6:088B`).
Remake: the composition root seeds the original generator (`seed * 08088405h + 1`) from `Clock::now()` packed as `Randomize` packs the DOS time (`DS:1D08 := CX`, hour and minute; `DS:1D0A := DX`, second and hundredths; `re/decomp/rtl.md`, 1462:0ED6-0EE2); tests inject a seed.
Both calls are replaced. The first one's stream feeds only the intro's draws: the transition mode and `PlayMusicStep` (`0DB6:54D3`, called at `0AB6:0B88`). They come before the reseed at `0AB6:0C42` and do not reach gameplay, so the remake takes them from a presenter-local generator: the composition root seeds the intro's own generator from `Clock::now()` at the intro's start, draws the mode `Random(10) + 1` from it and hands it to the terminal, which paces the transition's 50 ms steps itself, since the use case does not know the mode (KOM-232). `PlayMusicStep` also draws during play (`05D0:0417`, `05D0:04D9`, `05D0:0813`, `05D0:09B1`); those draws **stay on `RandomSource`**. Their count is not fixed: a note draws 4 times per pass (`Random(8)`, `Random(DS:3CDB)`, `Random(4)`, `Random(DS:3CDA)`, `0DB6:571B`, `0DB6:5727`, `0DB6:5735`, `0DB6:5741`) and makes `DS:3CDD div 8` passes, 4 to 408 draws for the shipped COMCASE.CMR, from the record of COMCASE.CMR at the file's current position, and only when `DS:469C` (restaurant_active) is not 0; with `DS:46A1 = 0` (file not opened) the restaurant plays `PlayJingle` and draws nothing (restaurant.md R4). So seeded replay stays in step only if the remake keeps the music file's record and read position as game state on `RandomSource`'s side (`OpenMusicFile`, `0DB6:5488`, called at `0AB6:0D5B`, resets it; `comcase-cmr.md` rule 2), or the golden scenarios avoid restaurant visits (R22.4). The second is the one that matters: the composition root seeds the generator once, at the point where `0AB6:0C42` ran, so a seeded replay starts at the same state as gameplay. The generator itself stays (standards S2). Draws whose count is fixed (casino `SpinAnimation`, `0DB6:2B53`) stay on the stream.
Why unchanged: the seed is the time of day at the end of an interactive intro, and the player cannot predict it either way.
Distribution and draw order are the same.

### Unicode
Original: CP866 text, frame characters from `DS:0178`, shade characters from `DS:00E4`, the sun and heart glyphs.
Remake: Unicode UI in Ukrainian; the original's glyphs map to their Unicode equivalents.
Why unchanged: text and glyphs are not inputs to a rule.

### Translated banner (KOM-232)
Original: the banner «    КОММЕРСАНТЪ» is 15 characters. The slide-in writes `Copy(banner, 16 − i, 15)` in colour `i` for
`i = 1..15`, with `Delay(100)` each (`spec/intro-credits.md` rule 4, `0AB6:09E9`..`0AB6:0A37`). The letter loop lights letters
4 to 15 in turn, 80 ms each (rule 5, `0AB6:0A51`..`0AB6:0BC4`).
Remake: the uk banner «    КОМЕРСАНТ» is 13 characters, and the uk row is not padded. The slide-in runs only the steps that
write a letter, `i = 3..15`, with the same text, colour and `Delay(100)` for each. The letter loop runs over letters 4 to 13,
with the tones of letters 4 to 7 and 13 and the delays unchanged. Taken literally, the original's loops would give 200 ms of
blank before the slide-in and three dark frames (240 ms) in each turn of the letter loop. The remake shows no empty step, and
a turn of the loop is two frames (160 ms) shorter.
Why unchanged: the intro decorates and decides nothing but `sound_on`, which still comes from the key that ends it (rule 6).
The text is the translation's, kept as the catalogue holds it.

### Terminal or window
Original: full-screen DOS text mode, written by direct video-memory moves (for example `0000:57D1`).
Remake: a terminal on crossterm 0.29 (`docs/architecture.md` section 6). The remake does not read the terminal's screen, so the opening picture's transition starts from a blank screen, where the original's starts from the DOS screen MAIN saved (`spec/intro-credits.md` rules 1 and 2; KOM-232).
Why unchanged: an adapter choice behind `Presenter` and `PlayerInput`; the domain and use cases do not change.

### High-score files (R15)
Original: `COMERSnn.REC`, 15 records of 44 bytes, CP866 name in a 10-byte field (`spec/formats.md`). Year end writes the table at
`0000:09CE`..`0000:0A59` (`Assign`, `Rewrite`, 15 record writes, `Close`); `0DB6:1783` loads it.
Remake: reads the original files so old scores show, and writes its own UTF-8 format with names of 10 characters.
Why unchanged: CP866 cannot hold І, і or Ґ and the field truncates, a 1991 limit. The ranking, the score and the 15-row table
are unchanged. Ruled by R15. The remake's own file and its name rule: [Remake score file (R29)](#remake-score-file-r29).

### Remake score file (R29)
Original: names are CP866 bytes. The name editor drops only codes below 20h (`1400:03D4`), and the table is written in CP866
(`0000:09CE`..`0000:0A59`).
Remake: the original's CP866 `COMERSnn.REC` files are still read (`high-scores.md` rule 16.1). The remake writes its own score
file in UTF-8, `COMERSnn.TXT` beside the `.REC` (`spec/formats.md` § .TXT; KOM-175), and reads it first, falling back to the
`.REC` only when there is no `.TXT`; the shipped `.REC` files are never written (`high-scores.md` rules 16.1, 16.2). One rule of name
characters, `domain::high_scores::is_name_char`, serves the name editor, the reader and the writer: a space, ASCII letters,
digits, punctuation and symbols, the one-column Latin, Greek and Cyrillic letters (all of І і Ї ї Є є Ґ ґ) and the apostrophes
U+2019 and U+02BC. The editor drops every other character as it is typed (control, bidi, invisible and wide characters;
`intro-credits.md` rule 11), so a name it stores is never refused when the table is read back.
Why unchanged: CP866 has no І, і, Ґ or ґ, a 1991 limit. The name is still 1 to 10 characters, and the score, the ranking and the
15-row table are unchanged. Ruled by R29.

### Score table without placeholder rows (R40 item 2)
Original: ShowHighScores prints all 15 rows of the table in memory (`0DB6:418B`..`0DB6:4325`). Two kinds of row hold no
result. (1) The empty entry: the table LoadScoreTable builds when there is no file fills every row with name `'**********'`
(`0DB6:176F`), zeros and date `'DD-MM-YY'` (`0DB6:177A`) (`0DB6:1860`..`0DB6:190E`); the year end writes all 15 rows
(`0000:0A25`..`0000:0A49`), so the shipped `COMERSnn.REC` files hold such rows too. (2) The blank row: before any load the
table is zero bytes (rule 11), so F8 before the first tick (fault 2) shows 15 rows of an empty name, `0` in each amount,
`00:00:00`, an empty date and score `0`.
Remake: the score view shows only the rows that hold an entry (`domain::high_scores::ScoreRow::is_entry`): a row equal to the
empty entry in every field, or to the blank row in every field, is not shown. The others keep their table order. An empty or
zero-bytes table shows its frame, title and header with no rows; fault 2's title 2255 is unchanged. The highlight (rule 18) is
on the lit row's place among the rows shown, and on none when the lit row is not shown. This supersedes KOM-165's catalogue
date for placeholder rows, which no longer appear.
Why unchanged: only the screen changes. The table in memory, the insert, the ranking and the file keep every row (owner, R40
item 2; coordinator, R31, on KOM-208 review round 1).

### Failed score write (KOM-175)
Original: the year end writes the table with `Assign`, `Rewrite`, 15 writes and `Close`, each followed by `IOCheck`
(`0000:09D9`..`0000:0A54`), so a disk that cannot be written stops the game with a run-time error.
Remake: the write goes to a temp file renamed over `COMERSnn.TXT` (`high-scores.md` rule 16.2). When it fails, the file that
was there is unchanged, the port returns `SaveProblem::Unwritable`, the year end drops it, and play goes on. A refused `.TXT`
at the name is renamed to the first free `COMERSnn.TXT.bad` (`.bad.1` …) before the write. Coordinator answers Q3 and Q6 on
KOM-175.
Why unchanged: only a disk that refuses the write behaves differently; the table in memory, the score and the ranking are the
same, and the year's rows stay on screen until the next load. Security hardening, R16.

### Screen wipe (KOM-175)
Original: `ScreenWipeOut` (`0DB6:4454`) redraws the DOS screen saved at start in a closing rectangle, with `Delay(35)` per pass,
then sounds `Sound(2000)`, `Delay(3)`, `NoSound` whatever `sound_on` is (`0DB6:4540`..`0DB6:4552`). It runs after the one-player
bankruptcy's table (`0DB6:5430`), after the all-out box (`0DB6:14FA`), and twice at the quit's end (`0000:5CD4`, `0000:5CDE`,
around the advert).
Remake: only the tone, at the one-player bankruptcy, the all-out end and twice at the quit's end, around the advert (KOM-248),
whatever `sound_on` is, as the original (`spec/intro-credits.md` fault 3); the terminal's own screen is put back when the
program leaves it.
Why unchanged: the wipe only restores the screen the game started on, which the terminal restores itself; the tone is kept.

### Damaged high-score files (KOM-90 F4)
Original: LoadScoreTable (`0DB6:1783`) reads rows 1..15 as 44-byte blocks (`0DB6:1818`..`0DB6:184C`, read at `0DB6:183A`) with
`IOCheck` after each read (`0DB6:1842`). A shorter file stops the game with a run-time error at that check (which error is
`high-scores.md` Open question 1). In a longer file, the bytes after the 15th record are not read. Length bytes are not checked
when the file is read.
Remake: refuses a file that is not 660 bytes (it reads at most 661), a name or date length byte over its field's maximum (10,
8), and anything that is not a regular file. A refused table is shown as the empty table of rule 11, and the problem goes to
the caller (`high-scores.md` rule 16.1).
Why unchanged: the game writes only 660-byte files whose length bytes fit (`0000:0A25`..`0000:0A49`; StrStore max 10 at
`0DB6:1FE5` and max 8 at `0DB6:20A5`), and so do the ten shipped files. Only a file damaged outside the game behaves
differently, and the original stops or shows bytes from outside the record there. Security hardening, R16.

### Sound, blink and monochrome (found in the decompile, beyond DR-1 section 7)
Original: PC-speaker `Sound` and `NoSound` (about 34 sites) and the music file `COMCASE.CMR`; the blink attribute (`0x8F` at `0000:595B`; also `0DB6:383D` and the wrong-number window); a monochrome path (`0DB6:03A1`, video segment `B000`).
Remake: the sound adapter plays the tones through the Mac's audio as square waves at the PC timer's pitch (R34, KOM-143); `Beep` (`Write(#7)`, `0DB6:01BC`) stays the terminal's bell. With no audio device the terminal rings its bell once each time a tone starts from silence. Blink is shown, as the terminal's slow blink (SGR 5), at all three sites: the pause's «П А У З А», the phone's «Ви неправильно» and the slot machine's «ВИ ПРОГРАЛИ!» (KOM-246, G19).
A sweep with no delay between its `Sound` calls, the slot machine's loss siren (`0DB6:385D-386F`), lasts as long as the CPU takes for the calls: on a fast machine, and at the stand's speed, it is over in about 2 ms and mostly its last pitch is heard, while on an XT or a 286 it was an audible sweep of 20 to 180 ms (KOM-228 review round 1, SPEC 4). The remake plays it at the fast machine's speed: `Sound(2500)` for the 20 ms before `NoSound`.
No monochrome path (its 6-line loop reads beyond a 4-line table, DC12 note 5).
Why unchanged: none of them carries a rule. The sound flag only decides whether tones play. Incidental, R16.

### Music file (KOM-143)
Original: `OpenMusicFile` (`0DB6:5488`) opens `COMCASE.CMR` of any size. PlayMusicStep indexes the note tables with the
record's octave and semitone (`0DB6:55FE`..`0DB6:564C`), so octave 0, semitone 0 and semitone 14 or more read bytes outside
`note_freq` and `semitone_ratio` (`DS:1C4E`, `DS:1C84`, from `DS:1CD8` on) and sound whatever they hold. A read that
finds less than a whole record is short: `FileRead` (`1462:1ADF`) sets error 100 and `IOCheck` halts the game with run-time
error 100. `Eof` (`1462:1BDF`) is true only at or past the file's size, so a file with an odd last byte plays every whole
record and halts at the note whose read reaches the odd byte (`0DB6:5507`): a 3-byte file at note 2, a 1,581-byte file at
note 791, a 1-byte file at the first note. An empty file is at its end at once, so the first note reopens it and halts at
the read after the reopen (`0DB6:5533`) (KOM-159 r2 SPEC 27, KOM-163 review SPEC 1).
Remake: a file over 1 MiB, an empty file and a file with an odd byte at the end are no music, as if the file were missing.
A record outside the tables is silent for its length (its delays are kept). Every other record plays as the original
plays it, the byte-wrapped `DS:3CDC` and the negative `DS:3CDD` length of nibble 15 included.
Why unchanged: the game ships one music file, 1,580 bytes with octaves 2 to 5 and semitones 1 to 13, and never writes it;
with that file every note, every delay and every draw is the original's. Only a file made outside the game behaves
differently. The music is not free of rules: in the restaurant each note makes `4 * (DS:3CDD div 8)` `Random` draws and the
jingle makes none (`spec/comcase-cmr.md` rule 2, `spec/restaurant.md` R4). So such a file changes the random stream from
the first restaurant visit (one over 1 MiB, which the original plays and the remake refuses), or the remake goes on where the
original halts (an empty or odd file).

### Ukrainian money word, R27
Original: `FormatMoney` (`0DB6:0B1E`) picks the unit word by the last digit only, so 11 gives «Гробль» and 12 gives «Гробля» (`spec/bank.md` rule 24, F-5, fault of the original, R18).
Remake: the Ukrainian word follows number agreement by the last two digits: 1, 21, 101 «Гробль»; 2-4, 22-24 «Гроблі»; 0, 5-20 and the rest «Гроблів» (11-14 «Гроблів»). `adapter-messages` chooses the ending from the number the domain passes; `FormatMoney`'s digits stay in the domain. The spec keeps F-5 as the original's behaviour. The same ruling sets «З Новим роком!» (`ds_0002`).
Why unchanged: text only, no rule reads it; the amounts, signs and layout of `FormatMoney` do not change (owner, R27).

### Readable colours, R33
Original: text is drawn in the attribute that `TextColor` and `TextBackground` set (`TextBackground` keeps bits 0 to 2, `1400:0273`), whatever the contrast. For example, the year-end price chart's box is drawn by `DrawWindowBox(6, 3, 75, 21)` (`0AB6:136E`) in the main loop's frame background 1, blue (`DS:48E6 := 1`, `0000:5B36-5B3B`), and its line «Изменение цен на … году.» (`0AB6:135D-0AB6:13DE`, `spec/exchange.md` rule 27) is black on blue, attribute 10h.
Remake: `adapter-terminal` keeps every cell's original attribute in its screen. When it draws a cell (`render`), a foreground below the minimum WCAG contrast against the cell's background is replaced. The minimum is 4.5:1 for text (WCAG 1.4.3) and 3:1 for box-drawing and block characters, U+2500 to U+259F (frames, `▒`, chart bars; WCAG 1.4.11, non-text graphics). Light grey (7) is used if it reaches the minimum. Otherwise the palette colour nearest in RGB to the original foreground that reaches it is used. Contrast is measured in the standard VGA text palette, the one the original's colour numbers mean. The adapter still sends the 16 ANSI colour indices, not RGB, so the player's terminal theme decides the exact shades. So the chart line and the bankruptcy-sale lines, black on blue (10h, 1.58:1), become light grey on blue. The main screen's green-on-blue frames (12h, 4.27:1) stay green, its `▒` fill (1Fh, white on blue) is unchanged, and green-on-blue text such as the chart's month names turns light grey. The key bar's red names (74h) become black, and the panel's weekday name, red or magenta on cyan (34h, 35h), becomes black or blue. The full list of changes is in `tracker/prs/PR-142.md`. Positions, text, backgrounds and blink are unchanged. A «classic colours» setting may restore the exact colours later (R33). The author box on `A` and Enter (`spec/intro-credits.md` rule 15) is drawn this way too (owner, R49 item 5): every character in it but a digit, green on blue (12h, 4.27:1), the blanks, «.» and «-» included, becomes light grey on blue; its digits (1Fh) and its shadow (07h) are unchanged. The remaster credit's rows in it (R59) take the same colours. Both screens of the quit advert (`spec/intro-credits.md` rule 18) are drawn this way too (owner, R49 item 5). Screen 1 keeps two text colours: inside its blue window the green Latin letters and `!` (4.27:1), the black digits and the black contact line become light grey, and everything else stays yellow; its frame stays green and its title white. Its `▓` fill, brown on green, draws black. Screen 2 draws all black on cyan: its brown letters (1.83:1), its green frame (1.09:1) and its red title (2.71:1) become black, and its black text stays. The intro's banner and letter animation ([Intro colour animation](#intro-colour-animation-r47)) and the opening picture ([Opening picture colours](#opening-picture-colours-r50)) are exempt.
Why unchanged: colour is not an input to any rule. Only the terminal output changes; the screen model, and every test that compares it with a recording, keep the original's attributes (owner, R33).

### Digit keys, R36

Original: commands are read as F-keys and as Home and Del. The main loop's table is at `0000:5B77`-`0000:5BEF` (F1 to F4, F8, F9, F10, Del at `0000:5BBA`, Home at `0000:5BD0`). The casino menu tests F1 and F2 (`0DB6:3538`, `0DB6:3A06`), and the roulette tests F1 to F3 (`0DB6:3B42`, `0DB6:3BED`, `0DB6:3C87`). Del sets the sound at the intro end (`0AB6:0BD4`) and at the welcome box (`0AB6:1E0B`). The labels read « F1» … « F9» on the key bar (`DS:011E`), and «F1» to «F3» in the casino.

Remake: wherever a read tests F-keys or Del as commands, digit N also works as FN, 0 works as F10, and ⌫ (7Fh, or Ctrl+H 08h) works as Del (`app::ports::command_key`). Tab works as Home in every read (`adapter-terminal` `keys`). The original drops 09h in the line editors as it drops Home, and neither 09h nor Home means anything in the other reads, so only the speed toggle sees a difference. F1 to F10, Home and Del still work. In the Ukrainian text the labels show the digit, with the «F» replaced by a space, so each digit stays in the column where the original printed it («  1-Банк», « 1 - Однорукий Джо»). Reads that take digits as answers test no F-key, so they keep their digits: the player count, the phone dial, the roulette's colour, parity and number, and the line editors. Inside the line editors, ⌫ is still Backspace.

The roulette screen uses one digit in two steps. The bet-kind read (`0DB6:3B28`) takes 1, 2 or 3 as F1 to F3. After F1 or F2, the next read on the same screen loops on {Esc, '0', '1'} (`set_341d`) and takes 1 or 0 as the answer. The owner kept digits for both steps (R36 addendum). So the Ukrainian help lines name the two steps («1 - Колір, далі 1 Чорний/0 Червоний > 1:2»), and the echo after the bet kind names the parity bet (« парність - ») instead of the key, as « колір - » already does for colour. The slot result (`0DB6:397C`, tested for F2 at `0DB6:3A06`) is not such a case: that read takes no digit as an answer, and any key closes the result. With R36, 2 there means F2, so it goes to the roulette as F2 does (coordinator, R31).

Why unchanged: these keys only add another way to give the same commands. No single read takes a digit both as an answer and as a command, so every key sequence of the original has the same effect in the remake, with one exception: a digit, Tab or ⌫ typed at one of the command reads above. At the main loop, the casino menu and the roulette's bet kind, the original ignored those keys. At the intro end, the welcome box and the slot result, any key ends the intro or closes the box there too, but ⌫ now also turns the sound off, and 2 after a slot result now opens the roulette (owner, R36).

### Detective name field
The remake's detective-name field holds more than the original's string[16] (`05D0:1D46`, `05D0:1D65`), so the Ukrainian title «Приватний детектив» (18 characters, catalogue `ds_05dc`) fits; the gameplay is unchanged (R7, owner's choice).

### Name echo after a Backspace past the wrap (KOM-148)
Original: the name entry's echo goes through Crt's line editor (`1400:0391`). A name longer than the 33 columns left on its row wraps to the next row (`1400:04A4-04B0`). Backspace erases by writing BS, a space and BS (`1400:03EB-03FB`), and Crt's BS never moves up a row (`1400:04B9-04BD`). So once the cursor is at the window's left edge, the erased characters on the row above stay on screen.
Remake: the name row is redrawn from the edited name after every key (`adapter-terminal` `draw.rs`, `str_0ab6_1bf5`), and only row 2 is cleared. After a Backspace past the wrap, the row above shows the name as it now is, and the stale cells are on the rows below instead. This differs only for names over 33 characters; the stored name is the same (coordinator, R31, on KOM-148).
Why unchanged: what stays on screen during entry is not an input to any rule.

### A character outside the line rule on the bank's line (KOM-148)
Original: the bank's amount and term entry reads the line through Crt's editor, which stores every code from 20h up (`1400:03D4`-`1400:03DC`), then `Val` (`ReadReal` `0DB6:0234`, `ReadInt` `0DB6:0061`). A character `Val` cannot read, such as «№», makes it refuse the whole line, and the entry beeps and asks again.
Remake: the editor drops every character outside the one line rule as it is typed (`app::ports::is_line_char`, R29), so «№» never reaches `Val`: «5№» reads as 5. Every character `Val` reads (digits, `.`, `e`, `E`, `+`, `-`, `$` and the space) is kept, so a line the original accepts is read the same way (coordinator, R31, on KOM-148).
Why unchanged: the bank's rules on an amount and a term are the same. Only a line that holds a character outside the rule reads differently: the original refused it and asked again, and the remake reads it without that character.

### Rate panel alignment (KOM-156)
Original: the left box of the main-screen panel writes each label at column 4 and its value straight after it, each with its own `Write` width (`spec/bank.md` rule 21): «Процент под кредит:» then `credit_rate_percent` (`DS:4688`) at `:4` (`0000:188E`-`0000:18AE`), «Процент под долг  :» then `lent_rate_percent` (`DS:468A`) at `:4` (`0000:18BD`-`0000:18DD`), «Подоходный налог:» then `income_tax_rate` (`DS:449E`) at `:2:0` (`0000:18EC`-`0000:1914`), «BC:» then `oil_price_bc[p]` (`DS:44D4`) at `:5:0` (`0000:1923`-`0000:195A`). The labels are 19, 19, 17 and 3 characters, so neither the colons nor the values line up.
Remake: the owner asked for an aligned panel. The four Ukrainian labels are 19 columns with the colon last («Внутрішній індекс :», `str_0000_11c5`), and `adapter-terminal` right-aligns the four values in one field of 6 columns: one blank after the colon, then the widest the original prints there, 5 (the credit rate is a Word with no cap, up to 65535, which `:4` prints in 5; BC is below 862 (`Sqr(Ln(S) / 3.0)` with S below 2^127), which `:5:0` prints in 5; the tax rate is at most 145 and the lent rate at most 40). Each line is 25 of the box's 25 columns, so nothing is cut, and every value, 65535 included, has a blank after its colon. The values and their `Write` widths in the view model are unchanged; only where the presenter puts them moves. The Russian rows get the same field, so their values line up too, while their colons stay where the Russian labels put them (coordinator, R31, on KOM-156).
Why unchanged: layout is not an input to any rule; the numbers shown are the same.

### Numbers in message boxes without padding (KOM-207)
Original: a message box (`MessageBox` 0DB6:0909) prints its sentence with the number at the original's width. Amounts go through `FormatMoney` (0DB6:0B1E, `spec/bank.md` rule 24), whose `Str(|x|:6:0)` (0DB6:0B7A) pads a short amount to 6 columns, with the sign written before the padding (0DB6:0C91-0CA9); other numbers have their own `Write` width, for example the jubilee's years `:3` (05D0:1A3A-1A50), the mafia's share `:2` (05D0:1BD0-1BEE), the new tax rate `:2:0` (05D0:2604-2620) and the next year `:4` (0AB6:1965-197A). So «Вы должны » + 4160 reads «Вы должны   4160» (`str_0000_01e9`).
Remake: the owner asked for the blanks to go (R40 item 1). In a `View::MessageBox` text each number is printed without its leading blanks, and a negative amount without the blanks after its «-» (`Line::box_text`, used by `adapter-terminal` `draw.rs`). Exactly one blank stands before the number, whatever the row ends in: «за доставку -» (`str_05d0_1502`) gains one, and «кредиторам  » (`str_05d0_0eb1`, two blanks in the Russian row too) keeps one; a number that starts the text has none. The box's width follows the shorter text. Panels, the bank table, the chart labels, the score table, the racetrack field and the bankruptcy act keep their widths, because they align columns. Where two catalogue rows join in a box text, the join has exactly one blank when either row has one there (KOM-212): the detective's offer reads «… -1 Гробль [1 - Так]», where the money ending «ь » (`str_0db6_0ad2`, «ь »/«я » in the Russian rows too) and « [1 - Так]» (`str_05d0_0ced`) gave two. A doubled blank inside one uk row of a box text is one blank in the catalogue cell (KOM-218): «Можеш негайно вилетіти? [1 - Так]» (`str_05d0_16f0`) and «Будете продавати? [1 - так]» (`str_0000_431c`), where the Russian rows have two; rows that align columns (tables, panels, menus, the key bar) and verbatim credit text keep theirs.
Why unchanged: layout is not an input to any rule; the numbers, their decimals and their money words are the same.

### Notice box on fewer rows (R43 item 2)
Original: the notice box (Window (11, 3, 69, 10), `intro-credits.md` rule 8, `0AB6:1CDB`-`0AB6:1D86`) breaks its first sentence over two rows: «КОММЕРСАНТЪ -» and « является не коммерческой программой,» on row 2 from column 6, then «свободной для тиражирования.» on row 3 from column 20; «Будем благодарны…» is on row 4, «<<  Телефон для связи  >>» on row 6 and the telephone number with «Rada Ltd.  КИЕВ» on row 7.
Remake: the sentence is on one row, reworded to fit the box's 59 columns: «КОМЕРСАНТ - некомерційна програма, вільна для поширення.» (uk rows `str_0ab6_1a7a` and `str_0ab6_1aa0`; the ru rows are unchanged). It is centred on row 2, «КОМЕРСАНТ -» in red and the rest in cyan as before. The rows below move up by one (rows 3, 5 and 6), keeping the original's one empty row before «<< Телефон…». The box's size, frame, corners, fill and siren are unchanged (owner, R43 item 2; KOM-212).
Why unchanged: the box is text only; no rule reads it.

### Phone window fill (R41 item 1)
Original: E32's «Телефон» window, `DrawWindow(25, 13, len + 27, 21)`, is filled with F0h, «Ё» in CP866 (`FillWindow`, characters only, `05D0:4237`), before the caller's line and the keypad are drawn.
Remake: the window is filled with «░» (light shade). Everything else in the window, its frame, line, keypad and colours, is drawn as before (owner, R41 item 1; KOM-209).
Why unchanged: the fill is decoration; no rule reads it.

### Typed digits in the phone's display row (R41 item 2, R66)
Original: during the dial (`05D0:432C`-`05D0:44FB`) a digit key only lights its keypad key and beeps (`05D0:4352`-`05D0:443D`); a key outside '0'..'9' draws nothing and counts as the right digit (fault F2, `spec/events.md` E32). Nothing shows which keys were typed. The window is `DrawWindow(25, 13, len + 27, 21)` and the keypad `DrawWindow(len div 2 + 22, 15, len div 2 + 30, 20)` (`05D0:421B`-`05D0:4232`, `05D0:426E`-`05D0:4297`), `len` the length of the line `surname.........ddd-dd-dd`; the keypad's inside is its four key rows.
Remake: the window is `DrawWindow(25, 12, len + 27, 22)`, two rows taller (owner, R66 addendum) and one row higher, so the caller's line is on screen row 14, the frame on rows 13 to 23 inside the main frame, its shadow on row 24 and the key bar untouched (owner, R66 addendum 3). The keypad box is `DrawWindow(x, 14, x + 10, 21)`, 11 columns where the original's is 9, centred in the window's inside (columns 26 to `len + 26`), the odd spare column on the right: `x = 26 + (len - 10) div 2` (owner, R66 addendum 2); its key digits stay in the original's columns. Inside it, from the top: a display row on black, an empty row, and the four key rows as before. The display row holds the nine cells of `ddd-dd-dd`: «···-··-··» in dark grey (8) when the window opens, drawn dim although 8 on 0 is below R33's contrast (exempt like R58's cells); each key read for the number is shown in its cell in yellow (14), before its flash and beep, the dash before places 4 and 6 with it (`View::PhoneTyped`) (owner, R66; coordinator, R31, on KOM-331's design note). A digit or another printable key shows as itself (printable is the line editors' character rule, `app::ports::is_line_char`, R29); a key that types no character (Enter, Esc, an F-key, ⌫, Home, Del) or a character outside that rule (a control, format or wide character, and also one-column symbols such as «№», «€» or «°») shows as a yellow «·» (coordinator, R31, on KOM-209 review round 2). The keypad's shadow crosses the window's bottom frame, as in the original (`events-phone-7f563412` screens/56). «Вы неправильно набрали номер» keeps `Window(32, 18, 47, 20)`, over the first three key rows.
Why unchanged: only the screen changes. The keys read, the comparison, fault F2, the beeps, «Вы неправильно набрали номер» and every draw outside the window are the same.

### The exchange's oil line without the comma (R66 item 2)
Original: the exchange's price lines are «Z. Земля   -  » with the land price and « за акр», and «N. Нефть   -  » with the oil price and «,  за баррель» (`str_0000_323E`, `MAIN.proc_33a2`), so the oil line reads «N. Нефть   -     25,  за баррель».
Remake: the uk row `str_0000_323e` is « за барель», with no comma and one blank, so the oil line reads «N. Нафта   -     25 за барель», as the land line does (owner, R66 item 2; KOM-331). The ru row is unchanged.
Why unchanged: the text is not an input to any rule.

### A note when speed or sound is toggled (R67)
Original: Home toggles `game_speed_divisor` between 2 and 1 and Del toggles `sound_on` (`0000:5BBA`-`0000:5BE3`, `turn-calendar.md` rule 12); nothing on screen shows the new state.
Remake: after the main loop's speed key (Home, or Tab, R35) or sound key (Del, or ⌫), a one-line note shows the new state: «Швидкість: звичайна» (divisor 2), «Швидкість: висока» (divisor 1), «Звук увімкнено» or «Звук вимкнено» (`rmk_speed_normal`, `rmk_speed_high`, `rmk_sound_on`, `rmk_sound_off` in `spec/catalogue/remake.tsv`). It is on screen row 22, the main screen's background under the panel, centred with a blank each side, in yellow (14) on black. It ends at the main loop's first clock reading 2 s or more after it was shown, at the next key, or when the tick ends, and the cells under it are put back; any view but the panel puts them back before it draws, so no saved screen holds the note, and a screen restore draws it again while it is live, so it lasts its 2 s through the days' save and restore; a second press replaces it. Nothing waits for it: the days go on passing by the clock while it shows (owner, R67; place, text and timing decided by the coordinator on KOM-331, R31).
Why unchanged: the toggles' state and timing are the original's; the note reads no key, sleeps for nothing and changes no state.

### Hint line, R42 and R44
Original: no screen names the speed toggle (Home), the sound toggle (Del) or the high-score key (F8). The executable has no text for any of them. The main loop reads them in its key table (`0000:5B77`-`0000:5C18`, `turn-calendar.md` rule 12). The key bar on screen row 25 names only F1, F2, F3, F4, F9 and Esc (`DS:011E`..`DS:0132`, `0AB6:0C5C`). Screen row 1 holds the credit line: «Rada Ltd.» at columns 2 to 10 (`str_0ab6_0c4b`) and «1991» at columns 75 to 78 (`str_0ab6_0c55`). No window drawn with `DrawWindowBox` reaches row 1, because it draws one row down (`0DB6:0662`). Only screens that replace the whole main screen write row 1: the end-of-game screen wipe and the pause screen (`turn-calendar.md` rule 24.3).
Remake: the main screen shows one hint line naming the main-loop keys that work and that the bar does not show: «Tab-Швидкість Del-Звук 8-Рекорди 0-Пауза», each key joined to its word by a dash as on the key bar, the sound key named «Del» (the original's key on a PC, "delete" on a Mac keyboard) (catalogue `rmk_hint_line`, in the remake-only part `spec/catalogue/remake.tsv`). The items are one space apart: with two spaces the line is 43 characters, over its 41 columns (R49 Q6). It is on screen row 1, in the credit line's colours (7 on 0), centred in columns 20 to 60. It covers neither credit text. `adapter-terminal` draws it as part of the main screen (`View::MainScreen`), so every copy of the screen taken after that brings it back when a window closes. The pause's key («0-Пауза») joined it with the pause (KOM-246) (owner, R42, R44, R49 Q6, R52, R54).
Why unchanged: the line is text only. No key, rule or number changes.

### Racetrack field: name, dot leader, odds (R43 item 1)
Original: RC1 writes each lane as `lane.`, the horse's name right-aligned in 14 columns (`Write(name:14)`) and « ставка  1:» with the odds straight after it (`spec/races.md` RC1, `0DB6:2394`-`0DB6:2409`), so «Пегги ставка  1:1.7» reads as one phrase.
Remake: each lane is `lane. `, the name left-aligned and followed by dots up to one column past the longest horse name of the catalogue's language (11 columns in Ukrainian, 12 in Russian), then the label and the odds as before, for example «1. Пеггі...... ставка 1:1.7». « ставка» starts in one column on all four lanes, with at least one dot before it; a lane is at most 29 of the window's 73 columns (owner, R43 item 1; KOM-211). The uk label `str_0db6_20d7` is « ставка 1:», with one blank before «1:», not two (R40's spare blanks; coordinator, R31, on PR-211); the Russian row keeps the original's two.
Why unchanged: layout is not an input to any rule; the horses, the odds and the keys are the same.

### Racetrack bet: no blanks after «У Вас нет столько денег!» (KOM-177)
Original: after the «Секретарь» box of a bet above the cash, RC3 writes 12 blanks at window (40, 6) (`str_0db6_21a3`, `0DB6:2577`-`0DB6:2583`) before the prompt «  Сколько:» at (45, 6) again. On that row the choice line «Вы ставите на : лошадь по кличке » + name reaches column 40 or beyond with a long name, so its last letters are erased («Перестройка» loses five).
Remake: the blanks are not written; the prompt is written again at (45, 6) and the line read's `ClrEol` clears the row from its entry point, as it does on the first pass (coordinator, R31, KOM-177 Q2; the owner asked for clean screens, R40 to R43).
Why unchanged: nothing is read or decided by the blanks; the bet, the box, the prompt and the keys are the same.

### Ctrl-C during a race (KOM-230)
Original: Crt tests Ctrl-Break (1400:0145) only from `ReadKey` (1400:032A) and from its output driver (1400:0467); `Delay`, `Sound` and `NoSound` do not test it (Hunt 29, `tracker/hunts.md`). The race reads no key (`spec/races.md` RC5), so in a race that never ends (F1) Ctrl-Break ends the game at the next `Write` while a horse still runs past its fourth lap, and when all four horses are out nothing is written and the game cannot be left at all.
Remake: Ctrl-C is a key (`adapter-terminal` `keys`). After each sweep that does not end the race, in every race and so in both F1 cases, the race flushes the keys typed (`PlayerInput::flush`). That flush drains every typed event and, on a Ctrl-C among them, restores the terminal and ends the game with 130, as it does before a box (KOM-141 B1). Other keys are dropped there. Nothing reads a key between the race's start and the result box, whose flush (0DB6:0940-0950) dropped them before, so no other key ends the race or reaches a read. F1 itself is reproduced.
Why unchanged: the race's draws, views, tones and delays are the same, and the flush waits for nothing; only leaving the program differs, and a never-ending race no longer needs the terminal closed.

### Keys the original reads as any key (KOM-237)
Original: every game read but the line editor goes through `ReadKeyExt` (0DB6:01E4). It returns a plain key's code (Ctrl+letter is 01h to 1Ah) and an extended key's scan code + 80h (0DB6:0219), so arrows, Ins, End, PgUp, PgDn and the Ctrl, Alt and Shift chords of the IBM PC BIOS (INT 16h AH=00h) all reach the read. The only callers of `Crt.ReadKey` are `ReadKeyExt` (0DB6:01F2, 0DB6:0200) and Crt's line editor (1400:03AD), which clears the pending scan code first (1400:03A7), so one press counts once. Apart from the line editor's Ctrl arms (01h, 04h, 06h, 13h, 1Ah; [intro-credits.md](intro-credits.md) rule 11), which the remake reproduces, and the market's arrows below, no read built so far tests these codes: a message box closes, a yes/no answer is no (E3), the intro ends with the sound on, a phone dial key is a non-digit (events.md F2), the wrong-number loop ends, and the command and set reads ignore them; the market's cursor moves on the arrows C8h, D0h, CBh and CDh ([market.md](market.md) rule 4, KOM-243). Shift+F1 to F10 are D4h to DDh, which are not commands. The five chords above 7Fh (Alt+9, Alt+0, Alt+-, Alt+=, Ctrl+PgUp) swallow the next key ([turn-calendar.md](turn-calendar.md) fault 6).

Remake: `adapter-terminal` `keys` gives these keys as `Key::Other` with the same byte. The departures:
- The five chords above 7Fh give no key, so the next key reads as itself (owner, R48: an exception to R18 for this fault only).
- Cmd chords (macOS) give no key, because DOS has no such key.
- Alt with a non-Latin letter gives no key, because the terminal reports the character and not the key's position.
- Ctrl+Alt chords give no key.
- Ctrl+Backspace (7Fh) is a character in the original's line editor (it is not below 20h, 1400:03D4); the remake's editors drop it, as they drop every control character ([Remake score file](#remake-score-file-r29)). Elsewhere it is any key, as in the original.
- 00h gives no key. A terminal sends 00h both for Ctrl+2, which the BIOS gives as 0300h (83h from `ReadKeyExt`, an any key), and for Ctrl+Space, which it gives as 3920h (a space), and crossterm reports both as Ctrl+Space. A space would type a blank in an editor or open the scoring-rules box at the year-end table, so neither is guessed (coordinator, R31, KOM-237; the five swallowing chords are R48's, above). Ctrl+2 reported as itself gives 83h.

Why unchanged: the swallow only turns a key into a different code, for example a printable key into an F-key command. No rule depends on it, and a player who presses one of these chords sees nothing happen in both games. Of the other dropped chords, Cmd does not exist in the original, and Ctrl+Alt chords and the chords INT 16h AH=00h discards give no code there. Alt with a non-Latin letter is an any key in the original (its key's scan code + 80h) and nothing in the remake: a gap (G17, backlog), not a rule, since every other key still closes the box or answers no. With 00h, the player who pressed Ctrl+2 or Ctrl+Space at an any-key read presses a key once more; neither chord is a command anywhere.

### Intro colour animation (R47)
Original: the banner's slide-in writes step `i` in colour `i` (1 to 15) and the letter loop lights letter `i` in colour `(i − 4) mod 6 + 1`, then draws it in colour 0, all on box 7's grey (`spec/intro-credits.md` rules 4 and 5, `0AB6:09E9`..`0AB6:0BC4`).
Remake: these cells keep the original's colours; `render` does not apply R33's readable colours to them (`Cell::original_colour`, set by `adapter-terminal` `draw.rs` for `View::IntroBanner` and `View::IntroLetter`). Under R33 most lit letters turned black or blue on the grey, so only letters 6, 8, 10 and 12 visibly lit. The opening picture is exempt as well ([Opening picture colours](#opening-picture-colours-r50)); every other cell, the intro's boxes included, keeps R33 (owner, R47; gap G16).
Why unchanged: colour is not an input to any rule.

### Remaster credit (R46, R51)
Original: the start notice box (Window (11, 3, 69, 10), `spec/intro-credits.md` rule 8) carries the original's lines only; after KOM-212 they are on window rows 2, 3, 5 and 6. Rows 1 and 8 hold only the corner marks at columns 2 and 58, and row 7 is empty. The «Бюрократ» window opens at `DrawWindowBox(15, 10, 65, 16)` (rule 11, called at `0AB6:1E72`), its frame on screen rows 11 to 17, directly under the box.
Remake: the box is Window (11, 3, 69, 12), two rows taller, on the same `$` field. The original's lines are unchanged (R32) and keep their rows. Then come a blank row (window row 7), the remaster and translation credit in Ukrainian, centred in the box's cyan (3): «Ремастер і переклад: Михайло Кулаков, 2026» on row 8 and «github.com/mykhailokulakov» on row 9 (`rmk_credit_remaster`, `rmk_credit_github` in `spec/catalogue/remake.tsv`), and a blank row 10 that holds the lower corner marks. So the taller box is not covered, «Бюрократ» opens two rows lower, at `DrawWindowBox(15, 12, 65, 18)` (frame on screen rows 13 to 19); everything inside it is drawn where it was relative to its frame, and no box is drawn over it while names are entered. `README.md` at the repository root gives the same credit beside the original's, «Коммерсантъ», Rada Ltd., Kiev, 1991 (owner, R46, R51; coordinator, R31, KOM-262 Q1; KOM-238, KOM-262).
Why unchanged: the box is text only; no rule reads it.

### Author box with the remaster credit (R59)
Original: `ShowAuthorCredits` (`0DB6:57AE`, `spec/intro-credits.md` rule 15) draws four 19-column rows, `lines[1..4]`, in a box at columns 30 to 49 with its shadow, five rows tall, rising from bottom row 30 to 16.
Remake: four rows follow the original's, laid out as in the start notice ([Remaster credit](#remaster-credit-r46-r51)): a blank row, «Ремастер і переклад: Михайло Кулаков, 2026», «github.com/mykhailokulakov» (`rmk_credit_remaster`, `rmk_credit_github`) and a blank row. The text is 47 columns wide, columns 16 to 62, centred on the original box's column 39: wide enough for the 42-column credit with the 2 blanks a side of the original's narrowest-margined row «  тел.  443-01-54  », and odd so it stays centred. Each row is centred in it as the start notice centres its credit, so the original's rows keep columns 30 to 48. The shadow is row b, columns 17 to 63, and column 63. The colours are the original rows' (1Fh digits, 12h the rest, under R33). The box is nine rows tall; it rises from bottom row 34, so its first step draws nothing as the original's does, one row per `Delay(100)` as before, and stops at bottom row 16, as the original's, with its top on row 8 and the key wait there (owner, R59; coordinator, R31, KOM-247).
Why unchanged: the box is text only; no rule reads it. The rise takes four steps (400 ms) longer.

### Quit advert shows every line (R63)
Original: the advert's second screen opens `DrawWindow(3, 3, 77, 12)` (`0DB6:6344`), whose inside has 8 rows (screen rows 5 to 12), and writes 8 lines with `WriteStyledLine`, each ending in `WriteLn` (`0DB6:6347`..`0DB6:63A4`); the eighth scrolls the window, so its first line «ПРОГРАММЫ:» is never seen (`spec/intro-credits.md` rule 18).
Remake: the window is `(3, 3, 77, 13)`, one row taller: its frame is on screen rows 4 to 14, the eight lines on rows 5 to 12 and the last `WriteLn` leaves the cursor on row 13, so nothing scrolls. Its columns, title, colours and lines are as the original's (owner, R63; coordinator, R31, KOM-248).
Why unchanged: the advert is text only; no rule reads it.

### Opening picture colours (R50)
Original: the opening picture, the 4000-byte text screen at `0AB6:205B` (`spec/intro-credits.md` rule 2), shows each cell in its own attribute, its 62 dark-blue shade cells included.
Remake: the picture's cells keep the original's colours; `render` does not apply R33's readable colours to them (`Cell::original_colour`, set by `adapter-terminal` `transition::picture`). Under R33 the 62 shade cells were drawn in light grey. The intro's banner and letters, drawn after it, are exempt as well ([Intro colour animation](#intro-colour-animation-r47)); every other cell, the intro's boxes included, keeps R33 (owner, R50; gap G18).
Why unchanged: colour is not an input to any rule.

### Pause decoration colours (R58)
Original: the pause screen writes each shade cell straight into video memory with its random attribute `Random(8) shl 4 + Random(16)` (`0000:5818`-`0000:5833`, `0000:589C`-`0000:58B3`, `0000:58E7`-`0000:5940`; `spec/turn-calendar.md` rule 24), whatever the contrast.
Remake: the shade cells keep the original's attributes; `render` does not apply R33's readable colours to them (`Cell::original_colour`, set by `adapter-terminal` `Screen::put_cell`). Under R33, 83 of the 128 attributes were redrawn, for example ▒ in dark blue on dark blue as grey on dark blue. The two texts and the seconds keep R33, and «П А У З А» keeps its own attribute 8Fh, blinking (owner, R58; KOM-246).
Why unchanged: colour is not an input to any rule.

### Ukrainian-layout letters at the exchange and the main screen (R49 item 4)
Original: the exchange's key loop reads Esc, `Z`, `z`, `N` and `n` (`set_32af`, `0000:37C5`-`0000:37DD`) and reads every other key again; on a Ukrainian or Russian layout the keys at Z and N give Я and Т, so a player had to switch the layout. The main screen opens the copyright box only on `A`, 41h (`0000:5BF4`), not on `a`.
Remake: Я, я, Т and т also act as Z, z, N and n there (`app::exchange`). The labels stay the original's («Z. Земля», «N. Нафта», «ESC - вихід без покупки; Z, N - покупка») (owner, R49 item 4). On the main screen `Ф`, Shift with the key at A, also opens the copyright box (`app::main_screen::handle_key`); `ф`, like `a`, does nothing (coordinator, KOM-247 Q2). There the original ignores `Ф`, and the remake opens the box, which changes no game state; the key that closes it is read as the box's own.
Why unchanged: these keys only add another way to give the same orders; no rule or price changes. A key sequence that presses Я, я, Т or т at the exchange's key loop does differ: the original reads the letter again and ignores it, the remake takes it as Z or N. For example Я then Esc: the original leaves the exchange on the Esc, while the remake takes Я as Z and asks «Скільки акрів:», and the Esc then clears that amount's line entry instead of leaving (owner, R49 item 4).

### Ukrainian-layout letters on the property screen (R49 item 4)
Original: the property screen's key loop reads Esc, `A`, `D`, `N` and `Z` in either case (`set_421c`, `0000:460F`-`0000:4625`) and reads every other key again; on a Ukrainian or Russian layout the keys at D, A, Z and N give В, Ф, Я and Т.
Remake: В, в, Ф, ф, Я, я, Т and т also act as D, A, Z and N there (`app::property`). The labels stay the original's («D. Будинок», «A. Автомобіль», «Z. Земля», «N. Нафта», «ESC - вихід без продажу; D, A, Z, N - продаж») (owner, R49 item 4).
Why unchanged: these keys only add another way to give the same orders; no rule or price changes. A key sequence that presses one of these letters at the loop does differ: the original reads it again and ignores it, while the remake takes it as its Latin key, so В sells the house and Ф the car at once (owner, R49 item 4).

### The secretary's report shows every line (R57)
Original: `SecretaryReport` (`0000:5294`) writes 7 to 11 lines, each ended by `WriteLn`, into `DrawWindow(8, 9, 72, 19)` (`U0DB6.DrawWindow`, 0DB6:0662), whose inside has 9 rows (`spec/turn-calendar.md` rule 28.3). With more than 8 lines the last `WriteLn`s scroll the window, so the first `N - 8` lines (with every line present: the heating line, the oil line and the first due date) are gone before the key is read.
Remake: the box is `DrawWindow(8, 9, 72, 22)`, three rows taller at the bottom: its inside has 12 rows, so the 11 lines and the last `WriteLn` fit and nothing scrolls. The position, the frame, the title, the colours and the lines are the original's; the frame's bottom is on screen row 23 and its shadow on row 24, above the key bar on row 25 (owner, R57; layout decided by the coordinator on KOM-245, R31).
Why unchanged: the report reads state and changes none; only how many of its lines are seen changes.

### Amount prompts can be cancelled (R69)
Original: the exchange's and the property screen's amount prompts read with `ReadRealInRange(1.0, …)` (buy land 0000:3827, buy oil 0000:3CB6, sell land 0000:48F1, sell oil 0000:4D05; `spec/exchange.md` rules 6, 10, 17 and 19), which refuses 0 and an empty line with a beep and reads again; Esc only clears the line (Crt, 1400:03C0). Once Z or N is pressed, only a valid amount leaves the prompt.
Remake: at these four prompts, 0, an empty Enter or Esc cancels: the screen's window (and on the exchange its hint) is shown again and its key loop reads on. Nothing is bought, sold or charged, no total or price changes, and nothing is drawn (`app` `line_read::read_amount`, `CrtLine::esc_cancels`). Every other line read keeps Crt's Esc and the range rule (owner, R69; KOM-340).
Why unchanged: a cancel changes no state and draws nothing, so every amount the original accepts gives the same purchase or sale and the same draws.

### Ukrainian names in place of the Russian setting (R68)
Original: the money unit is «Гробль» (`FormatMoney`, 0DB6:0B1E: stem 0DB6:0AFB, endings 0DB6:0AD2-0AD8, short unit 0DB6:0B02; the score table's «ГРОБЛИ», 0DB6:3FCC; «50-ти и 100-Гроблевые купюры», 05D0:0FDE); the phone callers and the helper have Russian, Greek, Georgian and Armenian surnames (DS:10D4-11A0, DS:0642); the lottery box is titled «Банк Petrov & Co.» (05D0:1290); a racehorse is «Штирлиц» (DS:02D2); a greeting is «Здорово» (DS:1060).
Remake: only the uk column changes, the ru rows stay. The money word is «гривня / гривні / гривень»: stem « грив», endings «ня », «ні », «ень» (each 3 columns, so the word stays 8 columns as « Гробл» plus a 2-column ending was; the three endings are in width-exempt.tsv), short unit « гривень», the score column «ГРИВНІ», «50- і 100-гривневі купюри». Surnames: Сидорук, Іваненко, Наливайко, Фесенко, Ковальчук, Сидорчук, Сидоренчук, Савчук, Козак, Тарасюк, Лук'яненко, Сушко, Стародуб, Новодуб, Сковорода, Сухаренко (Сидоренко, Петренко, Іщенко kept); each fits its `string[11]` slot. The detective's greeting `ds_1060` is «Вітаю» (owner, R68 addendum). The lottery box is «Банк Франко і Син», the horse «Бандера» (owner, R68 and its correction; KOM-334). The caller's phone window is `len + 27` wide, so it and its centred keypad follow the new lengths (R41, R66 addendum 2).
Why unchanged: only text changes; every amount, draw and choice is the original's.

### The property screen's rows in one layout (R70)
Original: «Ваша Собственность» (0000:4399, `spec/exchange.md` rule 14) writes the house and car rows as a 26-column lead plus the amount, and the land and oil rows as the 23-column texts «Z. Земли       -       » and «N. Нефть       -       » plus the amount, so only land and oil have a dash and their amounts end three columns left of the house's and car's (visits screens/44, rows 12-15: columns 41 and 38). The heading «Цена» stands over money and quantities alike.
Remake: every row's name is padded to one 26-column field (`draw.rs` `property`), the land and oil texts are «Z. Земля» and «N. Нафта» with no dash, so all four amounts end on screen column 42 with the unit after them; the heading is «Ціна / Кількість» over the amount column and the rule line is as long as the heading (42) (owner, R70; KOM-338).
Why unchanged: only the layout and the heading text change; the rows, the amounts, the keys and the sales are the original's.

## Not departures: faults of the original

Reproduced until the stand confirms each and the owner rules (R7 covers technical limits, not bugs; silent fixes are an
anti-pattern). The list is `tracker/reports/2026-11-22-pause.md` plus later confirmations: insurance question tests both
flags; house id stored before the affordability check; house trouble only with no oil; car accident tests the house flag and
pays on the car flag; old rate charged while the new one is shown; loan and deposit maturity by equality only; bank refusal
test does not match its message; roulette subtracts from the play-time origin (`0DB6:3DD6`); a race can run forever
(`0DB6:287E`); all-in refused at the racetrack but accepted by `AskBet`; a non-digit key counts as a dialled digit; the return
ticket is charged twice; two welcome messages when `RandomReal` < 0.05. Added from the Faults sections of the spec files, one line each: `races.md` F3 and `casino.md` CF3 (the racetrack, the slot machine and the roulette cannot be left with little or negative cash, because `ReadRealInRange` `0DB6:02D8` has no escape; two soft locks); `events.md` F4 (insurance flags shared by all players) and F6 (only the low word of the land bound); `turn-calendar.md` faults 3 to 5 (leap year by `year mod 4` only, a Latin C in the holiday greeting and the hospital bill title, `year_number` stale after a quit or a bankruptcy); `taxes.md` fault 2 (the tax rate is stored in a byte and wraps above 255); `bankruptcy.md` faults 1 to 3 (the label "Долг без N процентов" shows the recovered share and the rest is lost, the car and house ids are kept at value 0, the creditors of the bankrupt player are not paid). Added in KOM-80 (hunt 8 F5): `bank.md` F-1 (interest kept as the low byte of a Word), F-3 (a second loan re-rates the whole slot) and F-5 (the teen endings of `FormatMoney`: 11 gives «Гробль»); `exchange.md` F-1 to F-4 (a refused panic leaves the price changed, a stale `msg_text` on the sell screen, a sell screen with no holiday or closing gate, a chart that divides by `mx - mn`); `market.md` F-3 (price lists and stored values shared by all players); `high-scores.md` faults 1 to 4 (stale highlight after a year change, F8 before the first tick shows 2255, 256 tables at a first-year game end, a bankruptcy view labelled a year ahead). The faults listed above by description have these IDs: `bank.md` F-2 and F-4; `casino.md` CF1 and CF2; `events.md` F1 to F3 and F5; `market.md` F-1 and F-2; `races.md` F1 and F2; `intro-credits.md` fault 1; `taxes.md` fault 1; `turn-calendar.md` faults 1 and 2. Two further faults are not listed because the code they live in is dropped, not reproduced: the 6-iteration loop over a 4-row table in the monochrome path (DC12 note 5) and the string that is never written (DC12 open question 4). Added in KOM-97: `bank.md` F-6 (`Val` reads a lone `.`, `-.` and `.e5` as 0.0; `casino.md` CF3's `ReadRealInRange` takes it as a bet of 0 as well). Added in KOM-248: `intro-credits.md` fault 3 (the wipe's tone sounds whatever `sound_on` is). Added in KOM-243: `market.md` F-4 (the market's lit cell sits one column left on rows 10 and 11, two for the houses, because their number is one digit wider) and F-5 (with 0 rows the cursor lights car 1 on the blank row, and Enter buys the hidden item 1).
