# Restaurant (KOM-28, SP3)

## Overview

The **restaurant** is a scene the game plays for the current player: a friends' gift on a party day, the **Color Music** window with music (`COMCASE.CMR`, or a fallback jingle), a
30 percent chance that a **stranger** offers oil, and the **waiter's bill**. It is one routine, `U05D0.RestaurantVisit` (`05D0:02E6`), nested in the daily-events routine
`U05D0.DailyEvents` (`05D0:19CE`) and reached from four places (R1). Its by-products are the visit count and, for a stolen-oil sale, a timer that starts the police and court events.

This file does **not** restate the file format or the note playback of `COMCASE.CMR`: they are in `spec/comcase-cmr.md` (KOM-5). Its account of the restaurant
agrees with this file since KOM-163 settled the conflicts C1 to C3 (end of this file). The police, the court and the food-poisoning and alcoholism arms (`05D0:2E9B`, `05D0:2F1E`) are `spec/events.md`
(KOM-29); the bankruptcy that the bill can cause is `spec/bankruptcy.md` (KOM-26); the play-time clock that the visit shifts is `spec/turn-calendar.md` (KOM-26).

Notation: `p` is `DS:4695`; `Rnd1(n) = Random(n) + 1` (`U0DB6.RandomRange1`, `0DB6:19C0`); `BC` is the player rating `DS:44D4[p]`, defined in [bank.md](bank.md) rule 19 (`ComputeScore`, `0DB6:1B34`); `05D0:` addresses are code offsets (the
listing prints linear `5D00 + offset`). `AmountEvent(A, B, C)` is `U05D0.AmountEvent` (`05D0:0000`): if `B <= 0` then `B := |B| * A`; `amount := RandomReal * B + A` (a zero result becomes 1.0);
`player_money[p] += C * amount`; `DS:448C := amount`.

## State

| Address | Name (`re/globals.tsv`) | Meaning |
|---|---|---|
| `DS:03B8` | `restaurant_visits` `array[1..6]` of Byte (element p is `[DS:03B7 + p]`) | visits of player p; counted at `05D0:02FC`; read by the poisoning and alcoholism arms |
| `DS:469C` | `restaurant_active` Byte | 1 from `05D0:0300` to `05D0:0BC6`; `PlayMusicStep` draws its colour pattern only while it is 1 (`0DB6:5651`) |
| `DS:4696` | `colour_phase` Byte | cleared at the start of a visit (`05D0:0305`); advanced by `PlayMusicStep` (`spec/comcase-cmr.md`) |
| `DS:469F` | `party_pending` Byte | a party day (birthday, bride): friends give a gift; cleared at the end of a visit (`05D0:0BC1`) and at each year end (`0000:0ACC`, [turn-calendar.md](turn-calendar.md)) |
| `DS:46A0` | `anniversary_on` Byte | a jubilee year (`MonthEnd`): the bill is larger (R5) |
| `DS:46A1` | `comcase_open` Byte | `COMCASE.CMR` exists and is open (`0DB6:54C1` sets 1, `0DB6:54C8` sets 0, after `FileExists`) |
| `DS:03A3` | `year_number` Byte (year - 1999) | years in business: the gift and the jubilee text |
| `DS:04EA` | `stolen_oil_flag` `array[1..6]` of Byte (`[DS:04E9 + p]`) | the oil bought here is stolen; no stranger while it is set |
| `DS:03AA` | `oil_offer_price` Real48 | the offered price per barrel |
| `DS:03DA` | `oil_offer_barrels` `array[1..5]` of Real48 (`[DS:03D4 + 6p]`) | the offered barrels |
| `DS:03D0` | `stolen_oil_timer` `array[1..5]` of Word (`[DS:03CE + 2p]`) | days until the police arm; `Rnd1(10)+6` when stolen oil is bought |
| `DS:03C6` | `court_timer` `array[1..5]` of Word | cleared at an offer (`05D0:0483`); the court arm's own timer (`spec/events.md`) |
| `DS:4534` | `player_oil` `array[1..5]` of Real48 | barrels held |
| `DS:4492` | `oil_deal_cost` Real48 | barrels times price of a purchase |
| `DS:4552` | `play_time_origin` LongInt | shifted by a stranger visit (R4) |
| `DS:468D`, `DS:468E` | `scratch_b`, `scratch_c` | the last music draw and the sum of the draws of the visit |

## Rules

