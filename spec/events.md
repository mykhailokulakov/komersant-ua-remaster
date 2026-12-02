# Events

## Overview

Once per game day, MAIN calls `U05D0.DailyEvents` (`05D0:19CE`, far, no arguments) for the current player, at `0000:19A6`,
from the daily tick (the tick itself is in [turn-calendar.md](turn-calendar.md); the call is skipped while the player is in
hospital). `DailyEvents` is one procedure: a chain of checks run in listing order. Each check rolls its own chance; if it
does not fire, control goes on to the next check. A check that **ends the chain** jumps to the epilogue `05D0:4E59`, so
nothing after it runs that day. A few checks **fall through** after acting. All chances below are per call, that is per
day of the current player.

Money events go through `AmountEvent` (`05D0:0000`, rule E1). Checks whose subject belongs to another capability are listed
here in their place in the chain, with their trigger and effect, and link that capability's file for its state. The mafia
checks and the ransom are in [mafia.md](mafia.md); the racetrack and the casino arms only call those screens
([races.md](races.md), [casino.md](casino.md)).

Notation. `p` is `current_player` (`DS:4695`, 1..5). `U` is one `System.RandomReal` draw in [0, 1). `Random(n)` is 0..n-1.
`Roll(n)` is `U0DB6.RandomRange1` (`0DB6:19C0`) = `Random(n) + 1`, so 1..n. `BC` is `oil_price_bc[p]` (`DS:44D4`, elements
1..5; element 0 is the oil price, the daily panel prints it after `BC:` at `0000:11C5`). Every chance constant is the stored
Real48 value printed by `tools/real48.py`; the decimal in brackets is the intended value.
A message is `U0DB6.MessageBox` (`0DB6:0909`): a modal box with a title and a text; the key pressed is stored in
`last_key` (`DS:1D0F`). Before it draws, it drops every key typed and not yet read (`while KeyPressed do ReadKeyExt`,
`0DB6:0940-0950`); after its key it clicks, `Sound(1000)`, `Delay(2)`, `NoSound` (`0DB6:0AB2-0AC4`). Neither step tests the
sound setting (`DS:469E`). Every box of the game is this routine, so this holds for the boxes of every capability. "Yes" means `last_key` in the set `{'1','Y'}` (`05D0:0CF7`): the digit one or a Latin `Y`
(rule E3).

## State

| global | name (`re/globals.tsv`) | use here |
|---|---|---|
| `DS:4695` | `current_player` | index `p` |
| `DS:44F8` (base `DS:44F2`) | `player_money` | cash, changed by most arms |
| `DS:4516` (base `DS:4510`) | `player_land` | acres; earthquake, bomber, parcel, land deal |
| `DS:4534` (base `DS:452E`) | `player_oil` | barrels; house trouble, oil shock, depot fire, stolen oil |
| `DS:44D4` | `oil_price_bc` | [0] oil price, [p] BC |
| `DS:44CE` | `land_price` | parcel gift, land offer |
| `DS:4000` (base `DS:3FFA`) | `lent_total` | money the player lent (hunt 4 F6; glossary `interest on money lent` is its interest); bank failure, ransom |
| `DS:4042` (base `DS:401E`) | `lent_balance` | per-month lending slots, zeroed by the bank failure |
| `DS:44C2`, `DS:44C8` | `car_value`, `house_value` | zeroed by losses |
| `DS:4879` (base `DS:4878`) | `player_car` | car number, 0 = none |
| `DS:487F` (base `DS:487E`) | `house_rooms` | rooms, 0 = no house |
| `DS:0508`, `DS:050E` | `house_fire_pending`, `car_accident` | pending flags |
| `DS:4691`, `DS:4692` | `car_insurance_percent`, `house_insurance_percent` | payout percent |
| `DS:4697`, `DS:4698` | `car_insured`, `house_insured` | single bytes shared by all players |
| `DS:03BE` (base `DS:03BD`) | `hospital_days_left` | days in hospital |
| `DS:03B8` (base `DS:03B7`) | `restaurant_visits` | poisoning, alcoholism |
| `DS:449E` | `income_tax_rate` | new rate arm |
| `DS:03C4` | `month_number` | `year_number*12 + month` (hunt 4 F3) |
| `DS:03A6`, `DS:03A2` | `month`, `weekday` | house trouble months; casino weekend |
| `DS:4674`, `DS:467E`, `DS:03A4` | `birthday_day`, `birthday_month`, `day_of_month` | birthday |
| `DS:46A0`, `DS:03A3` | `anniversary_on`, `year_number` | anniversary |
| `DS:469F` | `party_pending` | restaurant gift and bill |
| `DS:03D0`, `DS:03C6`, `DS:04EA`, `DS:04E4` | `stolen_oil_timer`, `court_timer`, `stolen_oil_flag`, `court_case_pending` | stolen-oil case |
| `DS:03DA`, `DS:03AA`, `DS:4492` | `oil_offer_barrels`, `oil_offer_price`, `oil_deal_cost` | stolen-oil case and court |
| `DS:448C` | `amount` | last drawn amount |
| `DS:4552` | `play_time_origin` | parcel bomb adds 3 |
| `DS:469E` | `sound_on` | sounds only |
| `DS:0502` (base `DS:0501`) | `wife_lost` | picks «жена» or «любовница» in the shop bill |

