# DS typed-constant tables (KOM-5, FMT2)

Traces to M1 S4.3. Every statement cites `seg:off` (code) or `DS:off` (data); uncertain ones are in the Open questions at the end (`standards` S5). S4.3 names "titles": the tables for it are `address_form` (table 22, "товарищ", "господин", "сэр") and `menu_titles` (table 9).

## How to read this

- **DS** is segment `1629` (linear `0x16290` in `re/image.bin`). `DS:XXXX` below is the offset inside it. The initialised typed-constant region is `DS:0000`..`DS:1D0F` (`re/DECOMPILING.md` "Runtime facts"). Everything in it is zero except the tables and scalars listed here (checked by a coverage run, see Checks).
- **String tables** are Pascal `array of string[N]`: each element is a length byte, the text (CP866), then zero padding up to the **stride** (N+1). Text is quoted as CP866 decoded to Unicode.
- **Base constant** is the immediate that the code adds to `index * stride` (`add di, <base>`). The compiler subtracts the array's low bound times the stride, so `first element = base + index_base * stride`. **Index base** is the low bound that results, which is 1 or 0 as printed.
- **Count** is the number of elements between this table's first element and the next table. Where the code picks an element with `U0DB6.proc_19c0(N)` (`0DB6:19C0`: returns `Random(N)+1`, so 1..N), N is quoted and equals the count.
- The code that picks an element is named by procedure, with a `seg:off` for the `add di, <base>` instruction.
- Entry text is verbatim from the original, including its misspellings (for example "Прстите", "Рзршите обратитца", "Зравствуйте", "грипом", and "cдал" with a Latin c) and its leading and trailing spaces; each entry is in a code span so the spaces show. The credit rows (tables 7 and 16) are kept as they are (`project-rules` Value 2).

## Summary

| # | DS range | name | element | count | index base |
|---|---|---|---|---|---|
| 1 | `DS:0002`..`DS:0055` | `holiday_greeting` | string[27] (stride 28) | 3 | 1 |
| 2 | `DS:0056`..`DS:00D9` | `money_wish` | string[43] (stride 44) | 3 | 1 |
| 3 | `DS:00DA`..`DS:00E3` | `suffix_broken_car` | string[4] (stride 5) | 2 | 0 |
| 4 | `DS:00E4`..`DS:00E7` | `shade_chars` | byte | 4 | 0 |
| 5 | `DS:00E8`..`DS:00FB` | `debtor_relation` | string[9] (stride 10) | 2 | 0 |
| 6 | `DS:00FC`..`DS:0107` | `intro_tune_notes` | byte | 12 | 1 |
| 7 | `DS:0108`..`DS:011C` | `intro_credit_words` | string[6] (stride 7) | 3 | 1 |
| 8 | `DS:011E`..`DS:0135` | `menu_hotkeys` | string[3] (stride 4) | 6 | 0 |
| 9 | `DS:0136`..`DS:0177` | `menu_titles` | string[10] (stride 11) | 6 | 0 |
| 10 | `DS:0178`..`DS:0189` | `frame_chars` | byte x 6 | 3 | 0 |
| 11 | `DS:018A`..`DS:018D` | `sign_string` | string[1] (stride 2) | 2 | 0 |
| 12 | `DS:018E`..`DS:027D` | `poor_car_insult` | string[47] (stride 48) | 5 | 1 |
| 13 | `DS:027E`..`DS:030D` | `horse_name` | string[11] (stride 12) | 12 | 1 |
| 14 | `DS:030E`..`DS:0349` | `horse_mishap` | string[19] (stride 20) | 3 | 1 |
| 15 | `DS:034A`..`DS:0353` | `marker_chars` | byte | 10 | 1 |
| 16 | `DS:0354`..`DS:039F` | `author_rows` | 19 bytes per row | 4 | rows 1..4, columns 1..19: address = base + 19*row + column |
| 17 | `DS:0514`..`DS:0567` | `weekday_name` | string[11] (stride 12) | 7 | 1 |
| 18 | `DS:0568`..`DS:0597` | `month_abbr` | string[3] (stride 4) | 12 | 1 |
| 19 | `DS:0598`..`DS:0652` | `detective_name` | string[16] (stride 17) | 11 | 1 |
| 20 | `DS:0654`..`DS:1053` | `dish` | string[255] (stride 256) | 10 | 1 |
| 21 | `DS:1054`..`DS:109B` | `greeting_word` | string[11] (stride 12) | 6 | 1 |
| 22 | `DS:109C`..`DS:10D2` | `address_form` | string[10] (stride 11) | 5 | 1 |
| 23 | `DS:10D4`..`DS:11AB` | `surname` | string[11] (stride 12) | 18 | 1 |
| 24 | `DS:11AC`..`DS:1417` | `detective_report` | string[61] (stride 62) | 10 | 1 |
| 25 | `DS:1418`..`DS:14D7` | `shop_genitive` | string[23] (stride 24) | 8 | 1 |
| 26 | `DS:14D8`..`DS:152B` | `relative` | string[13] (stride 14) | 6 | 1 |
| 27 | `DS:152C`..`DS:16F7` | `closure_reason` | string[45] (stride 46) | 10 | 1 |
| 28 | `DS:1705`..`DS:1793` | `car_name` | string[12] (stride 13) | 11 | 1 |
| 29 | `DS:1794`..`DS:181B` | `speculator_remark` | string[67] (stride 68) | 2 | 0 |
| 30 | `DS:181C`..`DS:18ED` | `newspaper` | string[20] (stride 21) | 10 | 1 |
| 31 | `DS:18EE`..`DS:196B` | `disease` | string[20] (stride 21) | 6 | 1 |
| 32 | `DS:196C`..`DS:19E3` | `city` | string[11] (stride 12) | 10 | 1 |
| 33 | `DS:19E4`..`DS:1A55` | `country_accusative` | string[18] (stride 19) | 6 | 1 |
| 34 | `DS:1A56`..`DS:1A77` | `price_move_phrase` | string[16] (stride 17) | 2 | 0 |
| 35 | `DS:1A78`..`DS:1B94` | `oil_news` | string[56] (stride 57) | 5 | 1 |
| 36 | `DS:1B96`..`DS:1BA7` | `haiti_headline` | string[17] (stride 18) | 1 | none (a single constant, not an array) |
| 37 | `DS:1BA8`..`DS:1C0A` | `official_act` | string[32] (stride 33) | 3 | 1 |
| 38 | `DS:1C0C`..`DS:1C53` | `apology_phrase` | string[17] (stride 18) | 4 | 1 |
| 39 | `DS:1C54`..`DS:1C89` | `note_freq` | Real48 (6 bytes) | 9 | 1 |
| 40 | `DS:1C8A`..`DS:1CD1` | `semitone_ratio` | Real48 (6 bytes) | 12 | 1 |

