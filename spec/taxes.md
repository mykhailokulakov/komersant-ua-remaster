# Taxes and the charges of the month end

Capability `taxes` (S5.1). Written by SP1 (KOM-26) from the listing and `re/globals.tsv`. Addresses as in `spec/turn-calendar.md`
(`0000:` is MAIN, `05D0:` is U05D0, `0DB6:` is U0DB6; data `DS:OOOO`).
The income tax, the share of income paid to the mafia, the fee of the hired detective, the quarterly house bill and the land bill are all computed by
one routine, `MAIN.MonthEnd` (0000:020E), and paid by one subtraction from money. This file states them in the order the routine runs
them. `estate.md` (house and land), `mafia.md` (the share of income) and `events.md` (the detective, the tax-rate event) link here and do not repeat the rules.
The calendar part of the month end is in `turn-calendar.md`, rules 14 to 17.

## Overview

When a player's month ends, the player is charged, in this order: the detective's fee, the income tax on the month's profit, the mafia's
share of income taken from the same profit, the quarterly house bill and the land bill (every fourth month: 4, 8, 12). Each charge is shown in its own message box; the total is subtracted from money once
at the end. Heating oil is also used up at the month end (not a charge in money). A rare event changes the income tax rate (rule 11).

## State

| DS address | name (X1) | type | role here |
|---|---|---|---|
| DS:03C4 | `month_number` | Word | 0 skips all charges |
| DS:03A6 | `month` | Word | tests of months |
| DS:4695 | `current_player` | Byte | `p` |
| DS:44F8 | `player_money` | array[1..5] of Real48 | money of `p` (code reads it at base 44F2 + 6p) |
| DS:447A | `money_snapshot` | Real48 | money at the previous month end; after `NextPlayer` passes the turn, the new current player's money (rule 4) |
| DS:4498 | `profit` | Real48 (scratch) | money minus snapshot |
| DS:449E | `income_tax_rate` | Real48 (percent) | the rate |
| DS:44A4 | `tax_or_share` | Real48 (scratch) | tax, then share |
| DS:403C | `mafia_share_percent` | array[1..5] of Byte | the mafia's percent of profit |
| DS:04AC | `detective_fee_due` | array[1..5] of Real48 | monthly fee |
| DS:04FC | `detective_hired` | array[1..6] of Byte | hired flag |
| DS:4890 | `hired_detective_name` | array[1..5] of string[16] | box title of the fee |
| DS:44C8 | `house_value` | Real48 (current player) | base of the house bill |
| DS:4480 | `house_fee_rate` | Real48 | rate of the house bill (a fraction) |
| DS:4516 | `player_land` | array[1..5] of Real48 | acres of `p` (code base 4510 + 6p) |
| DS:44CE | `land_price` | Real48 (per acre) | base of the land bill |
| DS:4486 | `land_fee_rate` | Real48 | rate of the land bill (a fraction) |
| DS:4534 | `player_oil` | array[1..5] of Real48 | barrels (code base 452E + 6p) |
| DS:44B6 | `oil_usage` | Real48 | barrels used each month |
| DS:44D4 | `oil_price_bc` | array[0..5] of Real48 | element p is the BC of player `p` (element 0 is the oil price) |
| DS:448C | `amount` | Real48 (scratch) | shown amount of a bill |
| DS:1D0F | `last_key` | Byte | key returned by each box |
| DS:468D | `scratch_b` | Byte | new rate of the tax-rate event |
| DS:1BA8 | `official_act` | array[1..3] of string[32] | titles of the tax-rate event |

Local to `MonthEnd`: `total` (Real48, 6 bytes at `[bp-8]`), initialised to 0.0 at 0000:0227.

## Rules

1. All charges are skipped when `month_number = 0` (0000:021D-0224); the first month end of a game charges nothing.
2. `total := 0.0` (0000:0227-0231). `profit := player_money[p] - money_snapshot` (0000:0236-026D).
3. Detective fee: if `detective_hired[p] <> 0` and `detective_fee_due[p] > 0.0` (0000:0274-02A4), a box is shown whose title is `hired_detective_name[p]` (0000:02CA-02DC) and whose text is
   "С Вас за прошлый месяц - " followed by the fee in money format (0000:02E2-031F); `total += detective_fee_due[p]` (0000:02B5-02C7). The fee is charged every month while the flag is set.