## Rules

### Shared routine

- **E1. AmountEvent(A, B, C)** (`05D0:0000`–`05D0:00FD`, far, `retf 12h`). If `B` is not above 0 (`05D0:0013`), `B := |B| * A`
  (`05D0:0029`–`05D0:0035`). Then `amount := A + U * B` (`05D0:0043`–`05D0:006B`, stored in `DS:448C`); an amount of exactly 0
  becomes 1.0 (`05D0:0080`–`05D0:0093`). Then `player_money[p] += C * amount` (`05D0:0099`–`05D0:00F6`). The callers pass
  `C = +1.0` for a gain and `C = -1.0` for a charge. So a negative `B = -k` means "A plus up to k times A".
- **E2. Order.** The checks run in the order E4 to E34 (listing order `05D0:19DD`–`05D0:4E52`); "ends" means a jump to
  `05D0:4E59`. A check that ends the chain stops every later check that day.
- **E3. Yes keys.** Every yes/no question tests `last_key` against `{'1','Y'}` (set literal `05D0:0CF7`, bits 0x31 and 0x59).
  The prompts print «[1 - Да]»; a Cyrillic «Д» counts as no.

### Prologue stretch (`05D0:19DD`–`05D0:21F4`)

- **E4. Birthday** (`05D0:19DD`–`05D0:1A1A`). If `birthday_month[p] = month` and `birthday_day[p] = day_of_month`:
  `party_pending := 1`, message «Секретарь» / «Поздравляю с днем рождения!», then the restaurant visit `05D0:02E6`
  ([restaurant.md](restaurant.md)). Falls through.
- **E5. Anniversary** (`05D0:1A1E`–`05D0:1A8E`). If `anniversary_on` and `U < 0.010000000000005116` (0.01): «Друзья» /
  «Поздравляем с юбилем - N лет в Бизнесе» with `N = year_number` (width 3), `WaitSeconds(1)`, restaurant visit. It does not
  set `party_pending`. Falls through.
- **E6. Fire roll** (`05D0:1A92`–`05D0:1AFA`). If `U < 0.009000000000000341 / (r*r + 1)` (0.009), `r = house_rooms[p]`:
  `house_fire_pending[p] := (r > 0)`. Falls through; the fire itself is E9.
- **E7. Countdowns** (`05D0:1AFE`–`05D0:1B34`). `stolen_oil_timer[p]` and `court_timer[p]` each go down by 1 while above 1.
  The value 1 is what E26 and E27 test.
- **E8. Mafia and ransom checks:** the mafia demand (`05D0:1B38`, ends), the detective's offer (`05D0:1C27`), the
  detective's report (`05D0:1EB4`; a repeated report ends the chain), freedom from the mafia (`05D0:1F9A`) and a new bride
  (`05D0:2089`, ends). All are specified in [mafia.md](mafia.md) (rules M2–M6).
- **E9. House fire** (`05D0:20D6`–`05D0:21F2`). If `house_fire_pending[p]`: clear it; if `house_insured`, `player_money[p] +=
  house_insurance_percent * house_value / 100` (`05D0:2114`–`05D0:2181`); `house_value := 0`, `house_rooms[p] := 0`;
  «Примите соболезнования» / «Ваш дом сгорел дотла»; if insured, «Страховое агенство» / «Мы выплатим N% стоимости дома»;
  `house_insured := 0` (`05D0:21ED`). Ends. House state: [estate.md](estate.md).

