# DC8 notes — U0AB6 `0000–1326` (KOM-14)

Range: linear `0AB6:0000–0AB6:1326`, `re/asm/0ab6.asm` lines 2–1824, five procedures. Pseudo-code is in `dc8.pas`.
Addresses below are linear (the listing's own). Names are ours; a trailing `?` marks a guess.
MAIN calls the four far procedures in this order at game start: `proc_084d` (0000:5B1F), `proc_0c5c` (0000:5B24),
`proc_1c3a` (0000:5B29, DC9), `proc_0d4d` (0000:5B2E). Names ending in `?` are guesses; Open questions 1, 2, 3, 12 give the reasons.

## Routines

### proc_0000 — `FillWindowChars(ch)` (`0AB6:0000`, near)
- Purpose: write `ch` into the character byte of every cell of the current Crt window (attributes unchanged).
- In: `ch: Byte`. Out: none. Reads: Crt window `DS:48F2–48f5`. Writes: video RAM `B800`. No rolls, no texts.
- Callers: only `U0AB6.proc_1c3a` at `0AB6:1C72` (DC9). The `call proc_0000` lines in other listings are those segments' own procedures.

### proc_0097 — `ScreenTransition(newscreen, mode, delay_ms)` (`0AB6:0097`, near)
- Purpose: replace the screen by a 4000-byte text image with one of 10 animated patterns.
- In (push order): far pointer to the new image, `mode` 1..10, delay between steps (ms). Out: video RAM.
- Reads no `ds:` variable itself; calls `proc_03a1` (result kept in a local, never used here).
- Patterns (W = work copy of the screen, N = new image; one step = copy W to video, `Delay(delay_ms)`):
  1 new image's right strip grows from the left edge; 2 left strip grows from the right edge;
  3 rows: bottom of N grows from the top; 4 top of N grows from the bottom;
  5 the screen scrolls right, N enters from the left; 6 scrolls left, N enters from the right;
  7 scrolls down, N enters from the top; 8 scrolls up, N enters from the bottom;
  9 odd rows as 1, even rows as 2; 10 strips from the centre of N go to both edges.
  Exact moves are in `dc8.pas` per mode. Steps: 80 (modes 1, 2, 5, 6, 9), 25 (3, 4, 7, 8), 40 (10).
- After the pattern, or at once for a mode outside 1..10: `Sound(60)`, `Delay(2)`, `NoSound`.
- Rolls: none. Called once, with mode `Random(10)+1` and delay 50, by `proc_084d`.

### proc_084d — `Intro` (`0AB6:084D`, far)
- Purpose: intro sequence. Reads: `DS:468C`, `4874`, `469e` (`sound_enabled?`), `46a1`, `46a2`, typed constants `00fb`, `0101`, `1c4e` (note_freq[1..9]), `1c60`, `1c84` (semitone_ratio[1..12]), `1c96`. Writes: `469c`, `468c`, `468d`, `4699`,
  `469e`, `46a1` (via callee), `46a2`, `4874`, `1d0f`, Crt state.
- Random rolls: `Randomize` at `0AB6:0861` and `0AB6:0C42`; `Random(10)+1` at `0AB6:088B` picks the transition mode (1..10).
- Steps: (1) copy the 4000-byte image at `0AB6:205B` to a local; transition in; wait for a key (`proc_01e4`);
  open the case file (`proc_5488`). (2) cyan background; a loop of 12 steps, of which steps 1..7 draw a box via `proc_0662`: box `i` is
  `(4i, i+1, 80-4i, 24-2i)` for `i < 8`; boxes 1–3 carry the texts ` Rada `, ` (c) `, ` 1991 `; delay `10*i` ms for `i < 8`,
  160 ms after; after each, silence 10 ms; if `DS:469E` is nonzero, a note `Round(semitone_ratio[intro_tune_notes[i]] * c3_base_freq)` Hz, `c3_base_freq = 130.8127826503478`
  with `intro_tune_notes = 1,3,5,3,5,6,5,6,8,8,5,1` and `semitone_ratio[1..12]` the semitone table (base `DS:1C84`, 2^((k-1)/12)). MAIN sets `DS:469E := 0` at `0000:5B1A`, just before calling this procedure, so the box-phase notes do not play; the banner phase sets it to 1 at `0AB6:0A4C`.
  (3) The banner `    КОММЕРСАНТЪ` slides in over 15 steps, 100 ms each, colour = step. (4) Until a key is hit, one banner
  letter at a time (index 4..15, then back to 4) is redrawn in colour `(i-4) mod 6 + 1`; delay 80 ms; for `i < 8` a note as
  in (2) with index `i-3`; at `i = 13` a note `note_freq[tune_pos] * d_ratio` Hz (`d_ratio = 1.1224620483098988`), `tune_pos` cycling 5,4,3,2,5,..., delay 40 ms.
  A counter `DS:4874` counts frames; above 499 and with the case file open it turns sound off, calls `proc_54d3`,
  and holds the counter at 500. (5) Last key read: sound is on unless it was `0xD3` (extended scan 0x53 + 0x80 = the Del key, by `proc_01e4`'s mapping). (6) Boxes close: `i = 10..1`, `(3i, i+1, 80-3i, 24-i)`, empty text; `Window(1,1,80,25)`; `Randomize`.
- UI texts: `    КОММЕРСАНТЪ` (`0AB6:083C`), ` Rada `, ` (c) `, ` 1991 ` (`DS:0108/010f/0116`).
- Timing is `Crt.Delay`-based (R7 class: 1991 hardware speed).

### proc_0c5c — `DrawCreditsAndKeyBar` (`0AB6:0C5C`, far)
- Purpose: black screen; the copyright line `Rada Ltd.` at (2,1) and `1991` at (75,1) in light grey; on row 25 (`TextBackground(15)`, which `Crt.TextBackground` reduces to its low 3 bits, i.e. light grey; red text) the key names
  ` F1`, ` F2`, ` F3`, ` F4`, ` F9`, `Esc` at columns `frame_chars[0][i]+7` with `frame_chars[0] = 1,9,18,27,40,54`; then in black the labels `-Банк `, `-Рынок `,
  `-Биржа `, `-Хозяйство `, `-Секретарь `, `-Выход ` at `frame_chars[0][i]+10`.
- In/out: none; reads typed constants only; no rolls. Glossary terms: Банк (bank), Рынок (market), Биржа (exchange).

### proc_0d4d — `InitRandomGameData` (`0AB6:0D4D`, far)
- Purpose: draws random starting values for rates, per-month price histories, per-player values and (?) birthdays (see the Mechanics list); the meaning of most of them is not known from this range (Open questions 1–3, 12). Reads `DS:4694` (players), `45e4`/`4626` tables.
  Writes the globals listed in `dc8.globals.tsv`. Calls `proc_5488`, `proc_0fd1`, `proc_12f1`, `proc_19c0`.
- Rolls (`Random(N)` returns 0..N-1): rate A `(Random(15)+7)/100`; rate B `(Random(7)+1)/100`; `DS:44CE` 200+`Random(200)`; `DS:44D4[0]` 20+`Random(20)`;
  per player `Sqr(Ln(Random*50000+50000)/3)`; per month (1..12) `land_price_history` `200+Random(200)` and `oil_price_history` `20+Random(20)` (H3-1: months, not goods; these are the land price DS:44CE and oil price DS:44D4[0] ranges, and the histories dc4 fills at 0000:4EA4);
  `DS:449E` `Random(3)+1`; `DS:4688`, `DS:468A` `Random(10)+8`; `DS:4691`, `DS:4692` `Random(50)+50`; per player `50+Random(50)`, `150+Random(150)`,
  `Random(20000)`, two draws `Random(7)+1`, `birthday_month?` `Random(12)+1`, `birthday_day?` `Random(28)+1` if that month is 2 else `Random(30)+1`.
- Formulas: `DS:44B6 = (d1 * RandomReal) / 4 + d1 / 4` with `d1 = DS:44D4[1]` (as the code computes it, `0AB6:0E65-0EA4`); `DS:44F2[p] = DS:4510[p] * DS:44CE + Random(20000) + 20000`.
- Zeroed: per month × player: `43f6`, `437e`, `401e`, `4186`, `430c`, `4348`; per player: `3ffa`, `4018`, `403b`; `3ff3[0..11]`.
- Sets `DS:4672 := 2` (the game-time divisor, DR-1 F11 a).

## Mechanics (as far as this range shows)
- The intro only decorates; its only game-visible effects seen here are `DS:469E` (zero if the key that ended the intro was `0xD3`; a guess that it means 'sound on', Open question 12) and the case-file state `DS:46A1`.
- `proc_0d4d` draws, for players `1..DS:4694`, a month `1..12` and a day `1..28` if the month is 2, else `1..30`. That they are birthdays is a guess (Open question 12); the glossary has 'birthday' (`0000:51C7`).
- Starting values are random per player and per month; their meaning belongs to the MAIN/U05D0 decompilation (DC1–DC7) that reads them.
- Constants (Real48 decoded with `tools/real48.py`): `87 0 4800` = 100.0 (twice), `90 0 4350` = 50000.0 (twice), `82 0 4000` = 3.0, `83 0 0` = 4.0 (twice), `8f 0 1c40` = 20000.0. Table values at `DS:1C4E`, `DS:1C60`, `DS:1C84`, `DS:1C96` are in `dc8.globals.tsv`.

## Open questions
1. What do `DS:4480` (0.07..0.21) and `DS:4486` (0.01..0.07) mean (a loan and a deposit rate? an inflation?). Reason: written here, read in other segments; no name from this range alone. Needs DC1–DC7 readers.
2. What are `DS:44CE`, `DS:44D4[]`, `DS:44B6`, `DS:449E`, `DS:4688`, `DS:468A`, `DS:4691`, `DS:4692`, `3ff3[]`, `3ffa`, `4018`, `4510`, `452e`, `44f2`, `4878`, `487e`, `44c2`, `44c8`, `45e4`, `4626`, `403b`? Reason: this range only fills them.
3. Closed (hunt 3 H3-1, X1): 12 is the number of months, not goods. The arrays are indexed by month (`DS:03A6` at 0000:4EA4 for `oil_price_history`, 0000:5374 for `debt_due_day`; the loop at `0AB6:0EB4` is the month loop) and 5 is the player bound (`DS:4694` is at most 5). The six month grids pack end to end for `i = 1..12`, `p = 1..5` (first used elements `DS:4042`, `DS:41AA`, `DS:4312`, `DS:434E`, `DS:438A`, `DS:4402`; each starts where the previous one ends).
4. Array extents. the six month grids (`debt_balance`, `credit_balance`, `credit_rate`, `debt_rate`, `debt_due_day`, `credit_due_day`) are indexed `base + stride*i + width*p`; the loop bounds give `i = 1..12` and `p = 1..DS:4694`, and the row stride of 5 with exact end-to-end packing for `p = 1..5` suggests up to 5 players, but where each array starts and ends in `ds` is not shown in this range. The first used elements, from `di = stride*i + width*p` at `i = p = 1`, are `DS:4042` (`401e` array), `DS:41AA` (`4186`), `DS:4312` (`430c`), `DS:434E` (`4348`), `DS:438A` (`437e`) and `DS:4402` (`43f6`); the spans in `dc8.globals.tsv` are marked as inferred. Reason: only the strides and bounds are seen here.
5. `DS:468D`, `DS:469C`: written in `Intro`, never read in this range. Reason: no reader here.
6. `proc_03a1` result stored in `[bp-0xfa3]` of `ScreenTransition` and never read. The video segment is always `B800`. Reason: likely a leftover; not provable here.
7. Is `0xD3` the Del key only through `proc_01e4`'s mapping (scan `0x53` + `0x80`)? Reason: read from `proc_01e4` (`0DB6:0200–0DB6:0219`); not tested in DOSBox.
8. Closed (hunt 3 H3-3): `DS:0178` is one table, `frame_chars`, three 6-byte styles. `U0DB6.DrawFrame` (`proc_04ab`) indexes it with stride 6 (`0DB6:04D7`, `0DB6:0502`; `0DB6:04C8`..`0DB6:04D7` (lin 0E028..0E037) is shl/mov/shl/add, x6), and this procedure reads style 0 (`0AB6:0CC2`, `0AB6:0D06`) as the F-key bar columns 1, 9, 18, 27, 40, 54.
9. The ten U0DB6 far targets are named in `dc8.calls.tsv` from reading their heads only; `proc_5488`, `54d3`, `0662`, `0fd1`, `12f1`, `03a1` keep a `?`. Their contracts are DC10–DC12's.
10. The eight Real48 immediates are the only inline ones; `Round(x)` of Real in `Sound(Round(..))` uses a Longint result truncated to Word at `Crt.Sound` (`0AB6:09A4`, `0AB6:0B4F`): not checked for overflow.
11. `str_12e1..str_1325` (`0AB6:12E1–0AB6:1326`) lie inside this range's address span but belong to `proc_1327` (DC9); not listed here. The transcription of their text is DC9's.
12. Names that are guesses from use, each still marked `?` in `dc8.pas` and `dc8.globals.tsv`: `sound_enabled?` (`DS:469E`: gates the Sound/Delay calls, set to 0 when the ending key is `0xD3`; could be another flag), (the `good_*?` and `hold_*?` names are gone: H3-1 settled them as the month histories and month grids, see Open question 3 and `re/globals.tsv`), `birthday_month?`/`birthday_day?` (`DS:467C`, `DS:4674`: month 1..12 and a day below 29 for month 2, else below 31; fits a date, no reader seen), `kind_a?`/`kind_b?` and the other `?` names in the globals table. Reason: this range only writes them, and no string or reader here names their purpose. DC1–DC7 and X1 settle them. X1 settled the ones that matter in `re/globals.tsv`: `sound_enabled?` is `sound_on` (DS:469E), `birthday_day?`/`birthday_month?` are `birthday_day`/`birthday_month` (DS:4674, DS:467E), `kind_a?`/`kind_b?` are `player_car`/`house_rooms` (DS:4879, DS:487F).
