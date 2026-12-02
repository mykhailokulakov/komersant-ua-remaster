# DC6 notes -- `U05D0.proc_19ce`, arms from `05D0:21F5` to `05D0:3A3F`

Task DC6 (KOM-12). Range: linear `05D0:21F5`-`05D0:3A3F` of `re/asm/05d0.asm` (2,396 listing lines, listing lines 2078-4473), from RE1's
first split (`re/procs.tsv`: `split 05d0 21f5`) to just before its second (`split 05d0 3a40`). Pseudo-code: `dc6.pas`. Globals:
`dc6.globals.tsv`. Far targets: `dc6.calls.tsv`. Terms follow `spec/glossary.md` (money, account, bank, interest, oil, barrel, car,
house, hospital, treatment, court, lottery, police, restaurant, income tax, fine, inheritance, will). Addresses are linear
(`05D0:21F5` = `05D0:21F5`; offset = linear - `05D0:0000`).

## How the range is built

`proc_19ce` is the game's daily random-events procedure (F12, F13): `MAIN.proc_11c9` calls it once per game day. It is one frame
with a chain of arms. Each arm tests its own condition and chance; if the event does not fire it falls or jumps to the next arm;
an event that fires ends with `jmp 05D0:4E59` (exit), so at most one event arm in this stretch fires per call, with two exceptions:
`Arm_085c7` rolls three independent events in a row, and `Arm_0914f` runs four sections in a row. The listing has 16 arm labels in
the range; **14 are real arm starts**. `05D0:25EB` is unreachable code (a `jmp 05D0:2604` right after `jmp 05D0:4E59` at `05D0:25E8`), and `05D0:34A5`
(`jmp 05D0:34AB`, after `jmp 05D0:4E59` at `05D0:34A2`, with no jump to it) is unreachable too; it lies inside `Arm_0914f`. Both are treated as part of the arm before them (KOM-36 nit). The
only cross-arm jump inside the range is `05D0:29D8 -> 05D0:2C23` (F12). Two jumps leave the range, `05D0:3908` and `05D0:3920` -> `05D0:3A40`, DC7's
first arm. No other procedure of `re/procs.tsv` lies in the range, so each arm has one routine in `dc6.pas` (S3.1).

Shared locals touched here: `[bp-0200]`, `[bp-0300]`, `[bp-0400]`, all `string[255]` scratch buffers for message text (`strbuf_a`,
`_b`, `_c`). No other local is used (DC5 and DC7 name the other 12).

Common helpers (details in `dc6.calls.tsv`): `Msg(title, text)` is a modal message box and the arm stores the key in `last_key`
(`DS:1D0F`); `Roll(n)` = `Random(n)+1`; `MoneyToStr(s, amount, with_unit)` writes an amount as text; `AmountEvent(A, B, C)`
(`U05D0.proc_0000`) computes `amount = A + Rnd*B'` (`B' = |B|*A` when `B <= 0`, and 1.0 if the result is 0) and adds `C*amount` to
the player's cash, `C = +1` pays him and `C = -1` charges him; the amount is left in `DS:448C`.

## Routines (one per arm)

`w` below is `player_wealth[p]` (`DS:44D4[p]`, name uncertain, Open question 1). `Rnd < x` is the chance of the event.