### Middle stretch (`05D0:21F5`–`05D0:3A3F`)

- **E10. Car accident** (`05D0:21F5`–`05D0:237D`). If `U < 0.009000000000000341 / (c*c + 1)`, `c = player_car[p]`:
  `car_accident[p] := (c > 0)`. If it is set: clear it; if `car_insured` (`DS:4697`, `05D0:2298`), `player_money[p] +=
  car_insurance_percent * car_value / 100`; `car_value := 0`, `player_car[p] := 0`; «Примите соболезнования» / «Вашa
  машина попала в аварию»; **if `house_insured` (`DS:4698`, `05D0:2340`)** «Страховое агенство» / «Мы выплатим N% стоимости
  машины!»; `house_insured := 0` (`05D0:2378`). Ends. Fault F5. Car state: [car.md](car.md).
- **E11. Relative dies** (`05D0:2380`–`05D0:2558`). If `U < 0.0030000000000001137` (0.003): `relative[Roll(6)]` (`DS:14D8`,
  after a discarded `Roll(12)` at `05D0:2398`) in «Инюрколлегия» / «С прискорбием сообщаем, что у Вас умер…». Then if
  `U < 8.0 / BC` (`05D0:23EB`–`05D0:2419`): inheritance `AmountEvent(1000.0, -100.0, +1.0)` (1000 to 101000), «Завещание» /
  «Вы получили наследство …»; else estate debts `AmountEvent(lent_total[p]/10000 + player_money[p]/1000, -(BC/4), -1.0)`
  (`05D0:2499`–`05D0:250D`; `B` is negated only when not 0), «Завещание» / «Вы, как наследник, должны кредиторам …». Ends.
- **E12. New income tax rate** (`05D0:255B`–`05D0:2668`). Trigger: `U < 0.005000000000002558` (0.005) and `month_number > 1`
  (`05D0:2573`; always true in play, hunt 4 F3). The new rate, the message and the case where the rate is unchanged (which
  ends the chain with no message) are in [taxes.md](taxes.md) rule 11. Ends the chain either way.
  `05D0:25EB` (`jmp 05D0:2604`) is unreachable code inside this check, not a check of its own.
- **E13. Bank failure** (`05D0:266B`–`05D0:28C4`). If `lent_total[p] > 0` and `U < BC * 4.999999999999449e-05` (0.00005):
  «Программа 120+30» / «Обанкротился банк Ivanov & Co.»; with `d = lent_total[p]` and two draws `U1` then `U2`,
  `lent_total[p] := (d/3 * U2 + d/5 * U1) + d/10` (`05D0:26E6`–`05D0:278F`); «Банк Ivanov & Co.» / «Мы сможем вернуть лишь
  …»; `player_money[p] += lent_total[p]`; `lent_total[p] := 0`; `lent_balance[k][p] := 0` for k = 1..12
  (`05D0:2883`). Ends. Lending: [bank.md](bank.md).
- **E14. Car confiscated** (`05D0:28C7`–`05D0:2930`). If `U < BC * 3.999999999998449e-05` (0.00004): «ОМОН» / «Мы тут ревизию
  провели у Вас и изъяли Вашу машину.»; `player_car[p] := 0`, `car_value := 0`. Falls through to E15.
- **E15. House requisitioned** (`05D0:2932`–`05D0:299B`). If `U < BC * 3.999999999998449e-05`: «Горсовет» / «Мы решили передать
  Ваш дом ветеранам перестройки.»; `house_rooms[p] := 0`, `house_value := 0`. Falls through to E16.
- **E16. Banknote decree** (`05D0:299D`–`05D0:2C20`). If not `U < BC * 9.999999999996123e-06` (0.00001), go to E17
  (`05D0:29D8`). Else: `paper := Roll(10)`; «Указ ПРЕЗИДЕНТА» / «Изъять из обращения 50-ти и 100-Гроблевые купюры»;
  `lost := player_money[p] * (Random(30) + 10) / 100` (10–39 %, `05D0:29F8`–`05D0:2A31`); «ГосБанк» / «У Вас было таких
  купюр на сумму …»; `player_money[p] -= lost`; `back := lost / (U*3.0 + 1.2000000000007276)` (1.2, `05D0:2AD2`–`05D0:2AE4`);
  «ГосБанк» / «Мы можем обменять лишь …»; `player_money[p] += back`; title «Газета » + `newspaper[paper]` (`DS:181C`), text
  `speculator_remark[paper > 5]` (`DS:1794`); then if `U < 0.20000000000004547` (0.2) «Реклама» / «Храните деньги в Банке
  Ivanov & Co.». Ends.
