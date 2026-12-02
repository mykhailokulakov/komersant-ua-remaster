# Bank

Capability `bank` of `spec/glossary.md` (S5.1). Source of every rule: the listing (`re/asm/0000.asm` for MAIN, `re/asm/0ab6.asm`, `re/asm/0db6.asm`), cross-checked against `re/globals.tsv` and `re/symbols.tsv` (R17). Addresses follow `standards` S5 (R13). Names follow `re/globals.tsv`; the older dc names are not used.

## Overview

The player visits the bank «Банк Ivanov & Co.» with key F1 (0000:5B7B). The bank offers two operations, each for a **term** of 1 to 11 months: the player **borrows** money (`to borrow`; the glossary's `credit`, interest «Процент под кредит») or **lends** money (`to lend`; interest «Процент под долг», glossary `interest on money lent`). Direction, fixed once for the whole spec (hunt 4 F6, `re/globals.tsv` header):

- «Вы должны» (0000:1116, glossary `you owe`) is what the player owes: `credit_total`, fed by the credit slots. It is money the player **borrowed**.
- «Вам должны» (0000:1126, glossary `owed to you`) is what the bank owes the player: `lent_total`, fed by the lending slots. `lent_total` is what the player lent («долг» in the game's sense).
- The same direction holds for the interest: `credit_rate_percent` is paid on borrowed money, `lent_rate_percent` is earned on lent money.

Money moves in whole slots, one per month in which a term ends. Interest is added once per month to every slot balance (MonthEnd), and the slot is paid back in full on the day the term ends, by the daily tick. A visit takes no game time (`spec/turn-calendar.md`). The monthly interest, the new interest percents each month and the term ends are owned here; the order in which MonthEnd runs them is `spec/turn-calendar.md` (rule 17) and the bills of the month end are `spec/taxes.md`.

## State

Keys are the first real element of each array (`re/DECOMPILING.md` Output 3, `re/globals.tsv`); the listing operand base is given where it differs. `p` is `current_player` (DS:4695, 1-based), `m` a month 1..12.

| name | key | type | meaning |
|---|---|---|---|
| lent_balance | DS:4042 | array[1..12,1..5] of Real48 (month, player) | money lent, by the month the term ends (base DS:401E + 30m + 6p) |
| credit_balance | DS:41AA | array[1..12,1..5] of Real48 | money borrowed, by the month the term ends (base DS:4186 + 30m + 6p) |
| lent_rate | DS:434E | array[1..12,1..5] of Byte | interest, percent per month, of a lending slot (base DS:4348 + 5m + p) |
| credit_rate | DS:4312 | array[1..12,1..5] of Byte | interest, percent per month, of a credit slot (base DS:430C + 5m + p) |
| lent_due_day | DS:438A | array[1..12,1..5] of Word | day of the month the term of the lending slot ends (money returned to the player); 0 = none (base DS:437E + 10m + 2p) |
| credit_due_day | DS:4402 | array[1..12,1..5] of Word | day the term of the credit slot ends (the player pays); 0 = none (base DS:43F6 + 10m + 2p) |
| lent_total | DS:4000 | array[1..5] of Real48 | owed TO the player (base DS:3FFA + 6p) |
| credit_total | DS:401E | array[1..5] of Real48 | owed BY the player (base DS:4018 + 6p) |
| credit_rate_percent | DS:4688 | Word | current interest offered for borrowing |
| lent_rate_percent | DS:468A | Word | current interest offered for lending |
| borrow_count | DS:1D0E | Byte | credits taken recently; raises the interest of borrowing |
| player_money | DS:44F8 | array[1..5] of Real48 | money (base DS:44F2 + 6p) |
| player_land | DS:4516 | array[1..5] of Real48 | acres (base DS:4510 + 6p) |
| oil_price_bc | DS:44D4 | array[0..5] of Real48 | `[1..5]` the player's rating, «BC» (printed «BC:», glossary `BC`); `[0]` is the oil price (`spec/exchange.md`) |
| amount | DS:448C | Real48 scratch | the entered amount |
| day_of_month, month, weekday | DS:03A4, DS:03A6, DS:03A2 | Word, Word, Byte | calendar |
| hospital_days_left | DS:03BE | array[1..5] of Byte | treatment days (base DS:03BD + p) |
| player_car, car_broken | DS:4879, DS:3FF4 | Byte arrays | car number of the player (0 = none); broken flag per car number |

## Rules

**Entering the bank**

1. F1 (extended key 0xBB) in the main loop calls `BankVisit` (0000:1F4C) (0000:5B7B). The table is drawn first (rule 2); a key is read after it (0000:21E2) and ESC leaves (0000:21EA).
2. The bank window is drawn with title «Банк Ivanov & Co.» (0000:1F5A). It shows the 12 slots as a table (0000:1F70-0000:21DD): a header of the months 1..6 (width 10), a row `+ ` with `lent_balance[m,p]` for m = 1..6 and a second for m = 7..12 (colour 7, width 10, 0 decimals), then a row `- ` with `credit_balance[m,p]` for m = 1..6 and m = 7..12 (colour 3), then a line of 64 underscores.
3. Gates, in this order, each ends the visit after its message (0000:21F4-0000:22C7): player in treatment (`hospital_days_left[p] > 0`, `TreatmentBlocksVisit` 0000:1D0D); `day_of_month = 1` («Простите» / «1-го числа мы не работаем с клиентами!», 0000:2208); `weekday = 7` (Sunday, 0000:2224); a holiday greeting (`HolidayGreeting` 0000:0052, 0000:2240); no car (`player_car[p] = 0`, `NoCarCannotWalkTo` 0000:1C73 with «Банка», 0000:224A); car trouble on the way: with `k = player_car[p]`, a draw `RandomReal < 0.01 / (k*k + 1)` (Real48 717A 0A3D 23D7 = 0.010000000000005116) **or** `car_broken[k] <> 0` calls `CarBreakdown` (0000:1B21, `spec/car.md`) (0000:227F-0000:22C7). The draw is made first, always.
4. The choice box «Вы хотите» / «взять [1] или дать [0] деньги под проценты?» repeats until the key is ESC, `0` or `1`; uppercase `Y` counts as `1` and uppercase `N` as `0` (set at 0000:1EA1 holds {27, 48, 49}) (0000:22CA-0000:2311). ESC leaves.

**Borrowing (key 1)**

5. Refusal: the bank refuses with «Извините» / «Мы не можем Вам помочь, Вы бедны, у Вас мало земли!» when `oil_price_bc[p] > player_land[p]` **and** `player_money[p] > 50000.0` (Real48 90 0000 4350). The compare has `player_land[p]` as first operand (0000:2345-0000:234D) and `oil_price_bc[p]` as second (0000:2327-0000:232F, popped 0000:2351-0000:2353); the `jae` at 0000:2359 skips the refusal when land >= `oil_price_bc[p]`; the money test is `RealCmp(money, 50000.0)` with `jbe` at 0000:2383. Visit ends (0000:2385-0000:2397). A player with 50000.0 money or less is never refused.
6. Amount: row 7 prompt «Какую сумму вы хотели бы взять:», `ReadRealInRange(1.0, 1.0E29)` (Real48 37E1 07D7 218F = 1.0000000000003994E29, `U0DB6.ReadRealInRange` 0DB6:02D8; a lone `.` is 0.0 and out of range, F-6). The amount is accepted when `money * 2.0 > amount`; otherwise «Это многовато!» is written and the prompt repeats (0000:23C6-0000:2457). A line `ReadRealInRange` refuses is re-read at the point saved after the prompt, in window coordinates, with the rest of that row cleared and nothing left of it drawn again: `ReadReal` saves the cursor once (WhereX/WhereY 0DB6:0243) and starts every attempt with GotoXY and ClrEol there (0DB6:025F-0DB6:0264, `jne` back at 0DB6:0255 from 0DB6:02B4); an out-of-range value beeps and goes back the same way (0DB6:0341-0DB6:0346, the point `ReadRealInRange` saved at 0DB6:02E6). While the echo stays above the bank window's last row, the prompt stays on row 7 and the table does not move. An echo that reaches the last row (in the 69-column window `Window(6, 12, 74, 20)`, 107 characters or more after this 31-column prompt, 108 after rule 11's) wraps onto it, and its Enter scrolls the window (Crt's CR LF, 1400:04D4-1400:04EF); the next attempt then starts at the same window point, on whatever the scroll moved there.
7. Effect: `money += amount`; `credit_total[p] += amount` (0000:245A-0000:24F0). Then `AskLoanTerm` (rule 8) and the slot update (rule 9).
8. `AskLoanTerm` (0000:1D4B): row 8 prompt «На какой срок [1-11 месяцев]:», `ReadIntInRange(1, 11)` (0DB6:00E9); `t := month + n`; if `t > 12` then `t := t - 12` (0000:1D55-0000:1DBA). `t` is the month in which the term ends. `ReadInt` (0DB6:0061) reads the line with `System.ValLong` (1462:1387) and keeps only the low word of the Longint (0DB6:00C5); `ReadIntInRange` compares that word as a signed Integer (0DB6:0114, 0DB6:011C), so a typed `65537` is a term of 1 month and `-65535` one of 1 month too. Every refused line beeps (0DB6:00D1, 0DB6:011F) and the entry repeats at the point saved after the prompt, in window coordinates, with the rest of that row cleared and nothing left of it drawn again (`ReadInt` WhereX/WhereY 0DB6:0070, GotoXY and ClrEol 0DB6:008C-0DB6:0091, `jne` back at 0DB6:0082 from 0DB6:00D9; out of range 0DB6:012A-0DB6:012F). A term echo that reaches the window's last row (40 characters or more after this 29-column prompt) scrolls the window as in rule 6. This is the original's behaviour, reproduced (R18).
9. Slot update, credit: the day the term ends is `credit_due_day[t,p]`; if it is 0 then `credit_due_day[t,p] := 28` when `day_of_month > 28` and `t = 2`, else `day_of_month - 1`; an existing day is kept. `credit_balance[t,p] += amount`; `credit_rate[t,p] := Lo(credit_rate_percent)` (replaces the interest of the whole slot, also of an earlier credit in it) (0000:24FB-0000:25D9). The first bank gate makes `day_of_month >= 2`, so the day is at least 1.
10. After every credit the interest offered for borrowing rises: `credit_rate_percent := credit_rate_percent + (credit_rate_percent div 2) * borrow_count + Random(borrow_count * credit_rate_percent)`, then `borrow_count += 1` (0000:25DD-0000:261C). The sums and the product are 16-bit; `Random(0)` is 0 but still advances the seed (`System.Random` 1462:0E4F, `re/decomp/rtl.md`).

**Lending (key 0)**

11. Amount: row 7 prompt «Какую сумму вы хотели бы дать:», `ReadRealInRange(1.0, 1.0E29)` (F-6 as in rule 6). Accepted when `money > amount` (strict); otherwise `NotEnoughMoney` (0000:0021, «Простите» / «У Вас нет столько денег») and the prompt repeats (0000:262A-0000:26C2). A refused line is re-read at the point saved after the prompt, with the rest of that row cleared, as in rule 6.
12. Then `AskLoanTerm`; term-end day as in rule 9 against `lent_due_day[t,p]`; `lent_balance[t,p] += amount`; `money -= amount`; `lent_total[p] += amount`; `lent_rate[t,p] := Lo(lent_rate_percent)` (0000:26C5-0000:2844). `lent_rate_percent` and `borrow_count` do not change.

**Interest, every month**

13. MonthEnd (0000:020E), after the calendar has advanced and, at the end of a year, after `NextPlayer` (0000:0AC7), for the player who is now current (0000:0B4C-0000:0E7E): `credit_total[p] := 0` and `lent_total[p] := 0`; then for each slot 1..12 with a balance above 0.0: `balance := balance + LongToReal(interest) * balance / 100.0` (interest = the slot's `credit_rate` or `lent_rate` byte), and the new balance is added to the matching total. So the interest is percent per month and the totals are recomputed here.
14. New interest offers (0000:0E81-0000:100A), with `A = oil_price_bc[p]` (the element of the current player, not the oil price at element 0; 0000:0EA0-0000:0EAC) and `m = month`: first `lent_rate_percent := Round(A/10.0 + R2 * (A/8.0) + R1 * (A/(m+2))) + 3`, with the draws in the order `R1 = RandomReal` (0000:0EB7), `R2 = RandomReal` (0000:0EF1); then `credit_rate_percent` by the same formula with fresh draws (0000:0F7D, 0000:0FB7) (Real48 constants 10.0 = 84 0000 2000, 8.0 = 84 0000 0000). If `lent_rate_percent > 40` it becomes `Random(9) + 1 + 30` (31..39) (0000:100D-0000:1021, one draw only in that case). `credit_rate_percent` has no cap. Both are Words.
15. In the same MonthEnd, `borrow_count` is halved (integer `div 2`) when above 0 (0000:0953-0000:0965); it is set to 0 once when the program starts (0000:5ADA).
16. At the start of a game, `credit_rate_percent := Random(10) + 8` then `lent_rate_percent := Random(10) + 8` (both 8..17) (0AB6:1043, 0AB6:1052); every slot of every player starts empty: balances 0.0, interest 0, term-end days 0; `lent_total[p]`, `credit_total[p]` := 0.0 (0AB6:0F27-0AB6:1012, 0AB6:10C5, 0AB6:10E6).

**Term ends, in the daily tick** (`CalendarTick` 0000:11C9, for the current player only; call order in `spec/turn-calendar.md`)

17. Credit term ends: when `credit_due_day[month,p] = day_of_month`: `money -= credit_balance[month,p]`, `credit_total[p] -= credit_balance[month,p]`, the balance and the day are cleared (the interest byte is left); if `money < 0.0` then `Bankruptcy` (0DB6:4796, `spec/bankruptcy.md`) and the tick returns (0000:1395-0000:14F3).
18. Lending term ends: when `lent_due_day[month,p] = day_of_month`: `money += lent_balance[month,p]`, `lent_total[p] -= lent_balance[month,p]`, balance and day cleared; no bankruptcy test (0000:150B-0000:1638). The balance paid is the stored balance, i.e. with the monthly interest of rule 13 included; the tick adds no interest.

**Rating oil_price_bc[p] (BC)**

19. `oil_price_bc[p]` («BC», printed «BC:» at 0000:1923-0000:1964) is set by `ComputeScore` (0DB6:1B34) once per tick (0000:120E) and at the year-end score, as `spec/high-scores.md` rules 2, 3 and 5 state. It is the current player's value as of the last tick, and it is the input of rules 5 and 14 here and of `spec/market.md` and `spec/exchange.md`.
20. At the start of a game `oil_price_bc[p] := Sqr(Ln(RandomReal * 50000.0 + 50000.0) / 3.0)` for p = 1..player_count, one draw per player (0AB6:0DF6-0AB6:0E63).

**Screens**

21. The panel lines drawn by the tick: «У Вас на счету:» with `player_money[p]`, «Вы должны     :» with `credit_total[p]`, «Вам должны    :» with `lent_total[p]` (0000:1726-0000:1799, each through `PrintStatLine` 0DB6:0F69: text colour 0, then `WriteAt` at column 37 of rows 3, 4 and 5, the amount through `FormatMoney` 0DB6:0B1E with the unit flag, rule 24; 0DB6:0F8C-0DB6:0FC8); «Итого прибыль :» with `player_money[p] - money_snapshot` (DS:447A; the same `PrintStatLine` at row 6; 0000:179E-0000:17D5), a line of 36 underscores at (36, 7) (0000:17DA), «Плата за дом :» and «Плата за землю :» at column 37, rows 8 and 9, each followed by `house_fee_rate * 100.0` or `land_fee_rate * 100.0` with `:2:1` and «%» (0000:17EA-0000:1889; `spec/taxes.md` for the rates); and in the left box «Процент под кредит:» then `credit_rate_percent` (width 4) at row 9, «Процент под долг  :» then `lent_rate_percent` (width 4) at row 10, «Подоходный налог:» (`spec/taxes.md`), «BC:» then `oil_price_bc[p]` (width 5, 0 decimals) at row 12 (0000:188E-0000:1964). The date line and the rest of the panel are `spec/turn-calendar.md` rule 8.
22. The secretary (F9, 0000:5294) says «Вам должны вернуть деньги D-числа.» when `lent_due_day[month,p] > 0` and «Вы должны вернуть деньги D-числа.» when `credit_due_day[month,p] > 0`; the whole report is `spec/turn-calendar.md` rule 28.
23. The bank can fail by chance during daily events; what happens to the money lent is `spec/events.md` E13 (05D0:266B).
24. `FormatMoney` (0DB6:0B1E; `re/symbols.tsv`) is the money format of every screen of this capability and of `spec/taxes.md` and `spec/bankruptcy.md`. `Str(|x|:6:0)` runs whether or not the unit flag is set (0DB6:0B7A); with the flag the unit word is «Гробль» when the last digit is 1, «Гробля» for 2, 3, 4 and «Гроблей» otherwise (the endings are stored as «ь », «я » and «ей», the first two with a trailing space); the teens are not treated, because the teen test at 0DB6:0C05-0DB6:0C25 is reached only when the last digit is not 1 to 4 (F-5); the sign is «-» when `x < 0.0` (0DB6:0B3C-0DB6:0C6F); below 1.0E6 the text is sign + digits + « Гробл» + word (0DB6:0C7C-0DB6:0CC1); from 1.0E6 below 1.0E9 it is `|x|/1.0E6` with 3 decimals + « млн Гроблей», from 1.0E9 « млрд» (0DB6:0CD2-0DB6:0DE9), from 1.0E12 « трлн» (0DB6:0D74-0DB6:0E8C); from 1.0E15 the text is built from `Str(x:17:-1)` of the signed amount (0DB6:0EB1-0DB6:0ECB) and `pos := Pos('E', s)` (0DB6:0ED0-0DB6:0EDA): when `pos < 10` the result is `s` + the short unit « Гроблей» (0DB6:0EE2-0DB6:0F10), otherwise `Copy(s, 1, 7) + Copy(s, pos, Length(s)) + ` the short unit (0DB6:0F12-0DB6:0F5E), so the first 7 characters and the exponent part are kept. Amounts of 1.0E15 and more are reachable (rule 6 accepts up to 1.0E29). `Str(x:17:-1)` always puts the `E` at position 14 (the sign shares the leading cell, 1462:10A1; vectors of KOM-97), so the `pos < 10` branch is dead and only `Copy(s, 1, 7) + Copy(s, 14, Length(s))` runs. Without the unit flag the unit text is empty. The teen endings are bank F-5.

## Screens and texts

Catalogue ids (`spec/catalogue`). The panel labels 0000:1116, 0000:1126, 0000:118B and 0000:119F are catalogue entries of `MAIN.proc_11c9`.

| id | address | Russian text | used by |
|---|---|---|---|
| str_0000_1d2d | 0000:1D2D | На какой срок [1-11 месяцев]: | MAIN.proc_1d4b |
| str_0000_1dc7 | 0000:1DC7 | Банк Ivanov & Co. | MAIN.proc_1f4c |
| str_0000_1dd9 | 0000:1DD9 | +  | MAIN.proc_1f4c |
| str_0000_1ddc | 0000:1DDC | -  | MAIN.proc_1f4c |
| str_0000_1ddf | 0000:1DDF | ________________________________________________________________ | MAIN.proc_1f4c |
| str_0000_1e20 | 0000:1E20 | Простите | MAIN.proc_1f4c |
| str_0000_1e29 | 0000:1E29 | 1-го числа мы не работаем с клиентами! | MAIN.proc_1f4c |
| str_0000_1e50 | 0000:1E50 | Сегодня Воскресенье! | MAIN.proc_1f4c |
| str_0000_1e65 | 0000:1E65 | Банка | MAIN.proc_1f4c |
| str_0000_1e6b | 0000:1E6B | Вы хотите | MAIN.proc_1f4c |
| str_0000_1e75 | 0000:1E75 | взять [1] или дать [0] деньги под проценты? | MAIN.proc_1f4c |
| str_0000_1ec1 | 0000:1EC1 | Извините | MAIN.proc_1f4c |
| str_0000_1eca | 0000:1ECA | Мы не можем Вам помочь, Вы бедны, у Вас мало земли! | MAIN.proc_1f4c |
| str_0000_1efe | 0000:1EFE | Какую сумму вы хотели бы взять: | MAIN.proc_1f4c |
| str_0000_1f1e | 0000:1F1E | Это многовато! | MAIN.proc_1f4c |
| str_0000_1f2d | 0000:1F2D | Какую сумму вы хотели бы дать: | MAIN.proc_1f4c |


## Random draws

| where | draw | decides | order |
|---|---|---|---|
| 0000:229F | `RandomReal < 0.01/(k*k+1)` | car trouble on the way | first, every visit that reaches it |
| 0000:25DD | `Random(borrow_count * credit_rate_percent)` | rise of the interest offered for borrowing | once per credit |
| 0000:0EB7, 0000:0EF1, 0000:0F7D, 0000:0FB7 | `RandomReal` x4 | the two new interest percents | lending first |
| 0000:1017 | `Random(9)` | lending interest above 40 becomes 31..39 | only then |
| 0AB6:1043, 0AB6:1052 | `Random(10)` x2 | starting interest | borrowing, then lending |
| 0AB6:0E06 | `RandomReal` per player | starting `oil_price_bc[p]` | players 1..n |

## Faults of the original

All are reproduced as they are (R18); none is proposed for fixing.

- F-1: fault of the original (R18), reproduced. `credit_rate` and `lent_rate` hold only the low byte of a Word interest percent (0000:25C2 `mov byte ptr [di+430C], bl`; 0000:282D). `credit_rate_percent` grows without a cap by rule 10 and has no cap in rule 14, so an interest above 255 wraps when stored.
- F-2: fault of the original (R18), reproduced. The refusal text says the player is poor and has little land, but the test needs money above 50000.0 (rule 5): a player with 50000.0 or less is never refused, a richer one is refused whenever BC exceeds his acres.
- F-3: fault of the original (R18), reproduced. A second credit into a slot replaces the slot's interest for the old balance too, and keeps the old term-end day (rule 9; 0000:24FB-0000:25D9).
- F-4: fault of the original (R18), reproduced. After a quit or a bankruptcy the date is set to 1 Jan outside the tick and the next tick makes it 2 Jan, so a term ending on 1 Jan is not tested that year (`spec/turn-calendar.md` fault 2; 0000:121C, `re/decomp/dc2.notes.md` Open question 2).
- F-5: fault of the original (R18), reproduced. `FormatMoney` (0DB6:0B1E; rule 24) does not treat the teens: the unit word follows the last digit only, so 11 gives «Гробль» and 12 gives «Гробля» (the dead teen test 0DB6:0C05-0DB6:0C25).
- F-6: fault of the original (R18), reproduced. `Val` (`System.ValReal` 1462:141B, which `ReadReal` 0DB6:0234 and `ReadRealInRange` 0DB6:02D8 use for the amounts of rules 6 and 11) accepts `.`, `-.` and `.e5` as 0.0 with `code` 0, because its digit loop needs no digit on either side of the point (core 1462:1178, at 1462:11B2 and 1462:11BC: `.` after zero integer digits, then a possibly empty fraction). An empty string, a bare sign, `1.`, `.5` behave as Pascal does (`''` and `+` are errors with codes 1 and 2; `1.` is 1.0, `.5` is 0.5). A lone `.` typed at an amount prompt gives 0.0, which `ReadRealInRange(1.0, 1.0E29)` then rejects, so the entry repeats as for any out-of-range value (`remake/domain/tests/str_val_vectors.txt`, executed from the listing, not yet recorded on the stand).

## Open questions

- OQ-1: the tick pays the slot of `month` only for the current player. Whether a term can be skipped when the clock jumps over the day it ends (a day of 31 in a 30-day month cannot arise from rule 9, since the day is `day_of_month - 1`) is not proved for every date; needs a stand run.
- OQ-2: `Round` of an amount above the Longint range stops with runtime error 207 (`re/decomp/rtl.md`). Whether any reachable slot balance gets there (huge credits compounding) is not checked.
- OQ-3: «BC» is not expanded anywhere in the listing; the name is the game's.
- OQ-4: answered: the bank failure of rule 23 also clears every money-lent slot, `lent_balance[k,p] := 0` for k = 1..12 (`spec/events.md` E13, 05D0:2883).
