# DC9 notes: U0AB6 `1327`..`205A` (KOM-15)

Listing `re/asm/0ab6.asm` lines 1825-2967. Addresses are `seg:offset` (offset within the segment, as in the listing's own `seg:off`); bare four-digit addresses in a routine are offsets in the segment of that routine; the listing's first column is linear (`seg*16 + offset`). Pseudo-code: `dc9.pas`.
`0AB6:205B` to the segment end is the 4000-byte screen image (DR-1 F3), not decompiled. The three procedures cover the whole range.

## Routines

### price_chart, `0AB6:1327` (`proc_1327`)
- **Purpose.** Draws one "Биржевые ведомости" (stock news) bar chart: 12 monthly prices of one commodity.
- **Inputs.** `[bp+0A]` far ptr to 12 Real48 prices; `[bp+06]` far ptr to the commodity name string (`retf 8`).
- **Outputs.** Nothing returned. Sets `DS:1D0F` (last key) from the key wait at the end (`18C5`). The caller's array is copied first (`133B-1344`) and is not changed.
- **Globals.** Read `DS:03A8` year, `DS:0564` month names, `DS:469E` sound flag, `DS:1C66` note frequency, `DS:49FE` Output. Written `DS:468C` (loop variable), `DS:1D0F`.
- **Random rolls.** None.
- **Formulas.** `mn`, `mx` = minimum, maximum of the 12 prices (start values 2000000000.0 and 0). `k = 13.0 / (mx - mn)`, `step = (mx - mn) / 13.0`. Bar height `h[i] = Round((p[i] - mn) * k) + 1`, so 1..14 rows. Left labels at odd rows `i` in 2..15 show `(15 - i) * step + mn` (width 3, 0 decimals). Tone per bar (sound on) `Sound(Round(h[i] / 12.0 * 261.6255653006956 + 1.0))`; the tone uses the height, not the price.
- **Layout.** Frame by `titled_box(6,3,75,21)`; y axis `│` x=5 y=2..16; x axis `─` y=16 x=6..64; `└` at (5,16); arrows CP866 18h at (5,2) and 1Ah at (65,16); ticks `┬` at x=5*i+2; month names (colour 2) at x=5*i+1, y=17. Bar i: face `▒▒▒` at x=5*(i-1)+6, side `█` at x=5*(i-1)+9, cap `▄` at x=5*(i-1)+9, rows counted up from y=15.
- **Timing.** Per bar: tone 80 ms, silence 50 ms (`Delay` units are ms).
- **UI texts.** "Биржевые ведомости" `12E1`; "Изменение цен на " `12F4`; " в " `1306`; " году." `130A`.

### new_year_screen, `0AB6:191C` (`proc_191c`)
- **Purpose.** The year-change screen. Called from MAIN at `0000:0972`.
- **Steps.** Save the text screen (`B800:0`, 4000 bytes); `price_chart(DS:455A, "нефть")`; `ClrScr`; `price_chart(DS:45A2, "землю")`; `year_text := Str(year+1:4)`; then:
  - if `year = 0x7CF` (1999): with sound on, three `play_note(1,5,2)` separated by `Delay(50)` and a `play_note(1,1,8)`; `message_box("Вперед", "К сияющим вершинам Бизнеса!")`; `DS:4552 += 2` (play start moves 2 s later);
  - else: `message_box("Анонимка", "С Новым " + year_text + " Годом!")`.
  Then restore the screen and `Window(2,3,79,23)`.
- **Globals.** Read `DS:03A8`, `DS:469E`, `DS:4552`; `DS:455A` and `DS:45A2` are only passed on (not read here); written `DS:46A2`, `DS:4552`, `DS:1D0F`.
- **Random rolls.** None. **Formulas.** `year + 1`, `+2` on `DS:4552` (play start time).
- **UI texts.** `18D3` "нефть", `18D9` "землю", `18DF` "Вперед", `18E6` "К сияющим вершинам Бизнеса!", `1902` "Анонимка", `190B` "С Новым ", `1914` " Годом!".

### title_and_registration, `0AB6:1C3A` (`proc_1c3a`)
- **Caller.** `0000:5B29`, right after `proc_084D` and `proc_0C5C` (`0000:5B1F`, `0000:5B24`); the `jmp 0x1c3a` at `0000:1B93` is MAIN's own label, not this procedure.
- **Purpose.** Start-up screens: credits box, the "Rada" welcome messages, sound on/off by the first key, player count 1..5, name entry for each player.
- **Credits.** Text at `1A6C`, `1A7A`, `1AA0`, `1ABD`, `1AF2`, `1B0C`, `1B1C`: "КОММЕРСАНТЪ - является не коммерческой программой, свободной для тиражирования. Будем благодарны Вам за Ваши предложения и замечания", "<<  Телефон для связи  >>", "(044) 443-01-54", "  Rada Ltd.  КИЕВ".
- **Random rolls.** One: `RandomReal < 0.05` (`1DD2`): shows "ДОБРО ПОЖАЛОВАТЬ В НЕСЧАСТНЫЙ БИЗНЕС!" (`1B33`) before the normal "ДОБРО ПОЖАЛОВАТЬ В ЧАСТНЫЙ БИЗНЕС!" (`1B59`). The second message is always shown (no else at `1DF9`).
- **Sound flag.** `sound_on := (key <> 0xD3)` from the key returned by the welcome message (`1E0B-1E18`). 0xD3 is the Del scan code plus 0x80 (`0DB6:01E4` returns scan+0x80); MAIN toggles the same flag on 0xD3 (`0000:5BBE-5BCB`).
- **Player count.** Message "Коммерсантъ" / "Количество игроков [1..5]" repeats until the key is in the set at `0AB6:1BA2` (byte 6 = 0x3E, so `'1'..'5'`); `DS:4694 := key - 0x30`.
- **Name entry** for player 1..count: box "Бюрократ" (15,10,65,16); texts "Игрок " `1BCB` + number + " Вам необходимо зарегистрироваться" `1BD2` (width 40); "Имя [10 букв] :" `1BF5`; name read at (17,2) as string[10] into `DS:4831 + 11*p`; repeated until non-empty; then "____________________________" `1C05` and name + "   Приступайте к работе" `1C22`; `Delay(1500)`.
- **Sound (flag on).** Siren `Sound(5020 - 20*i)`, i=1..250, 8 ms each; `Sound(30)` at each registration box; during name entry `Sound(10*i)` is held until a key is pressed (i = 1 for the first try, +1 for each empty entry); after the name a sweep `Sound(20040-100*i)`/`Sound(100*i)`, i=1..200, 5 ms each.
- **Globals.** `DS:469E`, `DS:468C`, `DS:1D0F`, `DS:4694`, `DS:4695`, `DS:4831`, `DS:48FE`, `DS:49FE`.
- **Calls into DC8's range.** `0AB6:0000` near call with 0x24 (`1C72`).

## Mechanics (this range)
- The year-change screen shows an oil-price and a land-price chart for the finished year, then a greeting. The year in `DS:03A8` starts at 1999 (image value 0x07CF), and 1999 is the year that has its own text (the "Вперед" message); what MAIN does with the year at `0000:0AD1` (it only sets `DS:46A0`) is outside this range (Open question 8).
- Chart scale is relative: the lowest price of the year is 1 row, the highest 14 rows.
- Sound is a per-game on/off flag; this range sets it from the key pressed on the welcome message (Del turns it off); other writers exist (Open question 9).
- At start-up there is a 5% chance of an extra "unhappy business" welcome.

## Open questions
1. `0AB6:1DE5-1DF9`: when `RandomReal < 0.05` the code shows the "НЕСЧАСТНЫЙ БИЗНЕС" message and then falls through to the normal message without an else. I read it as both being shown in that case; I did not run it. The spec author should confirm in DOSBox.
2. `DS:455A` and `DS:45A2` are named oil and land prices from the strings passed with them ("нефть", "землю") only; who fills them (monthly or yearly prices) is outside this range (DC1-DC4 read the writers).
3. `0DB6:0909` I read only to `096E`; its box layout and return value (the key into `DS:1D0F`) come from the callers here, and the argument order (caption first) from `0918-0940`.
4. `0DB6:0662` argument roles x1,y1,x2,y2 are from `06DE-06F2` (the same four bytes go to `proc_04AB`, compared with 0x4F and 0x18); not confirmed.
5. `0AB6:19F6` adds 2 to `DS:4552`. That variable is the time of day (seconds) at which the current year of play started (`0000:0A83-0ABD`, reset at every player's year end, hunt 4 F4); `0DB6:1A08` subtracts it from the current time. So the 2 s shorten the elapsed play time. Why the 1999 greeting does this (a time credit for reading, or a correction) is unknown.
6. `0AB6:1F17-1F2E`: the inner loop `Sound(10*i)` waits for a key with `i` fixed, and the outer loop (name empty) adds 1 to `i` each time, so the tone is 10, 20, 30 Hz and so on on successive empty entries. I did not check what the PC speaker or DOSBox does for frequencies below about 20 Hz.
7. `1DC4` shows `mov ax, 0x12c` with a listing string "4 F9Esc...": the listing's string guess is spurious (the immediate is 300, the Delay in `1DC8`). The same for `1DA9` (0x139C), `2043` (0x5DC). They are numbers, not text.
8. `0000:0AD1-0AEE` sets `DS:46A0` from `DS:03A8` (0 if the year is at most 2000, else 1 if the year is divisible by 5). I did not find what ends the game or reads `DS:46A0` as a limit; the range here does not show it (DC1-DC4).
9. The sound flag `DS:469E` is also cleared at `0000:5B1A` and written inside `U0AB6.proc_084D` (called at `0000:5B1F`, DC8's range), so the "decided at start-up by the first key" reading in Mechanics is only what this range shows.
10. If all 12 prices of a chart are equal, `mx - mn` is 0 and the Real48 division at `0AB6:14E5` and `0AB6:151B` is a divide by zero (runtime error 200); I did not check whether the price series can be flat.