- **E17. Oil price shock** (`05D0:2C23`–`05D0:2E1F`). If `U < 0.006000000000000227` (0.006) and `player_oil[p] > 1000.0`:
  `factor := Random(4) + 1.1200000000008004` (1.12); `fell := U < 0.3000000000001819` (0.3, `DS:469A`); oil price
  (`DS:44D4` element 0) `:= Round(price / factor)` if `fell`, else `Round(price * factor)`; news «Программа "Время"» with
  `oil_news[Roll(5)]` (`DS:1A78`), item 4 followed by `city[Roll(10)]` (`DS:196C`); «Super Channel» / «В результате чего
  нефть подорожала в / упала в цене в F раза!» (factor with 2 decimals); `oil_price_history[month] := price`
  (`05D0:2DFC`). Ends. Oil market: [exchange.md](exchange.md).
- **E18. Homeless illness** (`05D0:2E22`–`05D0:2E98`). If `house_rooms[p] = 0` and `U < 0.05000000000001137` (0.05):
  «Больница» / «Ночуя на улице вы заболели » + `disease[Roll(6)]` (`DS:18EE`); `hospital_days_left[p] := Roll(14) + 10`.
  Ends. Treatment billing: [turn-calendar.md](turn-calendar.md).
- **E19. Food poisoning** (`05D0:2E9B`–`05D0:2F1B`). If `restaurant_visits[p] = 5` and `U < 0.05000000000001137`: visits + 1;
  «Больница» / «Будучи намедни в ресторане вы отравились » + `dish[Roll(10)]` (`DS:0654`); `hospital_days_left[p] :=
  Roll(7) + 10`. Ends.
- **E20. Alcoholism** (`05D0:2F1E`–`05D0:2F9D`). If `restaurant_visits[p] > Roll(5) + 15` and `U < 0.005000000000002558`:
  visits := 0; «Доктор» / «Частые походы в ресторан обернулись алкоголизмом!»; «НаркДиспансер» / «Ничего, полежите у нас
  месяцок, поправитесь!»; `hospital_days_left[p] := Roll(10) + 20`. Ends.
- **E21. House trouble** (`05D0:2FA0`–`05D0:3172`). Runs only if `player_oil[p] = 0.0` exactly (`05D0:2FB3`–`05D0:2FC6`,
  fault F3), then `U < 0.05000000000001137`, then `house_rooms[p] > 0`. If `month` is in {1, 2, 10, 11, 12} (set
  `05D0:1186`): «Больница» / «Ночуя в доме без отопления вы заболели » + `disease[Roll(6)]`, `hospital_days_left[p] :=
  Roll(10) + 7`. Otherwise «Секретарь» / «Не работает энергетическая установка!», then `Roll(4)`: 1 is a flood,
  `AmountEvent(house_value/4, -2.0, -1.0)`, «Cчет за ремонт» / «Дом затопило, с Вас …»; 2–4 is a burglary,
  `AmountEvent(player_money[p]/100, -25.0, -1.0)`, «Полиция» / «Отказала сигнализация, у Вас украли …». Ends.
- **E22. Shop bill** (`05D0:3175`–`05D0:32CB`). If `U < BC * 9.999999999998899e-05` (0.0001): `shop := Roll(8)`;
  `AmountEvent(player_money[p]/4000, -(shop/2), -1.0)`; title «Счет из » + `shop_genitive[shop]` (`DS:1418`) + « магазина»
  when `shop > 5`; text «Ваша » + `debtor_relation[wife_lost[p]]` (`DS:00E8`: 0 «жена», 1 «любовница») + « должна нам » +
  amount. Ends.
- **E23. Parking fine** (`05D0:32CE`–`05D0:339E`). If `U < BC * 4.999999999999449e-05` and `player_car[p] > 0`:
  `AmountEvent(player_money[p]/10000, -2.0, -1.0)`; «Полиция» / «За стоянку в неположенном месте с Вас штраф …». Ends.
