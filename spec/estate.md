# Estate: house and land (KOM-28, SP3)

## Overview

A player's **estate** is his **house** (a number of rooms) and his **land** (acres). This file holds the estate's state, the sale of the house at the property screen, and the list of places where
other capabilities create or change an estate. It states no rule that another file owns; those are linked by rule id:

| Subject | Owner |
|---|---|
| the market screen, buying a house, the insurance offer and its charge, `UpdateCarHouseMarket` (`0DB6:0FD1`), the start-of-game house and market | [market.md](market.md) rules 1 to 14 and 21; faults F-1, F-2, F-3 |
| the quarterly house bill, the land bill, the rate redraw and the old-rate-charged fault, the starting rates | [taxes.md](taxes.md) rules 8, 9, 12 and its fault 1 |
| house fire, requisition, homeless illness, house trouble, earthquake, atomic bomber, parcel, land deal | [events.md](events.md) E6, E9, E15, E18, E21, E29, E30, E31, E32 |
| buying and selling land and oil, the exchange gates | [exchange.md](exchange.md) |
| the player rating BC (`DS:44D4[p]`) | [bank.md](bank.md) rule 19 (`ComputeScore`, `0DB6:1B34`) |
| the main-screen panel that shows both rates | [bank.md](bank.md) rule 21 |
| the car, with the shared market screen and insurance | [car.md](car.md) |

Notation: `p` is the current player (`DS:4695`, 1-based); `05D0:` addresses are code offsets (the listing prints linear `5D00 + offset`); addresses follow `standards` S5 (R13).

## State

| Address | Name (`re/globals.tsv`) | Meaning for the estate |
|---|---|---|
| `DS:487F` | `house_rooms` `array[1..5]` of Byte (element p is `[DS:487E + p]`) | rooms of player p's house, 0 = none. Writers: `0AB6:11FF` (setup, market 21), `0000:2DE9` (purchase, market F-1), `0000:4836` (sale, E2), `05D0:219E` (fire), `05D0:2986` (requisition), `05D0:3FB5` (parcel bomb) |
| `DS:44C8` | `house_value` Real48 | the stored value of the **current player's** house, one cell for the whole table; 0 = none. Written by the market rebuild and the purchase (market 14, 7); cleared by the sale (`0000:481D`), the fire, requisition, the parcel bomb and bankruptcy (`0DB6:4AA2`) |
| `DS:462C` | `house_price` `array[1..11]` of Real48 | the house price list, by rooms (market 13) |
| `DS:4516` | `player_land` `array[1..5]` of Real48 (`[DS:4510 + 6p]`) | acres of player p |
| `DS:44CE` | `land_price` Real48 | price of one acre (market 16) |
| `DS:4480`, `DS:4486` | `house_fee_rate`, `land_fee_rate` Real48 | the rates of the two bills; one cell each for all players (taxes 8, 9, 12) |
| `DS:4698` | `house_insured` Byte | the last house insurance answer, shared by all players (market F-2, events F4) |
| `DS:4692` | `house_insurance_percent` Byte | the payout percent of the house policy |
| `DS:0508` | `house_fire_pending` `array[1..6]` of Byte (`[DS:0507 + p]`) | a fire roll succeeded (events E6, E9) |

`DS:4692` is settled against the listing: it is written by the house offer (`0000:30AE`, market 8) and by the start draw (`0AB6:107C`, market 21), and read as the payout percent at `05D0:20F3` and `05D0:2114`
(events E9). It holds the percent of the last house offer of **any** player. `DS:4691` is its car twin (`car.md`). Its range follows from those two rules: 80 to 105 after an offer,
`Round(25 * U + 80)` (market 8), and 50 to 99 from the start draw, `Random(50) + 50` (market 21).

## Rules

**E1. Whose house the cells hold.** `house_value` and `house_price` are one cell and one table for all players, not per player. The writers of `DS:44C8` are `0000:2EBC` (purchase), `0AB6:125E` (setup), `0DB6:12E2` (rebuild, only when
`house_rooms[p] <> 0`), `0DB6:49E0` (`Bankruptcy`) and the zeroing stores `0000:481D`, `05D0:2185`, `05D0:298B`, `05D0:3F90`, `0DB6:4AA2`. Who sees whose values after a player change: Fault F2.

