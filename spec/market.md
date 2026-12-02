# Market

Capability `market` of `spec/glossary.md` (S5.1): the «Рынок» screen where cars and houses are bought, the generation of its price lists, and the random walk of the land and oil prices. Sources and conventions as in `spec/bank.md`. The price histories and the price chart are in `spec/exchange.md`.

## Overview

F2 opens the market: a list of car models and of houses by room count, with a price for each. The lists are not fixed. They are regenerated, for the player who is current at that moment, with probability 0.7 at every month end and once per player at the start of the game; each price depends on its position in the list, on random draws and, for houses, on the player's rating `oil_price_bc[p]` (BC, `spec/bank.md` rule 19). The player buys one item; the old car or house is taken back at its stored value; an insurance offer follows. The land price and the oil price, which the exchange trades (`spec/exchange.md`), take a bounded random step at the same month ends (probability 0.75).

## State

| name | key | type | meaning |
|---|---|---|---|
| catalogue_size | DS:4693 | Byte | number of rows in the lists |
| car_price | DS:45EA | array[1..11] of Real48 | car price list (base DS:45E4 + 6i) |
| house_price | DS:462C | array[1..11] of Real48 | house price list, by rooms (base DS:4626 + 6i) |
| car_name | DS:1705 | array[1..11] of string[12] | model names, stride 13 (typed constant, `spec/ds-typed-constants.md`) |
| car_value | DS:44C2 | Real48 | stored value of the current player's car |
| house_value | DS:44C8 | Real48 | stored value of the current player's house |
| player_car | DS:4879 | array[1..5] of Byte | car number of the player, 0 = none (base DS:4878 + p) |
| house_rooms | DS:487F | array[1..5] of Byte | room count of the player's house, 0 = none (base DS:487E + p) |
| car_broken | DS:3FF4 | array[1..11] of Byte | broken flag per car number (base DS:3FF3 + i) |
| car_insured, house_insured | DS:4697, DS:4698 | Byte (0/1) | answer to the last insurance offer of that kind |
| car_insurance_percent, house_insurance_percent | DS:4691, DS:4692 | Byte | `Round(100*premium/V + 70)` of the last offer; read by events (`spec/events.md`, `spec/car.md`, `spec/estate.md`) |
| land_price | DS:44CE | Real48 | price of one acre |
| oil_price_bc | DS:44D4 | array[0..5] of Real48 | `[0]` is the oil price per barrel, `[1..5]` the player ratings, «BC» (`spec/bank.md` rule 19) |
| month | DS:03A6 | Word | 1..12 |
| player_money, hospital_days_left, weekday, current_player | DS:44F8, DS:03BE, DS:03A2, DS:4695 | | as in `spec/bank.md` |

## Rules

**The market screen** (`MarketBuyCarOrHouse` 0000:298C)

1. F2 (extended key 0xBC) calls it (0000:5B85).
2. The window «Рынок» is drawn, `DrawWindow(15, 17 - catalogue_size, 65, 22)` (0000:299B-0000:29BE), then the heading `A. Автомобили` / `D. Дома`, a line of 44 underscores, and for `i = 1 .. catalogue_size` one row: `i`, `. `, `car_name[i]`, `-`, `car_price[i]` (width 6, 0 decimals), `   I   `, `i`, `-комн. -`, `house_price[i]` (width 7, 0 decimals) (0000:29BE-0000:2AE5). Then, in text colour 4, an empty line (`WriteLn`, 0000:2AFA-0000:2B07) and the line «Выбор товара - CR, Выход без покупки - ESC» (0000:2B11).
3. The only gate is the treatment gate: `hospital_days_left[p] > 0` shows `TreatmentBlocksVisit` (0000:1D0D) and leaves (0000:2B2D). The market has no Sunday, holiday, car or breakdown gate.
4. The cursor starts on column 4 (cars), row 3 (window coordinates). Up and Down move the row within 3 .. `catalogue_size + 2`; Left and Right switch the column between 4 (cars) and 31 (houses); ESC leaves; Enter (13) chooses. The chosen item is `k = row - 2` (0000:2B41-0000:2C5D). The highlighted cell is drawn in text colour 0 on background 15 (0000:2B49-0000:2B54); the previous cell is redrawn in text colour 14 on background 1 (0000:2BFE-0000:2C5D). The cell is `car_name[row - 2]` at column 4 or «-комн. -» at column 31 (0000:2B5F-0000:2B90, 0000:2C27-0000:2C58). Every key but Esc and Enter leads back to the repaint of the lit cell (0000:2C64 to 0000:2B49); a move first redraws the cell it left. Esc leaves at once (0000:2BFB), and Enter ends the loop after the redraw of a cell left (0000:2C5D). The row stays within `3 .. max(3, catalogue_size + 2)`: Up is tested `row > 3` (unsigned, 0000:2BB0) and Down `row < catalogue_size + 2` (signed, 0000:2BBF-0000:2BD0).