| arm | address | event | chance and conditions | effect | UI text (address) |
|---|---|---|---|---|---|
| `Arm_07ef5` | `05D0:21F5` | car accident | owner of a car (`player_car[p]>0`) and `Rnd < 0.009/(player_car^2+1), player_car = car number (F8)` | with `car_insured` the player gets `insurance_percent% * car_value` added to cash; car value and car are removed | 'Примите соболезнования' / 'Вашa машина попала в аварию' (`0dce`, `0e2b`); then, if `DS:4698`, 'Страховое агенство' / 'Мы выплатим N% стоимости машины!' (`0dfa`, `0e0d`) |
| `Arm_08080` | `05D0:2380` | a relative dies | `Rnd < 0.003`; relative `Roll(6)` | with chance `8/w` he leaves money: `AmountEvent(1000, -100, +1)` = 1000 + Rnd*100000; otherwise estate debts: `AmountEvent(deposit/10000 + cash/1000, -w/4, -1)` charged | 'Инюрколлегия' (`0e5b`), 'Завещание' (`0e8f`), texts `0e68`, `0e99`, `0eb1` |
| `Arm_0825b` | `05D0:255B` | new income tax rate | `Rnd < 0.005` and `month_number > 1` | new rate = `Round(w/6*Rnd + 1)` percent (low byte), only if different from the current `income_tax_rate` | one of three authorities `Roll(3)` (`1b87` table), 'Установить подоходный налог в размере N%' (`0ed8`) |
| `Arm_0836b` | `05D0:266B` | bank 'Ivanov & Co.' fails | deposit > 0 and `Rnd < w*0.00005` | deposit becomes `((d/3*Rnd2) + (d/5*Rnd1)) + d/10` (two draws, Rnd1 first), is added to cash, the deposit and 12 `term_deposit` slots are zeroed | 'Программа 120+30' / 'Обанкротился банк Ivanov & Co.' (`0f01`,`0f12`); 'Банк Ivanov & Co.' / 'Мы сможем вернуть лишь ' (`0f31`,`0f43`) |
| `Arm_085c7` | `05D0:28C7` | car confiscated; house requisitioned; President's decree | three separate rolls: `w*0.00004`, `w*0.00004`, `w*0.00001` | car: car and value zeroed. House: house and value zeroed. Decree: `lost = cash*(Random(30)+10)/100` taken, then `lost/(Rnd*3+1.2)` given back; a newspaper comment (`Roll(10)` paper, text by paper>5); 20% a bank advertisement | 'ОМОН' (`0f5b`,`0f60`); 'Горсовет' (`0f93`,`0f9c`); 'Указ ПРЕЗИДЕНТА' (`0fce`,`0fde`); 'ГосБанк' (`100f`: `1017`, `1038`); 'Газета ' (`1050`); 'Реклама' (`1058`,`1060`) |
| `Arm_08923` | `05D0:2C23` | oil price shock | oil held `> 1000` barrels and `Rnd < 0.006` | `factor = Random(4)+1.12`; with chance 30% price := Round(price/factor), else Round(price*factor); result written to `oil_price_history[month]`; news item `Roll(5)` (item 4 adds a city `Roll(10)`) | 'Программа "Время"' (`1084`), 'Super Channel' (`1096`), `10a4`, `10bc`; tables `1a3f`, `1960`, `1a56` |
| `Arm_08b22` | `05D0:2E22` | homeless illness | no house and `Rnd < 0.05` | `hospital_days = Roll(14)+10`; disease `Roll(6)` | 'Больница' / 'Ночуя на улице вы заболели ' (`10c3`,`10cc`) |
| `Arm_08b9b` | `05D0:2E9B` | food poisoning | `restaurant_visits = 5` and `Rnd < 0.05` | visits +1, `hospital_days = Roll(7)+10`; dish `Roll(10)` | 'Больница' / 'Будучи намедни в ресторане вы отравились ' (`10e8`) |
| `Arm_08c1e` | `05D0:2F1E` | alcoholism | `restaurant_visits > Roll(5)+15` and `Rnd < 0.005` | visits := 0, `hospital_days = Roll(10)+20` | 'Доктор' (`1112`,`1119`), 'НаркДиспансер' (`114b`,`1159`) |
| `Arm_08ca0` | `05D0:2FA0` | trouble at home | oil held = 0 (Open question 2), house, `Rnd < 0.05` | months 1, 2, 10, 11, 12: illness, `hospital_days = Roll(10)+7`. Other months: `Roll(4)`; 1 = flood, `AmountEvent(house/4, -2, -1)`; 2-4 = burglary, `AmountEvent(cash/100, -25, -1)` | 'Больница' (`11a6`), 'Секретарь' (`11ce`), 'Cчет за ремонт' (`11f4`,`1203`), 'Полиция' (`0d4f`,`1218`) |
| `Arm_08e75` | `05D0:3175` | bill from shop / wife / mistress | `Rnd < w*0.0001` | `AmountEvent(cash/4000, -(shop/2), -1)`, shop `Roll(8)`; ' магазина' added for shop > 5 | 'Счет из ' (`1247`), 'Ваша ' (`1250`), ' должна нам ' (`1256`) |
| `Arm_08fce` | `05D0:32CE` | parking fine | car and `Rnd < w*0.00005` | `AmountEvent(cash/10000, -2, -1)` | 'Полиция' / 'За стоянку в неположенном месте с Вас штраф ' (`1263`) |
| `Arm_090a1` | `05D0:33A1` | lottery | `month_number > 3` and `Rnd < 0.01/w` | `AmountEvent(1000, -1000, +1)` = 1000 + Rnd*1,000,000 | 'Банк Petrov & Co.' / 'Вы выграли в лотерею ' (`1290`,`12a2`) |
| `Arm_0914f` | `05D0:344F` | restaurant offer; stolen-oil case; court verdict; oil depot fire | see below | see below | see below |