**R1. Who calls the visit.** Four callers, all inside `U05D0.DailyEvents`. Their conditions, chances and texts are owned elsewhere; this file keeps the call and what it sets:
1. Birthday, [events.md](events.md) E4: sets `party_pending := 1` (`05D0:1A03`), calls the visit at `05D0:1A1B`.
2. Jubilee, [events.md](events.md) E5: calls the visit at `05D0:1A8F`; `party_pending` is **not** set, so there is no gift.
3. New bride, [mafia.md](mafia.md) M6: sets `party_pending := 1` (`05D0:20CA`), calls the visit at `05D0:20D0` and ends the chain (`05D0:20D3`).
4. Invitation, [events.md](events.md) E25: "yes" calls the visit at `05D0:34A8`; the daily events then go on to `05D0:34AB`; "no" ends them (`05D0:34A2`). The yes set is `05D0:0CF7`.
Texts: `str_05d0_0bd1`, `str_05d0_0bdb`, `str_05d0_0bf7`, `str_05d0_0bfe`, `str_05d0_0c16`, `str_05d0_12b8`.

**R2. Start.** `restaurant_visits[p] += 1` (`05D0:02FC`); `DS:469C := 1` (`05D0:0300`); `DS:4696 := 0` (`05D0:0305`).

**R3. The gift and the greeting.** Only if `party_pending <> 0` (test `05D0:030A`): `AmountEvent(BC * year_number * 500.0, -4.0, +1.0)` (`05D0:0314`..`05D0:0361`; 500.0 = `Real48(0089 0000 7A00)`, -4.0 = `Real48(0083 0000 8000)`),
so the gift is `A + Random*4*A` with `A = BC * year_number * 500`. Box "Друзья" / "Прими скромную сумму в <gift>" (`str_05d0_01a9`, `str_05d0_01b0`; `05D0:036F`..`05D0:03A3`), a 1 second wait (`05D0:03AB`),
then box "Метрдотель" / "Добро пожаловать в наш ресторан!" (`str_05d0_01c8`, `str_05d0_01d3`; `05D0:03B3`..`05D0:03BD`). Without a party the visit has **no gift and no greeting** (C2, settled).

**R4. Music, in four blocks.** If `DS:46A1 <> 0` (test `05D0:03C5`) a window titled "Color Music" (`str_05d0_01f4`) opens (`05D0:03CC`..`05D0:03DD`, `U0DB6.DrawWindow(x1, y1, x2, y2, title)` at `0DB6:0662`, columns 30 to 50, rows 12 to 20 as pushed).
The window is drawn before block 1's roll (`05D0:03C5`..`05D0:03E2`).
Each block draws `roll = Rnd1(3)` into `DS:468D` and adds it to `DS:468E` (the first block sets it). With `DS:46A1 <> 0` the block plays `roll * n` notes with `U0DB6.PlayMusicStep` (`0DB6:54D3`; the playback is `spec/comcase-cmr.md`), otherwise it plays
`PlayJingle(octave)` (`05D0:0100`) for a range of octaves, the **fallback**. The blocks:

| Block | Condition | Draw | Notes if the file is open | Jingle octaves (file not open) |
|---|---|---|---|---|
| 1 | always | `05D0:03E2` | `roll * 60` (`05D0:03FA`..`05D0:0422`, call `05D0:0417`) | 3 to 6 (`05D0:0426`..) |
| 2 | stranger branch (R5) | `05D0:0499` | `roll * 40` (`05D0:04BC`..`05D0:04E4`, call `05D0:04D9`) | 2 to 4 (`05D0:04E8`..`05D0:0500`) |
| 3 | stranger branch, after the offer text | `05D0:07D3` | `roll * 20` (`05D0:07F6`..`05D0:081E`, call `05D0:0813`) | 1 to 2 (`05D0:0822`..`05D0:083A`) |
| 4 | stranger branch, after the answer | `05D0:0971` | `roll * 20` (`05D0:0994`..`05D0:09BC`, call `05D0:09B1`) | 3 to 3 (`05D0:09C0`..`05D0:09D8`) |

The restaurant never opens the file: `U0DB6.OpenMusicFile` (`0DB6:5488`) runs from the intro and the game setup (`0AB6:08A0`, `0AB6:0D5B`) and again at the end of the file inside `PlayMusicStep` (`0DB6:551E`); it sets `DS:46A1`.
The note counts are stored in a Byte (`roll * 60 <= 180`, no overflow). `PlayJingle(o)` is the eight-note figure `(o,1,2) (o,5,2) (o,8,4) (o+1,1,8)`, a pause (`Delay(100)`), `(o+1,8,2) (o+1,5,2) (o+1,1,4)`, a pause, `(o+1,1,8)`
(`05D0:0100`; no random draw, no global).

