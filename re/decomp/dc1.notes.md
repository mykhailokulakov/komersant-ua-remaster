# DC1 notes: MAIN `0000-11c8` (KOM-7)

Pseudo-code is `re/decomp/dc1.pas`. Addresses are linear = MAIN offsets. Names are proposals (`?` = uncertain); they use the
terms of `spec/glossary.md` (bank, credit, interest on money lent, interest, income tax, mafia, house, land, oil, holiday). The range holds four
procedures (`re/procs.tsv`): `proc_0021`, `proc_0052`, `proc_0111`, `proc_020e`. The 15 string literals at listing lines 1541-1555 (`10bf-11c5`) are string
literals of `proc_11c9` (DC2); they are listed in `dc1.pas` only because they lie inside the range. Library and RTL calls
(System, Crt, U13F2) are cited from `re/decomp/rtl.md` and not renamed. Real48 immediates were decoded with
`tools/real48.py`; the second operand of a Real routine is `cx:si:di` (cx plays the role of `ax`).

## Conventions used in the three tables

- `dc1.globals.tsv`: the key is the base offset the code adds its index to, not the first real element (exceptions: `DS:0002` `holiday_greetings` and `DS:0056` `dream_phrases` are keyed at their first element; the code bases are `ffe6`/`0002` + 28*h and `002a` + 44*r): elements are `key + 6*p` (Real48), `key + 4*p`, `key + 30*slot + 6*p`, `key + 5*slot + p`, `key + 6*month`, `key + 28*(i-1)`, `key + 44*i` as the type column says. So `DS:4554`/`DS:459C` (month 1 is `455a`/`45a2`), `DS:430C`, `DS:4348`, `DS:401E`, `DS:44F2` are bases that can lie inside the previous row's address range; they are listed by the code's base.
- Addresses: in `dc1.pas` and in evidence columns, `0000:xxxx` is a MAIN offset (= linear). `SEG:xxxxx` with five hex digits after the colon (for example `0DB6:1540`, `05D0:1D35`, `0AB6:0EA9`) is the linear address printed in the left column of `re/asm/SEG.asm`; `SEG:xxxx` with four digits in the first column of `dc1.calls.tsv` is the offset in the segment. One repo-wide form is a separate proposal.
- Names: `.pas` and `.globals.tsv` use the same names. `slot` (DS:468E) is the loop index of the 12 credit and debt slots; money borrowed is `credit_*` and money lent is `debt_*` (`re/globals.tsv`, F6; glossary rows credit and interest on money lent), so "loan" is not used.

## Routines

### `0000:0021` NotEnoughMoney
- Purpose: message box "Простите / У Вас нет столько денег" (`str_0000`, `str_0009`).
- Inputs: none. Outputs: `last_key` (DS:1D0F) gets the key returned by the box. Globals written: DS:1D0F. Random: none.
- Called from the buy screens at `0000:26B9` (DC2 range) and `2dcf`, `2f16`, `3887`, `3ab8`, `3d16`, `3f52` (DC3 range).

### `0000:0052` HolidayGreeting: Boolean
- Purpose: tests the calendar for three holidays, shows a greeting box, returns whether it was a holiday.
- Reads: day DS:03A4, month DS:03A6. Writes: `holiday_index` DS:468D (0 none, 1 = 1 January, 2 = 7 January, 3 = 8 March), DS:1D0F.
- Texts: title `С праздником!` (`str_0041`); text `C ` (`str_004f`, the first character is Latin C, byte 0x43) followed by the greeting from the
  typed-constant table at DS:0002 (28-byte records): `Новым Годом!`, `Рождеством Христовым!`, `Международным Женским Днем!`.
- Random: none. Called at `0000:2240` (DC2 range) and `0000:360F` (DC3 range).

### `0000:0111` DreamBox
- Purpose: box "Дорогой <name>!" / "На эти деньги Вы сможете <phrase>".
- Reads: `current_player` DS:4695, `player_name` DS:4831 (stride 11). Writes DS:1D0F.
- Random: `RandomRange1(3)` = Random(3)+1 picks the phrase from the 44-byte records at DS:0056, DS:0082, DS:00AE:
  `купить прекрасный Кольт и 1 патрон`, `целый день кататься на трамвае`, `наконец-то плюнуть на все и сходить в музей`.
