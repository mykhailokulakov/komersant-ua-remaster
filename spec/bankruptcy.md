# Bankruptcy

Capability `bankruptcy` (S5.1). Written by SP1 (KOM-26) from the listing, `re/globals.tsv` and `re/decomp/dc12.pas`/`dc12.notes.md`.
Addresses as in `spec/turn-calendar.md`: `0DB6:` is the offset in U0DB6 (listing linear = offset + the base of `0DB6:0000 (lin 0DB60)`), `0000:` is MAIN. The turn order, `NextPlayer` and the quit dialog are in `turn-calendar.md`;
this file covers what happens to the player's assets and to the game when money is below zero.
Direction of the two sums (hunt 4 F6): `lent_total` (DS:4000, the bank's «долг») is money OWED TO the player, a receivable; `credit_total` (DS:401E) is money OWED BY the player.

## Overview

When a player's money is below 0.0 at a credit maturity or at the end of a day's tick, a bailiff sells the player's assets at a price cut by a random divisor of 2 or 3,
in a fixed order: car, house, oil, land. After each sale the sale stops as soon as money is above 0.0 ("collapse avoided"). If money is still not above 0.0 after the
assets, the money owed to the player is called in at 30 to 59 percent of its value; the rest is lost (rule 8). If money is still not above 0.0 the player is bankrupt: he leaves the game, and the turn goes to
the next player; if he was the last player, the game ends.

## State

| DS address | name (X1) | type | role here |
|---|---|---|---|
| DS:4695 | `current_player` | Byte | `p`, the bankrupt player |
| DS:44F8 | `player_money` | array[1..5] of Real48 | money (code base 44F2 + 6p) |
| DS:44C2 | `car_value` | Real48 (current player) | value of the car |
| DS:44C8 | `house_value` | Real48 (current player) | value of the house |
| DS:4879 | `player_car` | array[1..5] of Byte | car number, indexes `car_name` DS:1705 (code base 4878 + p) |
| DS:487F | `house_rooms` | array[1..5] of Byte | rooms of the house (code base 487E + p) |
| DS:4534 | `player_oil` | array[1..5] of Real48 | barrels (code base 452E + 6p) |
| DS:44D4 | `oil_price_bc` | array[0..5] of Real48 | element 0 is the oil price |
| DS:4516 | `player_land` | array[1..5] of Real48 | acres (code base 4510 + 6p) |
| DS:44CE | `land_price` | Real48 (per acre) | land price |
| DS:4000 | `lent_total` | array[1..5] of Real48 | owed to the player (code base 3FFA + 6p) |
| DS:4042 | `lent_balance` | array[1..12,1..5] of Real48 | the 12 monthly slots of money owed to the player (code base 401E + 0x1E*k + 6p) |
| DS:448C | `amount` | Real48 (scratch) | ratio, proceeds, percent |
| DS:46A2 | `text_scratch` | string[80] | ratio as text |
| DS:04DE | `player_out` | array[1..6] of Byte | set for a bankrupt player (code base 04DD + p) |
| DS:4694 | `player_count` | Byte | starting number of players |
| DS:468E | `scratch_c` | Byte | loop index, then the old player index |
| DS:03A3 | `year_number` | Byte | argument of the final high-score view |
| DS:03A4, DS:03A6, DS:03A8 | `day_of_month`, `month`, `year` | Word | reset or advanced after the bankruptcy |
| DS:469E | `sound_on` | Byte | gates the farewell tune |
| DS:2CBA | `screen_save` | array[0..3999] of Byte | saved screen |
| DS:1D0F | `last_key` | Byte | key returned by each box |
| DS:4552 | `play_time_origin` | LongInt | moved by each 2-second pause |

## Rules

1. `Bankruptcy` is `U0DB6.Bankruptcy` (0DB6:4796), far, no arguments, acting on `current_player`. It has four callers: the credit maturity of the tick (0000:14EE, when money is below 0.0 after the repayment, test at 0000:14E7)
   and the end of the day's tick (0000:19FC, when money is below 0.0, test at 0000:19F5); both then end the tick (`turn-calendar.md`, rule 4);
   the market (0000:318D); and an event of unit 05D0 (05D0:0BBC, (lin 068BC), after a MessageBox).
2. Box "Банкрот!" with text "Простите, но Вы прогорели! Вы должны " followed by the player's money in money format (0DB6:479C-47E8).
3. `ratio = Random(2) + 2`, that is 2.0 or 3.0 (0DB6:47F2-47F7). The box "Судебный исполнитель" shows "Будем продавать Ваше имущество по ценам в " + ratio with 2 decimals + " раз ниже существующих" (0DB6:4801-4853).
   The screen is saved (0DB6:4859). The window "Акт на продажу имущества" is drawn at (12,12)-(68,21) with text colour 0 (0DB6:4871-4886).
4. Car (0DB6:488E-4988): `car_value := Round(car_value / ratio)`; the line "1. Автомобиль " + `car_name[player_car[p]]` + " ............... " + the value is written; a 2-second wait (`WaitSeconds(2)`, 0DB6:1919);
   `player_money[p] += car_value`; `car_value := 0`. If `player_money[p] > 0.0` (0DB6:498E): rule 9 and the routine ends. A player with no car has `player_car[p] = 0` and the name is the empty string at DS:16F8 (13 zero bytes), so the line shows an empty name and the value 0.
5. House (0DB6:49BD-4AAE): `house_value := Round(house_value / ratio)`; the line "2. Дом " + `house_rooms[p]` + "-комнатный        ................ " + the value; 2-second wait (0DB6:4A52); `player_money[p] += house_value`; `house_value := 0`. If `player_money[p] > 0.0` (0DB6:4AB4): rule 9.
6. Oil (0DB6:4AB4-4D99): `unit = oil_price_bc[0] / ratio`; `proceeds = player_oil[p] * unit`; barrels to sell `n = player_oil[p]`. If `|player_money[p]| < proceeds` then `n = |player_money[p]| / unit + 1.0` and `proceeds = n * unit` (0DB6:4B6C-4BED).
   `player_oil[p] -= n`, a negative result is set to 0.0 (0DB6:4C4A-4C7E); `player_money[p] += proceeds`. The line "3. Нефть - " + n + " Баррл. по " + unit + ". Итого :" + proceeds is written, then a 2-second wait (0DB6:4D6A). If `player_money[p] > 0.0` (0DB6:4D6D): rule 9.
7. Land (0DB6:4D9C-5050): the same with `unit = land_price / ratio`, `player_land[p]`, the line "4. Земля - " + acres + " акр. по " + unit + ". Итого :" + proceeds, a 2-second wait (0DB6:5021). If `player_money[p] > 0.0` (0DB6:5024): rule 9.
8. Money owed to the player (0DB6:5053-5257): `pct = Random(30) + 30` (30 to 59, 0DB6:5053-5057) is drawn in every case; `lent_total[p] := lent_total[p] * pct / 100.0` (0DB6:5071-509D, divisor Real48 87 0 4800). If `lent_total[p] > 0.0` (0DB6:50DA-50F1):
   the line "5. Долг без " + pct with 0 decimals + " процентов - " + the amount is written (0DB6:50F6); `player_money[p] += lent_total[p]` (0DB6:5167-51C5); `lent_total[p] := 0.0` (0DB6:51C9-51E4); and for k = 1..12 the three words of `lent_balance[k, p]` are set to 0 (0DB6:51EA-5229).
   Only these balances are cleared; the amounts the player owes (`credit_total`, DS:401E, and the 12 slots at DS:41AA) are never read or written by this routine. If `player_money[p] > 0.0` (0DB6:522B-5257): rule 9.
9. Collapse avoided: box "Судебный исполнитель" / "Вам удалось избежать краха, продолжайте!" then the saved screen is restored (`U0DB6.proc_4599`, dc name `AvoidCollapse`, 0DB6:4599-45C7); the routine returns. The player stays in the game with the sales already made.
10. Otherwise (money not above 0.0 after rule 8; 0DB6:525A-53F1): a line of 48 underscores; "Итого Остаток Долга:" + `|player_money[p]|` in money format (0DB6:5276-52C3);
    if `sound_on <> 0` the farewell tune (0DB6:52C8-53BF): notes as `(octave, semitone, units)`, each unit 100 ms, then `Delay(ms)`:
    (1,5,10) 100; (1,5,10) 50; (1,5,3) 50; (1,5,7) 200; (1,8,10) 200; (1,7,3) 50; (1,7,7) 100; (1,5,3) 50; (1,5,7) 100; (1,5,3) 50; (1,5,7) 800;
    box "Прощайте " + `player_name[p]` / "Буду Рада видеть Вас в любой удобный для Вас момент!" (0DB6:53C4-53F1); the saved screen is restored (0DB6:53F7).
11. If `player_count = 1` (0DB6:540F): `ShowHighScores(year_number)` (0DB6:5416), `Window(1,1,80,25)` (0DB6:541E), `ScreenWipe` (0DB6:5430), `Halt(1)` (0DB6:5433). The game ends.
12. Otherwise (0DB6:543D-5470): `player_out[p] := 1`; `scratch_c := p`; `NextPlayer` (0DB6:5450; rules in `turn-calendar.md`, rule 18: it ends the game if every player is out);
    `month := 1`, `day_of_month := 1` (0DB6:5453, 0DB6:5459); if the new `current_player` is below `scratch_c`, `year += 1` (0DB6:545F-5468). None of the other year-end steps of `turn-calendar.md` rule 16 run here, so `year_number` is not recomputed (`turn-calendar.md`, fault 5).
13. Each 2-second wait of rules 4 to 7 (0DB6:492C, 0DB6:4A52, 0DB6:4D6A, 0DB6:5021) adds 2 to `play_time_origin`, so the bankruptcy screen does not count as play time (`turn-calendar.md`, rule 22).
14. The random draws are `Random(2)` (0DB6:47F2, rule 3) and `Random(30)` (0DB6:5053, rule 8), in that order; no `RandomReal` is drawn here.
15. A player who is bankrupt is skipped by `NextPlayer` from then on (0DB6:14AB-14D8, 0DB6:1505-1530; `turn-calendar.md`, rule 18); the values of his assets remain as left by rules 4 to 8 (the routine does not write `player_car` or `house_rooms`).
16. How the values are printed (0DB6:4796-5470; "money format" is `FormatMoney`, 0DB6:0B1E, `bank.md` rule 24, with or without its unit flag):
    box 1 (rule 2): the money with the unit (0DB6:47DB); the ratio of rule 3: `Str(ratio:1:2)`, so «2.00» or «3.00» (0DB6:4813-4824, into `text_scratch`);
    car line (rule 4): the value with the unit (0DB6:490F); house line (rule 5): `house_rooms[p]` by `Write` with width 0 (0DB6:4A11), the value with the unit (0DB6:4A35);
    oil and land lines (rules 6, 7): the barrels or acres `n` without the unit (0DB6:4CF5, 0DB6:4FAB), the unit price with the unit (0DB6:4D1A, 0DB6:4FD6), the proceeds with the unit (0DB6:4D4D, 0DB6:5004);
    the money-lent line (rule 8): `pct` by `Write(pct:2:0)` (0DB6:5114-511B), the amount with the unit (0DB6:514E); rule 10: `|player_money[p]|` with the unit (0DB6:52A9-52B3).
    The barrels and acres of rules 6 and 7 are not rounded (`|money| / unit + 1.0`); only their printed digits are.

## Screens and texts (catalogue ids)

| text | address | id |
|---|---|---|
| Банкрот! | 0DB6:45D2 | `str_0db6_45d2` |
| Простите, но Вы прогорели! Вы должны | 0DB6:45DB | `str_0db6_45db` |
| Судебный исполнитель | 0DB6:4601 | `str_0db6_4601` |
| Будем продавать Ваше имущество по ценам в / раз ниже существующих | 0DB6:4616, 0DB6:4641 | `str_0db6_4616`, `str_0db6_4641` |
| Акт на продажу имущества | 0DB6:4658 | `str_0db6_4658` |
| 1. Автомобиль / ............... | 0DB6:4671, 0DB6:4680 | `str_0db6_4671`, `str_0db6_4680` |
| 2. Дом / -комнатный ... | 0DB6:4692, 0DB6:469A | `str_0db6_4692`, `str_0db6_469a` |
| 3. Нефть - / Баррл. по / . Итого : | 0DB6:46BE, 0DB6:46CA, 0DB6:46D6 | `str_0db6_46be`, `str_0db6_46ca`, `str_0db6_46d6` |
| 4. Земля - / акр. по | 0DB6:46E0, 0DB6:46EC | `str_0db6_46e0`, `str_0db6_46ec` |
| 5. Долг без / процентов - | 0DB6:46F6, 0DB6:4703 | `str_0db6_46f6`, `str_0db6_4703` |
| 48 underscores | 0DB6:4711 | `str_0db6_4711` |
| Итого Остаток Долга: | 0DB6:4742 | `str_0db6_4742` |
| Прощайте / Буду Рада видеть Вас в любой удобный для Вас момент! | 0DB6:4757, 0DB6:4761 | `str_0db6_4757`, `str_0db6_4761` |
| Судебный исполнитель / Вам удалось избежать краха, продолжайте! | 0DB6:455B, 0DB6:4570 | `str_0db6_455b`, `str_0db6_4570` |

## Random draws

| rule | draw | decides |
|---|---|---|
| 3 | `Random(2) + 2` | price divisor 2.0 or 3.0 |
| 8 | `Random(30) + 30` | percent of the money owed to the player that is recovered |

## Faults of the original

1. The label "Долг без N процентов" (debt without N percent) is printed with the recovered amount, which is N percent of the money owed, not the remainder; the rest is simply lost, since the 12 slots are cleared whatever the percent (rule 8) (fault of the original (R18), reproduced; whether the label is meant that way is open question 3).
2. The routine does not clear `player_car` or `house_rooms`, only the values (rule 15); a player who avoids collapse keeps a car number with value 0 (fault of the original (R18), reproduced).
3. The money the player owes (DS:401E, DS:41AA) is not touched, so a bankrupt player's creditors are not paid and the amount stays in the table (fault of the original (R18), reproduced).

## Open questions

1. How a negative amount is printed by money format (`0DB6:0B1E`, `bank.md`): rule 2 shows `player_money[p]` negative and rule 10 shows its absolute value; the minus sign is not read here.
2. Whether `car_value` and `house_value` (DS:44C2, DS:44C8) hold the current player's car and house values at the moment of the call: X1 names them "current player"; the code that fills them is in `estate.md` and `car.md`.
3. The meaning for the player of "Долг без N процентов": the arithmetic of rule 8 is exact, the intended reading of the label is not settled.
4. The effect of the final `year += 1` (rule 12) when the new player index equals the old one cannot happen with two or more players left; the single-player case ends in rule 11.