Not tables, listed in "Scalars" below: `DS:03A2`..`DS:03A9`, `DS:03B1`, `DS:1D0C`.

## 1. `holiday_greeting`

- **DS offset:** `DS:0002` (linear `0x16292`), length 84 bytes, ends before `DS:0056`.
- **Element:** string[27] (stride 28); **count:** 3.
- **Base constant:** `0xffe6` (index base 1).
- **Used by:** MAIN.proc_0052 0000:00C2. "C " + element: greeting for a holiday (after "С праздником!").

  - `[1]` `DS:0002` (12) `Новым Годом!`
  - `[2]` `DS:001E` (21) `Рождеством Христовым!`
  - `[3]` `DS:003A` (27) `Международным Женским Днем!`

## 2. `money_wish`

- **DS offset:** `DS:0056` (linear `0x162E6`), length 132 bytes, ends before `DS:00DA`.
- **Element:** string[43] (stride 44); **count:** 3.
- **Base constant:** `0x002a` (index base 1).
- **Used by:** MAIN.proc_0111 0000:0172. "На эти деньги Вы сможете " + element; element chosen by proc_19c0(3).

  - `[1]` `DS:0056` (34) `купить прекрасный Кольт и 1 патрон`
  - `[2]` `DS:0082` (30) `целый день кататься на трамвае`
  - `[3]` `DS:00AE` (43) `наконец-то плюнуть на все и сходить в музей`

## 3. `suffix_broken_car`

- **DS offset:** `DS:00DA` (linear `0x1636A`), length 10 bytes, ends before `DS:00E4`.
- **Element:** string[4] (stride 5); **count:** 2.
- **Base constant:** `0x00da` (index base 0).
- **Used by:** MAIN.proc_1b21 0000:1B60. "У Вас слома" + element + " машина".

  - `[0]` `DS:00DA` (4) `лась`
  - `[1]` `DS:00DF` (2) `на`

## 4. `shade_chars`

- **DS offset:** `DS:00E4` (linear `0x16374`), length 4 bytes, ends before `DS:00E8`.
- **Element:** byte; **count:** 4.
- **Base constant:** `0x00e4` (index base 0).
- **Used by:** MAIN.proc_57b9 0000:5842 and 0000:58D7 (mov al,[di+0xe4]). bytes b0 b1 db 00 = light/medium/full block and NUL.

  - `[0]` `DS:00E4` `b0`
  - `[1]` `DS:00E5` `b1`
  - `[2]` `DS:00E6` `db`
  - `[3]` `DS:00E7` `00`

## 5. `debtor_relation`

- **DS offset:** `DS:00E8` (linear `0x16378`), length 20 bytes, ends before `DS:00FC`.
- **Element:** string[9] (stride 10); **count:** 2.
- **Base constant:** `0x00e8` (index base 0).
- **Used by:** U05D0.proc_19ce 05D0:328F. "Ваша " + element + " должна нам ".

  - `[0]` `DS:00E8` (4) `жена`
  - `[1]` `DS:00F2` (9) `любовница`

## 6. `intro_tune_notes`

- **DS offset:** `DS:00FC` (linear `0x1638C`), length 12 bytes, ends before `DS:0108`.
- **Element:** byte; **count:** 12.
- **Base constant:** `0x00fb` (index base 1).
- **Used by:** U0AB6.proc_084d 0AB6:0972, 0AB6:0AD1. index 1..12 into semitone_ratio (see COMCASE spec). The 12-step use at 0AB6:0972 is gated on `DS:469E`, which MAIN zeroes at `0000:5B1A` before `proc_084d`, so it does not sound; the audible use at 0AB6:0AD1 runs while `DS:468C` < 8 and indexes `DS:468C`-3 (`DS:468C` = 4..7), so only elements 1..4 (`01 03 05 03`) ever sound. Elements 5..12 are never sounded.

  - `[1]` `DS:00FC` `01`
  - `[2]` `DS:00FD` `03`
  - `[3]` `DS:00FE` `05`
  - `[4]` `DS:00FF` `03`
  - `[5]` `DS:0100` `05`
  - `[6]` `DS:0101` `06`
  - `[7]` `DS:0102` `05`
  - `[8]` `DS:0103` `06`
  - `[9]` `DS:0104` `08`
  - `[10]` `DS:0105` `08`
  - `[11]` `DS:0106` `05`
  - `[12]` `DS:0107` `01`

## 7. `intro_credit_words`

- **DS offset:** `DS:0108` (linear `0x16398`), length 21 bytes, ends before `DS:011D`.
- **Element:** string[6] (stride 7); **count:** 3.
- **Base constant:** `0x0101` (index base 1).
- **Used by:** U0AB6.proc_084d 0AB6:08D5. CREDIT ROW, kept verbatim: "(c) 1991, Rada" words of the intro screen, index 1..3 (loop 468c 1..3).

  - `[1]` `DS:0108` (6) ` Rada `
  - `[2]` `DS:010F` (5) ` (c) `
  - `[3]` `DS:0116` (6) ` 1991 `

## 8. `menu_hotkeys`

- **DS offset:** `DS:011E` (linear `0x163AE`), length 24 bytes, ends before `DS:0136`.
- **Element:** string[3] (stride 4); **count:** 6.
- **Base constant:** `0x011e` (index base 0).
- **Used by:** U0AB6.proc_0c5c 0AB6:0CDA. menu bar key labels F1 F2 F3 F4 F9 Esc.

  - `[0]` `DS:011E` (3) ` F1`
  - `[1]` `DS:0122` (3) ` F2`
  - `[2]` `DS:0126` (3) ` F3`
  - `[3]` `DS:012A` (3) ` F4`
  - `[4]` `DS:012E` (3) ` F9`
  - `[5]` `DS:0132` (3) `Esc`