- **E24. Lottery** (`05D0:33A1`–`05D0:344C`). If `month_number > 3` (always true in play, hunt 4 F3) and `U < 0.010000000000005116
  / BC`: `AmountEvent(1000.0, -1000.0, +1.0)` (1000 to 1001000); «Банк Petrov & Co.» / «Вы выграли в лотерею …». Ends.
- **E25. Restaurant invitation** (`05D0:344F`–`05D0:34AA`). If `U < 0.005000000000002558`, `stolen_oil_flag[p] = 0` and
  `court_case_pending[p] = 0`: «Секретарь» / «Не хотите ли расслабиться, сходить в ресторан [1 - да]». Yes: restaurant visit
  (`05D0:34A7`), then control goes on to E26 (`05D0:34AB`). No: ends (`05D0:34A2`). `05D0:34A5` (`jmp 05D0:34AB`) is unreachable code, not a check of its own.
- **E26. Stolen oil found** (`05D0:34AB`–`05D0:36D5`), when `stolen_oil_timer[p] = 1`. If `stolen_oil_flag[p]`:
  `player_oil[p] -= oil_offer_barrels[p]`, `oil_offer_barrels[p] := 0`; «Полиция: Вам продали ворованную нефть!» / «Мы
  вынуждены ее изъять. Не хотите ли обратиться в суд [1-Да]»; `court_case_pending[p] := (last_key = '1')` (only the digit,
  `05D0:3564`); if `player_oil[p] < 0`, fine `AmountEvent(|oil| * oil price, 0.0, -1.0)`, «Полиция» / «Кстати, за торговлю
  ворованной нефтью - штраф …», oil := 0; `stolen_oil_flag[p] := 0`; `stolen_oil_timer[p] := Roll(5) + 5` if a court case
  was asked for, else 0. If not `stolen_oil_flag[p]`: «Суд» / «Мы приняли дело на рассмотрение», `court_timer[p] := Roll(20)
  + 10`, `stolen_oil_timer[p] := 0`. Falls through. The oil purchase: [restaurant.md](restaurant.md).
- **E27. Court verdict** (`05D0:36D6`–`05D0:38DD`), when `court_timer[p] = 1`: `court_case_pending[p] := 0`, `court_timer[p] := 0`;
  `value := oil_offer_barrels[p] * oil_offer_price`. If `U < 0.10000000000002274` (0.1): «Суд» / «К сожалению, ничем не
  можем помочь!», `costs := value/100 * U + 1.0`. Else «Суд» / «Поздравляем, дело выграно, Вам вернут деньги!»,
  `player_money[p] += oil_deal_cost`, `oil_deal_cost := 0`, `costs := value/20 * U + 10.0`. Then «Суд» / «Судебные издержки
  составили …» and `player_money[p] -= costs`. Falls through. In play `value` is always 0, so the costs are exactly 1.0 (lost)
  or 10.0 (won): a case reaches the verdict only after E26 seized the oil, which zeroes `oil_offer_barrels[p]` (`05D0:3540`), and
  the only later write to it, the stranger's offer, first zeroes `court_timer[p]` (`05D0:0483`, [restaurant.md](restaurant.md)),
  so that case never reaches a verdict (KOM-168, reasoned from the listing, not recorded).
- **E28. Oil depot fire** (`05D0:38DE`–`05D0:3A3D`). If `player_oil[p] > 900.0` and `U < 0.0009999999999994458` (0.001):
  «Пожарная часть» / «На нефтехранилище пожар»; `burnt := oil/100 + oil/2 * U`; «Сводка» / «Сгорело N баррл. нефти»;
  `player_oil[p] -= burnt`. Ends. Otherwise control reaches E29 (`05D0:3908`, `05D0:3920`).

### Last stretch (`05D0:3A40`–`05D0:4E5C`)

- **E29. Earthquake** (`05D0:3A40`–`05D0:3BB2`). If `player_land[p] > 200.0` and `U < BC * 3.999999999998449e-05`:
  «МетеоСлужба» / «Крупное землетрясение!»; `lost := Random(Word(Round(land/2))) + land/100` (only the low word of the
  rounded value is the bound, `05D0:3B0F`); «Сводка» / «N акр. земли непригодно для использования»; `player_land[p] -= lost`.
  Ends.
