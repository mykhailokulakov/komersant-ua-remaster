# DC3 - MAIN 298c-4398: market (cars, houses) and exchange (land, oil) buying

Range `0000:298C-4398` (listing lines 3674-5866 of `re/asm/0000.asm`) holds three procedures from `re/procs.tsv`:
`proc_298c`, `proc_31b5`, `proc_33a2`. `proc_33a2` ends at `0000:412C`; bytes `0000:412D-4398` are the string literals
and 32-byte set constants of `proc_4399` (DC4, the exchange sell screen), so the real code of DC3 is
`0000:298C-412C`: 2,120 listing lines of which about 1,700 are instructions (the design note's 2,091 counted the
trailing `proc_4399` string and set-constant lines as code; the ~2,000-line stop rule is not reached). Pseudo-code: `dc3.pas`. Globals: `dc3.globals.tsv`. Far and
near targets outside the range: `dc3.calls.tsv`. Crt and System routines used are named in `re/symbols.tsv` and
contracted in `re/decomp/rtl.md` (RE2) and are not repeated here. Glossary terms (GL1): market, exchange,
broker, oil, house, land, car, insurance agency.

Conventions: `p` = `current_player` (`DS:4695`), per-player arrays `ds:BASE + 6*p` (Real48) or `+ p` (Byte).
Key codes are those of `U0DB6.proc_01e4`: extended key = scan code + `$80`.

## Routines

### MarketBuyCarOrHouse - `0000:298C` (market, "Рынок" `str_284c`)
- Purpose: the player picks a car or a house from two columns, buys it in part exchange for the old one, and may
  insure it. Called from the main body at `0000:5B85` (outside DC3, DC4).
- Inputs: `DS:4693` (number of rows, `catalogue_size`), tables `car_name`, `car_price`, `house_price`, current
  player's `money`, `car_value` (`DS:44C2`), `house_value` (`DS:44C8`), `car_owned`/`house_owned`,
  `treatment_left`, `car_broken`.
- Output: changes `money[p]`, `car_owned[p]` or `house_owned[p]`, `car_value`/`house_value`, `DS:4691/4692/4697/4698`.
  Calls Bankruptcy (`U0DB6.proc_4796`) if money is below 0.0 at the end.
- Screen: frame, header `A. Автомобили ... D. Дома`, rows `i. <car name 12> -<price:6> I <i>-комн. -<price:7>`,
  help `Выбор товара - CR, Выход без покупки - ESC`. Cursor: Up/Down move the row (3 .. n+2), Left/Right switch
  column (4 = cars, `$1F` = houses), CR chooses, ESC leaves. Item index chosen = row - 2.
- Order of checks: player in hospital (`DS:03BD[p] > 0`) -> message and leave (before the cursor starts).
  Car: broken car -> `Механик` / `Эта машина сломана!`; else affordable when
  `car_price[k] < money[p] + car_value` (strict); not affordable -> `NotEnoughMoney`.
  Purchase: `money += car_value; car_value := car_price[k]; money -= car_value; car_owned[p] := k`.
  House: same with `house_value`, `house_price`, `house_owned`; there is no broken test.
- Insurance offer (title `Страховое агенство` `str_2903`): premium
  `Random_real * (V / 4.0) + V / 10.0`, `V` = value of the item just bought (the new `car_value` or `house_value`).
  Text `Вы не хотели бы застраховать машину за <premium> [1- да]` (`str_2916`, `str_293e`) or `... дом за ...`
  (`str_2967`). Answer yes = key in `['1','Y']` (set `cs:2947`; Latin `Y`, no Cyrillic letter). The roll `Random_real`
  is one `RandomReal` call per offer. Also `DS:4691`/`DS:4692` := `Round(100.0 * premium / V + 70.0)`, which is
  80..105 for the premium range [V/10, V/10 + V/4) (computed, not observed). Nothing in DC3 reads these two bytes.
- Premium charged when `DS:4697 <> 0` or `DS:4698 <> 0` (see Q3). No random roll other than the premium.

### BrokerCalmPanic - `0000:31B5`
- Shows `Брокер` / `Паника немного утихла` (`str_3198`, `str_319f`) and sets `exchange_closed_this_month` (`DS:469B`)
  to 1. Called from ExchangeBuy when the player refuses to buy at the panic price (`0000:3AE4`, `0000:3F7E`) and also from `proc_4399` (`0000:4B1A`, `0000:4F2E`, DC4).