## 9. `menu_titles`

- **DS offset:** `DS:0136` (linear `0x163C6`), length 66 bytes, ends before `DS:0178`.
- **Element:** string[10] (stride 11); **count:** 6.
- **Base constant:** `0x0136` (index base 0).
- **Used by:** U0AB6.proc_0c5c 0AB6:0D32. menu bar item titles Банк Рынок Биржа Хозяйство Секретарь Выход.

  - `[0]` `DS:0136` (5) `Банк `
  - `[1]` `DS:0141` (6) `Рынок `
  - `[2]` `DS:014C` (6) `Биржа `
  - `[3]` `DS:0157` (10) `Хозяйство `
  - `[4]` `DS:0162` (10) `Секретарь `
  - `[5]` `DS:016D` (6) `Выход `

## 10. `frame_chars`

- **DS offset:** `DS:0178` (linear `0x16408`), length 18 bytes, ends before `DS:018A`.
- **Element:** byte x 6; **count:** 3.
- **Base constant:** `0x0178` (index base 0).
- **Used by:** U0DB6 0DB6:04D7..0DB6:0644 ([di+0x178..0x17d], di = DS:48E8*6). three 6-byte character sets, of which only [1] and [2] are frame characters (`DS:48E8` is stored only as 2 or 1: `0000:1A94`, `0000:1AAF`, `0000:5AD5`; no store of 0 found, so set [0] is not selected as a frame style). Also U0AB6.proc_0c5c 0AB6:0CC2 and 0AB6:0D06 read elements 0..5 of set `[0]` (stride 1) as the F-key bar columns 1, 9, 18, 27, 40, 54.

  - `[0]` `DS:0178` `01 09 12 1b 28 36`
  - `[1]` `DS:017E` `da bf d9 c0 c4 b3`
  - `[2]` `DS:0184` `c9 bb bc c8 cd ba`

## 11. `sign_string`

- **DS offset:** `DS:018A` (linear `0x1641A`), length 4 bytes, ends before `DS:018E`.
- **Element:** string[1] (stride 2); **count:** 2.
- **Base constant:** `0x018a` (index base 0).
- **Used by:** U0DB6 0DB6:0C99. index 0 or 1: "" or "-" (number sign), index from [bp-0x41].

  - `[0]` `DS:018A` (0) ``
  - `[1]` `DS:018C` (1) `-`

## 12. `poor_car_insult`

- **DS offset:** `DS:018E` (linear `0x1641E`), length 240 bytes, ends before `DS:027E`.
- **Element:** string[47] (stride 48); **count:** 5.
- **Base constant:** `0x015e` (index base 1).
- **Used by:** U0DB6.proc_15e3 0DB6:1648. remark to a buyer after "СЭР!".

  - `[1]` `DS:018E` (37) `С Вашими деньгами и на такой машине?!`
  - `[2]` `DS:01BE` (42) `ВЫ не могли бы еще приехать на велосипеде!`
  - `[3]` `DS:01EE` (45) `Простите, у нас серьезные клиенты. А тут Ваш `
  - `[4]` `DS:021E` (38) `Может Вы ищете автомобильное кладбише?`
  - `[5]` `DS:024E` (47) `Экономить на машине в Вашем положении СМЕШНО!!!`

## 13. `horse_name`

- **DS offset:** `DS:027E` (linear `0x1650E`), length 144 bytes, ends before `DS:030E`.
- **Element:** string[11] (stride 12); **count:** 12.
- **Base constant:** `0x0272` (index base 1).
- **Used by:** U0DB6.proc_225b 0DB6:23C8 (also 0DB6:24E4, 0DB6:2868, 0DB6:28CB); the horse number is drawn by proc_19c0(12) at 0DB6:2328. horse names for the races.

  - `[1]` `DS:027E` (11) `Белая метка`
  - `[2]` `DS:028A` (8) `Наполеон`
  - `[3]` `DS:0296` (8) `Костолом`
  - `[4]` `DS:02A2` (6) `Роккер`
  - `[5]` `DS:02AE` (8) `Ласточка`
  - `[6]` `DS:02BA` (5) `Пегги`
  - `[7]` `DS:02C6` (6) `Молния`
  - `[8]` `DS:02D2` (7) `Штирлиц`
  - `[9]` `DS:02DE` (11) `Перестройка`
  - `[10]` `DS:02EA` (6) `Ангина`
  - `[11]` `DS:02F6` (7) `Паранья`
  - `[12]` `DS:0302` (7) `Гаврила`

## 14. `horse_mishap`

- **DS offset:** `DS:030E` (linear `0x1659E`), length 60 bytes, ends before `DS:034A`.
- **Element:** string[19] (stride 20); **count:** 3.
- **Base constant:** `0x02fa` (index base 1).
- **Used by:** U0DB6.proc_225b 0DB6:28E6. "Лошадь " + name + element.

  - `[1]` `DS:030E` (13) ` сломала ногу`
  - `[2]` `DS:0322` (19) ` сбросила наездника`
  - `[3]` `DS:0336` (18) ` сошла с дистанции`

## 15. `marker_chars`

- **DS offset:** `DS:034A` (linear `0x165DA`), length 10 bytes, ends before `DS:0354`.
- **Element:** byte; **count:** 10.
- **Base constant:** `0x0349` (index base 1).
- **Used by:** U0DB6.proc_2a8b 0DB6:2AD6 and proc_2fe9 0DB6:3009, 0DB6:3024 and 0DB6:3044 (mov al,[di+0x349]). glyph characters passed to System.CharToStr: 01..06 = smiley, ♥ ♦ ♣ ♠ family, 0B and 0C = male and female signs, 0F = sun, 24 = $.

  - `[1]` `DS:034A` `01`
  - `[2]` `DS:034B` `02`
  - `[3]` `DS:034C` `03`
  - `[4]` `DS:034D` `04`
  - `[5]` `DS:034E` `05`
  - `[6]` `DS:034F` `06`
  - `[7]` `DS:0350` `0b`
  - `[8]` `DS:0351` `0c`
  - `[9]` `DS:0352` `0f`
  - `[10]` `DS:0353` `24`