- **E30. Atomic bomber** (`05D0:3BB5`–`05D0:3D27`). If `player_land[p] > 600.0` and `U < BC * 1.9999999999992246e-05`
  (0.00002): «Министерство Обороны» / «На Вашу землю случайно упал бомбардировщик с атомной бомбой!»; `lost :=
  Random(Word(Round(land/2))) + land/10` (`05D0:3C84`); same «Сводка» text; `player_land[p] -= lost`. Ends.
- **E31. Parcel** (`05D0:3D2A`–`05D0:4073`). If `U < 0.0004999999999997229` (0.0005): delivery fee `AmountEvent(BC*10, -5.0,
  -1.0)`, «Почтальон» / «Вам посылочка, за доставку -…». Then if `U < 0.8000000000001819` (0.8): gift `acres :=
  player_money[p] / land_price * 0.5 * U + 40.0`, «Дедушка» / «Внучек, шлю тебе дарственную на N акр. земли.»,
  `player_land[p] += acres`; ends. Otherwise the bomb: «Берегитесь» / «В посылке БОМБА с часовым механизмом!!!»; if `sound_on`
  (gate `05D0:3EE3`) ten ticks, each `Sound(100)`, `Delay(2)`, `NoSound`, `Delay(200)`, `Sound(200)`, `Delay(2)`, `NoSound`,
  `Delay(200)` (`05D0:3EED`–`05D0:3F3D`), then the siren `Sound(4040 - 20*i)`, `Delay(5)` for i = 1..200 (`05D0:3F3F`–`05D0:3F6F`),
  whose last 40 Hz sounds on; `WaitSeconds(1)` and `NoSound` (`05D0:3F71`–`05D0:3F79`) run whatever `sound_on` is;
  `car_value`, `house_value`, `player_car[p]`, `house_rooms[p]` all := 0
  (`05D0:3F7E`–`05D0:3FB5`); «Саперы» / «Взрывом разнесло вдребезги дом и машину!»; if `sound_on` (gate
  `05D0:3FCC`) the explosion sweep `Sound(40*i)`, `Delay(i)` for i = 1..100 (`05D0:3FD3`–`05D0:3FFE`); `WaitSeconds(1)` and
  `NoSound` (`05D0:4000`–`05D0:4008`) run whatever `sound_on` is; «Страховое агенство» /
  «Ущербы от взрывов не по нашей части!»; if `U < 0.10000000000002274`: «Доктор» / «Вас ранило осколками - срочно в
  больницу!», `hospital_days_left[p] := Roll(12) + 12`; `play_time_origin += 3` (`05D0:4060`, on both paths). Ends.
