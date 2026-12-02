# File formats of the original

Addresses are `seg:off` in the unpacked image (`re/image.bin`); the listing address is
linear = `seg*16 + off` (e.g. `0DB6:1E5A` is (lin 0F9BA) in `re/asm/0db6.asm`). DS = `0x1629`;
`ds:XXXX` below is a data-segment offset. Text is CP866.

## .REC — high-score table (`COMERSnn.REC`, `nn` = 00..09)

One file is 660 bytes: **15 records of 44 (0x2C) bytes**, no header, no trailer. It is a Turbo
Pascal `file` opened with record size `0x2C` (the mechanism is in `re/decomp/rtl.md`, File opening and record size); the table lives in memory at `DS:3D34 + 0x2C*i`, i = 1..15
(file record k is table row k+1; row 0 is unused). Rows are sorted by the score word, descending.
`10` files exist, named `COMERS` + two-digit number + `.REC` on disk (the code's literal is `'Comers'`..`'.rec'`, which DOS
stores upper case; `spec/high-scores.md` rule 10). The number is built by ZeroPad2 (`0DB6:167B`: decimal, left-padded with
`0` to two digits, see `0DB6:1679`), and inside LoadScoreTable by its nested copy ZeroPad2Nested (`0DB6:16F0`). The number
is `year_number − 1` (`DS:03A3`), and ShowHighScores (`0DB6:40CB`) shows the table (`spec/high-scores.md` rules 10, 12, 17).