## 16. `author_rows`

- **DS offset:** `DS:0354` (linear `0x165E4`), length 76 bytes, ends before `DS:03A0`.
- **Element:** 19 bytes per row; **count:** 4.
- **Base constant:** `0x0340` (rows 1..4, columns 1..19: address = base + 19*row + column).
- **Used by:** U0DB6.proc_57ae 0DB6:581F. CREDIT ROWS, kept verbatim and stored encoded: 4 rows x 19 bytes, character = byte + column (1..19); decoded text below.

  - row 1 `DS:0354` `1f 1e 1d 1c 1b 1a 19 78 99 d8 a3 d4 13 12 11 10 0f 0e 0d` -> `'       Автор       '`
  - row 2 `DS:0367` `1f 1e 1d 91 9b da e0 9d a4 a0 a3 14 75 20 71 1e 0f 0e 0d` -> `'   Харченко В.А.   '`
  - row 3 `DS:037A` `1f 1e df a1 a6 28 19 18 2b 2a 28 21 23 23 1e 25 23 0e 0d` -> `'  тел.  443-01-54  '`
  - row 4 `DS:038D` `1f 1e 1d 1c 85 82 7e 7a 17 16 15 25 2c 2b 22 10 0f 0e 0d` -> `'    КИЕВ   1991    '`

## 17. `weekday_name`

- **DS offset:** `DS:0514` (linear `0x167A4`), length 84 bytes, ends before `DS:0568`.
- **Element:** string[11] (stride 12); **count:** 7.
- **Base constant:** `0x0508` (index base 1).
- **Used by:** MAIN.proc_11c9 0000:16E9. weekday names, Monday first (DS:03A2 1..7).

  - `[1]` `DS:0514` (11) `Понедельник`
  - `[2]` `DS:0520` (11) `  Вторник  `
  - `[3]` `DS:052C` (11) `   Среда   `
  - `[4]` `DS:0538` (11) `  Четверг  `
  - `[5]` `DS:0544` (11) `  Пятница  `
  - `[6]` `DS:0550` (11) `  Суббота  `
  - `[7]` `DS:055C` (11) `ВОСКРЕСЕНЬЕ`

## 18. `month_abbr`

- **DS offset:** `DS:0568` (linear `0x167F8`), length 48 bytes, ends before `DS:0598`.
- **Element:** string[3] (stride 4); **count:** 12.
- **Base constant:** `0x0564` (index base 1).
- **Used by:** MAIN.proc_11c9 0000:168C; U0AB6 0AB6:1709. English 3-letter months.

  - `[1]` `DS:0568` (3) `Jan`
  - `[2]` `DS:056C` (3) `Feb`
  - `[3]` `DS:0570` (3) `Mar`
  - `[4]` `DS:0574` (3) `Apr`
  - `[5]` `DS:0578` (3) `May`
  - `[6]` `DS:057C` (3) `Jun`
  - `[7]` `DS:0580` (3) `Jul`
  - `[8]` `DS:0584` (3) `Aug`
  - `[9]` `DS:0588` (3) `Sep`
  - `[10]` `DS:058C` (3) `Oct`
  - `[11]` `DS:0590` (3) `Nov`
  - `[12]` `DS:0594` (3) `Dec`

## 19. `detective_name`

- **DS offset:** `DS:0598` (linear `0x16828`), length 187 bytes, ends before `DS:0653`.
- **Element:** string[16] (stride 17); **count:** 11.
- **Base constant:** `0x0587` (index base 1).
- **Used by:** U05D0.proc_19ce 05D0:1D4D. private detective / hero names.

  - `[1]` `DS:0598` (12) `Белый Ниндзя`
  - `[2]` `DS:05A9` (15) `Коммисар Катани`
  - `[3]` `DS:05BA` (6) `Бэтмэн`
  - `[4]` `DS:05CB` (5) `Гдлян`
  - `[5]` `DS:05DC` (16) `Частный детектив`
  - `[6]` `DS:05ED` (7) `Штирлиц`
  - `[7]` `DS:05FE` (12) `Майор Пронин`
  - `[8]` `DS:060F` (10) `Чак Норрис`
  - `[9]` `DS:0620` (7) `Сталоне`
  - `[10]` `DS:0631` (11) `Шварцнеггер`
  - `[11]` `DS:0642` (7) `Сухарев`

## 20. `dish`

- **DS offset:** `DS:0654` (linear `0x168E4`), length 2560 bytes, ends before `DS:1054`.
- **Element:** string[255] (stride 256); **count:** 10.
- **Base constant:** `0x0554` (index base 1).
- **Used by:** U05D0.proc_19ce 05D0:2EEE (index << 8). "Будучи намедни в ресторане вы отравились " + element; element by proc_19c0(10).

  - `[1]` `DS:0654` (12) `манной кашей`
  - `[2]` `DS:0754` (19) `шашлыками по карски`
  - `[3]` `DS:0854` (20) `дичью с шампиньонами`
  - `[4]` `DS:0954` (19) `акульими плавниками`
  - `[5]` `DS:0A54` (17) `уткой по Пекински`
  - `[6]` `DS:0B54` (14) `суточными щами`
  - `[7]` `DS:0C54` (18) `супом Любительским`
  - `[8]` `DS:0D54` (23) `портвейном "Приморским"`
  - `[9]` `DS:0E54` (20) `морковными котлетами`
  - `[10]` `DS:0F54` (14) `салатом оливье`

## 21. `greeting_word`

- **DS offset:** `DS:1054` (linear `0x172E4`), length 72 bytes, ends before `DS:109C`.
- **Element:** string[11] (stride 12); **count:** 6.
- **Base constant:** `0x1048` (index base 1).
- **Used by:** U05D0.proc_19ce 05D0:1D7F. phone greeting; element by proc_19c0(6).

  - `[1]` `DS:1054` (6) `Привет`
  - `[2]` `DS:1060` (7) `Здорово`
  - `[3]` `DS:106C` (11) `Добрый день`
  - `[4]` `DS:1078` (11) `Зравствуйте`
  - `[5]` `DS:1084` (5) `Hello`
  - `[6]` `DS:1090` (3) `Чао`