- **E32. Phone call** (`05D0:4076`–`05D0:4BD7`). If `U < 0.003999999999997783` (0.004):
  1. Caller `surname[Roll(18)]` (`DS:10D4`) into `caller_name` (`DS:46F4`); a 7-digit number of `Roll(10) - 1` digits, a
     first `'0'` becomes `'9'` (`05D0:40BE`–`05D0:4115`); «Секретарь» / «Вам звонил » + `address_form[Roll(5)]` (`DS:109C`) +
     surname + «. Просил срочно позвонить ему!».
  2. The «Телефон» window shows `surname.........ddd-dd-dd` and a keypad. The player presses seven keys
     (`U0DB6.ReadKeyExt`, `05D0:4337`). A digit key is flashed and beeps (`Sound(Ord(key)*50)`, if `sound_on`) and compared
     with the next digit (`05D0:4442`–`05D0:4453`); a wrong digit shows «Вы неправильно набрали номер» until a key is pressed
     and ends the chain. **A non-digit key is not compared and counts as a correct digit** (fault F2).
  3. The phone rings `n := Roll(7) + 2` times (3–9; 1 s tone, 2 s silence, each through `WaitSeconds`). `city_name :=
     city[Roll(10)]`; `price := land_price / (Random(2) + 1.2000000000007276)`; `acres := (player_money[p]/4 * U +
     player_money[p]/10) / price`. If `n > 7` or `acres < 1.0`: «Секретарь» / «Никого нет дома»; ends.
  4. Offer (`05D0:4675`): «Привет! Можно купить N акр. земли по P» and «Это город C. Ты можешь срочно вылететь?  [1 - Да]»,
     both titled with the caller's name. Not yes: ends.
  5. Ticket (`05D0:471E`): `AmountEvent(BC*50, -3.0, -1.0)`, «Секретарь» / «Билет на самолет стоил …», `WaitSeconds(2)`.
     Then if `U < 0.10000000000002274`: crash news («Внимание!», «Голос Америки», «Не волнуйтесь» / «Вы летели другим
     рейсом»), and if again `U < 0.10000000000002274`, «Доктор» and `hospital_days_left[p] := Roll(5) + 5`.
  6. Hijack: if `U < 0.20000000000004547`: «Стюардесса» texts with `country_accusative[Roll(6)]` (`DS:19E4`); flight back
     `AmountEvent(BC*100, -10.0, -1.0)`; caller: «Увы, ты опоздал на сделку, земля уже продана!»; «Билет на самолет обратно
     стоил …». Then if `U < BC * 0.0009999999999994458` (0.001): «Полиция» / «У вас террористы украли Ваш чемоданчик с
     деньгами», `AmountEvent(BC*1000, player_money[p]/10, -1.0)`, «Акт» / «Всего похищенно …»; else if `U <
     0.10000000000002274`: «Доктор», `hospital_days_left[p] := Roll(7) + 7`. Ends.
  7. Deal (`05D0:4AA2`): «Поздравляю с удачной сделкой!»; `AmountEvent(amount, -4.0, -1.0)` with `amount` the ticket just paid
     (`05D0:4AB4`–`05D0:4AD7`) charges the return ticket; then `player_money[p] := player_money[p] - price*acres - amount`
     (`05D0:4ADA`–`05D0:4B4A`) charges it again (fault F1); `player_land[p] += acres`; «Билет на самолет обратно стоил …»
     prints the ticket once. Ends.
  Sound sites (each `Sound` is gated on `sound_on`; the `Delay`, `NoSound` and `WaitSeconds` around it always run, except in
  the ticket sweep, whose `Delay(10)` is gated with its `Sound`):
  - the dial tone `Sound(600)` (gate `05D0:4314`, `05D0:431F`) as the keypad is drawn. It lasts until the first digit's
    `NoSound`, or, when no digit is pressed, until the first ring's `NoSound`;
  - each digit's `Sound(Ord(key)*50)` (gate `05D0:43BD`, `05D0:43CF`), then `Delay(400)` and `NoSound` (`05D0:43D8`,
    `05D0:43DD`);
  - the wrong-number loop after a wrong digit: `Sound(600)` (gate `05D0:44C3`, `05D0:44CE`), `Delay(600)`, `NoSound`,
    `Delay(400)` (`05D0:44D7`–`05D0:44E5`), until `KeyPressed` (`05D0:44EA`). The key is not read; the main loop reads it after
    the chain;
  - each ring: `Sound(600)` (gate `05D0:4528`, `05D0:4533`), `WaitSeconds(1)`, `NoSound`, `WaitSeconds(2)` (`05D0:453B`–`05D0:4548`),
    so the rings add `3n` to `play_time_origin` and last at most 27 s;
  - the ticket sweep after «Билет на самолет стоил …»: `Sound(40*i)`, `Delay(10)`, i = 1..100, the whole loop skipped when
    `sound_on` is 0 (gate `05D0:479F`, `05D0:47BC`, `05D0:47C5`), then `WaitSeconds(2)` and `NoSound` whatever `sound_on` is
    (`05D0:47D4`, `05D0:47D9`);
  - and every box's click (Overview).
  When the check does not fire, control goes to E33 (`05D0:408B`).
- **E33. Ransom** (`05D0:4BDA`–`05D0:4DEC`): see [mafia.md](mafia.md) rules M8–M10.
- **E34. Racetrack and casino** (`05D0:4DEE`–`05D0:4E52`). If `U < 0.0019999999999988916` (0.002): `U0DB6.Racetrack`
  (`05D0:4E03`), ends ([races.md](races.md)). Else if `weekday > 5` (Saturday or Sunday; Monday = 1) and `U <
  0.05000000000001137 / BC`: `U0DB6.Casino` (`05D0:4E52`) ([casino.md](casino.md)). The procedure ends either way.

## Screens and texts

