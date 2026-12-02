# Car (KOM-28, SP3)

## Overview

A player may own one **car**, a number `1..11` that names one of 11 models. A car is needed to go to the **bank** and to the **exchange** (and to the land and oil rows of the property screen); on such a trip it can **break down**.
This file holds the car's state, the model list, what a breakdown does, the no-car message and the sale of the car. Everything another file owns is linked by rule id:

| Subject | Owner |
|---|---|
| the market screen, buying a car, the insurance offer and charge, the price lists, the `car_broken` clear in the rebuild, the start-of-game car | [market.md](market.md) rules 1 to 14 and 21; faults F-2, F-3 |
| the breakdown **roll** and the place of the no-car and breakdown steps in the bank visit | [bank.md](bank.md) rule 3 (`0000:21F4`..`0000:22C7`) |
| the same steps in the exchange visit and the property screen | [exchange.md](exchange.md) rules 2 and 16 |
| car accident, confiscation, parking fine, parcel bomb | [events.md](events.md) E10, E14, E23, E31; faults F4, F5 |
| the player rating BC (`DS:44D4[p]`) | [bank.md](bank.md) rule 19 (`ComputeScore`, `0DB6:1B34`) |
| the house, with the shared screen | [estate.md](estate.md) |

Notation: `p` is `DS:4695`; `05D0:` addresses are code offsets (the listing prints linear `5D00 + offset`); addresses follow `standards` S5 (R13).

## State

| Address | Name (`re/globals.tsv`) | Meaning |
|---|---|---|
| `DS:4879` | `player_car` `array[1..5]` of Byte (element p is `[DS:4878 + p]`) | the car number of player p, 0 = none (hunt 4 F8) |
| `DS:44C2` | `car_value` Real48 | the stored value of the **current player's** car, one cell for the whole table |
| `DS:45EA` | `car_price` `array[1..11]` of Real48 | the car price list (market 13) |
| `DS:3FF4` | `car_broken` `array[1..11]` of Byte (`[DS:3FF3 + k]`) | model k is broken: **one flag per model**, shared by every player who has that model |
| `DS:1705` | `car_name` `array[1..11]` of string[12] | model names (`spec/ds-typed-constants.md` table 28) |
| `DS:00DA` | `suffix_broken_car` `array[0..1]` of string[4] (stride 5) | "лась" for 0, "на" for 1 (table 3) |
| `DS:4697`, `DS:4691` | `car_insured`, `car_insurance_percent` Byte | the last car insurance answer (shared by all players) and the payout percent of the car policy |
| `DS:050E` | `car_accident` `array[1..6]` of Byte (`[DS:050D + p]`) | an accident roll succeeded (events E10) |

`DS:4691` is settled against the listing: written by the car offer (`0000:2FC0`, market 8) and by the start draw (`0AB6:106D`, market 21), read as the payout percent at `05D0:227E` and `05D0:22A6` (events E10).
Its range follows from those two rules: an offer stores `Round(100.0 * premium / V + 70.0)` with `premium / V = RandomReal / 4.0 + 0.1`, that is `Round(25 * U + 80)`, 80 to 105 (market 8);
the start draw stores `Random(50) + 50`, 50 to 99 (market 21).

## Rules

**C1. The models.** In order, `DS:1705`: 1 ЛуАЗ-969, 2 Москвич-412, 3 Москвич-2141, 4 ВАЗ-2106, 5 ВАЗ-2109, 6 ГАЗ-24, 7 ГАЗ-3102, 8 Ауди, 9 Мерседесс, 10 Форд, 11 Роллс-Ройс
(`spec/ds-typed-constants.md` table 28; catalogue `ds_1705`..`ds_1787`). The start car is model 1 to 7 ([market.md](market.md) 21, `0AB6:11D5`..`0AB6:11E8`).

**C2. The broken flag belongs to the model.** `car_broken[k]` is one byte per model number, not per player (`DS:3FF3 + k`, read at `0000:2C7A`, `0000:22AE`, `0000:3742`.., `0000:4709`). It is cleared only by the market rebuild,
together with the row's price, as [market.md](market.md) rule 13 states (store at `0DB6:1265`, (lin 0EDC5), the last statement of the row loop; rows above `catalogue_size` keep price and flag, market 14). Setup clears
`car_broken[0..11]` (`0AB6:107F`..`0AB6:109B`, market 21). So a model that broke stays broken for every player who owns it until a rebuild covers its row.