## 22. `address_form`

- **DS offset:** `DS:109C` (linear `0x1732C`), length 55 bytes, ends before `DS:10D3`.
- **Element:** string[10] (stride 11); **count:** 5.
- **Base constant:** `0x1091` (index base 1).
- **Used by:** U05D0.proc_19ce 05D0:4140. "Вам звонил " + element; proc_19c0(5).

  - `[1]` `DS:109C` (8) `товарищ `
  - `[2]` `DS:10A7` (9) `господин `
  - `[3]` `DS:10B2` (7) `мистер `
  - `[4]` `DS:10BD` (10) `гражданин `
  - `[5]` `DS:10C8` (4) `сэр `

## 23. `surname`

- **DS offset:** `DS:10D4` (linear `0x17364`), length 216 bytes, ends before `DS:11AC`.
- **Element:** string[11] (stride 12); **count:** 18.
- **Base constant:** `0x10c8` (index base 1).
- **Used by:** U05D0.proc_19ce 05D0:40A5. surnames; proc_19c0(0x12).

  - `[1]` `DS:10D4` (7) `Сидоров`
  - `[2]` `DS:10E0` (9) `Иванопуло`
  - `[3]` `DS:10EC` (9) `Надирадзе`
  - `[4]` `DS:10F8` (8) `Флейшман`
  - `[5]` `DS:1104` (6) `Акопян`
  - `[6]` `DS:1110` (9) `Сидоренко`
  - `[7]` `DS:111C` (7) `Сидарян`
  - `[8]` `DS:1128` (9) `Сидаридзе`
  - `[9]` `DS:1134` (8) `Петренко`
  - `[10]` `DS:1140` (8) `Саркисян`
  - `[11]` `DS:114C` (6) `Козлов`
  - `[12]` `DS:1158` (6) `Ищенко`
  - `[13]` `DS:1164` (7) `Тарасов`
  - `[14]` `DS:1170` (8) `Лукьянов`
  - `[15]` `DS:117C` (5) `Сухов`
  - `[16]` `DS:1188` (11) `Стародубцев`
  - `[17]` `DS:1194` (10) `Новодубцев`
  - `[18]` `DS:11A0` (8) `Столыпин`

## 24. `detective_report`

- **DS offset:** `DS:11AC` (linear `0x1743C`), length 620 bytes, ends before `DS:1418`.
- **Element:** string[61] (stride 62); **count:** 10.
- **Base constant:** `0x116e` (index base 1).
- **Used by:** U05D0.proc_19ce 05D0:1F8C. detective status reports.

  - `[1]` `DS:11AC` (41) `Иду по следу, купил замечательную собаку!`
  - `[2]` `DS:11EA` (49) `Сегодня провел ночь с женой мафиози, есть успехи!`
  - `[3]` `DS:1228` (59) `Прошлую ночь провел под машиной главаря, заработал насморк.`
  - `[4]` `DS:1266` (61) `Столкнувшись с бандой, стрелял в упор. Разбил упор вдребезги!`
  - `[5]` `DS:12A4` (59) `Сегодня мне в голову пришла гениальная мысль, я ищу не там!`
  - `[6]` `DS:12E2` (57) `Пытался споить и расколоть мафиози... Жутко болит голова.`
  - `[7]` `DS:1320` (40) `Сегодня я cдал бутылки и купил пистолет.`
  - `[8]` `DS:135E` (33) `Я ранен. Иду в аптеку за зеленкой`
  - `[9]` `DS:139C` (39) `Боже мой! Какой бардак в этой стране!!!`
  - `[10]` `DS:13DA` (42) `Я близок к победе, ждите хороших известий!`

## 25. `shop_genitive`

- **DS offset:** `DS:1418` (linear `0x176A8`), length 192 bytes, ends before `DS:14D8`.
- **Element:** string[23] (stride 24); **count:** 8.
- **Base constant:** `0x1400` (index base 1).
- **Used by:** U05D0.proc_19ce 05D0:3257. "Счет из " + element.

  - `[1]` `DS:1418` (14) `парикмахерской`
  - `[2]` `DS:1430` (5) `сауны`
  - `[3]` `DS:1448` (12) `супермаркета`
  - `[4]` `DS:1460` (9) `ресторана`
  - `[5]` `DS:1478` (23) `косметического кабинета`
  - `[6]` `DS:1490` (10) `мебельного`
  - `[7]` `DS:14A8` (13) `комиссионного`
  - `[8]` `DS:14C0` (10) `ювелирного`

## 26. `relative`

- **DS offset:** `DS:14D8` (linear `0x17768`), length 84 bytes, ends before `DS:152C`.
- **Element:** string[13] (stride 14); **count:** 6.
- **Base constant:** `0x14ca` (index base 1).
- **Used by:** U05D0.proc_19ce 05D0:23C9. "С прискорбием сообщаем, что у Вас умер" + element; proc_19c0(6).

  - `[1]` `DS:14D8` (8) ` дедушка`
  - `[2]` `DS:14E6` (10) `ла бабушка`
  - `[3]` `DS:14F4` (5) ` дядя`
  - `[4]` `DS:1502` (7) `ла тетя`
  - `[5]` `DS:1510` (11) ` прадедушка`
  - `[6]` `DS:151E` (13) `ла прабабушка`

## 27. `closure_reason`

- **DS offset:** `DS:152C` (linear `0x177BC`), length 460 bytes, ends before `DS:16F8`.
- **Element:** string[45] (stride 46); **count:** 10.
- **Base constant:** `0x14fe` (index base 1).
- **Used by:** MAIN.proc_33a2 0000:36F6. "У нас " + element; proc_19c0(0xa).

  - `[1]` `DS:152C` (15) `санитарный день`
  - `[2]` `DS:155A` (9) `переучет `
  - `[3]` `DS:1588` (7) `ремонт `
  - `[4]` `DS:15B6` (27) `главный брокер ушел в запой`
  - `[5]` `DS:15E4` (43) `все уехали в подшефное фермерское хозяйство`
  - `[6]` `DS:1612` (14) `работает ОБХСС`
  - `[7]` `DS:1640` (20) `прорвало канализацию`
  - `[8]` `DS:166E` (30) `месячник по борьбе с инфляцией`
  - `[9]` `DS:169C` (41) `Шеф ушел в отпуск, велел никого не пущать`
  - `[10]` `DS:16CA` (45) `все уехали в Госплан выбивать лимиты на нефть`

