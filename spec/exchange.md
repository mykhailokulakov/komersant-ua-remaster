# Exchange

Capability `exchange` of `spec/glossary.md` (S5.1): buying and selling land (Z) and oil (N) at the «Биржа», the broker's refusal of service and panic, the price histories and the year-end price chart «Биржевые ведомости». The price generation (walk and lists) is `spec/market.md`. Sources and conventions as in `spec/bank.md`.

## Overview

Two screens trade on the exchange (glossary `to buy`, `to sell`). F3 (`ExchangeBuy`, 0000:33A2) shows the month-by-month land and oil price table and buys land or oil. F4 (0000:4399, «Ваша Собственность») shows what the player owns and sells; its keys N and Z trade oil and land through the same exchange rules, its keys D and A sell the house and the car with no exchange rule (rule 22). Both screens share the closed flag `exchange_closed_this_month` and the same price panic: an order that is large against what the money can buy (or against what the player owns) may swing the price, and the player may refuse the order at the new price. At the end of each player's year a bar chart of the 12 monthly prices is shown (rules 26-30).

## State

| name | key | type | meaning |
|---|---|---|---|
| land_price | DS:44CE | Real48 | price per acre |
| land_price_history | DS:45A2 | array[1..12] of Real48 | price entry per month (base DS:459C + 6m) |
| oil_price_history | DS:455A | array[1..12] of Real48 | price entry per month (base DS:4554 + 6m) |
| player_land, player_oil | DS:4516, DS:4534 | array[1..5] of Real48 | acres, barrels (bases DS:4510, DS:452E) |
| land_bought, oil_bought | DS:03F8, DS:0416 | array[1..5] of Real48 | amounts bought (bases DS:03F2, DS:0410) |
| land_sold, oil_sold | DS:0434, DS:0452 | array[1..5] of Real48 | amounts sold (bases DS:042E, DS:044C) |
| land_result, oil_result | DS:0470, DS:048E | array[1..5] of Real48 | money result: minus the cost of a purchase, plus the proceeds of a sale (bases DS:046A, DS:0488) |
| exchange_closed_this_month | DS:469B | Byte | 1 = no trading until the month changes |
| msg_text | DS:47EA | string[80] | the last closing reason text; written only at 0000:3706 |
| closure_reason | DS:152C | array[1..10] of string[45] | reasons after «У нас », stride 46 (base DS:14FE + 46i) |
| poor_car_insult | DS:018E | array[1..5] of string[47] | refusal lines, stride 48 (base DS:015E + 48i) |
| oil_price_bc | DS:44D4 | array[0..5] of Real48 | `[0]` the oil price per barrel; `[1..5]` the player rating «BC» (`spec/bank.md` rule 19) |
| trade_threshold, amount | DS:44BC, DS:448C | Real48 scratch | panic threshold or factor; the entered quantity |
| text_scratch | DS:46A2 | string[80] | the factor printed by `Str(f:1:2)` |
| player_car, car_broken, hospital_days_left, weekday, month, player_money | | | as in `spec/market.md` and `spec/bank.md` |

## Rules

**Entry and gates, buying** (`ExchangeBuy` 0000:33A2)

