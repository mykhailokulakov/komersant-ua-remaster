# DC4 notes: MAIN `0000:4399` to the end (property exchange, secretary, year results loop, pause screen, main loop)

Pseudo-code: `re/decomp/dc4.pas`. DS variables: `re/decomp/dc4.globals.tsv`. Outside routines: `re/decomp/dc4.calls.tsv`.
Addresses are linear listing addresses (segment 0000, so linear = offset). The range holds 5 procedures
(`re/procs.tsv`) and the program entry stub `0000:5AB0`. Data between the procedures: linear `0000:412D-4398` (29 items: 26 strings and 3 sets) is this task's and is cited per use in `PropertyExchange`; `0000:50DD-5A90` is cited where used.
Tag legend: **read** = seen in the listing, **reasoned** = inferred.

## Routines

### `0000:4399` PropertyExchange (key F4, `0xBE`)
- **Purpose.** Screen "Ваша Собственность": the current player's house (D), car (A), land (Z), oil (N); sells one.
- **Inputs.** `cur_player` (DS:4695), `house_rooms[p]`, `house_price`, `car_type[p]`, `car_price`, `land_acres[p]`, `oil_barrels[p]`,
  `weekday` (DS:03A2), `month` (DS:03A6), `player_sick_days[p]`, `exchange_closed_flag?` (DS:469B), `car_trip_flag?[car_type]` (DS:3FF3).
- **Outputs.** `cash[p]` up by the sale; the sold item cleared (house, car) or reduced (land, oil); sales totals `land_sold[p]`,
  `land_result[p]`, `oil_sold[p]`, `oil_result[p]`; after a panic `land_price` or `oil_price_bc[0]` and their month history.
- **Rows shown (read).** House row only if `house_rooms[p]<>0` and `house_price<>0`; car row only if `car_type[p]<>0` and `car_price<>0`;
  the Z and N rows always. Keys accepted: ESC, A, D, N, Z in either case (set at `0000:421C`, read from the image).
- **Sale of house or car (read, `0000:47C5-48B1`).** No checks: `cash += price`, price := 0, item := 0.
- **Land or oil (keys N, Z; set at `0000:423C`) has checks first (read, `0000:4644-47C2`), in this order:**
  1. `player_sick_days[p] > 0`: near call `0000:1D0D`, leave.
  2. `DS:469B <> 0`: message box "Биржа" / "Приходите в другой раз! " + string at DS:47EA, leave.
  3. `weekday = 7`: "Биржа" / "Сегодня воскресенье" (Sunday), leave.
  4. `car_type[p] = 0`: near call `0000:1C73('Биржи')`, leave.
  5. Trip event: with `n = car_type[p]`, if `RandomReal < 0.01/(n*n+1)` or `DS:3FF3[n] <> 0`: near call `0000:1B21`, leave.
     The constant is `Real(717A 0A3D 23D7) = 0.010000000000005116`. One `RandomReal` draw.
  6. `oil_price_bc[p] = Real at DS:44D4+6p`; `x = Round(oil_price_bc[p]/38.0 - 1.0)`; if `car_type[p] < x` and `oil_price_bc[p]/38.0 - 1.0 < 8.0`: far call `0DB6:15E3` (the exchange refuses service: "СЭР!" / "Биржа" / "К глубокому сожалению мы не можем ВАС обслужить!", `0DB6:15E3-1678`), leave.
     Constants: `Real(0086 0000 1800) = 38.0`, `Real(0081 0000 0000) = 1.0`, `Real(0084 0000 0000) = 8.0`.
  The meaning of 5 and 6 is **reasoned** only (a journey to the exchange by car that can go wrong): Open question 3.
- **Amount asked.** `0DB6:02D8(1.0, max)`: acres, max `Real(F4DA 8F27 4ECB) = 9.99999999999859e+26`;
  barrels, max `Real(F9DE 3978 013F) = 1.0000000000007597e+28`. Not enough land or oil: "Простите" / "У вас нет столько земли" or "...нефти", leave.
- **Panic rule (read).** `limit = A/2 * RandomReal + A/2` (A = what the player owns; `2.0 = Real(0082 0000 0000)`). The sale panics the market if
  `amount > limit` **and** `amount > RandomReal * T1 + T2`, with T1, T2 =
  land: `Real(008D 0000 7D20) = 8100.0`, `Real(008B 0000 7A00) = 2000.0`;
  oil: `Real(0093 0000 7424) = 500000.0`, `Real(0091 0000 4350) = 100000.0`.
  Random rolls: up to three `RandomReal` (limit; threshold, only if `amount > limit`; factor, only if both held), none is a `Random(N)`.
  On panic: message "Брокер" / "Такая крупная продажа вызвала панику на бирже!"; `f = RandomReal * 3.0 + 2.0`
  (`Real(0082 0000 4000) = 3.0`, `Real(0082 0000 0000) = 2.0`), so f is in [2, 5); `f` shown with `Str(f:1:2)`;
  `price := price / f`, stored also in the month history; message "Цена на землю|нефть упала в f раза до price";
  question "Будете продавать?  [1 - да]". Answer 1 or Y (set at `0000:4338`): the sale goes on at the lowered price.
  Any other answer: near call `0000:31B5`, `price := price * 2.0` (history too), leave without selling.