4. `money_snapshot := player_money[p]` (0000:0322-0344). The charges of this month are not yet subtracted, so the next month's profit counts from the money before this month's charges. `NextPlayer` (0DB6:148B) overwrites the snapshot again whenever it passes the turn: it copies the money of the new current player into it (0DB6:157D-159F; `turn-calendar.md`, rule 18.5). It is called after the charges at a year end (0000:0AC7), on a quit (0000:5C9D) and after a bankruptcy (0DB6:5450). It leaves the snapshot alone only when every player is out: it then returns at 0DB6:14E5 when `quit_flag` (DS:03A0) is not 0, or halts at 0DB6:1500.
5. Income tax: if `profit > 0.0` (0000:0348-035E): `tax = profit * income_tax_rate / 100.0` (0000:0363-038C; divisor 100.0 is Real48 87 0 4800). A box titled "Налоговая инспекция" with text
   "С вашего счета снимаем " followed by the tax is shown (0000:0397-03D0); `total += tax` (0000:03D3-03ED). No tax is charged on a loss.
6. Mafia share of income: if `profit > 0.0` (the same branch) and `mafia_share_percent[p] > 0` (0000:03F6-0402): `share = mafia_share_percent[p] * profit / 100.0` (0000:0407-0439). A box titled "Мафия" with text "Должок " followed by the share is shown (0000:0444-047D); `total += share` (0000:0489-049D).
   Where the percent comes from is in `mafia.md`.
7. Heating oil: `player_oil[p] -= oil_usage`, and a negative result is set to 0.0 (0000:04A3-0539). No message. Then `oil_usage` is recomputed for the next month (0000:0539-06B9) as
   `x + RandomReal * x` with `x = oil_price_bc[p] / D` and `D = 2.0` in months 1, 2, 11 and 12 (0000:0550-05C4), `D = 3.0` in months 3 and 10 (0000:05D1-0647), `D = 4.0` in all other months (0000:0649-06BD). One `RandomReal` draw. The usage subtracted in rule 7 is therefore the one computed at the previous month end.
8. House bill: only in months 3, 6, 9 and 12 (`month mod 3 = 0`, 0000:06BD-06CA) and when `house_value > 0.0` (0000:06CF-06E5): `total += house_value * house_fee_rate` (0000:06EA-0714) using the CURRENT `house_fee_rate`;
   then `house_fee_rate := (Random(15) + 7) / 100.0` (0000:071D-073D), range 0.07 to 0.21 in steps of 0.01 (Real48 values, not exact hundredths); then `amount = house_fee_rate * house_value` with the NEW rate is shown in the box "Счет за дом" / "Вы должны " (0000:0748-07A8). The amount charged and the amount shown differ (taxes fault 1, below).
9. Land bill: only in months 4, 8 and 12 (`month mod 4 = 0`, 0000:07AB-07B8) and when `player_land[p] > 0.0` (0000:07BD-07E5): `total += player_land[p] * land_price * land_fee_rate` (0000:07E8-082E; the product is formed as acres times price, then times the rate) using the CURRENT `land_fee_rate`;
   then `land_fee_rate := (Random(7) + 1) / 100.0` (0000:083C-0861), range 0.01 to 0.07; then `amount = player_land[p] * land_fee_rate * land_price` with the NEW rate is shown in the box "Счет за землю" / "Вы должны " (0000:0865-08E6). Same fault as rule 8 (taxes fault 1, below).