1. F3 (extended key 0xBD) calls it (0000:5B8F). The window «Биржа» is drawn, `DrawWindow(7, 9, 73, 20)` (0000:33B1-33C2), then `ClrScr`; the header numbers 1..12 (width 5) in colour 0; in colour 7, a row of «  » + `Round(land_price_history[i])` and a row of «  » + `Round(oil_price_history[i])` for `i = 1 .. month` (width 5; `month` DS:03A6); a line of 52 underscores; then, in colour 14, «Z. Земля   -  » + `Round(land_price)` (width 5) + « за акр» and «N. Нефть   -  » + `Round(oil_price_bc[0])` (width 5) + «,  за баррель», and an empty line (0000:33C7-0000:35D5). All of it is drawn before gate (a) of rule 2.
2. Gates, in this order, each ends the visit after its message (0000:35DF-0000:37A6): (a) treatment: `hospital_days_left[p] > 0` (`TreatmentBlocksVisit` 0000:1D0D); (b) `weekday = 7`: «Простите» / «Сегодня Воскресенье!»; (c) a holiday greeting (`HolidayGreeting` 0000:0052); (d) the broker's wealth test (rule 3); (e) random closing (rule 4); (f) no car: `NoCarCannotWalkTo` with «Биржи» (0000:3729); (g) car trouble on the way: `RandomReal < 0.01 / (c*c + 1)` (Real48 717A 0A3D 23D7 = 0.010000000000005116) with `c = player_car[p]`, **or** `car_broken[c] <> 0`, then `CarBreakdown` (0000:1B21, `spec/car.md`) (0000:3742-0000:37A6); the draw is made first.
3. The broker's wealth test (the name is this spec's; the game has no label): `t := Round(oil_price_bc[p] / 38.0 - 1.0)` as a Longint (Real48 38.0 = 86 0000 1800, 1.0 = 81 0000 0000); the player is refused when `player_car[p] < t` (signed Longint compare, 0000:3665-0000:366D) **and** `oil_price_bc[p] / 38.0 - 1.0 < 8.0` (Real48 84 0000 0000, `jae` skip at 0000:36AF). The refusal of service is `BrokerRefusal` (rule 21); it ends the visit (0000:3619-0000:36B6). It comes before the no-car gate, so a rich player without a car is refused here, not told to walk. The refusal needs `Round(oil_price_bc[p]/38 - 1) > player_car[p]` and `oil_price_bc[p] < 342`, i.e. about `oil_price_bc[p] >= 38 * (player_car[p] + 1.5)`: only a player whose rating is high for his car (reasoned from the formula, Open question OQ-1).
4. Random closing: `RandomReal < 0.08` (Real48 717D 0A3D 23D7 = 0.08000000000004093) **or** `exchange_closed_this_month <> 0` closes the exchange: the draw is made first, always (0000:36B9-0000:36CE). The reason is «У нас » + `closure_reason[Random(10) + 1]` (`RandomRange1(10)`, 0DB6:19C0), stored into `msg_text` (`StrStore` maxlen 80, 0000:3706) before the box, shown under «Просим прощения»; `exchange_closed_this_month := 1` after the box's key (0000:3721); the visit ends (0000:36D5-0000:3726). A set flag therefore always closes the exchange with a fresh reason.
5. The key loop accepts ESC, `Z`, `z`, `N`, `n` (set at 0000:32AF), anything else is ignored; the hint line «ESC - выход без покупки; Z, N - покупка» is written only after gate (g) passes (0000:37A9-0000:37C0), then the keys are read (0000:37C5-0000:37DD). ESC leaves. On a Ukrainian layout the remake also takes Я, я, Т and т as Z, z, N and n (R49 item 4, `spec/departures.md`).

**Buying land (Z)**