- **Land or oil sale proper (read).** `cash += amount*price`; stock `-= amount`; `*_sold[p] += amount`; `*_result[p] += amount*price`.

### `0000:5294` SecretaryReport (key F9, `0xC3`)
- **Purpose.** Window "Секретарь": lines about the coming month and the player's trade totals, then waits for a key.
- **Lines, in order (read).** "На " + ("отопление дома и " if `month` in {1,2,3,10,11,12}, set at `0000:50EB`) + "энергетическую установку в этом месяце";
  "понадобится N баррл. нефти" (N = `DS:44B6`, Real, shown with width 3, 0 decimals); "Вам должны вернуть деньги D-числа." if the word at
  `DS:437E + 10*month + 2*p` is above 0; "Вы должны вернуть деньги D-числа." if the word at `DS:43F6 + 10*month + 2*p` is above 0;
  "Ваше дело находится на рассмотрении в суде" if `player_in_court[p] <> 0`; "Ваш день рождения d-m" from `birthday_day[p]`, `birthday_month[p]`;
  if `player_sick_days[p] > 0`: "Доктор говорит, что Вам нужно полежать еще N" + " денек." (N in 1, 21, 31) | " денька." (2-4, 22-24) | " деньков." (5-20, 25-30).
  Then a rule line of 45 dashes (`str_5221`) and the table "Куплено / Продано / Результат" for "Нефти" and "Земли".
- **Colours (read).** TextColor 3 for the top block, TextColor 0 for the table header and rows.
- **No random rolls.** Reads only; writes only the scratch string DS:46A2 and `last_key`.

### `0000:5748` ShowYearResults
- **Purpose.** After the main loop ends, for i = 0..`year_minus_1999`-1 call `0DB6:1783(i)` then `0DB6:40CB(i)`; ESC (`DS:1D0F = 0x1B`) after the pair stops the loop.
  `DS:03A3` is the year minus 1999 (**read**: its only store is `0000:0B01-0B07`, `sub ax,0x7cf` on `DS:03A8`), and `0DB6:1783` builds the file name `Comers<n>.rec`
  from its argument (`0DB6:1798-17B7`), so the loop is over the years played, not over the players. The player count is `DS:4694`, the digit key typed at `0AB6:1E3D-1E45`.
  What each of the two far calls does with a year (write, read, show) is not read here.
- **Inputs/outputs.** Reads `year_minus_1999?` (DS:03A3); writes the loop variable DS:468E. UI texts: none in this routine.

### `0000:57B9` PauseScreen (key F10, `0xC4`; DR-1 F11 b)
- **Purpose.** Pause: the screen is saved, then painted with random shade cells until a key is pressed.
- **Exact random loop (read, `0000:5849-599A`), one pass:**
  1. `GetTime(1d10, 1d12, 1d16, 1d18)`; if the second (DS:1D16) differs from DS:1D14: store it and `secs += 1`.
  2. `cell := Random(2000) + 1` (`Random(0x7D0)`; one roll).
  3. `RandomReal < Real(8D78 6E97 0312) = 0.0019999999999988916`: new `attr := (Random(8) shl 4) + Random(16)` (two rolls, `Random(8)` first).
  4. A second, independent `RandomReal < 0.0019999999999988916`: new character `fill_chars[Random(2)]` (one roll), table DS:00E4 = `B0 B1 DB 00`, so `B0` or `B1`.
  5. Video cell `cell*2-2` in B800 (colour) or B000 (mono, per `0DB6:03A1`): byte +0 = character, byte +1 = attribute.
  6. TextColor 15; "` К О М Е Р С А Н Т Ъ `" at (col 28, row 10); TextColor `0x8F`; "` П А У З А  `" at (col 32, row 12); TextColor 14; `secs` written at the cursor.
  7. Leave the loop when `Crt.KeyPressed`.
  Rolls per pass: always `Random(2000)` and two `RandomReal`; plus `Random(8)`, `Random(16)` with probability about 0.002; plus `Random(2)` with probability about 0.002.
  Before the loop: `attr := (Random(8) shl 4) + Random(16)`, `char := fill_chars[Random(2)]` (three rolls). The number of passes depends on wall time and key timing (F11 b).