## 28. `car_name`

- **DS offset:** `DS:1705` (linear `0x17995`), length 143 bytes, ends before `DS:1794`.
- **Element:** string[12] (stride 13); **count:** 11.
- **Base constant:** `0x16f8` (index base 1).
- **Used by:** MAIN.proc_298c 0000:2A53 (also 0000:2B76, 0000:2C3E) and MAIN.proc_4399 0000:44E2. car model names, 7 domestic then 4 foreign.

  - `[1]` `DS:1705` (12) `ЛуАЗ-969    `
  - `[2]` `DS:1712` (12) `Москвич-412 `
  - `[3]` `DS:171F` (12) `Москвич-2141`
  - `[4]` `DS:172C` (12) `ВАЗ-2106    `
  - `[5]` `DS:1739` (12) `ВАЗ-2109    `
  - `[6]` `DS:1746` (12) `ГАЗ-24      `
  - `[7]` `DS:1753` (12) `ГАЗ-3102    `
  - `[8]` `DS:1760` (12) `Ауди        `
  - `[9]` `DS:176D` (12) `Мерседесс   `
  - `[10]` `DS:177A` (12) `Форд        `
  - `[11]` `DS:1787` (12) `Роллс-Ройс  `

## 29. `speculator_remark`

- **DS offset:** `DS:1794` (linear `0x17A24`), length 136 bytes, ends before `DS:181C`.
- **Element:** string[67] (stride 68); **count:** 2.
- **Base constant:** `0x1794` (index base 0).
- **Used by:** U05D0.proc_19ce 05D0:2BB1. 0-based; element 0 at the base constant itself.

  - `[0]` `DS:1794` (27) `Так вам и надо спекулянтам!`
  - `[1]` `DS:17D8` (66) `Это является сильным ударом по перестройке экономических отношений`

## 30. `newspaper`

- **DS offset:** `DS:181C` (linear `0x17AAC`), length 210 bytes, ends before `DS:18EE`.
- **Element:** string[20] (stride 21); **count:** 10.
- **Base constant:** `0x1807` (index base 1).
- **Used by:** U05D0.proc_19ce 05D0:2BE1. "Газета " + element.

  - `[1]` `DS:181C` (6) `Правда`
  - `[2]` `DS:1831` (16) `Советская Россия`
  - `[3]` `DS:1846` (12) `Пульс Тушино`
  - `[4]` `DS:185B` (20) `Московский Литератор`
  - `[5]` `DS:1870` (15) `Молодая Гвардия`
  - `[6]` `DS:1885` (18) `Московские новости`
  - `[7]` `DS:189A` (11) `Коммерсантъ`
  - `[8]` `DS:18AF` (18) `Мегаполис-Экспресс`
  - `[9]` `DS:18C4` (20) `Комсомольская правда`
  - `[10]` `DS:18D9` (20) `Комсомольский Огонек`

## 31. `disease`

- **DS offset:** `DS:18EE` (linear `0x17B7E`), length 126 bytes, ends before `DS:196C`.
- **Element:** string[20] (stride 21); **count:** 6.
- **Base constant:** `0x18d9` (index base 1).
- **Used by:** U05D0.proc_19ce 05D0:2E6B. "Ночуя на улице вы заболели " + element; proc_19c0(6).

  - `[1]` `DS:18EE` (6) `грипом`
  - `[2]` `DS:1903` (11) `простатитом`
  - `[3]` `DS:1918` (18) `воспалением легких`
  - `[4]` `DS:192D` (7) `свинкой`
  - `[5]` `DS:1942` (11) `дизинтерией`
  - `[6]` `DS:1957` (5) `корью`

## 32. `city`

- **DS offset:** `DS:196C` (linear `0x17BFC`), length 120 bytes, ends before `DS:19E4`.
- **Element:** string[11] (stride 12); **count:** 10.
- **Base constant:** `0x1960` (index base 1).
- **Used by:** U05D0.proc_19ce 05D0:2D81 and 05D0:4567. city names; proc_19c0(0xa).

  - `[1]` `DS:196C` (6) `Москва`
  - `[2]` `DS:1978` (4) `Киев`
  - `[3]` `DS:1984` (8) `Нью-Йорк`
  - `[4]` `DS:1990` (8) `Монреаль`
  - `[5]` `DS:199C` (10) `Задрыпинск`
  - `[6]` `DS:19A8` (6) `Одесса`
  - `[7]` `DS:19B4` (6) `Ереван`
  - `[8]` `DS:19C0` (8) `Жмеринка`
  - `[9]` `DS:19CC` (11) `Баден-Баден`
  - `[10]` `DS:19D8` (6) `Гомель`

## 33. `country_accusative`

- **DS offset:** `DS:19E4` (linear `0x17C74`), length 114 bytes, ends before `DS:1A56`.
- **Element:** string[18] (stride 19); **count:** 6.
- **Base constant:** `0x19d1` (index base 1).
- **Used by:** U05D0.proc_19ce 05D0:48C5. "И мы теперь летим в " + element; proc_19c0(6).

  - `[1]` `DS:19E4` (10) ` Финляндию`
  - `[2]` `DS:19F7` (7) ` Турцию`
  - `[3]` `DS:1A0A` (10) ` Татарстан`
  - `[4]` `DS:1A1D` (8) ` Израиль`
  - `[5]` `DS:1A30` (17) ` Арабские Эмираты`
  - `[6]` `DS:1A43` (8) ` Ташкент`

## 34. `price_move_phrase`

- **DS offset:** `DS:1A56` (linear `0x17CE6`), length 34 bytes, ends before `DS:1A78`.
- **Element:** string[16] (stride 17); **count:** 2.
- **Base constant:** `0x1a56` (index base 0).
- **Used by:** U05D0.proc_19ce 05D0:2DD5. 0-based: " подорожала в " / " упала в цене в ".

  - `[0]` `DS:1A56` (14) ` подорожала в `
  - `[1]` `DS:1A67` (16) ` упала в цене в `