### `Arm_0914f` sections

A. **Restaurant offer** (`05D0:344F`-`05D0:34AA`): `Rnd < 0.005` and `stolen_oil_bought[p]=0` and `court_wanted[p]=0`; 'Секретарь' asks 'Не хотите ли
расслабиться, сходить в ресторан [1 - да]' (`12b8`); key '1' or 'Y' (the code-segment set `cs:0cf7`, bits 49 and 89) calls the restaurant scene
`U05D0.proc_02e6` (DC5), any other key exits.
B. **Stolen oil** (`05D0:34AB`-`05D0:36D5`), when `stolen_case_timer[p] = 1`: if `stolen_oil_bought[p]` is set, the police take the stolen barrels
from the player's oil (`oil -= stolen_oil`), ask whether he goes to court ('Полиция: Вам продали ворованную нефть!', `12ef`, `1316`),
`court_wanted := (key = '1')`; if his oil is now negative, a fine `AmountEvent(|oil|*oil_price, 0, -1)` is charged and the oil set
to 0 ('Кстати, за торговлю ворованной нефтью - штраф ', `1353`); `stolen_case_timer := Roll(5)+5` if he wants a trial, else 0. If not
bought: 'Суд' 'Мы приняли дело на рассмотрение' (`1386`), `court_timer := Roll(20)+10`, `stolen_case_timer := 0`.
C. **Court verdict** (`05D0:36D6`-`05D0:38DD`), when `court_timer[p] = 1`: value = `stolen_oil[p] * stolen_oil_price`; with chance 10% the case is lost
('К сожалению, ничем не можем помочь!', `13a6`), costs = `value/100*Rnd + 1`; else 'Поздравляем, дело выграно, Вам вернут деньги!'
(`13ca`), `court_refund` added to cash and cleared, costs = `value/20*Rnd + 10`; then 'Судебные издержки составили ' (`13f8`) and
cash -= costs.
D. **Oil depot fire** (`05D0:38DE`-`05D0:3A3D`): oil held `> 900` and `Rnd < 0.001`: burnt = `oil/100 + oil/2*Rnd`; 'Пожарная часть' 'На нефтехранилище
пожар' (`1424`), 'Сводка' 'Сгорело N баррл. нефти' (`143c`, `1443`, `144c`); oil -= burnt. If D does not fire, control reaches DC7's
first arm at `05D0:3A40`.

## Mechanics (rules found in this range)

- Events are checked in the order of the table, once per game day, for the current player (`DS:4695`); a firing event ends the chain
  (sections B-D of `Arm_0914f` are reached on every pass that gets there, see above).
- Chances are per day and mostly proportional to `w` (`player_wealth`): confiscations and the decree 0.004%, 0.004%, 0.001% times `w`; bank
  failure 0.005% times `w` (deposit > 0); shop bill 0.01% times `w`; parking fine 0.005% times `w`. The inheritance chance `8/w` and the lottery
  chance `0.01/w` shrink as `w` grows.
- Illness always sets `hospital_days` (days in hospital) to a roll: 11-24 homeless, 11-17 poisoning, 21-30 alcoholism, 8-17 no heating.
  MAIN bills the treatment (F13).
- Money events use one routine, `AmountEvent`; a negative second argument means "up to that many times the first argument".
- The lottery pays 1000-1,001,000; the inheritance 1000-101,000.
- Oil: the price moves by 1.12, 2.12, 3.12 or 4.12 times, up 70% of the time and down 30%, and only if the player holds more than 1000
  barrels. Holding no oil at all is required for the house-trouble arm (Open question 2).
- Constants: every Real48 immediate in the range is in `dc6.pas`, with `tools/real48.py`'s decoded value. 66 triples were found by a
  script (3 of them the zero Real compared against, one the zero Real passed to `AmountEvent` at `05D0:35DB`), and each is cited by its address.

## Random rolls (what each decides)

`Random(30)+10` (`05D0:29FC`): percent of cash withdrawn by the decree (10-39). `Random(4)` (`05D0:2C6C`): oil factor, 1.12-4.12. `Roll(n)` (1..n):
12 relative-type slot `05D0:23A0` (stored in `DS:468C`, never used again in this range); 6 relative `05D0:23BB`; 3 tax authority `05D0:2628`; 10 newspaper
`05D0:29DE`; 5 news item `05D0:2D3F`; 10 city `05D0:2D73`; 6 disease `05D0:2E5D`, `05D0:301C`; 14, 7, 10, 10 hospital days (`05D0:2E81`, `05D0:2F04`, `05D0:2F86`, `05D0:3040`); 10 dish
`05D0:2EE1`; 5 restaurant threshold `05D0:2F21`; 4 flood or burglary `05D0:306F`; 8 shop `05D0:31B6`; 5 and 20 case timers (`05D0:366D`, `05D0:36AE`). Every
`RandomReal` is compared with a constant listed in `dc6.pas`.