**Buying a car** (column 4)

5. If `car_broken[k] <> 0`: «Механик» / «Эта машина сломана!» and leave (0000:2C7A-0000:2C8B).
6. The purchase is allowed when `car_price[k] < cash + car_value` (strict; `RealCmp`, `jb` at 0000:2CEB). Then `player_car[p] := k`, `cash := cash + car_value` (the old car at its stored value), `car_value := car_price[k]`, `cash := cash - car_value` (0000:2CA5-0000:2DCD). Otherwise `NotEnoughMoney` (0000:0021) and leave (0000:2DCF).

**Buying a house** (column 31)

7. `house_rooms[p] := k` is stored first (0000:2DE9); then the purchase is allowed when `house_price[k] < cash + house_value` (0000:2E33-0000:2E47); then `cash := cash + house_value`, `house_value := house_price[house_rooms[p]]`, `cash := cash - house_value`. Otherwise `NotEnoughMoney` and leave (0000:2F16). There is no broken test for houses.

**Insurance offer** (after either purchase; glossary `car insurance`, `house insurance`, `insurance agency`)

8. For a car, `V = car_value` (the new value); for a house, `V = house_value`. `premium := RandomReal * (V / 4.0) + V / 10.0` (Real48 4.0 = 83 0000 0000, 10.0 = 84 0000 2000) and the percent byte `Round(100.0 * premium / V + 70.0)` (87 0000 4800 and 87 0000 0C00) is stored in `car_insurance_percent` (0000:2FC0) or `house_insurance_percent` (0000:30AE) (0000:2F34-0000:2FC0, 0000:3022-0000:30AE).
9. The box «Страховое агенство» shows «Вы не хотели бы застраховать машину за » (or «...дом за ») + the premium as money + « [1- да]»; the answer is yes for key `1` or uppercase `Y` (set at 0000:2947) (0000:2FC3-0000:300F, 0000:30EC-0000:30FD). The answer is stored on every purchase of that kind: `car_insured := 0 or 1` at 0000:301C after a car purchase, `house_insured := 0 or 1` at 0000:310A after a house purchase.
10. Then, whichever kind was just bought: if `house_insured <> 0` **or** `car_insured <> 0`, `cash := cash - premium` (0000:310D-0000:3161); finally if `cash < 0.0` then `Bankruptcy` (0DB6:4796, `spec/bankruptcy.md`) (0000:3165-0000:318D). The premium charged is that of the offer just shown. The cash test runs after every purchase, charged or not (the `je` at 0000:3119 jumps to it); a purchase never leaves the cash below 0 by itself (rules 6 and 7 are strict), so only a charge reaches `Bankruptcy`. It ends a one-player game only when the collapse is not avoided: a sale that leaves the money above 0 returns to the market (`spec/bankruptcy.md` rule 9), and rule 11 is reached only after rule 10.

**Regenerating the lists** (`UpdateCarHouseMarket` 0DB6:0FD1; for the current player `p`)