### ExchangeBuy - `0000:33A2` (exchange, "Биржа" `str_31da`)
- Screen: frame, month numbers 1..12 (width 5), land prices of months 1..`month` (`DS:459C`), oil prices of
  months 1..`month` (`DS:4554`), underline `str_31e3`, then `Z. Земля   -  <price:5> за акр` and
  `N. Нефть   -  <price:5>,  за баррель` with the current prices `DS:44CE`, `DS:44D4` rounded to integers.
- Gates, in this order (each ends the visit): hospital (`DS:03BD[p] > 0`, message `Доктор`); Sunday
  (`DS:03A2 = 7`, `Простите` / `Сегодня Воскресенье!`); holiday (`MAIN.proc_0052` returns True after its own
  greeting); dress-code test (Q1, `BrokerRefusal`); random closing (below); no car (`Секретарь`, `У Вас нет
  автомобиля, пешком до Биржи не дойти`); car breakdown (below).
- Random rolls: (1) `RandomReal < 0.08` closes the exchange until the month changes ("У нас <reason>", reason index =
  `Random(10)+1` into the table at `DS:14FE`, then `Просим прощения`); an already-set `DS:469B` closes it with
  a fresh reason, always. (2) `RandomReal < 0.01 / (car*car + 1)` breaks the car (`MAIN.proc_1b21`);
  a car already flagged broken (`DS:3FF3[car]`) gives the same message every time.
- Keys: ESC, `Z`/`z` (land), `N`/`n` (oil); any other key is ignored (set `cs:32af`).
- Buy land: quantity `trade_qty` = ReadReal in [1.0, 1e27]; `cost = land_price * trade_qty`; money < cost -> `NotEnoughMoney`.
  Panic test: `T = (money/price/2) * Random_real + (money/price/2)` (between money/price/2 and money/price); panic when
  `trade_qty > T` and `trade_qty > Random(10000) + 2000`. Panic: broker message, price factor `f = Random_real*2.1 + 2.0`
  (2.0 .. 4.1), new price `land_price * f` written to the month's history cell, message
  `Цена на землю подскочила в <f:1:2> раза до <price>`; if the player cannot afford the new cost the answer is forced
  to `'0'`, otherwise `Будете покупать? [1 - Да]`; answer in `['1','Y']` -> buy at the new price; anything else ->
  `BrokerCalmPanic`, price := price / 2.0 (history cell too), no purchase.
  Purchase: `money -= trade_qty*price`, `land_acres[p] += trade_qty`, `land_bought?[p] += trade_qty`, `land_net_spend?[p] -= cost`.
- Buy oil: same with ReadReal in [1.0, 1e28], `oil_price_bc[0]`; panic needs `trade_qty > T` and
  `trade_qty > Random_real*500000.0 + 100000.0`; factor `f = Random_real*3.0 + 2.0` (2.0 .. 5.0); arrays `oil_barrels`,
  `oil_bought?`, `oil_net_spend?`; messages `Цена на нефть подскочила в ...` (`str_3386`).
- The price change is not undone after a purchase accepted at the panic price: the inflated price stays in
  `DS:44CE` / `DS:44D4` and in the history table.

## Mechanics summary
1. Cars: 11 models in the typed-constant table (`DS:16F8`, `ЛуАЗ-969` (1), `Москвич-412` (2) ... `Роллс-Ройс` (11)), each with a price;
   buying trades in the old car at its stored value (`car_value`) at no loss. Houses: one price per room count.
2. A car decides access to the exchange: no car = no exchange; chance of a breakdown per visit
   `0.01 / (car*car + 1)`: car 1: 0.5 %, car 11: about 0.008 %.
3. Exchange prices: one land price and one oil price, both with a per-month history. A large order
   (above half of what the money could buy, and above a random cap) triggers a panic: the price multiplies by
   2.0..4.1 (land) or 2.0..5.0 (oil) before the order is filled and the player may decline; declining leaves the
   price at half of the inflated value.
4. Insurance is offered at purchase at `V/10 + Random*V/4`; only the accept/decline flag and a percentage
   byte are stored here.