**R5. The stranger.** After block 1: `RandomReal < 0.3` (`Real48(9A7F 9999 1999)` = 0.3000000000001819, `05D0:0440`..`05D0:0453`; the draw is always made) **and** `stolen_oil_flag[p] = 0` (test `05D0:045F`). If both:
1. `stolen_oil_timer[p] := 0` and `DS:03C6[p] := 0` (`05D0:0474`, `05D0:0483`); box "Официант" / "Извините, с Вами хочет поговорить какой-то странный тип" (`str_05d0_0200`, `str_05d0_0209`). Block 2.
2. `stolen_oil_flag[p] := RandomReal < BC * 0.005` (`Real48(7179 0A3D 23D7)` = 0.005000000000002558; `05D0:0502`..`05D0:0550`). The oil is stolen with that chance.
3. `oil_offer_price := oil_price / LongToReal(Random(3) + 2)`, where `oil_price` is the unindexed `DS:44D4`, element 0 of the table `oil_price_bc` (`05D0:0550`..; hunt 2 H2-3 closes dc5 Q2), a divisor 2 to 4.
4. `oil_offer_barrels[p] := BC * 2000.0 * RandomReal + BC * 1000.0` (`05D0:0584`..`05D0:060C`; 2000.0 = `Real48(008B 0000 7A00)`, 1000.0 = `Real48(008A 0000 7A00)`);
   if `barrels * price > player_money[p]` (`05D0:0610`..`05D0:065D`) then `barrels := (player_money[p] * RandomReal / 3.0 + player_money[p] / 50.0) / price` (`05D0:0667`..`05D0:06FC`; 3.0 = `Real48(0082 0000 4000)`, 50.0 = `Real48(0086 0000 4800)`);
   a zero count becomes 1.0 (`05D0:0704`..`05D0:0747`).