11. When it runs: with probability 0.7 at every MonthEnd (`RandomReal < 0.7`, Real48 3380 3333 3333 = 0.6999999999998181, 0000:1024-0000:1039), and once for each player p = 1..player_count in the game-start loop (0AB6:1203) after that player's `player_car` and `house_rooms` have been drawn (rule 21).
12. The row count: `catalogue_size := RealRound(oil_price_bc[p] / 20.0) + 6` (Real48 20.0 = 85 0000 2000; 0DB6:0FEE-0DB6:1012); if above 11 it becomes 11 (0DB6:1015-0DB6:101C); then if `player_car[p] > catalogue_size` it is raised to `player_car[p]` (0DB6:102C-0DB6:103D), and if `house_rooms[p] > catalogue_size` it is raised to `house_rooms[p]` (0DB6:104B-0DB6:105C). It is a cap followed by two raises, not a minimum of the three. The size is stored as a Byte (`mov [4693], al` at 0DB6:1012) before the cap, so `RealRound(...) + 6` wraps modulo 256: a rating of -120 gives -6 + 6 = 0 and one of 5000 gives 250 + 6 = 256 = 0, and the cap does not apply to 0 (`size_is_a_wrapping_byte` in `remake/domain/tests/market.rs`). With no car and no house the list then has 0 rows; with them the raises lift it. So `catalogue_size` lies in 0..11 (KOM-122 F5). Whether a rating reaches such values in play is not argued here. The market screen draws a 0-row list (rule 2) and its cursor still stands on item 1 (F-5).
13. For `k = 1 .. catalogue_size`, in this order (0DB6:1065-0DB6:1272): `t := 1.0` when `k < 8`, else `t := RandomReal + 1.0` (draw 0DB6:1090); `car_price[k] := Round( (7000.0*k + Rb*((k-1)*3000.0) + (Ra*3000.0*k)/2.0) * t )` with `Ra` drawn at 0DB6:10BF and `Rb` at 0DB6:1113 (Real48 7000.0 = 8D 0000 5AC0, 3000.0 = 8C 0000 3B80, 2.0 = 82 0000 0000); `house_price[k] := Round( ((1000.0*k + Rd*((k-1)*800.0)) + Rc*800.0) * oil_price_bc[p] / 3.0 * t )` with `Rc` drawn at 0DB6:11A0 and `Rd` at 0DB6:11DA (1000.0 = 8A 0000 7A00, 800.0 = 8A 0000 4800, 3.0 = 82 0000 4000); both are stored as the integer value converted back to Real48; `car_broken[k] := 0` (0DB6:1265, in the same pass as the row's price; the loop compare is at 0DB6:126D). So rows `1..catalogue_size` get their price and `car_broken := 0` together; rows above `catalogue_size` keep both.
14. After the loop: if `player_car[p] <> 0` then `car_value := car_price[player_car[p]]`; if `house_rooms[p] <> 0` then `house_value := house_price[house_rooms[p]]` (0DB6:1275-0DB6:12E9). The player's stored values are revalued at the new quotes. Items above `catalogue_size` keep their old prices; the screen shows only `catalogue_size` rows (rule 2).

**The land and oil price walk** (`UpdateMarketPrices` 0DB6:12F1)

15. When it runs: with probability 0.75 at every MonthEnd (`RandomReal < 0.75`, Real48 0.75 = 80 0000 4000, 0000:103E-0000:1052), after rule 11's roll, and once per player in the game-start loop (0AB6:1208). Both rolls of MonthEnd are drawn whether or not the routines then run.
16. Land: `a := Random(month*20)`, `b := Random(200)`, `land_price := (b + land_price) - a`; if `land_price < 150.0` or `land_price > 800.0` (Real48 150.0 = 88 0000 1600, 800.0 = 8A 0000 4800) then `land_price := Random(200) + 200` (200..399) (0DB6:12FB-0DB6:1391). The draws are in this order: `Random(month*20)`, `Random(200)`, then `Random(200)` only on the reset.
17. Oil: `c := Random(month*2)`, `d := Random(20)`, `oil_price_bc[0] := (oil_price_bc[0] - d) + c`; if `oil_price_bc[0] < 15.0` or `oil_price_bc[0] > 60.0` (Real48 15.0 = 84 0000 7000, 60.0 = 86 0000 7000) then `oil_price_bc[0] := Random(20) + 20` (20..39) (0DB6:139C-0DB6:1435). Draw order: `Random(month*2)`, `Random(20)`, then `Random(20)` only on the reset.
18. `month * 20` and `month * 2` are 16-bit products of `month` (1..12 in play; 12 at the start of a game) (0DB6:12FB-0DB6:1301, 0DB6:139C).
19. The walk is global, not per player: every MonthEnd of every player's year may step it, so the price moves once per player-month, not once per calendar month (MonthEnd runs for each player's turn, `spec/turn-calendar.md`; 0000:103E-0000:1052).

**Starting values** (`InitRandomGameData` 0AB6:0D4D, called at 0000:5B2E)