- Called at `0000:1A42` (DC2 range) after a Real comparison.

### `0000:020E` MonthEnd(static_link: Word)
Purpose: everything that happens when a player's calendar passes the last day of a month. The caller (`push bp` at `0000:1334`, `134e`, `136f`, `137c`; the calls are at `0000:1335`, `134f`, `1370`, `137d`) pushes its own bp; the word is never read. Order of work, with the player `p` = DS:4695:

1. If `month_number` (DS:03C4) is 0 (the first call after the game starts) the bills are skipped.
2. Bills for the month that ends (all amounts shown with `MoneyStr`, each in its own box):
   - Detective's fee: when `detective_hired[p]` is set and `detective_fee_due[p]` > 0: title is the detective's name (DS:487F), text
     `С Вас за прошлый месяц - <amount>`. The amount is added to the total.
   - `profit = cash[p] - money_snapshot`; then `money_snapshot := cash[p]`.
   - If profit > 0: income tax `profit * income_tax_percent / 100.0`, box `Налоговая инспекция` / `С вашего счета снимаем <tax>`.
     If `mafia_share_percent[p]` > 0: share `mafia_share_percent[p] * profit / 100.0`, box `Мафия` / `Должок <share>`.
   - Oil: `oil_stock[p] -= oil_usage`, floor 0.0 (no message).
   - Months 3, 6, 9, 12 (`month mod 3 = 0`) and `house_value > 0`: house bill. Total is increased by `house_value * house_rate`; then
     `house_rate := (Random(15)+7)/100.0` (0.07..0.21) and the box `Счет за дом` / `Вы должны <house_rate * house_value>` is shown with
     the NEW rate. So the amount charged and the amount shown differ (see Open questions 3).
   - Months 4, 8, 12 (`month mod 4 = 0`) and `land_acres[p] > 0`: land bill, the same pattern with `land_acres[p] * land_price`
     and `land_rate := (Random(7)+1)/100.0` (0.01..0.07), box `Счет за землю` / `Вы должны <...>`.
   - `cash[p] -= total` (total = detective fee + tax + mafia share + house bill + land bill).
