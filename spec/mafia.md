# Mafia

## Overview

The mafia story is one chain of states per player, all driven from `U05D0.DailyEvents` (`05D0:19CE`, see
[events.md](events.md) for the chain and its notation: `p`, `U`, `Roll(n)`, `BC`, "yes", "ends").

1. A ransom demand: the player's wife is held (M8). Paying ends it (M10). Refusing (M9) marks the wife as lost and opens
   the mafia's interest.
2. The mafia demand (M2): a share of every month's income from now on.
3. While the share is charged, a detective may offer his help (M3) and then send reports (M4).
4. Freedom (M5): the share stops, by a police raid or after the seventh new report.
5. A new ransom demand (M8) needs both flags clear again: `wife_lost`, cleared only by a new bride (M6, `05D0:20B3`), and
   `ransom_refused`, cleared only by freedom (M5, `05D0:2084`). M6 tests only `wife_lost` (`05D0:2090`), so the bride and
   the freedom can come in either order; the ransom check tests `wife_lost` at `05D0:4BE1` and `ransom_refused` at
   `05D0:4C30`.

The monthly charging of the share and of the detective's fee happens at month end in MAIN and is specified in
[taxes.md](taxes.md); this file states only how each starts and ends (M7).

## State

| global | name (`re/globals.tsv`) | meaning |
|---|---|---|
| `DS:04F0` (base `DS:04EF`) | `ransom_refused` | 1 after a refused ransom; gates the mafia demand and blocks a new ransom (hunt 4 F7) |
| `DS:0502` (base `DS:0501`) | `wife_lost` | copy of `ransom_refused` set at the ransom; gates the new bride and picks «любовница» in the shop bill (F7) |
| `DS:04F6` (base `DS:04F5`) | `mafia_extorting` | the share is being charged |
| `DS:403C` (base `DS:403B`) | `mafia_share_percent` | percent of monthly income, 3..10; 0 = none |
| `DS:04FC` (base `DS:04FB`) | `detective_hired` | hired flag (hunt 4 F1) |
| `DS:04AC` (base `DS:04A6`) | `detective_fee_due` | monthly fee, 0 for a free detective (F1) |
| `DS:488E` | `detective_pick` | index into `detective_name` |
| `DS:4890` (base `DS:487F`) | `hired_detective_name` | the hired detective's name, string[16] |
| `DS:0598` | `detective_name` | table of 11 names ([ds-typed-constants.md](ds-typed-constants.md) table 19) |
| `DS:1054` | `greeting_word` | 6 greetings (table 21) |
| `DS:11AC` | `detective_report` | 10 reports, string[61] (table 24) |
| `DS:03B2` (base `DS:03B1`) | `detective_advice_count` | number of distinct reports received |
| `DS:4884` (base `DS:4882`) | `detective_advice_seen` | set of report numbers already shown |
| `DS:4000` (base `DS:3FFA`) | `lent_total` | money the player lent; part of the ransom |
| `DS:44F8` (base `DS:44F2`) | `player_money` | cash |
| `DS:469F` | `party_pending` | set by the new bride |

## Rules

- **M1. Start values.** `mafia_share_percent` is zeroed at game set-up (`0AB6:12CD`). Every other flag above is 0 until the
  rules below set it.
- **M2. Mafia demand** (`05D0:1B38`–`05D0:1C24`). If `ransom_refused[p]` and not `mafia_extorting[p]` and `U < BC *
  0.00019999999999997797` (0.0002): «Мафия» / «Ты помнишь как ты не пожалел своей жены?»; `mafia_extorting[p] := true`
  (`05D0:1BB1`); `mafia_share_percent[p] := Roll(8) + 2` (3..10, `05D0:1BB6`–`05D0:1BCC`); «Мафия» / «Теперь ежемесячно ты
  будешь платить нам N% от дохода!». Ends the chain.