## 35. `oil_news`

- **DS offset:** `DS:1A78` (linear `0x17D08`), length 285 bytes, ends before `DS:1B95`.
- **Element:** string[56] (stride 57); **count:** 5.
- **Base constant:** `0x1a3f` (index base 1).
- **Used by:** U05D0.proc_19ce 05D0:2D65 and 05D0:2DA7. headline; 468c = proc_19c0(5).

  - `[1]` `DS:1A78` (26) `Кризис в Персидском заливе`
  - `[2]` `DS:1AB1` (29) `Обанкротилась Petroleum Corp.`
  - `[3]` `DS:1AEA` (55) `Забастовка рабочих нефтеперерабатывающей промышленности`
  - `[4]` `DS:1B23` (25) `Паника на бирже в городе `
  - `[5]` `DS:1B5C` (43) `Инфаркт у нефтяного короля шейха Абу-Стебая`

## 36. `haiti_headline`

- **DS offset:** `DS:1B96` (linear `0x17E26`), length 18 bytes, ends before `DS:1BA8`.
- **Element:** string[17] (stride 18); **count:** 1.
- **Used by:** none found. string[17] "Переворот в Гаити", not on the 57-byte stride; no code reference found.

  - `[0]` `DS:1B96` (17) `Переворот в Гаити`

## 37. `official_act`

- **DS offset:** `DS:1BA8` (linear `0x17E38`), length 99 bytes, ends before `DS:1C0B`.
- **Element:** string[32] (stride 33); **count:** 3.
- **Base constant:** `0x1b87` (index base 1).
- **Used by:** U05D0.proc_19ce 05D0:2636. proc_19c0(3).

  - `[1]` `DS:1BA8` (20) `Решение райисполкома`
  - `[2]` `DS:1BC9` (32) `Постановление Кабинета Министров`
  - `[3]` `DS:1BEA` (15) `Указ президента`

## 38. `apology_phrase`

- **DS offset:** `DS:1C0C` (linear `0x17E9C`), length 72 bytes, ends before `DS:1C54`.
- **Element:** string[17] (stride 18); **count:** 4.
- **Base constant:** `0x1bfa` (index base 1).
- **Used by:** U05D0.proc_02e6 05D0:075E. proc_19c0(4).

  - `[1]` `DS:1C0C` (7) `Прстите`
  - `[2]` `DS:1C1E` (10) `Сорри, Сэр`
  - `[3]` `DS:1C30` (17) `Рзршите обратитца`
  - `[4]` `DS:1C42` (6) `Чувак!`

## 39. `note_freq`

- **DS offset:** `DS:1C54` (linear `0x17EE4`), length 54 bytes, ends before `DS:1C8A`.
- **Element:** Real48 (6 bytes); **count:** 9.
- **Base constant:** `0x1c4e` (index base 1).
- **Used by:** U0DB6.proc_54d3 0DB6:5632 ([di+0x1c4e]); U0AB6.proc_084d 0AB6:0B2D. Real48 Hz of C1..C9 (1-based, base 0x1c4e).

  - `[1]` `DS:1C54` `86 16 86 12 d0 02` = 32.7032
  - `[2]` `DS:1C5A` `87 16 86 12 d0 02` = 65.4064
  - `[3]` `DS:1C60` `88 16 86 12 d0 02` = 130.813
  - `[4]` `DS:1C66` `89 16 86 12 d0 02` = 261.626
  - `[5]` `DS:1C6C` `8a 16 86 12 d0 02` = 523.251
  - `[6]` `DS:1C72` `8b 16 86 12 d0 02` = 1046.5
  - `[7]` `DS:1C78` `8c 16 86 12 d0 02` = 2093
  - `[8]` `DS:1C7E` `8d 16 86 12 d0 02` = 4186.01
  - `[9]` `DS:1C84` `8e 16 86 12 d0 02` = 8372.02

## 40. `semitone_ratio`

- **DS offset:** `DS:1C8A` (linear `0x17F1A`), length 72 bytes, ends before `DS:1CD2`.
- **Element:** Real48 (6 bytes); **count:** 12.
- **Base constant:** `0x1c84` (index base 1).
- **Used by:** U0DB6.proc_54d3 0DB6:5614 ([di+0x1c84]); U0AB6.proc_084d 0AB6:0982. Real48 2^((i-1)/12), i=1..12 (1-based, base 0x1c84).

  - `[1]` `DS:1C8A` `81 00 00 00 00 00` = 1
  - `[2]` `DS:1C90` `81 cc 96 7c 9c 07` = 1.05946
  - `[3]` `DS:1C96` `81 3f 1e d6 ac 0f` = 1.12246
  - `[4]` `DS:1C9C` `81 8e 51 f0 37 18` = 1.18921
  - `[5]` `DS:1CA2` `81 6c cc 17 45 21` = 1.25992
  - `[6]` `DS:1CA8` `81 87 47 08 dc 2a` = 1.33484
  - `[7]` `DS:1CAE` `81 fa 33 f3 04 35` = 1.41421
  - `[8]` `DS:1CB4` `81 47 bb 86 c8 3f` = 1.49831
  - `[9]` `DS:1CBA` `81 eb 29 f5 2f 4b` = 1.5874
  - `[10]` `DS:1CC0` `81 d7 ca fc 44 57` = 1.68179
  - `[11]` `DS:1CC6` `81 76 3a f0 11 64` = 1.7818
  - `[12]` `DS:1CCC` `81 81 38 bf a1 71` = 1.88775

## Scalars (initialised variables, not tables)

These are the only other non-zero bytes in `DS:0000`..`DS:1D0F`.