10. `player_money[p] := player_money[p] - total` (0000:08E9-092F). The result may be negative; the check for it is not here but in the next tick (`turn-calendar.md`, rule 4.9; `bankruptcy.md`). In a month with several charges the order of the boxes is rules 3, 5, 6, 8, 9.
11. The tax-rate event (`05D0:DailyEvents`, arm at 05D0:255B; the daily events procedure is in `events.md`): on a day it runs, with `RandomReal < 0.005` (Real48 value 0.005000000000002558, 05D0:255B-2569) and `month_number > 1` (05D0:2573):
    `new = Round(oil_price_bc[p] / 6.0 * RandomReal + 1.0)` stored in the byte `scratch_b` (05D0:257D-25C6; one `RandomReal` after the roll; the byte wraps above 255). If the new value equals `income_tax_rate`
    nothing happens (05D0:25E1-25E8). Otherwise `income_tax_rate := new` as Real48 (05D0:25ED-2604) and a box is shown whose title is `official_act[Random(3) + 1]` and whose text is "Установить подоходный налог в размере " followed by the rate as `Str(rate:2:0)`, width 2 and 0 decimals, so a rate under 10 has a space before it, and "%" (05D0:2604-2668). The new rate is held in `scratch_b`, which `HolidayGreeting` also uses (`turn-calendar.md`, rule 10); the two uses do not interact, because `HolidayGreeting` writes `scratch_b` at 0000:0061 before it reads it at 0000:009A, and the tax-rate event reads it at 05D0:25C9 right after writing it at 05D0:25C6.
12. In `U0AB6.InitRandomGameData` (0AB6:0D4D) `house_fee_rate` starts as `(Random(15) + 7) / 100.0` (0AB6:0D60-0D80), `land_fee_rate` as `(Random(7) + 1) / 100.0` (0AB6:0D8B-0DA9) and `income_tax_rate` as `Random(3) + 1` (0AB6:1027-1038; value 1 to 3).

## Screens and texts (catalogue ids)

| text | address | id |
|---|---|---|
| С Вас за прошлый месяц - | 0000:0189 | `str_0000_0189` |
| Налоговая инспекция | 0000:01A3 | `str_0000_01a3` |
| С вашего счета снимаем | 0000:01B7 | `str_0000_01b7` |
| Мафия | 0000:01CF | `str_0000_01cf` |
| Должок | 0000:01D5 | `str_0000_01d5` |
| Счет за дом | 0000:01DD | `str_0000_01dd` |
| Вы должны | 0000:01E9 | `str_0000_01e9` |
| Счет за землю | 0000:01F4 | `str_0000_01f4` |
| Подоходный налог: (panel label) | 0000:11B3 | `str_0000_11b3` |
| Установить подоходный налог в размере | 05D0:0ED8 | `str_05d0_0ed8` |

## Random draws

| rule | draw | decides |
|---|---|---|
| 7 | `RandomReal` | oil usage of next month |
| 8 | `Random(15) + 7` | house fee rate, percent |
| 9 | `Random(7) + 1` | land fee rate, percent |
| 11 | `RandomReal` < 0.005; `RandomReal`; `Random(3) + 1` | tax-rate event: whether, new rate, title |

The order inside one month end is rules 7, 8, 9 (each only when its branch runs).

## Faults of the original

1. House and land bills charge the rate drawn at the previous bill while the box shows the next rate (rules 8 and 9: 0000:06EA-0714 against 0000:0748-07A8, 0000:07E8-082E against 0000:0865-08E6). Fault of the original (R18), reproduced.
2. The tax-rate event stores the new rate in a byte (`scratch_b`), so a rate above 255 wraps (05D0:25C6) (fault of the original (R18), reproduced).

## Open questions

1. What `oil_price_bc[p]` is: X1 names element `p` of DS:44D4 the "BC" of player `p` (a wealth measure; the label "BC:" is at 0000:11C5), and the rules above use it as stated; its meaning for the player is for `exchange.md` and `bank.md`.
2. Whether `house_value` (DS:44C8) holds the current player's house value at every month end: X1 names it "current player"; the routine that sets it for the current player is not part of this capability.
3. Real48 exactness: `profit * income_tax_rate / 100.0` and the fee products are Real48 operations; the amounts shown use `FormatMoney` (`bank.md`, 0DB6:0B1E). Which results must be bit-exact is for AR2 and the checklist (`standards` S2); none was measured on the stand. For the tests, `docs/test-strategy.md` § 2.5 gives the practice (KOM-98, accepted as test practice by the coordinator, not a ruling): a Real48 kept in state is compared as its six bytes, and a value only shown is compared as printed.
4. The hunt-4 finding F1 says the fee is the hired detective's; the decompile text of dc1 still calls it a friend's bill (see PR conflict list).