3. Calendar: `day_of_month := 1`, `exchange_notice_shown := 0`, `month += 1`, `month_number := year_number*12 + month`; if `credit_counter` > 0 it is halved.
4. If `month = 13` (end of the player's year):
   - `YearChartsScreen` (`0AB6:191C`).
   - If `year_number` > 0: add `ElapsedSeconds` to `play_seconds[p]`; `ScoreCurrentPlayer`; `ShowHighScores(year_number-1)`;
     write the 15 records of DS:3D34 (44 bytes each) to `Comers<NN>.rec`, NN = `TwoDigits(year_number-1)`; `Window(2,3,79,23)`.
   - `session_start_seconds := hh*3600 + mm*60 + ss` from `GetTime`; `month := 1`; `NextPlayer` (changes `current_player`);
     `special_day_flag := 0`; `jubilee_year := (year > 2000) and (year mod 5 = 0)`; if `year_wrapped` then `year += 1`, then `year_wrapped := 0`;
     `year_number := year - 1999`; `LoadYearRecords(year_number-1)`; if `sound_enabled`, 11 beeps of (13-i)*100 Hz (1200 down to 200), 100 ms each.
5. For the player now current (possibly the next one): `credit_total`, `debt_total` := 0.0, then for the 12 credit and debt slots every positive
   balance grows by `rate` percent (`bal += rate*bal/100.0`) and is added to the total (credit slots: DS:4186, rates DS:430C;
   debt slots: DS:401E, rates DS:4348).
6. New monthly rates (month `m` = DS:03A6 after the change, `A = oil_price[p]`): twice `Round(A/10.0 + RandomReal*(A/8.0) + RandomReal*(A/(m+2))) + 3`;
   the first is `debt_rate_percent` (DS:468A), capped: if > 40 it becomes `Random(9)+1+30` (31..39); the second is `credit_rate_percent` (DS:4688), uncapped.
   (The original draws four `RandomReal` values in the order given in `dc1.pas`.)
7. With probability 0.7 `UpdateCarHouseMarket` (`0DB6:0FD1`); with probability 0.75 `LandPriceDrift` (`0DB6:12F1`); two independent `RandomReal` draws.
8. Price history: `land_price_history[month] := land_price`, `oil_price_history[month] := oil_price[0]`.
9. Beep: `Sound(month*100)`, `Delay(100)`, `NoSound`.

- Globals read: DS:03A3, 03a4, 03a6, 03a8, 03b1, 03c4, 04a6[p], 04c6[p], 04fb[p], 1d0e, 3d34.., 401e.., 403b[p], 4186.., 430c.., 4348.., 447a, 4480, 4486,
  449e, 44b6, 44c8, 44ce, 44d4, 44f2[p], 4510[p], 452e[p], 469e, 4695. Written: see `dc1.globals.tsv`.
- Random rolls: `Random(15)+7` (house rate), `Random(7)+1` (land rate), `RandomReal` x1 (oil usage, one of three branches) and x4 (rates), `Random(9)+1` (debt cap),
  `RandomReal` x2 (events). Oil usage: with `x = oil_price[p]/D`, `oil_usage := x + RandomReal*x`, D = 2.0 in months 1, 2, 11, 12, D = 3.0 in months 3 and 10, D = 4.0 in months 4..9;
  the value is computed after it was used, so it takes effect at the next month end.

## Mechanics (what DC1 found)

- Calendar: initial date is 31 December 1999 (DS:03A4 = 31, 03a6 = 12, 03a8 = 1999, typed constants); `year_number = year - 1999`.
- First `MonthEnd` call (`month_number = 0`; `proc_11c9` is called at `0000:5B51` inside MAIN's loop and is itself a tick loop, so this is the first tick that passes the clock test (`1a45-1a4e`, back to `11d8`)): the bills are skipped (`021d` jumps to `0933`), then everything else runs:
  `day_of_month := 1`, `month := 13`, `month_number := 0*12 + 13 = 13`, `credit_counter` stays 0; the year-end branch (`0968`): `YearChartsScreen` (`0972`), no score or file
  (`year_number = 0`), `GetTime` into `session_start_seconds`, `month := 1`, `NextPlayer` (`0ac7`), `special_day_flag := 0`, `jubilee_year := 0` (year 1999),
  then `year := year + 1` only if `NextPlayer` set `year_wrapped` (it writes DS:03B1 at `0DB6:1540` before `0af1` reads it, so the typed initial value 1 is not used). Outcome: the setup loops of `U0AB6.proc_0d4d` (`0AB6:0E02`, `0AB6:0F3C`, `0AB6:10B2`) leave `current_player` at the last player, `NextPlayer` wraps to player 1, `year_wrapped` = 1, so `year` becomes 2000 and `year_number` 1;
  `year_number := year - 1999`, `LoadYearRecords(year_number-1)` (`0b0a`; the argument pushed is 0xffff if `year_number` is 0), the 11 beeps if `sound_enabled`.
  Then, as in every call, `0b4c-10bc` run: totals cleared, interest loops (all balances are 0 at this point), the four `RandomReal` draws for the two rates (`0eb7`, `0ef1`, `0f7d`, `0fb7`),
  `Random(9)` at `1017` if the debt rate exceeds 40, the `RandomReal` draws for the 0.7 `UpdateCarHouseMarket` and 0.75 `LandPriceDrift` tests (`1024-1052`), the January entries of both
  price histories (`1057-1099`) and the month beep. A seeded replay depends on this order of draws and also on the draws inside `Random(9)` (`19c0`), the `UpdateCarHouseMarket` loop (`0DB6:1074-10A4`) and `LandPriceDrift` (`0DB6:1304`, `0DB6:1317`, replacement draw `0DB6:1347-1391`) when those run.
- Players play in turn: `NextPlayer` runs at the end of each player's year, and the calendar year advances only when the turn order wraps (`year_wrapped`).
- Monthly bills: the hired detective's monthly fee, income tax on the month's cash increase, mafia share of that increase, quarterly house bill (months 3, 6, 9, 12),
  land bill (months 4, 8, 12). Rates for house and land are redrawn each time a bill is raised and used for the NEXT bill; the first values come from `U0AB6.proc_0d4d` (`house_rate` at `0AB6:0D80`, `land_rate` at `0AB6:0DA9`, called from MAIN `0000:5B2E` before the game loop); both are single globals, not per player.
- Credit and debt balances (12 slots per player) grow by their own percent each month; the rates are re-rolled from the oil price every month.
- A holiday greeting is shown on 1 January, 7 January and 8 March.
- End of a player's year writes the 15-record high-score file `Comers<NN>.rec` (NN = `year_number-1`, two digits) after showing the table.

## Open questions

1. `DS:44D4` (evidence for X1). In this range: 12 indexed reads with the index byte DS:4695 (p), address 6*p + 44d4/44d6/44d8, at `055f`, `0599`, `05e0`, `061b`, `0658`, `0692`, `0ea0`, `0ed6`, `0f10`, `0f66`, `0f9c`, `0fd6`;
   one direct element-0 read at `107a-1081`, copied to DS:4554 + 6*month at `1091-1099`; no writes. So here element 0 is the price the history records, and the element indexed by the current player is what the oil usage and the interest-rate draws use.
   Outside the range: `0AB6:0DE5` sets element 0 := Random(20)+20, `0AB6:0E51` sets elements 1..DS:4694 from Sqr(Ln(RandomReal*50000.0+50000.0)/3.0), `0AB6:0E6A` reads element 1. Players are 1-based, so element 0 is never a player.
   This range does not settle whether element 0 is a market price and 1..n are per-player prices; X1 decides with DC3, DC4 and DC10.
2. `DS:44C8`: three direct reads (`06cf`, `06ea`, `0753`), no index, no write in this range; it is multiplied by `house_rate` and tested `> 0.0`: it may be a market price or the current player's house value. Not decided from this range.
3. The house and land charges added to `total` use the rate drawn at the previous bill (`DS:4480`, `DS:4486`); the box shows the new rate times the same base. Whether this is
   intended (the box announces the next bill) cannot be decided from this range; the remake must reproduce it or record a departure.
4. `oil_usage` (DS:44B6) is read at `04be` before it is stored at `05b9`, `063c`, `06b2`, so every month uses the previous month's roll. Its first value is not zero: `U0AB6.proc_0d4d` writes it at `0AB6:0EA9` (RandomReal*oil_price[1]/4.0 + oil_price[1]/4.0), called from MAIN `0000:5B2E` before the game loop.
5. `credit_counter?` (DS:1D0E): incremented at `0000:261C` in the credit routine (DC3), zeroed at `0000:5ADA`, halved here. Name from use only; the credit routine's reading will settle it.
6. `credit_total` / `debt_total`: settled (F6, hunt 4; `re/globals.tsv`): `debt_total` (DS:3FFA, a[1] at DS:4000) is the money the player LENDS, a receivable, printed «Вам должны» (0000:1126); `credit_total` (DS:4018, a[1] at DS:401E) is the own borrowing of the player, printed «Вы должны» (0000:1116). The bank's «долг» is the lending side (0000:119F, rate DS:468A).
7. `detective_hired` (DS:04FB) and `detective_fee_due` (DS:04A6): the only writers are in U05D0 (`05D0:1D35`, `05D0:1EA4`); DC5 (05D0:1EA4) confirms it is the hired detective (F1, hunt 4).
8. `income_tax_percent` (DS:449E) is assigned from byte `DS:468D` at `05D0:25F9` (the same byte that holds `holiday_index` here); whether that is a reuse of the byte or a different
   meaning is for DC5-DC7.
9. `jubilee_year` (DS:46A0) and `special_day_flag` (DS:469F) are named from the single test in U05D0; their effect is outside this range.
10. The strings `str_004f` (`C `) and `str_10bf` (`Cчет за лечение`) begin with Latin `C` (0x43), not Cyrillic `С`; translation (TR1-TR4) should keep this in mind. The remake may normalise it (R7 does not cover this; ask the owner).
11. Bodies of `0DB6:1EF8`, `40cb`, `1783`, `0fd1`, `12f1`, `0b1e` and `0AB6:191C` were read only as far as the call contracts in `dc1.calls.tsv`; names with `?` there are proposals pending DC10-DC12, DC9 and X1.