20. `land_price := 200 + Random(200)` (0AB6:0DB4-0AB6:0DCE); `oil_price_bc[0] := 20 + Random(20)` (0AB6:0DD2-0AB6:0DEC).
21. Per player p = 1..player_count, with DS:4695 stepping p: `player_car[p] := Random(7) + 1`, `house_rooms[p] := Random(7) + 1` (0AB6:11D5-0AB6:11FF); rule 11's `UpdateCarHouseMarket`, rule 15's `UpdateMarketPrices`, then `car_value := car_price[player_car[p]]` and `house_value := house_price[house_rooms[p]]` (0AB6:1203-0AB6:1265). `car_insurance_percent` and `house_insurance_percent` start at `Random(50) + 50` (0AB6:1061, 0AB6:1070); `car_broken[0..11] := 0` (0AB6:107F-0AB6:109B).

## Screens and texts

| id | address | Russian text | used by |
|---|---|---|---|
| str_0000_284c | 0000:284C | Рынок | MAIN.proc_298c |
| str_0000_2852 | 0000:2852 | A. Автомобили                    D. Дома | MAIN.proc_298c |
| str_0000_287b | 0000:287B | ____________________________________________ | MAIN.proc_298c |
| str_0000_28a8 | 0000:28A8 | .  | MAIN.proc_298c |
| str_0000_28ab | 0000:28AB |    I    | MAIN.proc_298c |
| str_0000_28b3 | 0000:28B3 | -комн. - | MAIN.proc_298c |
| str_0000_28bc | 0000:28BC | Выбор товара - CR, Выход без покупки - ESC | MAIN.proc_298c |
| str_0000_28e7 | 0000:28E7 | Механик | MAIN.proc_298c |
| str_0000_28ef | 0000:28EF | Эта машина сломана! | MAIN.proc_298c |
| str_0000_2903 | 0000:2903 | Страховое агенство | MAIN.proc_298c |
| str_0000_2916 | 0000:2916 | Вы не хотели бы застраховать машину за  | MAIN.proc_298c |
| str_0000_293e | 0000:293E |  [1- да] | MAIN.proc_298c |
| str_0000_2967 | 0000:2967 | Вы не хотели бы застраховать дом за  | MAIN.proc_298c |
| ds_1705 | DS:1705 | ЛуАЗ-969     | MAIN.proc_298c, MAIN.proc_4399 |
| ds_1712 | DS:1712 | Москвич-412  | MAIN.proc_298c, MAIN.proc_4399 |
| ds_171f | DS:171F | Москвич-2141 | MAIN.proc_298c, MAIN.proc_4399 |
| ds_172c | DS:172C | ВАЗ-2106     | MAIN.proc_298c, MAIN.proc_4399 |
| ds_1739 | DS:1739 | ВАЗ-2109     | MAIN.proc_298c, MAIN.proc_4399 |
| ds_1746 | DS:1746 | ГАЗ-24       | MAIN.proc_298c, MAIN.proc_4399 |
| ds_1753 | DS:1753 | ГАЗ-3102     | MAIN.proc_298c, MAIN.proc_4399 |
| ds_1760 | DS:1760 | Ауди         | MAIN.proc_298c, MAIN.proc_4399 |
| ds_176d | DS:176D | Мерседесс    | MAIN.proc_298c, MAIN.proc_4399 |
| ds_177a | DS:177A | Форд         | MAIN.proc_298c, MAIN.proc_4399 |
| ds_1787 | DS:1787 | Роллс-Ройс   | MAIN.proc_298c, MAIN.proc_4399 |


The insult and refusal texts are in `spec/exchange.md`; the treatment, no-car and money messages are `MAIN.proc_1d0d`, `proc_1c73` and `proc_0021` (`spec/glossary.md` rows `doctor`, `treatment`).

## Random draws

| where | draw | decides |
|---|---|---|
| 0000:2F4E, 0000:303C | `RandomReal` | insurance premium, once per purchase |
| 0000:1024 | `RandomReal < 0.7` | list regeneration at month end |
| 0000:103E | `RandomReal < 0.75` | price walk at month end |
| 0DB6:1090 | `RandomReal` | `t`, only for `k >= 8` |
| 0DB6:10BF, 0DB6:1113 | `RandomReal` x2 | car price of row k |
| 0DB6:11A0, 0DB6:11DA | `RandomReal` x2 | house price of row k |
| 0DB6:1304, 0DB6:1317, 0DB6:137F | `Random(month*20)`, `Random(200)`, `Random(200)` | land walk |
| 0DB6:139F, 0DB6:13B2, 0DB6:141F | `Random(month*2)`, `Random(20)`, `Random(20)` | oil walk |
| 0AB6:0DB4 ff. | `Random(200)`, `Random(20)`, `Random(7)` x2, `Random(50)` x2 | starting values |