**E2. Selling the house.** The property screen (`0000:4399`; its rows, gates and the N and Z keys are [exchange.md](exchange.md) rule 14 and 16) accepts key `D` or `d` whether or not the house row is shown. It does
`player_money += house_value; house_value := 0; house_rooms[p] := 0` (`0000:47C5`..`0000:483B`; stores `0000:481D`, `0000:4836`) and leaves. No check applies to this key: not hospital, not weekday, not the exchange gates (those guard only
N and Z, `0000:4631`..`0000:47C2`). So `D` without a house adds `house_value` (0.0 unless Fault F2 left a stale value) and clears the room count. Texts: `str_0000_4183`, `str_0000_418b`.

**E3. The house in other capabilities.** The effects are stated where they happen; this list completes the state above: fire (events E6, E9: `house_value := 0`, `house_rooms[p] := 0`, payout percent `DS:4692`);
requisition (E15, same clears, no ownership test); homeless illness, gate `house_rooms[p] = 0` (E18); house trouble, gate `house_rooms[p] > 0` (E21); parcel bomb (E31: `house_value := 0` at `05D0:3F90` and `house_rooms[p] := 0` at `05D0:3FB5`);
bankruptcy zeroes it (`0DB6:4AA2`, [bankruptcy.md](bankruptcy.md)).

**E4. Land.** Acres are `player_land[p]`. They are bought and sold through the exchange ([exchange.md](exchange.md)) and changed by the earthquake (events E29, store `05D0:3BA6`), the atomic bomber (E30, `05D0:3D1B`),
the parcel gift (E31, `05D0:3EC2`) and the land deal of the phone call (E32, `player_land[p] += acres`, `05D0:4B8F`). The banknote decree (E16, `05D0:299D`..`05D0:2C20`) changes only money, not acreage.

**E5. The rates on the main-screen panel.** Both rates, `DS:4480` and `DS:4486` times 100.0 with `%`, are shown on the main-screen panel drawn by `MAIN.CalendarTick` (`0000:11C9`; house `0000:17F0`..`0000:1832`, read at `0000:17FF`;
land `0000:183C`..`0000:1889`, read at `0000:1851`): [bank.md](bank.md) rule 21 owns the panel. They are the rates the **next** bill charges ([taxes.md](taxes.md) 8, 9).

## Screens and texts (catalogue ids)

`str_0000_412d` "Ваша Собственность", `str_0000_4140`, `str_0000_4183`, `str_0000_418b`, `str_0000_41ee`. The panel labels are in `bank.md`, the market and insurance texts in `market.md`, the fire texts in `events.md`.

## Random draws

None of its own; the draws of the market, the rates, the fire and the land events are in the linked files.

## Faults of the original

Each fault is described once, in the owning file, marked there as a reproduced fault (R18). Their effect on the estate:

- **F1. The room count is stored before the money check** (`0000:2DE9` against `0000:2E33`): [market.md](market.md) F-1. `house_rooms[p]` then differs from the house `house_value` belongs to, until the next rebuild.
- **F2. Stale values across players**: [market.md](market.md) F-3 (three `NextPlayer` callers, no rebuild after a quit or a bankruptcy, `house_value` rewritten only when `house_rooms[p] <> 0`). Effect here: E1 and E2.
- **F3. The insurance flags** (`DS:4698` shared and stale): [market.md](market.md) F-2 and [events.md](events.md) F4.
- **F4. The old rate is charged, the new rate shown** at the house and land bills: [taxes.md](taxes.md) fault 1 (`0000:06EA`..`0000:0714` against `0000:0748`..`0000:07A8`; land `0000:07E8`..`0000:082E` against `0000:0865`..`0000:08E6`).

## Open questions

- **O1, answered from the listing.** Setup rebuilds the market once per player (`0AB6:1203`, market 21) and its loops leave `DS:4695` at the last player (`0AB6:10B2`), whose `house_value` the cell holds; the first day is his. Its month end closes the
  year, and `NextPlayer` (`0000:0AC7`) gives the turn to player 1, whose `house_value` is rebuilt only if rule 17's roll at `0000:1024` succeeds (0.7) and he owns a house (market 14);
  otherwise he starts with the last player's value: market F-3, reproduced (R18).