**C3. What a breakdown does** (`0000:1B21` `MAIN.CarBreakdown`, `0000:1B21`..`0000:1C3D`; called from the bank visit at `0000:22C4`, the exchange purchase at `0000:37A3` and the property screen at `0000:471F`; the roll
and the gates are bank 3 and exchange 2 and 16). With `k = player_car[p]`:
1. The text is "У Вас слома" + `suffix_broken_car[car_broken[k]]` + " машина": "лась" when the model is not yet broken, "на" when it is (box "Механик"; `str_0000_1ae4`, `str_0000_1aec`, `str_0000_1af8`; `0000:1B5C`..`0000:1B7A`).
2. Only if `car_broken[k] = 0` (`0000:1B8C`): `car_value := car_value / (RandomReal * 16.0 + 4.0)`, a divisor in `[4.0, 20.0)` (`0000:1B96`..`0000:1BC9`; Real48 16.0 and 4.0); `car_price[k] := car_value`
   (`0000:1BD4`..`0000:1C04`); `car_broken[k] := 1` (`0000:1C17`); `player_car[p] := 0` (`0000:1C23`); second box "Механик" / "Ее только можно по дешевке сдать" (`str_0000_1b00`, `0000:1C28`..`0000:1C37`).
3. If the model was already broken, only the first box is shown and the player **keeps the car number**: every later trip of his ends in the same box until a rebuild renews that row (C2).
`car_value` is not cleared: the reduced value stays in the cell and is credited as the "old car" at the next purchase ([market.md](market.md) 6), unless a rebuild or another writer overwrites it first.

**C4. No car.** A player with `player_car[p] = 0` who goes to the bank, the exchange purchase or the land and oil rows of the property screen gets box "Секретарь" / "У Вас нет автомобиля, пешком до <place> не дойти"
(`MAIN.NoCarCannotWalkTo`, `0000:1C73`; `str_0000_1c3e`, `str_0000_1c48`, `str_0000_1c69`). `<place>` is "Банка" (call `0000:225D`, `str_0000_1e65`) or "Биржи" (calls `0000:373C`, `0000:46B8`; `str_0000_3281`, `str_0000_428f`).
The visit ends. The order of this step among the other gates is bank 3 and exchange 2 and 16.

**C5. Selling the car.** The property screen (`0000:4399`, [exchange.md](exchange.md) rule 14; the car row is shown under the conditions stated there) accepts key `A` or `a` whether or not the row is shown. It does
`player_money += car_value; car_value := 0; player_car[p] := 0` (`0000:483E`..`0000:48B1`, stores `0000:4893`). No check applies; `car_broken` is not touched. Text: `str_0000_419e`.

**C6. The car in other capabilities.** The effects are stated where they happen: accident (events E10: payout by `DS:4697`, `car_value := 0`, `player_car[p] := 0`); confiscation (E14, no ownership test); parking fine (E23, owners only);
parcel bomb (E31: `car_value := 0` at `05D0:3F7E`..`05D0:3F8A` and `player_car[p] := 0` at `05D0:3FA9`, with the house in the same blast, and no insurance test or payout); exchange dress code (exchange.md rule 3: `player_car[p]` against the broker's wealth test, `0000:3619`..`0000:36B1`, refusal `0DB6:15E3` naming the car in one text); bankruptcy zeroes
`car_value` (`0DB6:497C`, [bankruptcy.md](bankruptcy.md)).

## Screens and texts (catalogue ids)

Mechanic: `str_0000_1ae4`, `str_0000_1aec`, `str_0000_1af8`, `str_0000_1b00`, `ds_00da`, `ds_00df`. Secretary: `str_0000_1c3e`, `str_0000_1c48`, `str_0000_1c69`. Property screen: `str_0000_412d`, `str_0000_419e`.
Car names `ds_1705`..`ds_1787`. The market and insurance texts are in `market.md`; the accident texts in `events.md`.

## Random draws

| Draw | Address | Range |
|---|---|---|
| breakdown price divisor | `0000:1B96` | `RandomReal * 16.0 + 4.0` |

The other car draws (list prices, insurance price, accident, breakdown roll) are in `market.md`, `events.md`, `bank.md` and `exchange.md`.

## Faults of the original

Each fault is described once, in the owning file. Their effect on the car:

- **F1. The insurance flags** (`DS:4697` shared, stale, never cleared; the price charged although the player declines): [market.md](market.md) F-2 and [events.md](events.md) F4.
- **F2. Stale values across players**: [market.md](market.md) F-3 (three `NextPlayer` callers; `car_value` rewritten only when `player_car[p] <> 0`). Effect here: after a breakdown the cell keeps the reduced value of C3 for the same reason.
- **F3. The accident reads the house flag and pays on the car flag** (`05D0:2298`, `05D0:2340`, `05D0:2378`): [events.md](events.md) F5.

## Open questions

- **O1, answered from the listing.** Setup rebuilds the market once per player (`0AB6:1203`, market 21) and its loops leave `DS:4695` at the last player (`0AB6:10B2`), whose `car_value` the cell holds; the
  first day (31 December 1999) is his. Its month end closes the year, and `NextPlayer` (`0000:0AC7`) gives the turn to player 1, whose `car_value` is rebuilt only if rule 17's roll at
  `0000:1024` succeeds (0.7) and he owns a car (market 14). Otherwise player 1 starts with the last player's value: market F-3, reproduced (R18).
- **O2.** Whether `DS:050E` has a writer other than `05D0:2247` (events E10): none found in the listings read.