- **M3. Detective's offer** (`05D0:1C27`–`05D0:1EAF`). If `mafia_extorting[p]` and not `detective_hired[p]` and `U <
  0.020000000000010232` (0.02): then if `U < 0.10000000000002274` (0.1) a free detective, `detective_pick := Roll(4)` (1..4),
  `detective_fee_due[p] := 0.0`; else a paid one, `detective_pick := Roll(7) + 4` (5..11), `detective_fee_due[p] := BC * U *
  2000.0 + BC * 1000.0` (`05D0:1CB5`–`05D0:1D3D`). `hired_detective_name[p] := detective_name[detective_pick]`
  (`05D0:1D41`–`05D0:1D69`). Messages: title `greeting_word[Roll(6)]`, text «Я » + name + «. Я могу помочь Вам»; then title
  the name, text «Мои услуги » + («бесплатны, у меня свои счеты с Мафией» if the fee is 0, else «будут стоить Вам в Месяц »
  + fee) + « [1 - Да]». `detective_hired[p] := yes` (`05D0:1E85`–`05D0:1EA4`); `detective_advice_count[p] := 0`
  (`05D0:1EAF`). Falls through, also when refused.
- **M4. Detective's report** (`05D0:1EB4`–`05D0:1F97`). If `detective_hired[p]` and `U < 0.040000000000020464` (0.04):
  `k := Roll(10)`. If `k` is in `detective_advice_seen[p]`, the chain **ends** with no message (`05D0:1EE8`–`05D0:1F11`).
  Else (`05D0:1F14`) `detective_advice_count[p] += 1`, `k` is added to the set, and the message titled with the detective's name shows
  `detective_report[k]`. Falls through.
- **M5. Freedom** (`05D0:1F9A`–`05D0:2084`). If `mafia_extorting[p]` and (`U < 0.005000000000002558 / BC` or
  `detective_advice_count[p] = 7`): «Радио Россия» / «Разоблачена крупная мафиозная группировка!»; «Полиция» / «Теперь Вы
  свободны от выплат!»; `mafia_share_percent[p] := 0`, `detective_advice_seen[p] := []`, `detective_hired[p] := false`,
  `detective_advice_count[p] := 0`, `mafia_extorting[p] := false`, `ransom_refused[p] := false` (`05D0:2028`–`05D0:2084`).
  `detective_fee_due[p]` is not cleared. Falls through. The `U` is drawn only when `mafia_extorting[p]`; the count test
  follows the draw. On the day of the seventh new report (M4), M5 fires in the same call.
- **M6. New bride** (`05D0:2089`–`05D0:20D3`). If `wife_lost[p]` and `U < 0.003999999999997783` (0.004): `wife_lost[p] :=
  false` (`05D0:20B3`); «Соседи» / «У Вас невеста? Поздравляем! Приглашай на свадьбу!»; `party_pending := 1`; restaurant
  visit (`05D0:20D0`, [restaurant.md](restaurant.md)). Ends the chain.
- **M7. Monthly charges.** At month end MAIN charges «Мафия» / «Должок » + `mafia_share_percent[p]` % of the month's profit
  while the percent is above 0 (`0000:03F6`–`0000:04A0`), and the detective's fee while `detective_hired[p]` and the fee is
  above 0 (`0000:0274`–`0000:031F`). The amounts and order are in [taxes.md](taxes.md). The share starts at M2 and stops at
  M5 (percent 0); the fee starts at M3 and stops at M5 (hired false).
- **M8. Ransom demand** (`05D0:4BDA`–`05D0:4D40`). If `wife_lost[p] = 0` and `U < BC * 3.999999999998449e-05` (0.00004) and
  `ransom_refused[p] = 0` (the draw comes between the two flag tests): «Спокойно!» / «Ваша жена в надежном месте»;
  `ransom := U * (lent_total[p]/10 + player_money[p]/10) + player_money[p]/1000` (`05D0:4C4C`–`05D0:4CED`, kept in
  `DS:448C`); «Выкуп!» / «Если хочешь увидеть ее живой, гони » + ransom; «Последнее предупреждение» / «Если согласен, нажми
  единицу, если нет - хорошенько подумай!».
- **M9. Ransom refused.** `ransom_refused[p] := not yes` (`05D0:4D43`–`05D0:4D62`), `wife_lost[p] := ransom_refused[p]`
  (`05D0:4D66`–`05D0:4D78`). If refused, nothing else happens now; the chain ends (`05D0:4D7C`–`05D0:4D8A`).
- **M10. Ransom paid** (`05D0:4D8D`–`05D0:4DEC`). «Молодец!» / «Ты себя спас от больших неприятностей!»;
  `player_money[p] -= ransom` (no check that the cash covers it). Ends the chain.

## Screens and texts

All are message boxes (`U0DB6.MessageBox`, `0DB6:0909`); texts are quoted above with their code addresses. Catalogue ids
are `str_05d0_<offset>`: «Мафия» `str_05d0_0c25`, «Ты помнишь как ты не пожалел своей жены?» `str_05d0_0c2b`, «Теперь
ежемесячно ты будешь платить нам » `str_05d0_0c54`, «% от дохода!» `str_05d0_0c7d`, «Я » `str_05d0_0c8a`, «. Я могу помочь
Вам» `str_05d0_0c8d`, «бесплатны, у меня свои счеты с Мафией» `str_05d0_0ca1`, «будут стоить Вам в Месяц »
`str_05d0_0cc7`, «Мои услуги » `str_05d0_0ce1`, « [1 - Да]» `str_05d0_0ced`, «Радио Россия» `str_05d0_0d17`, «Разоблачена
крупная мафиозная группировка!» `str_05d0_0d24`, «Полиция» `str_05d0_0d4f`, «Теперь Вы свободны от выплат!»
`str_05d0_0d57`, «Соседи» `str_05d0_0d95`, the bride text `str_05d0_0d9c`, «Спокойно!» `str_05d0_18f8`, «Ваша жена в надежном
месте» `str_05d0_1902`, «Выкуп!» `str_05d0_191d`, the demand `str_05d0_1924`, «Последнее предупреждение» `str_05d0_1948`, its
text `str_05d0_1961`, «Молодец!» `str_05d0_199e`, `str_05d0_19a7`. The detective names, greetings and reports are DS
strings (tables 19, 21, 24).

## Random draws

M2: one `U`, then `Roll(8)`. M3: `U` (0.02), `U` (0.1), then `Roll(4)` or `Roll(7)` and, for a paid detective, one `U` for
the fee; then `Roll(6)` for the greeting. M4: `U`, `Roll(10)`. M5: one `U`. M6: one `U`. M8: one `U` for the chance, one
for the ransom.

## Faults of the original

None found in these rules. The shared `{'1','Y'}` yes set (a Cyrillic «Д» counts as no) is stated in [events.md](events.md)
rule E3.

## Open questions

1. Settled (reproduced, tested; KOM-176): `detective_fee_due[p]` survives M5 (`the_fee_survives_freedom`,
   `the_seventh_report_frees_in_the_same_call`). A later M3 overwrites it before any new hiring, and the monthly charge is
   gated by `detective_hired`, so no extra charge follows (`a_month_end_with_a_hired_detective_shows_the_fee_box`); not
   checked on the stand.
2. Settled from the flag tests (Overview item 5): after a refused ransom, a new one needs both M6 and M5, in either order,
   and M5 needs the mafia demand (M2) first. How long the cycle takes in play is not measured on the stand.
3. Settled: the glossary has rows for detective («Частный детектив», `DS:05DC`, cited in the R13 `DS:OOOO` form the check
   accepts since KOM-71) and wife («жены», `05D0:0C2B`). Report has no printed word in the game, so it is listed with the
   English-only terms in the glossary's notes (KOM-176).