## Open questions

1. **What is `DS:44D4[p]` (`player_wealth`)?** It appears in 8 formulas as a size measure (chance `8/w`, `0.01/w`, `w*0.00004`, tax `w/6*Rnd+1`, ...).
   The tax formula yields a percent below 100 only if `w` is small (the result is cut to one byte at `05D0:25C6`), the chance formulas suggest values near 100-1000.
   `dc6.globals.tsv` names it `player_wealth[p]?`; X1 must settle it with DC1-DC4, which compute it.
2. **House trouble runs only with no oil in stock** (`05D0:2FB3`-`05D0:2FC6`: `RealCmp(DS:452E[p], 0.0)`, skipped unless equal). The arm's own texts
   ('без отопления' `11a6`, 'Не работает энергетическая установка!' `11ce`, 'Отказала сигнализация' `1218`) fit "no oil, no heating or power", so
   this is probably intended; the remake should confirm it with the owner before keeping or dropping it.
3. **Car accident, insurance flags.** `DS:4697` (car insurance, MAIN `0000:301C`) gates the payout (`05D0:2298`). `DS:4698` (house insurance, MAIN `0000:310A`) gates only
   the message 'Мы выплатим N% стоимости машины!' (`05D0:2340`) and is then cleared (`05D0:2378`; also `05D0:21ED` in DC5's range). `DS:4697` has one write, MAIN `0000:301C`
   (`0000:3014`-`0000:301C`): 0 when the player declines the question, 1 on '1' or 'Y'; nothing else clears it. Both flags are single bytes shared by all players, so one
   player's answer gates another player's payout. Probably an original slip; AR1/AR2 decide whether to keep it.
4. **Aliasing at index 0.** `DS:03C4` is both `month_number` = year_number*12 + month (F3; unindexed, `05D0:2573`, `05D0:33A1`; both guards are always true in play) and element 0 of `court_timer[p]` (`[di+03c4]`); `DS:44D4` is both
   `oil_price` (unindexed) and element 0 of `player_wealth[p]`. This works if players are numbered from 1. The player index range is not shown in
   this range (`DS:4695` is set at `0DB6:151F` to 1 in U0DB6).
5. **Who sets `court_refund` (`DS:4492`) and `stolen_oil_bought` (`DS:04E9`)?** Not in this range. `stolen_oil` and `stolen_oil_price` are set in DC5's range (`05D0:0604`, `05D0:0579`).
   The timers are decremented in `proc_19ce` itself, in DC5's range: `DS:03CE[p]` at `05D0:1B17` and `DS:03C4[p]` at `05D0:1B34`, each while its value is above 1 (`05D0:1B07`, `05D0:1B24`).
6. **`DS:4691` (`insurance_percent`)** is printed as a percent and used as the payout share; it is set in MAIN (`0000:2FC0`) and in U0AB6 (`0AB6:106D`, linear `0AB6:106D`); its value range is not seen here.
7. **Meaning of `term_deposit[k][p]`** (`DS:401E + 1Eh*k + 6p`, `k = 1..12`): only the zeroing is in this range.
8. **Names of the callees** (`AmountEvent`, `Msg`, `Roll`, `MoneyToStr`, `RestaurantVisit`) are proposals; contracts were read from the code
   (`dc6.calls.tsv`). `proc_0909` is a UI routine of U0DB6 (contract only).
9. **Typos kept as printed**: 'выграли' (`12a2`, `13ca`), 'Вашa' with a Latin `a` (`0e2b`), 'Cчет' with a Latin `C` (`11f4`),
   'баррл.' (`144c`), 'Инюрколлегия' (`0e5b`). The glossary and TR1 decide how to treat them.
10. **`DS:469A`, `DS:468C-468e`** are shared scratch bytes used only within one arm at a time; they are named by use, not as game concepts.
11. **`StrReal` widths in the tax message**: `Str(rate:2:0)` (`05D0:2610`-`05D0:2614`) prints a whole percent; `new_rate` is a byte so it wraps above 255.
12. **Dead code**: `05D0:25EB` and `05D0:34A5` are unreachable. The 14 arm count differs from the 16 labels printed by `annotate.py` (KOM-36 item).