5. Exchange is closed on Sundays, holidays, while the player is in hospital, with probability 0.08 per visit,
   and, once the flag `DS:469B` is set, on every further visit until the month changes. The flag is set only by a
   random closing (`0000:3721`) and by a declined panic price (`0000:31D1`, via `BrokerCalmPanic`); an accepted panic and
   the hospital, Sunday, holiday, dress-code, no-car and breakdown exits do not set it. The only clear is at
   `0000:0939` (outside DC3, DC1: `DS:03A4 := 1; DS:469B := 0; Inc(DS:03A6)`, the month rollover).

## Open questions
- **Q1 (dress-code test, `0000:3619-36B1`), closed (H2-3).** The code reads `oil_price_bc[p]` (`DS:44D4 + 6*p`), computes `Round(x/38.0 - 1.0)` and, if `car_owned[p]` is smaller and `x/38.0 - 1.0 < 8.0`, calls `BrokerRefusal` (`U0DB6.proc_15e3`). `DS:44D4` is `array[0..5] of Real48`: element 0 is the oil price, elements 1..5 the per-player `BC`, which MAIN prints after the label `BC:` (`0000:1929`, then `0000:194F` pushes `[di+44D4]` with `di = 6*[4695]`); see `re/globals.tsv` `oil_price_bc`. `BC` is `Sqr(Ln(net worth)/3)` (`0DB6:1CBD`, `0DB6:1CCA`; dc10.pas, `re/globals.tsv` `oil_price_bc`).
- **Q2 (`BrokerRefusal` table, resolved).** `proc_15e3` picks `Random(5)+1` and indexes `DS:015E + 48*i`: 1 `С Вашими деньгами и на такой машине?!`, 2 `ВЫ не могли бы еще приехать на велосипеде!`, 3 `Простите, у нас серьезные клиенты. А тут Ваш ` (the player's car name is appended only for 3), 4 `Может Вы ищете автомобильное кладбише?`, 5 `Экономить на машине в Вашем положении СМЕШНО!!!`. (Decoded from `re/image.bin`, `DS:015E+48*i`.)
- **Q3 (insurance flags).** `DS:4697` (car) and `DS:4698` (house) are single global bytes, set only in the branch
  that was just asked, and the test at `0000:310D` reads both. If the other flag is left over from an earlier
  purchase and the player declines this time, the premium is still charged (`money -= premium`). Neither flag is
  cleared in DC3. Whether another procedure resets them (a month tick in DC1/DC2) or the original has this fault
  must be checked there or in DOSBox.
- **Q4 (house id stored before the money check, `0000:2DE9`).** `house_owned[p] := row-2` is written before the
  affordability test; a failed purchase leaves `house_owned[p]` changed while `house_value` and money are not.
  The car branch writes after the test (`0000:2D01`). To be confirmed in the stand.
- **Q5 (`DS:03F2`, `DS:0410`, `DS:046A`, `DS:0488`).** Four more per-player Real arrays updated only by these
  two buy actions (quantity bought, money spent with sign). Their readers (statistics, tax, ranking?) are outside
  this range; names are guesses.
- **Q6 (`DS:4691`, `DS:4692`).** Bytes `Round(100*premium/V + 70)`; not read in DC3. Probably the insured
  payout percentage in a later event; unresolved.
- **Q7 (U0DB6 contracts).** Only the heads of `proc_0662` (title window; arguments 2-4), `proc_0909`
  (modal box) and `proc_0b1e` (money text, effect of flag 1) and `proc_4796` were read. Their contracts in
  `dc3.calls.tsv` carry `?` where the body was not traced. X1 (KOM-21) reconciles these names.
- **Q8 (probability constants in Real48).** `0.08`, `0.01` are stored with a 12-digit tail
  (`0.08000000000004093`, `0.010000000000005116`) because Real48 has 39 mantissa bits; the intended values are
  0.08 and 0.01 (an assumption: the printed value is what the original computes with).
- **Q9 (`DS:469B`, `DS:03BD`).** `exchange_closed_this_month` is set at `0000:31D1` and `0000:3721` and tested at `0000:36CE`, and
  cleared only at `0000:0939` (month rollover, DC1), so the exchange stays closed until the month changes (also tested
  at `0000:4658` in DC4). What else sets it is for DC1/DC2/DC4 to say. `treatment_left` is a guess for `DS:03BD`: it is
  tested `> 0` at `0000:2B34` and `0000:35E6` with the message "Вы не прошли еще курс лечения"; its unit and who decrements it
  are outside DC3.