Per row k the draw order is: `t` (if `k >= 8`), `Ra`, `Rb`, `Rc`, `Rd`.

## Faults of the original

- F-1: fault of the original (R18), reproduced. The house number is stored before the affordability test (rule 7): a refused purchase leaves `house_rooms[p]` at the chosen row, while `house_value` and the cash are unchanged. The car branch stores after the test.
- F-2: fault of the original (R18), reproduced. The premium is charged whenever either insured flag is set, not only the one just answered (rule 10). The flags are written only at a purchase of their own kind (0000:301C, 0000:310A; the house flag is also cleared by events at 05D0:21ED and 05D0:2378). So a player who accepted a house insurance earlier and now buys a car and declines is still charged the premium of the car offer just shown, and likewise in the other direction; events clear the house flag only (`spec/events.md` F4 and F5). The car flag is written at every car purchase (0 on decline, 1 on accept) and is read by events at 05D0:2298 (`spec/events.md` E10, F5).
- F-3: fault of the original (R18), reproduced. The price lists (`car_price`, `house_price`, `catalogue_size`) and the stored `car_value`, `house_value` (DS:44C2, DS:44C8) are single cells shared by all players; `NextPlayer` (0DB6:148B; called at 0000:0AC7 year end, 0000:5C9D quit, 0DB6:5450 bankruptcy) writes none of them. After a year end the rebuild runs for the new player only if the roll at 0000:1024 succeeds (probability 0.7); after a quit or a bankruptcy no rebuild runs until a later month end's roll succeeds. Until then the new player sees lists computed from the previous player's `oil_price_bc[p]` and uses the previous player's `car_value` and `house_value` (trade-in, rules 6 and 7; `oil_price_bc[p]`, `spec/bank.md` rule 19; the D and A keys of `spec/exchange.md`). Even after a rebuild, rule 14 rewrites `car_value` only if `player_car[p] <> 0` and `house_value` only if `house_rooms[p] <> 0`.
- F-4: fault of the original (R18), reproduced. The row number is written with width 0 (`WriteLong` at 0000:2A35 and 0000:2AAC), so rows 10 and 11 are one column wider than rows 1 to 9, but the lit cell is written at the fixed columns 4 and 31 (0000:2B5F-0000:2B90, 0000:2C27-0000:2C58). On rows 10 and 11 the lit car name starts one column left of the row's own, over the blank after «10.», and the lit «-комн. -» starts two columns left of the row's own, over the two digits of the room count; the row's last two characters before the price stay visible after it.
- F-5: fault of the original (R18), reproduced. With `catalogue_size = 0` (rule 12) the window has a heading, the underline, a blank row and the help line, and the cursor still starts on row 3 (0000:2B41-0000:2B45): `car_name[1]` is lit on the blank row above the help line, Up and Down do not move it (Left and Right switch the column, 0000:2BD7-0000:2BF1), and Enter buys item 1 (`k = row - 2`, 0000:2C70), a car or a house whose row is not shown, at its stored price and broken flag.

## Open questions

- OQ-1 (answered from the listing, KOM-124 SPEC 30): the game-start loop runs p = 1..`player_count`: it reads DS:4694 at 0AB6:109D, its body is 0AB6:10B2..0AB6:12DA, and it exits with DS:4695 = `player_count` (0AB6:12D2-0AB6:12DD), so rule 11's rebuild runs once per player in the game, not for all five slots.
- OQ-2 (answered, KOM-250): the percent byte of rule 8 is the payout percent of that kind's policy, read by events E9 and E10; `spec/car.md` (`DS:4691`) and `spec/estate.md` (`DS:4692`) state it against the listing, and `re/globals.tsv` rows `DS:4691` and `DS:4692` are `settled`.
- OQ-3 (answered, KOM-78 r2 QUAL 12): `car_value` of a player without a car after a breakdown keeps the reduced value `CarBreakdown` wrote (`spec/car.md` C3); only a rebuild for a player with a car (rule 14), the start (rule 21) or another writer (F-3; the car's sale sets it to 0, `car.md` C5, 0000:4893; `car.md` C6) changes it, and the next purchase credits it as the old car (rule 6).