Every text above is quoted from the listing at its cited address; the full set with catalogue ids is in
`spec/catalogue/part*.tsv` (ids `str_05d0_<offset>`, for example `str_05d0_0bd1` «Секретарь», `str_05d0_163e` «Телефон»,
`str_05d0_1717` «Билет на самолет стоил »). Tables used: `official_act` (`DS:1BA8`), `newspaper` (`DS:181C`),
`speculator_remark` (`DS:1794`), `oil_news` (`DS:1A78`), `city` (`DS:196C`), `disease` (`DS:18EE`), `dish` (`DS:0654`),
`shop_genitive` (`DS:1418`), `debtor_relation` (`DS:00E8`), `relative` (`DS:14D8`), `surname` (`DS:10D4`), `address_form`
(`DS:109C`), `country_accusative` (`DS:19E4`); their contents are in [ds-typed-constants.md](ds-typed-constants.md).

## Random draws

Draws happen in the order of the chain, only for checks that are reached, and every check draws its chance before any
other value. A check that tests a state condition first draws nothing when that condition fails (for example E13 when
`lent_total[p] = 0`, E17 rolls first and then tests the oil). Order per check, as listed in the rules; in particular:
E11 draws `Roll(12)` (discarded) then `Roll(6)` then the inheritance `U`; E13 draws `U1` before `U2`; E16 draws
`Roll(10)` before `Random(30)`; E32 draws surname, seven digits, address form, ring count, city, `Random(2)`, then `U`
for the acres. AmountEvent draws one `U`.

## Faults of the original

Each is a reproduced fault (R18). The list in [departures.md](departures.md#not-departures-faults-of-the-original)
names F1 to F6.

- **F1. Return ticket charged twice** (`05D0:4AB4`–`05D0:4B4A`). In the land deal, `AmountEvent(amount, -4.0, -1.0)` already
  takes the return ticket from cash, and the next statement subtracts `price*acres + amount` again. Example: cash 10000,
  `price*acres` 5000, return ticket 300: cash ends at 10000 - 300 - 5000 - 300 = 4400. The message shows the ticket once.
  Fault of the original (R18), reproduced.
- **F2. A non-digit key dials** (`SetIn` at `05D0:4348`, `jne` at `05D0:434D`, `jmp 05D0:44F6` at `05D0:434F`). A key outside
  `{'0'..'9'}` (set `05D0:1662`) skips the comparison and jumps to the same continue point as a correct digit, so any seven
  non-digit keys (for example Enter) dial the number. Fault of the original (R18), reproduced.
- **F3. House trouble only with no oil** (`05D0:2FB3`–`05D0:2FC6`). E21 runs only when `player_oil[p]` is exactly 0.0; a
  player holding any oil never gets the illness, flood or burglary of that arm. Fault of the original (R18), reproduced.
- **F4. Insurance flags.** `car_insured` and `house_insured` are single bytes shared by all players (`DS:4697`, `DS:4698`), so
  one player's answer gates another's payout. Fault of the original (R18), reproduced.
- **F5. Car accident tests the house flag** (`05D0:2340`). The payout is gated by `car_insured` (`05D0:2298`) but the
  insurer's message by `house_insured`, which the arm then clears (`05D0:2378`). Fault of the original (R18), reproduced.
- **F6. Low word of the land bound** (`05D0:3B0F`, `05D0:3C84`). `Random` gets only the low 16 bits of `Round(land/2)`; above
  131070 acres the bound wraps, and at a multiple of 65536 it is `Random(0)`. Fault of the original (R18), reproduced.

## Open questions

1. `play_time_origin += 3` at `05D0:4060` after the parcel bomb: the arm already adds 2 through `WaitSeconds`; the reason for
   the extra 3 is not shown (dc7 OQ9). The rule is stated as the code does it.
2. The tax rate's own questions (for example its low byte, `05D0:25C6`) are in [taxes.md](taxes.md).
3. Settled (KOM-168). The bill of the court case (E27) reads `oil_offer_price` (`DS:03AA`) as it stands, and any player's next
   offer overwrites it. It changes nothing in play: at every verdict `oil_offer_barrels[p]` is 0 (E27), so `value` is 0 and
   the costs are 1.0 or 10.0 whatever the price. The remake reproduces the read (a unit test from a set-up state shows that
   another price gives other costs).
4. Settled. Glossary: `BC` has a row (`bank`, `0000:11C5`). A term whose Russian exists only in a DS string cites the `DS:OOOO`
   (R13) of the typed constant that holds it, which the glossary `awk` check accepts (KOM-71; coordinator on KOM-162, R31), as
   the `detective` row does (`DS:05DC`). This task added secretary, phone, land deal, bomb and hijack under `events`.