- **On exit (read).** The key is read and discarded; `play_start_time_base (DS:4552, LongInt) += secs` (the seconds counted); colours set to 14 on 1; the saved 4000 bytes are put back.
- **Note for AR1.** `DS:4552` is the play-start time base: `0000:0A83-0ABD` sets it to hours*3600 + minutes*60 + seconds at every player's year end, in the month = 13 branch of month end (hunt 4 F4; not once at game start) and `0DB6:1A3D` subtracts it from the current time. The pause adds its counted seconds to the base, so a pause does not count as play time (**read** for the add at `0000:59AE-59BF`; the effect is **reasoned** from `0a83` and `0DB6:1A3D`).

### `0000:5ABA` main program body; entry stub `0000:5AB0`
- **Start (read).** `System.Init; Crt.Init;` then `0DB6:0031` (cursor off, **reasoned**); `DS:48E5:=2, 48e6:=1, 48e7:=15, 48e8:=1`; `DS:1D0E:=0`;
  copy of the 80x25 text screen to `DS:1D1A`; `DS:469E:=0`; far calls `0AB6:084D`, `0c5c`, `1c3a`, `0d4d` (in that order); near `0000:1A62`;
  `48e5:=2, 48e6:=1`.
- **Loop (read, `0000:5B40-5CCE`), one pass per key:** `Window(2,3,79,23)`; `proc_11c9` (calendar tick, DC2); save screen to `DS:2CBA`;
  `GetKey` (`0DB6:01E4`); then:

  | key (value from GetKey) | what | action |
  |---|---|---|
  | `0xBB` (F1, scan 3B) | `0000:5B77` | near `0000:1F4C` |
  | `0xBC` (F2) | `0000:5B81` | near `0000:298C` |
  | `0xBD` (F3) | `0000:5B8B` | near `0000:33A2` |
  | `0xBE` (F4) | `0000:5B95` | `PropertyExchange` |
  | `0xC2` (F8) | `0000:5B9F` | far `0DB6:40CB(year_minus_1999-1)` (the last year; same call as the last pass of `ShowYearResults`) |
  | `0xC3` (F9) | `0000:5BB1` | `SecretaryReport` |
  | `0xD3` (Del) | `0000:5BBA` | toggles `DS:469E` between 0 and 1 |
  | `0xC7` (Home) | `0000:5BD0` | `DS:4672` := 1 if it is 2, else 2 (the 1 or 2 second step of the tick, DR-1 F11 a) |
  | `0xC4` (F10) | `0000:5BEB` | `PauseScreen` |
  | `'A'` (0x41, upper case only) | `0000:5BF4` | box "(c) 1991, Rada Ltd." / " *** Commersant V1.0  ***   Kiev, tel. 443-01-54 "; Enter (0x0D) then far `0DB6:57AE` |
  | `0x1B` (ESC) | `0000:5C18` | `DS:03A0 := 1` |

  Scan codes: `0DB6:01E4` returns scan code + 0x80 for an extended key (`0DB6:0219`), so F1..F10 = `0xBB..0xC4`, Home `0xC7`, Del `0xD3`.
  After the key: if `DS:03A0 <> 0`: box "Коммерсантъ" / name of `cur_player` (`DS:4831 + 11*p`) + ", Вы действительно хотите выйти [1 - Да]?"; answer 1 or Y (set `0000:5A90`) keeps `03a0 = 1`, else `03a0 := 0`.
  On a confirmed quit: `player_quit[p] := 1`; `month := 1`; `day_counter := 1`; `DS:468E := p`; far `0DB6:148B`; then if `p < DS:468E` (bytes, unsigned, compared after the call) `DS:03A8 += 1` (`DS:03A8` is the year, so it goes up when the turn order wraps).
  `0DB6:148B` (**read**, `0DB6:148E-15A5`) does not end the game while other players remain: if every `player_quit[1..player_count]` is set and `DS:03A0 = 0` it shows "Коммерсант" / "Увы, Вы обанкротились, прощайте!" and calls `Halt(1)`; if all are set and `DS:03A0 <> 0` it returns (the main loop then ends); otherwise it sets `DS:03A0 := 0`, moves `cur_player` to the next player whose `player_quit` is 0 (wrapping from `player_count` to 1), shows "<name>, теперь Ваша очередь" when `player_count > 1`, and copies that player's cash to `DS:447A`.
  The saved screen is put back at the end of every pass. The loop ends when `DS:03A0 <> 0`.