| offset | size | type | field | written at | read at |
|---|---|---|---|---|---|
| 0x00 | 11 | Pascal `string[10]` (length byte, text, unused tail) | name (ИМЯ): the player's name (`DS:4831 + 11*player`) | `0DB6:1FE5` (`0DB6:1FE5`, StrStore max 10) | whole record is read as a block by `0DB6:1783` (loop `0DB6:181F`..`184C`, read call `0DB6:183A` = `0DB6:183A`) |
| 0x0B | 6 | Real48 | grobl (ГРОБЛИ), copied from `DS:44F2 + 6*player` | `0DB6:1FF9`..`2010` (lin 0FB59..0FB70) | block read as above |
| 0x11 | 6 | Real48 | land (ЗЕМЛЯ), from `DS:4510 + 6*player` | `0DB6:2023`..`203A` (lin 0FB83..0FB9A) | block read |
| 0x17 | 6 | Real48 | oil (НЕФТЬ), from `DS:452E + 6*player` | `0DB6:204D`..`2064` (lin 0FBAD..0FBC4) | block read |
| 0x1D | 4 | LongInt (little endian) | time (ВРЕМЯ): `DS:04C6 + 4*player` (the player's elapsed play time; `0DB6:1A80` formats it as HH:MM:SS (hours zero-padded by ZeroPad2, (lin 0F61F)..(lin 0F623)), the unit being seconds: it divides by 60 twice and takes mod 60 at (lin 0F640) and (lin 0F668), joined with ":" ((lin 0F5E0)..(lin 0F689)), and `0DB6:19E6` multiplies hours by 3600 at (lin 0F57D) and minutes by 60 at (lin 0F58C); `0DB6:1B34` resets it to `0x320` if it is below `0x172`) | `0DB6:2073`..`2080` (lin 0FBD3..0FBE0) | block read |
| 0x21 | 2 | Word | score (ИТОГО): result of `0DB6:1B34` (`DS:4876`), RealRound of the weighted sum of Real48 values; the table is ordered on it, descending (insertion search at `0DB6:1F3E`..`0DB6:1F5D`, compare at `0DB6:1F59`) | `0DB6:2084`..`208A` (lin 0FBE4..0FBEA) | compared at `0DB6:1F55`; block read |
| 0x23 | 9 | Pascal `string[8]` | date (ДАТА) `D-MM-YY`, from GetDate (see below) | `0DB6:2095`..`20A5` (lin 0FBF5..0FC05) | block read |

Total 0x2C = 11 + 3*6 + 4 + 2 + 9. The unused tail of a string field is not cleared by the original:
after the text it holds leftover bytes from an earlier, longer value (e.g. `2-01-93` followed by `2`).
A reader must honour the length byte only. The remake's reader refuses a length byte over the field's maximum (10 for the
name, 8 for the date). It also refuses any size other than 660 bytes, and anything that is not a regular file. It reads at
most 661 bytes, and it shows a refused file as the empty table below (`spec/high-scores.md` rule 16.1).

Names in the shipped files are partly Latin ("roma", "BORIS", "vit") and partly CP866 Cyrillic
("Виктор" is `82 a8 aa e2 ae e0`).

**Note W (insert).** The routine that inserts a new result is `0DB6:1EF8` (lin 0FA58): it finds the first
row whose score is below the new one, shifts the rows below it down by one with `System.Move`
(`0DB6:1FAA`, 0x2C bytes each, from row 14 down to the insertion row), then fills the row field by field as
in the table above. Row 15 falls off the table. The routine's caller is `0000:09BD`, which then writes
the whole table back: `Assign` (`0000:0A04`), `Rewrite` with record size `0x2C` (`0000:0A12`), write of
rows 1..15 (loop `0A25`..`0A49`, write call `0A3C`), `Close` (`0A54`).

**Empty table.** When a file does not exist (`0DB6:1783`, test at `0DB6:17C5`) each row is initialised
at `0DB6:1867`..`0DB6:190E`: name = `**********` (10 asterisks, length byte `0x0A`, literal at `0DB6:176F`), the
three Real48 fields, the LongInt and the score zero, date = `DD-MM-YY` (literal at `0DB6:177A`). Unused
rows of a saved file look like this (e.g. rows 13..15 of `COMERS00.REC`).

### Date field and GetDate `0DB6:1E5A`

The date is built by `0DB6:1E2E` (lin 0F98E) which calls `13F2:006C`, the DOS GetDate wrapper
(call at `0DB6:1E5A` (lin 0F9BA)), with four VAR words in the order Year (`bp-0x102`), Month (`bp-0x104`),
Day (`bp-0x106`), DayOfWeek (`bp-0x108`). Then:

1. year < 2000: year := year - 1900 (lin 0F9E5); otherwise year := year - 2000 (lin 0F9F2);
2. text := Str(Day) with **no** padding, `-`, `0DB6:167B(Month)` (two digits), `-`, `0DB6:167B(year)` (two digits);
3. stored with `StrStore` max 255 into the caller's string, then copied into the record's Date field
   with max 8 characters (lin 0FC05).

So the format is `D-MM-YY` or `DD-MM-YY`, e.g. `24-12-92`, `2-01-93`; the 8-character limit never cuts it.
The date is the real system date at the time of the entry (a 1991 clock dependency, R7), not a game date.

### Open questions

- The units and semantics of grobl, land and oil (`DS:44F2`, `DS:4510`, `DS:452E`, per-player arrays with
  stride 6; the names are the game's own header, `0DB6:3FCC`) and of the weights `DS:44CE`/`DS:44D4` belong
  to the scoring/economy spec. This file only fixes where they sit in the record.
- Closed (H2-4): the LongInt is seconds, formatted HH:MM:SS ((lin 0F5E0)..(lin 0F689); (lin 0F57D)).

## .TXT — the remake's own high-score table (`COMERSnn.TXT`, R15, R29)

Not a file of the original: the remake writes it at each year end instead of `COMERSnn.REC`, in the same directory, under the
same number (`spec/high-scores.md` rules 16 to 16.2; [departures: Remake score file (R29)](departures.md#remake-score-file-r29)).
UTF-8, lines ending in LF, at most 4096 bytes:

- line 1: the signature `KOMERSANT SCORES 1`;
- lines 2 to 16: the 15 rows in table order, each 7 fields joined by a tab: name, grobl, land, oil, time, score, date;
- the file ends with the LF of line 16.

| field | form |
|---|---|
| name | 0 to 10 characters, each a name character (`domain::high_scores::is_name_char`, R29) or one a `.REC` can give (CP866 through `glyphs`) |
| grobl, land, oil | 12 hex digits: the Real48's 6 bytes in `.REC` order, so a table reads back equal |
| time | the LongInt in decimal, `-` for a negative value |
| score | the Word in decimal, up to 5 digits, as an unsigned Word |
| date | 0 to 8 characters, as the name |

No field can hold a tab or a line end, since neither is a name or a CP866 character. A `.REC` file cannot carry the
signature: its first byte is a name length of 0 to 0Ah. The reader refuses the whole file at the first line that breaks a rule
above (`ScoreProblem::BadFormat`, with the 1-based line; 17 when anything follows line 16 or its LF is missing; 0 for a file over
4096 bytes).