5. Box titled with one of four phrases `DS:1C0C + 18*(i-1)`, `i = Rnd1(4)` (`apology_phrase`, `spec/ds-typed-constants.md` table 38: "Прстите", "Сорри, Сэр", "Рзршите обратитца", "Чувак!", with the original's spelling), text
   "Я могу продать Вам <barrels> баррл. нефти по <price>" (`str_05d0_0241`, `str_05d0_0255`; `05D0:076A`..`05D0:07D0`). Block 3.
6. Box "Думай скорее" / "Если согласен, нажми 1" (`str_05d0_0267`, `str_05d0_0274`; `05D0:083C`..`05D0:0846`). Key `1` or `Y` (set `05D0:028B`, the same bits as E3's `05D0:0CF7`; `05D0:084E`..`05D0:085C`) buys: if the oil is stolen
   `stolen_oil_timer[p] := Rnd1(10) + 6` (7 to 16, `05D0:086F`); `player_oil[p] += barrels` (`05D0:088B`..`05D0:08E9`); `oil_deal_cost := barrels * price` (`05D0:08ED`..`05D0:0920`); `player_money[p] -= oil_deal_cost` (`05D0:0924`..`05D0:096D`).
   There is no cash check on the purchase; the cap of step 4 is the only limit. Block 4.
7. `play_time_origin += (DS:468E div 4) * 34` seconds (`05D0:09DA`..`05D0:09F6`; `DS:468E` is the sum of the four rolls, 4 to 12, so the shift is 34, 68 or 102 seconds): the visit's music time does not count in the play time
   (`spec/turn-calendar.md`). Only the stranger branch shifts the clock: both tests of the branch jump past step 7 to `05D0:09FA` (`05D0:0455`, `05D0:0466`).
The follow-up of stolen oil (the police, the court) starts from `stolen_oil_timer`: `spec/events.md` (`05D0:34AB`..`05D0:38DD`).

**R6. The bill.** `half = BC / 2.0` (`Real48(0082 0000 0000)`, `05D0:09FA`..`05D0:0A1C`); `amount = (half^2 * 10.0) * RandomReal + half^2` (`RealSqr`, then `RealMul` by 10.0, then by `RandomReal`, `05D0:0A21`..`05D0:0A43`; the sum `05D0:0A75`, stored in `DS:448C`; 10.0 = `Real48(0084 0000 2000)`).
If `party_pending <> 0` or `anniversary_on <> 0` (`05D0:0A85`, `05D0:0A8C`): `AmountEvent(amount * 10.0, player_money[p] / 1000.0, -1.0)` (`05D0:0A93`..`05D0:0AD9`), so the bill is `10 * amount + Random * B` with `B = player_money/1000` (or `B = |B| * 10 * amount` if `B` is not above 0; `AmountEvent` computes `Random * B + A`, `05D0:0000`..`05D0:00FD`). Otherwise `player_money[p] -= amount` (`05D0:0AEA`..`05D0:0B33`). Box "Официант" / "С Вас по счету - <amount>" (`str_05d0_0200`, `str_05d0_02ab`; `05D0:0B37`..`05D0:0B6B`);
the amount shown is `DS:448C`, which equals the amount charged in both cases (`AmountEvent` stores the charged amount there, `05D0:0000`).
If `DS:46A1 <> 0`, `TextBackground(1)` (`05D0:0B73`..`05D0:0B7D`).

**R7. Debt, end.** If `player_money[p] < 0.0` (`05D0:0B82`..`05D0:0BA8`): box "Официант" / "Нечего ходить по кабакам если денег нет!" (`str_05d0_02bd`) then `U0DB6.Bankruptcy` (`0DB6:4796`, `spec/bankruptcy.md`).
Then `party_pending := 0` (`05D0:0BC1`) and `restaurant_active := 0` (`05D0:0BC6`). The visit returns to the daily events, which go on with the next check after the call in every caller except the bride call, which ends the chain (`05D0:20D3`); the invitation call goes on to `05D0:34AB`.

**R8. What the visit count does.** `restaurant_visits[p]` feeds two health arms of `spec/events.md`: food poisoning (`05D0:2E9B`, the count equals 5 and a 5 percent roll) and alcoholism (`05D0:2F1E`,
the count above `Rnd1(5) + 15` and a 0.5 percent roll). Both are described there; the texts are the glossary's "to get poisoned" and "alcoholism".

## Screens and texts (catalogue ids)

`str_05d0_01a9`, `str_05d0_01b0` (friends), `str_05d0_01c8`, `str_05d0_01d3` (maitre d'), `str_05d0_01f4` ("Color Music"), `str_05d0_0200` (waiter), `str_05d0_0209`, `ds_1c0c`..`ds_1c42` (stranger phrases),
`str_05d0_0241`, `str_05d0_0255`, `str_05d0_0267`, `str_05d0_0274`, `str_05d0_02ab`, `str_05d0_02bd`; callers' texts `str_05d0_0bd1`, `str_05d0_0bdb`, `str_05d0_0bf7`, `str_05d0_0bfe`, `str_05d0_0c16`, `str_05d0_12b8`.

## Random draws

| Draw | Address | Range |
|---|---|---|
| block-1 roll | `05D0:03E2` | `Rnd1(3)` |
| stranger | `05D0:0440` | `RandomReal < 0.3`, always drawn |
| block-2 roll | `05D0:0499` | `Rnd1(3)` |
| stolen | `05D0:0502` | `RandomReal < BC * 0.005` |
| price divisor | `05D0:0550` | `Random(3) + 2` |
| barrels | `05D0:0584` | `RandomReal`; `05D0:0667` a second `RandomReal` only if over the cash |
| title | `05D0:075E` | `Rnd1(4)` |
| block-3 roll | `05D0:07D3` | `Rnd1(3)` |
| stolen timer | `05D0:086F` | `Rnd1(10) + 6`, only if bought and stolen |
| block-4 roll | `05D0:0971` | `Rnd1(3)` |
| bill | `05D0:0A21` | `RandomReal`; inside `AmountEvent` another `RandomReal` for a party or jubilee bill |
| gift | inside `AmountEvent` at `05D0:036F` | `RandomReal`, only at a party |

The order is the listing's order of the table (the title draw sits between the barrels and the third roll).

## Faults of the original

None recorded for the restaurant in the listings read. If the stand shows one it goes here as a reproduced fault (R18). Two behaviours that look odd are rules above, not faults: the stranger's purchase
has no cash check beyond the cap of R5.4, and the visit shifts the play clock (R5.7).

## Open questions and settled conflicts

- **C1 to C3, settled.** `spec/comcase-cmr.md` (Callers, Restaurant; rule 1) was corrected by KOM-163 (RS1) to the listing's account above: rounds 2 to 4
  only in the stranger branch with `stolen_oil_flag[p] = 0` (C1, R4, R5); the greeting only on a party day, after the gift (C2, R3); `DS:46A1` means
  "COMCASE.CMR exists and is open", and `PlayJingle` is the fallback when it is 0 (C3, R4).
- **O2, reproduced.** `DS:03C6` (`court_timer`) is cleared by the stranger (`05D0:0483`) as the listing does, whether or not the court arm needs it
  (DR-3 § 8; KOM-171).
- **O3, answered.** The window routine is `U0DB6.DrawWindow` (`0DB6:0662`, `re/symbols.tsv`); R4 names it.