- **End (read).** `ShowYearResults`; far `0DB6:4454`, `61cc`, `4454`, `0049`; `Halt(0)`.
- **Turn and menu flow note for AR1/SP1.** The main loop has no turn counter of its own; turns, days and months advance inside `proc_11c9`
  (DC2). The only state changes made in this loop are the flag toggles and the quit sequence above.
- **No random rolls in the main loop itself.**

## Mechanics (what this range tells a designer)
- Selling property: a house or car sells at the shown price with no checks. Land and oil sell at the current market price, but only on a weekday (not Sunday 7),
  not when ill, and only with a car; the car trip can fail (probability 0.01/(n*n+1) with n the car type, certain for flagged types).
- A big land or oil sale can crash the price by a factor 2 to 5; the player may then still sell at the lower price or decline (price then doubles, not restored exactly).
- The secretary reminds the player of heating oil in months 1, 2, 3, 10, 11, 12, loans and court, the birthday and sick leave.
- The pause screen is a screensaver whose length (and therefore the number of random draws) depends on how long the player waits; the counted seconds are added to the play-start time base, so a pause is not play time.

## Open questions

1. **Index base of the per-player arrays.** The listing indexes arrays as `base + stride*p` with `p = DS:4695`. Scalars sit at the same address as slot 0
   (for example `DS:4672` is the game-speed divisor at `0000:5BD4` and also the first birthday-day word at `0000:5484`; `DS:44D4` is the oil price and also the
   base of `oil_price_bc[p]` at `0000:4734`; `DS:4554` is the high word of `play_start_time_base` at `0000:59B8` and also the oil price history at `0000:4EB0` when `month` = 0).
   This fits arrays declared from 1 with p in 1..`player_count`, and `0DB6:148B` agrees: it loops `1..DS:4694` and wraps `cur_player` to 1 (`0DB6:14A1-14A7`, `0DB6:151F`).
   The 0-based loop in `proc_5748` is over years (`DS:03A3`), not players, so it does not argue against this. I take p as 1-based; the base addresses in
   `dc4.globals.tsv` do not depend on it. DC2/DC3 and X1 can confirm.
2. **What `oil_price_bc[p]` (Real at `DS:44D4 + 6*p`) is**, closed (H2-3): the per-player `BC` printed by MAIN after `BC:` (`0000:1929`, `0000:194F`), element 0 being the oil price. Used at `0000:4725-47BB` as `Round(x/38.0 - 1.0)` against `car_type[p]` and as `x/38.0 - 1.0 < 8.0`. `BC` is `Sqr(Ln(net worth)/3)` (`0DB6:1CBD`, `0DB6:1CCA`; dc10.pas, `re/globals.tsv` `oil_price_bc`).
3. **What `car_trip_flag?` (`DS:3FF3[car_type]`), `exchange_closed_flag?` (`DS:469B`), and the near routines `1d0d`, `1c73`, `1b21`, `31b5`** do.
   Their callers are in this range; their bodies are in DC2/DC3 ranges. Names carry `?` and are proposals.
4. **`DS:47EA`**: the string appended after "Приходите в другой раз! " at `0000:4674`. Its content is set outside the range.
5. **`DS:03A8`** is the year (compared with 2000 at `0000:0AD1`, incremented at `0000:0AF8`, source of `DS:03A3` at `0000:0B01`); why a wrap of the turn order adds 1 (`0000:5CAB`) is not settled here.
6. **`DS:48E5..48e8`** (set to 2, 1, 15, 1 at `0000:5AC6-5AD5`) and **`DS:1D0E`**: purpose not established in this range.
7. **`DS:03A4`** is set to 1 on a confirmed quit; DR-1 F11 a says the tick increments it. Whether it counts days of the month, of the game, or something else: not established here.
8. **The unnamed U0DB6/U0AB6 targets.** `dc4.calls.tsv` gives each a proposed name from its call site; the 16 U0DB6 and 4 U0AB6 bodies were not read except the few lines
   quoted as evidence (`01e4`, `03a1`, `0031`, `0049`). DC10 (contracts for `0000-1e2d`) and the DC8/DC9/DC11/DC12 owners may refine them.
9. **`0DB6:02D8` range check.** The bounds `1.0` and the large constants are passed; whether the routine rejects, clamps or reprompts outside them is not read here.
   So "the player cannot ask for more than 9.99999999999859e+26 acres" is a call-site fact; the effect on the sale is **reasoned** only.
10. **Sale dialogue effect of answering "no" (`proc_31b5` then `price*2`).** The code doubles the lowered price (not the original); whether `31b5` also restores
    something else is not read here (it belongs to DC3's range).
11. **`DS:469E`** (set to 0 at `0000:5B1A`, toggled by Del at `0000:5BBE`): nothing in this range reads it; its meaning (a display or sound switch?) is not established.