| DS | value | size | meaning | evidence |
|---|---|---|---|---|
| `DS:03A2` | 5 | byte | weekday number 1..7, Monday = 1; 5 is "Пятница" | `cmp [03A2],5` at `0000:16BE`; used as the index of `weekday_name` at `0000:16E9` (stride 12 times `[03A2]`) |
| `DS:03A4` | 31 (`1F 00`) | word | day of month | stepped by `inc` at `0000:121C`, reset to 1 at `0000:0933` (*reasoned*: name from its 1..N cycle) |
| `DS:03A6` | 12 (`0C 00`) | word | month number, index of `month_abbr` | `0000:1684` loads it, shifts left twice (stride 4) and adds the table base `0x564`; `inc` at `0000:093E` |
| `DS:03A8` | 1999 (`CF 07`) | word | year | compared with `0x7D0` (2000) at `0000:0AD1` |
| `DS:03B1` | 1 | byte | unknown flag | `cmp [03B1],0` at `0000:0AF1`, set to 0 at `0000:0AFC`; also `[di+03B1]` with a register index at `05D0:1EAF`. See Open question 5 |
| `DS:1D0C` | 2 | byte | Turbo Pascal `FileMode` (default 2, read/write) | read as the open mode by System `Reset` at `1462:1A2A` (`mov al,[1D0C]; mov ah,3Dh`); this is a System unit variable, not a game table |

So the game starts on Friday, 31 December 1999 (*reasoned* from the five values together; the weekday and the date agree with the real calendar, which supports the reading).

## Zero-initialised typed-constant arrays (left to the decompilation tasks)

`DS:03A0`..`DS:0513` and `DS:1D0E`..`DS:1D0F` hold typed-constant storage that is all zero in the image except the scalars above. These are the game's state arrays and flags, not content tables, so this task lists where they are and not what they mean (KOM-21 merges the globals; spec S3.3 covers them). Bases seen in the code as `[di+base]` or `[base]` (an array element is `base + index * element size`):

- Real48 arrays, 30 bytes (five elements) each (`shl di,1; shl di,1; add` = times 6): bases `03D4`, `03F2`, `0410`, `042E`, `044C`, `046A`, `0488`, `04A6` (each 30 bytes after the previous; the three words `+0/+2/+4` are one Real48, for example `mov ax,[di+3D4]; mov bx,[di+3D6]; mov dx,[di+3D8]` at `05D0:0604` onwards).
- Four-byte array of LongInt, the players' play time in seconds: `DS:04C6 + 4*player`, player 1..5 (`0000:0998`, `0DB6:1B56`); globals key `DS:04CA` (`play_seconds`, `re/globals.tsv`); copied into the high-score field time (`spec/formats.md`, .REC).
- Word arrays: `03C4` and `03CE` (`05D0:0483`, `05D0:0474`).
- Byte arrays: `03B1`, `03B7`, `03BD`, and `04DD`, `04E3`, `04E9`, `04EF`, `04F5`, `04FB`, `0501`, `0507`, `050D` (six bytes apart).
- Scalars: `03A0`, `03A1`, `03A3`, `03AA`/`03AC`/`03AE` (one Real48, `05D0:0579`), `1D0E`, `1D0F` (`DS:1D0F` is referenced 244 times, as a working byte).

## Open questions

1. **Selector for tables 1, 3, 5, 12, 19, 24, 25, 28, 29, 30, 34.** Each count is the number of filled elements up to the next table. For tables 2, 13, 14, 20, 21, 22, 23, 26, 27, 31, 32, 33, 35, 37 and 38 (15 tables) the code's own `proc_19c0(N)` bound (`0DB6:19C0`) was found and equals the count (table 13: `proc_19c0(12)` at `0DB6:2328`). For the 11 listed here the index comes from an earlier variable or loop (for example `DS:468C`), which was not traced; their counts rest on the data alone, and the decompilation tasks (KOM-7 to KOM-13, KOM-16) will confirm them. Tables 3 and 29 are zero-based by the base constant; table 12's reader is in U0DB6 (KOM-16).
2. **`haiti_headline` (`DS:1B96`).** The string "Переворот в Гаити" sits one byte past the end of `oil_news` (a sixth element would start at `DS:1B95`, which is zero) and has no code reference by immediate. The only caller of `oil_news` draws its index with `proc_19c0(5)` (`05D0:2D3C`), so a sixth headline is unreachable that way. Whether it is a leftover or is reached some other way is not settled.
3. **`shade_chars` (`DS:00E4`).** Answered by the decompilation of `0000:5837`..`0000:58DB` (`re/decomp/dc4.pas` 247 and 257): both readers (`0000:5842`, `0000:58D7`) index with `Random(2)`, so only indices 0 and 1 (`B0`, `B1`) are used; the third byte `DB` and the NUL are never read.
4. **`frame_chars` (`DS:0178`).** The layout is exact (index `DS:48E8` times 6 plus 0..5 at `0DB6:04D7`..`0DB6:0644`; the x6 is at `0DB6:04C8`..`0DB6:04D7` (lin 0E028..0E037)). Answered: the first set (`01 09 12 1B 28 36`) is not a frame; it is the F-key bar column table read by `U0AB6.proc_0c5c` at `0AB6:0CC2` and `0AB6:0D06` (`re/decomp/dc8.pas`).
5. **`DS:03B1`.** Its role is not known.
6. **What each screen shows with `marker_chars` (`DS:034A`).** Answered by `re/decomp/dc11.pas`: they are the slot-machine reel glyphs, reel value 1..10 (`proc_2a8b` draws one at `0DB6:2AD6`; `proc_2fe9` SlotPayout reads three at `0DB6:3009`..`0DB6:3044`; 10 is `$`, 3 a heart); no other element is read.

## Checks

- Run after `tools/regen.sh` (sha256 of `re/image.bin` unchanged). A one-off coverage run over `re/image.bin` confirmed that every element of every string table has a length below its stride and only zero bytes up to the next element, that no two tables overlap, and that the only non-zero bytes of `DS:0000`..`DS:1D0F` outside the tables are the scalars above. Its output is quoted in `tracker/prs/PR-5.md`. The script is not added to the repository: a tool would be a crate (R5.2); KOM-20's string extractor is where a committed check belongs.
- Real48 values were decoded with `real48_from_bytes` of `tools/real48.py`. Rounding does not change any value for the shipped data: every product and 2^n * 0.8 computed from the tables for the shipped `COMCASE.CMR` is far from a .5 boundary (S2).