6. «Сколько акров:» then `ReadRealInRange(1.0, 9.99999999999859E26)` (Real48 F4DA 8F27 4ECB) into `amount` (0000:37F5-0000:3827). `cost := land_price * amount`; if `player_money[p] < cost` then `NotEnoughMoney` (0000:0021) and leave (0000:3837-0000:3887). Departure: 0, an empty line or Esc cancels back to the key loop ([R69](departures.md#amount-prompts-can-be-cancelled-r69)).
7. Panic test: `T := (cash / land_price / 2.0) * R + (cash / land_price) / 2.0` with `R = RandomReal` (0000:38B7-0000:3916; T lies between half and all of what the cash buys). Panic when `amount > T` **and** `Random(10000) + 2000 < amount` (the second draw only when the first test holds; 0000:393D-0000:396B). Without panic the purchase goes ahead (rule 9).
8. Panic: «Брокер» / «Такая крупная покупка вызвала панику на бирже!»; `f := RandomReal * 2.099999999998545 + 2.0` (Real48 6682 6666 0666 and 82 0000 0000; the value 2.1 is stored with this tail, 0000:3982-0000:399C); `land_price := land_price * f`; `land_price_history[month] := land_price`; «Брокер» / «Цена на землю подскочила в » + `Str(f:1:2)` + « раза до » + the new price as money (0000:39C9-0000:3A60); `cost := land_price * amount`; if `cash < cost` then `NotEnoughMoney` and the answer is forced to `'0'` (0000:3AB1-0000:3AC0); else the box «Будете покупать? [1 - Да]» (0000:3ACC). If the answer is not `1` or uppercase `Y` (set at 0000:3354): `BrokerCalmPanic` (rule 20), `land_price := land_price / 2.0`, the history entry the same, and the visit ends without a purchase (0000:3AE4-0000:3B2C). The price therefore ends at `old_price * f / 2`, which is above the old price (2.0 <= f < 4.1). Order against the boxes: the factor is drawn after the key of the panic box (0000:397A, then 0000:3982); the price and the history entry are written before the box that tells them (0000:39EA-3A14, box 0000:3A60); the cost is recomputed after it (0000:3A7F); the halving comes after `BrokerCalmPanic` returns (0000:3AE7-3B28). The money is almost never enough at the panic price: `amount > T >= cash / land_price / 2` and `f >= 2.0` give `cost > cash`, so the forced `'0'` is the normal path; the question is asked only at a Real48 rounding edge with both `RandomReal`s 0 (for example cash 3405055, price 554, amount `8c f9 24 78 12 40`, one unit above T: the cost at 1108 equals the cash; found with `remake/domain/tests/gen/rtl_emu.py`, KOM-251).
9. Purchase: `cash := cash - amount * land_price`; `player_land[p] += amount`; `land_bought[p] += amount`; `land_result[p] := land_result[p] - cost` (0000:3B2F-0000:3C76; `cost` is the last computed value, equal to `amount * land_price` on every path that reaches here: `RealMul`'s operand order did not change the bytes in 3000 random pairs run through `rtl_emu.py`, so rules 9 and 13 are one rule). An accepted panic price stays in `land_price` and in the history entry.

**Buying oil (N)**

10. «Сколько баррелей:» then `ReadRealInRange(1.0, 1.0000000000007597E28)` (Real48 F9DE 3978 013F); `cost := oil_price_bc[0] * amount`; `cash < cost`: `NotEnoughMoney` and leave (0000:3C84-0000:3D19). Departure: 0, an empty line or Esc cancels back to the key loop ([R69](departures.md#amount-prompts-can-be-cancelled-r69)).
11. Panic test: `T` as in rule 7 with `oil_price_bc[0]` (draw 0000:3D5A); panic when `amount > T` **and** `RandomReal * 500000.0 + 100000.0 < amount` (Real48 93 0000 7424, 91 0000 4350; the second draw at 0000:3DD6 only when the first test holds) (0000:3D1F-0000:3E06).
12. Panic: the same message; `f := RandomReal * 3.0 + 2.0` (Real48 82 0000 4000, 82 0000 0000; 2.0 <= f < 5.0, draw 0000:3E1D); `oil_price_bc[0] := oil_price_bc[0] * f`, `oil_price_history[month]` the same; «Цена на нефть подскочила в » + `Str(f:1:2)` + « раза до » + money; then as rule 8: forced `'0'` when the cash is short, else «Будете покупать? [1 - Да]»; a refusal gives `BrokerCalmPanic`, `oil_price_bc[0] := oil_price_bc[0] / 2.0`, the history entry the same, no purchase (0000:3E15-0000:3FC6). The order against the boxes and the money short at the panic price are as in rule 8 (factor 0000:3E1D after the box at 0000:3E15; price and history 0000:3E84-3EAE before the box at 0000:3EFA; halving 0000:3F81-3FC2).
13. Purchase: `cash := cash - amount * oil_price_bc[0]`; `player_oil[p] += amount`; `oil_bought[p] += amount`; `oil_result[p] := oil_result[p] - amount * oil_price_bc[0]` (0000:3FC9-0000:4129).

**Selling** (0000:4399)

14. F4 (extended key 0xBE) calls it (0000:5B99). The window «Ваша Собственность» (0000:43A8) lists: the heading «      Наименование            Цена», a rule of 31 underscores, `D. Дом ` + rooms + «-комнатный        » + the house value when `house_rooms[p] <> 0` and the stored house value is not 0.0; `A. Автомобиль ` + model name + the car value when `player_car[p] <> 0` and the stored car value is not 0.0; `Z. Земли       -       ` + acres + « акров»; `N. Нефть       -       ` + barrels + « баррелей»; the hint «ESC - выход без продажи; D, A, Z, N - продажа» (0000:43C3-0000:460A). Amounts are shown through `FormatMoney` with 0 decimals for acres and barrels.
15. The key loop accepts ESC, `A`, `D`, `N`, `Z` in either case (set at 0000:421C); ESC leaves (0000:460F-0000:462E). Keys N and Z first run the exchange gates (rule 16); D and A skip them.
16. Gates for N and Z, in this order (0000:4631-0000:47C2): treatment (`hospital_days_left[p] > 0`, 0000:1D0D); `exchange_closed_this_month <> 0`: «Биржа» / «Приходите в другой раз! » + `msg_text`; `weekday = 7`: «Биржа» / «Сегодня воскресенье»; no car (`NoCarCannotWalkTo` «Биржи»); car trouble (`RandomReal < 0.01/(n*n+1)` or `car_broken[n] <> 0`, then `CarBreakdown`; draw first, 0000:46DE-0000:4722); the wealth test of rule 3 (0000:4725-0000:47C2). There is no holiday gate and no random closing on this screen.
17. Z: «Сколько акров:», `ReadRealInRange(1.0, 9.99999999999859E26)`; if `player_land[p] < amount`: «Простите» / «У вас нет столько земли» and leave (0000:48B4-0000:4941). Departure: 0, an empty line or Esc cancels back to the key loop ([R69](departures.md#amount-prompts-can-be-cancelled-r69)).
18. Sale panic, land: `L := (player_land[p] / 2.0) * RandomReal + player_land[p] / 2.0`, computed as `RealAdd(h/2, RealMul(R, h/2))` with `R` always drawn once the amount is held (draw 0000:496E; the `RealDiv` before it is at 0000:4966); panic when `amount > L` **and** `RandomReal * 8100.0 + 2000.0 < amount` (Real48 8D 0000 7D20, 8B 0000 7A00; second draw 0000:49D4, only when the first test holds). Panic: «Брокер» / «Такая крупная продажа вызвала панику на бирже!»; `f := RandomReal * 3.0 + 2.0` (2.0 <= f < 5.0, draw 0000:4A1B); `land_price := land_price / f`, history entry the same; «Цена на землю упала в » + `Str(f:1:2)` + « раза до » + money; the box «Будете продавать?  [1 - да]»; an answer other than `1` or `Y` (set at 0000:4338) gives `BrokerCalmPanic`, `land_price := land_price * 2.0`, the history entry the same, and the visit ends without a sale (0000:4949-0000:4B62). The price then ends at `2 * old_price / f`, at or below the old price (equal only at f = 2.0). Order against the boxes: the factor is drawn after the key of the panic box (0000:4A13, then 0000:4A1B); the price and the history entry are written before the box that tells them (0000:4A75-4AA4, box 0000:4AF0); the doubling comes after `BrokerCalmPanic` returns (0000:4B1D-4B5E). There is no money check after the panic: the question is asked every time, at 0000:4AF8-4B07 for land and 0000:4F0C-4F1B for oil (the two call sites of `str_0000_431c`), and both answers are normal paths: `1` or `Y` sells at `old_price / f` (rule 19), any other answer leaves `2 * old_price / f` and closes the exchange for the month (rule 20, F-1). A panic needs `amount > L >= player_land[p] / 2` and `amount > 2000` (oil: `amount > 100000`), so only a player holding more than 2000 acres (100000 barrels) who sells more than half of it can meet one (reasoned from the formulas; KOM-254).
19. Sale: `cash := cash + amount * land_price`; `player_land[p] -= amount`; `land_sold[p] += amount`; `land_result[p] += amount * land_price` (0000:4B65-0000:4CC5). Oil (N): «Сколько баррелей:», `ReadRealInRange(1.0, 1.0000000000007597E28)` (departure: 0, an empty line or Esc cancels, [R69](departures.md#amount-prompts-can-be-cancelled-r69)), «Простите» / «У вас нет столько нефти»; `L` with `player_oil[p]`; second test `RandomReal * 500000.0 + 100000.0 < amount` (Real48 93 0000 7424, 91 0000 4350); panic `f := RandomReal * 3.0 + 2.0`; `oil_price_bc[0] := oil_price_bc[0] / f`; «Цена на нефть упала в »; the same order against the boxes (factor 0000:4E2F after the box at 0000:4E27; price and history 0000:4E89-4EB8 before the box at 0000:4F04; the question at 0000:4F0C-4F1B) and the same refusal handling with `oil_price_bc[0] * 2.0`; sale `cash += amount * oil_price_bc[0]`, `player_oil[p] -= amount`, `oil_sold[p] += amount`, `oil_result[p] += amount * oil_price_bc[0]` (0000:4CC8-0000:50D5, panic 0000:4DCA-0000:4F76).
20. `BrokerCalmPanic` (0000:31B5): «Брокер» / «Паника немного утихла», then, after the box's key, `exchange_closed_this_month := 1` (box 0000:31C9, flag 0000:31D1). Callers: 0000:3AE4, 0000:3F7E (refused purchase at the panic price), 0000:4B1A, 0000:4F2E (refused sale at the panic price). The flag is cleared only at the month change in MonthEnd (0000:0939, `spec/turn-calendar.md`); it is set only here and at 0000:3721 (rule 4). An accepted panic, the treatment, Sunday, holiday, wealth, no-car and breakdown exits do not set it.
21. `BrokerRefusal` (0DB6:15E3): `roll := Random(5) + 1` (`RandomRange1`, 0DB6:19C0; 1..5); for `roll = 3` the player's car name (`car_name[player_car[p]]`, string[12], trailing blanks kept) is appended, else nothing; the box «СЭР!» shows `poor_car_insult[roll]` + that name (0DB6:15F2-0DB6:165E); then the box «Биржа» / «К глубокому сожалению мы не можем ВАС обслужить!» (0DB6:166F). Callers: 0000:36B1 and 0000:47BD. The five lines: 1 «С Вашими деньгами и на такой машине?!», 2 «ВЫ не могли бы еще приехать на велосипеде!», 3 «Простите, у нас серьезные клиенты. А тут Ваш » + car name, 4 «Может Вы ищете автомобильное кладбише?», 5 «Экономить на машине в Вашем положении СМЕШНО!!!» (`spec/catalogue` ds_018e..ds_024e).

**D and A on the selling screen**

22. D (house) and A (car) are sold with no check at all (0000:47C5-0000:48B1); they bypass every exchange gate of rule 16. Their effects belong to the estate and car capabilities, `spec/estate.md` and `spec/car.md`.

**Histories**

23. At every MonthEnd, after the interest and market steps, `land_price_history[month] := land_price` (0000:1057-0000:1076) and `oil_price_history[month] := oil_price_bc[0]` (0000:107A-0000:1099); a panic in rules 8, 12, 18 or 19 overwrites the entry of the current month as shown there. MonthEnd order: `spec/turn-calendar.md`.
24. At the start of a game each month i = 1..12 gets `land_price_history[i] := 200 + Random(200)` then `oil_price_history[i] := 20 + Random(20)`, in that order per month (0AB6:0EBF-0AB6:0F23); the histories are not cleared at a new year, so an entry keeps last year's value until its month comes round.
25. The table of rule 1 prints only months 1..`month` (0000:343A, 0000:34BD).

**Price chart** (`PriceChart` 0AB6:1327; names: `price_chart` in `re/decomp/dc9.pas`)

26. Call: `NewYearScreen` (0AB6:191C) saves the screen, then calls the chart with `oil_price_history` and the name «нефть» (0AB6:194F), clears the screen, calls it with `land_price_history` and «землю» (0AB6:1962); the year screen runs in MonthEnd's year-end branch (0000:0972, `spec/turn-calendar.md`) and once at the start of play.
27. Arguments: a far pointer to 12 Real48 prices (copied to a local array, 0AB6:133B-0AB6:1344) and the commodity name. A box «Биржевые ведомости» (6, 3, 75, 21) is drawn; the line «Изменение цен на » + name + « в » is right-aligned in 40 columns, followed by the year `DS:03A8` and « году.» (0AB6:135D-0AB6:13DE).
28. Scale: `mn := 2000000000.0` and `mx := 0` (Real48 9F 2800 6E6B), then the minimum and maximum of the 12 prices; `k := 13.0 / (mx - mn)` and `step := (mx - mn) / 13.0` (Real48 13.0 = 84 0000 5000); the bar height of month i is `Round((p[i] - mn) * k) + 1`, so 1 to 14 rows (0AB6:13E3-0AB6:15A4). The y axis labels at the odd rows `i` in 3..15 show `(15 - i) * step + mn` (width 3, 0 decimals) (0AB6:1651-0AB6:16D9).
29. Drawing (colours and positions, 0AB6:15A6-0AB6:18B6): y axis `│` at column 5, rows 2..16; x axis `─` at row 16, columns 6..64; `└` at (5,16); arrows CP866 18h at (5,2) and 1Ah at (65,16); month ticks `┬` at columns `5*i + 2`; month names (colour 2) at `5*i + 1`, row 17; bar i: face `▒▒▒` at column `(i-1)*5 + 6`, side `█` and cap `▄` at column `(i-1)*5 + 9`, rows counted up from row 15.
30. Sound and wait: for each bar, with sound on (`sound_on` DS:469E), `Sound(Round(h / 12.0 * 261.6255653006956 + 1.0))` (DS:1C66 holds the frequency constant), 80 ms of tone and 50 ms of silence (0AB6:1723-0AB6:18BB); then the screen waits for a key (0DB6:01E4; 0AB6:18C5).

## Screens and texts

| id | address | Russian text | used by |
|---|---|---|---|
| str_0000_3198 | 0000:3198 | Брокер | MAIN.proc_31b5 |
| str_0000_319f | 0000:319F | Паника немного утихла | MAIN.proc_31b5 |
| str_0000_31da | 0000:31DA | Биржа | MAIN.proc_33a2 |
| str_0000_31e0 | 0000:31E0 |    | MAIN.proc_33a2 |
| str_0000_31e3 | 0000:31E3 | ____________________________________________________ | MAIN.proc_33a2 |
| str_0000_3218 | 0000:3218 | Z. Земля   -   | MAIN.proc_33a2 |
| str_0000_3227 | 0000:3227 |  за акр | MAIN.proc_33a2 |
| str_0000_322f | 0000:322F | N. Нефть   -   | MAIN.proc_33a2 |
| str_0000_323e | 0000:323E | ,  за баррель | MAIN.proc_33a2 |
| str_0000_324c | 0000:324C | Простите | MAIN.proc_33a2 |
| str_0000_3255 | 0000:3255 | Сегодня Воскресенье! | MAIN.proc_33a2 |
| str_0000_326a | 0000:326A | У нас  | MAIN.proc_33a2 |
| str_0000_3271 | 0000:3271 | Просим прощения | MAIN.proc_33a2 |
| str_0000_3281 | 0000:3281 | Биржи | MAIN.proc_33a2 |
| str_0000_3287 | 0000:3287 | ESC - выход без покупки; Z, N - покупка | MAIN.proc_33a2 |
| str_0000_32cf | 0000:32CF | Сколько акров: | MAIN.proc_33a2 |
| str_0000_32de | 0000:32DE | Брокер | MAIN.proc_33a2 |
| str_0000_32e5 | 0000:32E5 | Такая крупная покупка вызвала панику на бирже! | MAIN.proc_33a2 |
| str_0000_3314 | 0000:3314 | Цена на землю подскочила в  | MAIN.proc_33a2 |
| str_0000_3330 | 0000:3330 |  раза до  | MAIN.proc_33a2 |
| str_0000_333a | 0000:333A | Будете покупать? [1 - Да] | MAIN.proc_33a2 |
| str_0000_3374 | 0000:3374 | Сколько баррелей: | MAIN.proc_33a2 |
| str_0000_3386 | 0000:3386 | Цена на нефть подскочила в  | MAIN.proc_33a2 |
| str_0000_412d | 0000:412D | Ваша Собственность | MAIN.proc_4399 |
| str_0000_4140 | 0000:4140 |       Наименование            Цена | MAIN.proc_4399 |
| str_0000_4163 | 0000:4163 | _______________________________ | MAIN.proc_4399 |
| str_0000_4183 | 0000:4183 | D. Дом  | MAIN.proc_4399 |
| str_0000_418b | 0000:418B | -комнатный         | MAIN.proc_4399 |
| str_0000_419e | 0000:419E | A. Автомобиль  | MAIN.proc_4399 |
| str_0000_41ad | 0000:41AD | Z. Земли       -        | MAIN.proc_4399 |
| str_0000_41c5 | 0000:41C5 |  акров | MAIN.proc_4399 |
| str_0000_41cc | 0000:41CC | N. Нефть       -        | MAIN.proc_4399 |
| str_0000_41e4 | 0000:41E4 |  баррелей | MAIN.proc_4399 |
| str_0000_41ee | 0000:41EE | ESC - выход без продажи; D, A, Z, N - продажа | MAIN.proc_4399 |
| str_0000_425c | 0000:425C | Биржа | MAIN.proc_4399 |
| str_0000_4262 | 0000:4262 | Приходите в другой раз!  | MAIN.proc_4399 |
| str_0000_427b | 0000:427B | Сегодня воскресенье | MAIN.proc_4399 |
| str_0000_428f | 0000:428F | Биржи | MAIN.proc_4399 |
| str_0000_4295 | 0000:4295 | Сколько акров: | MAIN.proc_4399 |
| str_0000_42a4 | 0000:42A4 | Простите | MAIN.proc_4399 |
| str_0000_42ad | 0000:42AD | У вас нет столько земли | MAIN.proc_4399 |
| str_0000_42c5 | 0000:42C5 | Брокер | MAIN.proc_4399 |
| str_0000_42cc | 0000:42CC | Такая крупная продажа вызвала панику на бирже! | MAIN.proc_4399 |
| str_0000_42fb | 0000:42FB | Цена на землю упала в  | MAIN.proc_4399 |
| str_0000_4312 | 0000:4312 |  раза до  | MAIN.proc_4399 |
| str_0000_431c | 0000:431C | Будете продавать?  [1 - да] | MAIN.proc_4399 |
| str_0000_4358 | 0000:4358 | Сколько баррелей: | MAIN.proc_4399 |
| str_0000_436a | 0000:436A | У вас нет столько нефти | MAIN.proc_4399 |
| str_0000_4382 | 0000:4382 | Цена на нефть упала в  | MAIN.proc_4399 |
| str_0ab6_12e1 | 0AB6:12E1 | Биржевые ведомости | U0AB6.proc_1327 |
| str_0ab6_12f4 | 0AB6:12F4 | Изменение цен на  | U0AB6.proc_1327 |
| str_0ab6_1306 | 0AB6:1306 |  в  | U0AB6.proc_1327 |
| str_0ab6_130a | 0AB6:130A |  году. | U0AB6.proc_1327 |
| str_0ab6_1311 | 0AB6:1311 | │ | U0AB6.proc_1327 |
| str_0ab6_1313 | 0AB6:1313 | ─ | U0AB6.proc_1327 |
| str_0ab6_1315 | 0AB6:1315 | └ | U0AB6.proc_1327 |
| str_0ab6_1317 | 0AB6:1317 | \x18 | U0AB6.proc_1327 |
| str_0ab6_1319 | 0AB6:1319 | \x1a | U0AB6.proc_1327 |
| str_0ab6_131b | 0AB6:131B | ┬ | U0AB6.proc_1327 |
| str_0ab6_131d | 0AB6:131D | ┤ | U0AB6.proc_1327 |
| str_0ab6_131f | 0AB6:131F | ▒▒▒ | U0AB6.proc_1327 |
| str_0ab6_1323 | 0AB6:1323 | █ | U0AB6.proc_1327 |
| str_0ab6_1325 | 0AB6:1325 | ▄ | U0AB6.proc_1327 |
| str_0db6_15a7 | 0DB6:15A7 | СЭР! | U0DB6.proc_15e3 |
| str_0db6_15ac | 0DB6:15AC | Биржа | U0DB6.proc_15e3 |
| str_0db6_15b2 | 0DB6:15B2 | К глубокому сожалению мы не можем ВАС обслужить! | U0DB6.proc_15e3 |
| ds_018e | DS:018E | С Вашими деньгами и на такой машине?! | U0DB6.proc_15e3 |
| ds_01be | DS:01BE | ВЫ не могли бы еще приехать на велосипеде! | U0DB6.proc_15e3 |
| ds_01ee | DS:01EE | Простите, у нас серьезные клиенты. А тут Ваш  | U0DB6.proc_15e3 |
| ds_021e | DS:021E | Может Вы ищете автомобильное кладбише? | U0DB6.proc_15e3 |
| ds_024e | DS:024E | Экономить на машине в Вашем положении СМЕШНО!!! | U0DB6.proc_15e3 |
| ds_152c | DS:152C | санитарный день | MAIN.proc_33a2 |
| ds_155a | DS:155A | переучет  | MAIN.proc_33a2 |
| ds_1588 | DS:1588 | ремонт  | MAIN.proc_33a2 |
| ds_15b6 | DS:15B6 | главный брокер ушел в запой | MAIN.proc_33a2 |
| ds_15e4 | DS:15E4 | все уехали в подшефное фермерское хозяйство | MAIN.proc_33a2 |
| ds_1612 | DS:1612 | работает ОБХСС | MAIN.proc_33a2 |
| ds_1640 | DS:1640 | прорвало канализацию | MAIN.proc_33a2 |
| ds_166e | DS:166E | месячник по борьбе с инфляцией | MAIN.proc_33a2 |
| ds_169c | DS:169C | Шеф ушел в отпуск, велел никого не пущать | MAIN.proc_33a2 |
| ds_16ca | DS:16CA | все уехали в Госплан выбивать лимиты на нефть | MAIN.proc_33a2 |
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


## Random draws

| where | draw | decides |
|---|---|---|
| 0000:377E, 0000:46FA | `RandomReal < 0.01/(c*c+1)` | car trouble on the buy and on the sell screen; drawn first |
| 0000:36B9 | `RandomReal < 0.08` | random closing, buy only; always drawn |
| 0000:36E8 | `Random(10)+1` | closing reason, only when closing |
| 0000:38CB, 0000:3D5A | `RandomReal` | buy threshold T (land, oil) |
| 0000:394B | `Random(10000)` | land buy panic cap, only if `amount > T` |
| 0000:3DD6 | `RandomReal` | oil buy panic cap, only if `amount > T` |
| 0000:3982, 0000:3E1D | `RandomReal` | buy panic factor f |
| 0000:496E, 0000:4D82 | `RandomReal` | sell limit L (land, oil) |
| 0000:49D4, 0000:4DE8 | `RandomReal` | sell panic cap, only if `amount > L` |
| 0000:4A1B, 0000:4E2F | `RandomReal` | sell panic factor f |
| 0DB6:15F2 | `Random(5)+1` | line of the refusal of service |

## Faults of the original

- F-1: fault of the original (R18), reproduced. A refused panic leaves the price at `old*f/2` after a buy and at `2*old/f` after a sale, never at the old price, and an accepted panic price stays; the exchange also closes for the month after a refusal (rules 8, 12, 18, 20).
- F-2: fault of the original (R18), reproduced. The sell screen shows `msg_text` after «Приходите в другой раз! ». `msg_text` is written only when the buy screen closes the exchange at random (0000:3706); if the flag was set by a refused panic first, the text is whatever was left there (empty at the start of a game, a stale reason otherwise).
- F-3: fault of the original (R18), reproduced. The sell screen has neither the holiday gate nor the random closing of the buy screen, and checks the wealth test last instead of before the car; so the same player can be refused on one screen and served on the other.
- F-4: fault of the original (R18), reproduced. The chart divides by `mx - mn` (rule 28); equal prices would be a division by zero (runtime error 200). The price series are random, so this is not reachable in practice (Open question OQ-2).

## Open questions

- OQ-1: the exact reading of rule 3 for a given BC is computed from the formula, not observed; the refusal region should be confirmed on the stand (a player with `oil_price_bc[p]` from about 38*(car+1.5) to below 342; rule 3).
- OQ-2: whether the 12 histories of a chart can be equal (flat) at a year end: the initial entries are independent draws (rule 24), later entries come from the walk of `spec/market.md`; not proved.
- OQ-3: the title line of the chart: the catalogue comment for 0AB6:1306 says a month name follows « в », while `re/decomp/dc9.pas` prints `year` then « году.»; the listing order (0AB6:137B-0AB6:13DE) is the authority and is followed in rule 27, but the month-name reading was not re-checked.
- OQ-4: closed by KOM-252, reproduced as listed. The D row needs `house_rooms[p] <> 0` (0000:4402) and `house_value <> 0.0` (`RealCmp` with 0, 0000:4417); the A row needs `player_car[p] <> 0` (0000:4497) and `car_value <> 0.0` (0000:44AC). A house bought and refused (`spec/market.md` F-1) sets the room count and leaves `house_value` as it was, so the row shows the old house's value, or is missing when that value is 0.0; D still sells whatever the cell holds (`spec/estate.md` E2).
- OQ-5: `Round(land_price)` and similar roundings use `RealRound` to the nearest; whether an exact `.5` rounds up or to even is `System.RealRound`'s (`re/decomp/rtl.md`), not re-derived here.
- OQ-6: closed by `spec/turn-calendar.md` rule 28 (KOM-245): the secretary's table shows the six trade arrays of this file's State through `FormatMoney`, with no arithmetic of its own; the arrays are written only by rules 9, 13 and 19 and are never reset, so they total the whole game.
