# Comparison checklist (S5.3, CL1 / KOM-32)

Eleven numbered scenarios for the stand (build-process § Stand), each with its inputs, the clock and seed it starts from, the
result the spec predicts, and the `spec/` rules it exercises. The state values and draws of S1 to S10 are exact; where a
scenario's screen line is not fixed by the spec, the scenario says "approximate" (S5, S7, S8, S9, S11). The stand run and the
observed result are the work of CL2 and CL3: each scenario below carries an **Observed** block under its prediction (S1 to S5 by CL2, S6 to S11 by CL3; predictions are left as written). The scenarios were not run when the predictions were written.

## How to read a scenario

- **Script.** Each scenario gives its key list in shorthand (`P` below) and its `dump` line; the other `run.in` lines are the same
  in all of them: `seed 78563412`, `clock vclock`, `wait 5`, `pace 10`. Every scenario uses `seed 78563412` (the 4 bytes written to
  `DS:1D08`, which is `12345678h` as a LongInt) and `clock vclock` (1991-09-27 12:00:00.00, +37 hundredths per key read, R19).
  `wait 5` and `pace 10` are those of the recorded run `spec/stand/runs/bank-seed-78563412`. Key `j` is typed at about
  `5 + 10 (j-1)` s, so one dump `10 n` s into a run follows key `n` (docs/test-strategy § 2.3, not yet confirmed on the stand).
  There is no `final` line: the `final` screen exists only after a recording.
- **The common prefix** `P` is the recorded run's keys up to the main screen: `enter 2 enter 1 enter a enter f1 f1 f1` (10 keys:
  the intro's two, the answer to the welcome box (intro-credits 9), the player count, the key that opens the name window, the name `a`, its `enter`, and the three year-change screens). Its state
  is the same in every scenario (S1). The ordinary key `f1` that follows opens the bank, as in the recorded run.
- **Days must not pass.** A day passes only in a main-loop pass whose clock second is even and new
  (`turn-calendar.md` rules 2, 3; divisor 2; `last_tick_second` is 0 at start and the first tick, at the first main screen, is the one that runs the start's month end) and every day after the first runs the daily events
  (`turn-calendar.md` rule 4.8), whose draws this file does not model. The clock after `k` key reads is `0.37 k` s, so a main
  screen reached after `k` keys ticks when `floor(0.37 k)` is even and differs from `last_tick_second`. The scripts below end inside a visit or on a main
  screen reached at an odd second (k = 10, 14, 16, 19), so every scenario stays on 1-Jan-2000 (Saturday). If a recording shows
  another date, the key-per-read assumption (KOM-62) is what is wrong, and CL2 records that.
- **State after the start (S1).** Seed `12345678h` stepped as `seed := seed * 08088405h + 1`; `Random(N)` is the high word mod N
  (`docs/test-strategy.md` § 3). The draws, in order: 1 welcome `RandomReal` (intro-credits 9); 2 to 76 `InitRandomGameData`
  (`turn-calendar.md` "Game start", which lists the 75 draws; market 20 and 21, exchange 24, bank 16 and 20, taxes 12) for one player; 77 to 87 the first month end
  (month 1, turn-calendar 17: four rate `RandomReal`, the 0.7 roll that does not fire, the 0.75 roll that fires, the land walk
  `Random(20)`, `Random(200)`, the oil walk `Random(2)`, `Random(20)` and the oil reset `Random(20)`). Draw 88 is the next draw
  of every scenario. A throwaway script (kept out of the repo) stepped these; its starting-state values reproduce the five
  six numbers already on screen 14 of the recorded run (account 43375, the two fees 8.0% and 4.0%, credit 9, interest on money lent 7, BC 15), and the other
  values below follow from the same draws.

  | value | predicted |
  |---|---|
  | `house_fee_rate`, land fee | 8.0%, 4.0% (taxes 12) |
  | acres, land price after the first walk | 84, 227 (the first month end set land history[1] = 227) |
  | oil price `oil_price_bc[0]` after the walk and reset | 36 (oil history[1] = 36) |
  | cash | 43375 (`84 * 244 + Random(20000) (2879) + 20000`; 244 is the land price at that draw, 230 only after the start walk) |
  | `player_oil` | 177 (`150 + Random(150)` with `Random(150) = 27`, draw 38; `0AB6:112C`..`0AB6:1163`, `re/globals.tsv` DS:4534) |
  | `credit_rate_percent`, `lent_rate_percent` | 9, 7 after the first month end (bank 14 with month 1); at the start of the game (draws 33, 34 `Random(10) + 8`) they are 8 and 16, and rule 17 of `turn-calendar.md` rewrites both with its four `RandomReal` |
  | BC | 14.576 at the start, about 15.159 after the first tick (`ComputeScore` runs before the month end: land 230, oil price 16, oil 177), shown as 15 |
  | car, house | model 5 (ВАЗ-2109), value 46029; 1 room, value 6676 |
  | `catalogue_size` and the market rows | 7; cars 7918, 19563, 27056, 39482, 46029, 57050, 65233; houses 6676, 15331, 16325, 27771, 31117, 44711, 35352 |
  | birthday | 14 December |

  The car and house prices use Real48 products rounded by `Round`; none of them is within 0.01 of a half.
- **Untried keys.** The stand has exercised only `enter`, digits, letters and `f1`. Every other key a script uses is marked
  "untried" and CL2 confirms it.
- **Panel timing.** `turn-calendar.md` rule 4.7 redraws the panel inside a day step, and no day passes in these scenarios, so
  whether the panel shows a changed cash right away is not fixed by the spec (Open question 1). Each scenario states the state
  values (exact) and, where a screen shows them, says which dump to read.

## S1. New game to the first main screen

- **Script:** `P` (10 keys). `dump start 100 every 10 count 1`.
- **Predicted:** main screen on «Сегодня : 1-Jan-2000», «Суббота»; account 43375, «Вы должны» 0, «Вам должны» 0, «Итого
  прибыль» 0; «Плата за дом :8.0%», «Плата за землю :4.0%»; «Процент под кредит:   9», «Процент под долг  :   7»; BC 15.
  The state table above holds the rest. The recorded run's screen 14 already shows these values.
- **Rules:** intro-credits 2, 6, 8 to 12; taxes 12; bank 16, 20; market 20, 21; exchange 24; turn-calendar 14 to 17 (first month
  end, charges skipped), 20.
- **Draws:** the 87 above, no other.
- **Observed (CL2, run `checklist-s01`, 2026-11-23 07:43:47, load1 2.46):** the dump after key 10 is identical to the recorded run's screen 14 (the run's `final` check matched; it was also identical in a second run at load1 3.11). It shows «Сегодня : 1-Jan-2000», «Суббота», account 43375, «Вы должны» 0, «Вам должны» 0, «Итого прибыль» 0, «Плата за дом :8.0%», «Плата за землю :4.0%», «Процент под кредит:   9», «Процент под долг  :   7», «Подоходный налог: 3», «BC:   15». Match on every predicted item; the «Подоходный налог: 3» line is on screen but not predicted (KOM-81). Draws and the state-table values other than those on screen are not observable on this screen.

## S2. Player-count prompt ignores bad keys

- **Script:** `enter 2 enter 6 0 7 8 1 enter a enter f1 f1 f1` (14 keys; `6 0 7 8` are the bad keys). `dump start 140 every 10 count 1`.
- **Predicted:** the same screen and state as S1: the box «Количество игроков [1..5]» repeats until `'1'..'5'` and consumes no draw,
  so seeds and prices equal S1's. The main screen is reached at key 14 (clock 5.18 s, odd), so the date stays 1-Jan-2000.
- **Rules:** intro-credits 10 (and 11 for the name window).
- **Draws:** as S1.
- **Observed (CL2, run `checklist-s02`, 2026-11-23 07:47:00, load1 2.78):** the dump after key 14 is the same main screen as S1 (date 1-Jan-2000, account 43375, fees 8.0% and 4.0%, 9, 7, BC 15; no differences in the text). Match: the bad keys `6 0 7 8` were ignored and the date stayed 1-Jan-2000 at key 14. Draw counts are not observable on screen; equal prices and account to S1 are consistent with no draw consumed.

## S3. Bank on the first of the month

- **Script:** `P f1 enter` (12 keys). `dump start 120 every 10 count 1`. (`f1` as in the recorded run; `enter` is any key
  except Esc.)
- **Predicted:** after key 11 the bank table shows (recorded screens 15 to 17: twelve empty slots). Key 12 leaves the table and
  the box «Простите» / «1-го числа мы не работаем с клиентами!» appears; the visit then ends. No draw is made (the day gate is
  before the car-trouble roll); cash, slots and date are unchanged.
- **Rules:** bank 1 to 3 (the day gate comes before the weekday, holiday and car gates), 21.
- **Draws:** none after 87.
- **Observed (CL2, run `checklist-s03`, 2026-11-23 07:54:24, load1 2.60):** the dump after key 12 shows the bank table «Банк Ivanov & Co.» (columns 1 to 6, two `+` rows and two `-` rows, all 0, i.e. twelve empty slots) with the box «Простите» / «1-го числа мы не работаем с клиентами!» over it; the main screen's panel behind it is unchanged (account 43375, 1-Jan-2000). Match. Whether the visit then ends is not shown by this dump.

## S4. Exchange on a holiday

- **Script:** `P f3` (11 keys; `f3` untried). `dump start 110 every 10 count 1`.
- **Predicted:** the exchange window is drawn and then the box «С праздником!» with the text «C Новым Годом!» (the first letter
  is a Latin C), because 1 January is `HolidayGreeting` 1 and gate (c) comes before the wealth test and the closing roll. The
  visit ends; nothing is bought and no draw is made.
- **Rules:** exchange 1, 2 (gates a to c); turn-calendar 10.
- **Draws:** none.
- **Observed (CL2, run `checklist-s04`, 2026-11-23 07:56:27, load1 3.76):** `f3` works. The dump after key 11 shows the «Биржа» window (land 227, oil 36) with the box «С праздником!» / «C Новым Годом!»; the first letter is a single ASCII byte, a Latin C. Match. Whether the visit then ends and that no draw is made are not shown by one dump; the land and oil prices equal the predicted 227 and 36.

## S5. Market: buy the cheapest car and accept the insurance

- **Script:** `enter 2 enter 6 0 7 8 9 0 1 enter a enter f1 f1 f1 f2 enter 1` (19 keys: the prefix with six bad keys makes 16,
  the main screen at key 16 is at 5.92 s, then `f2` untried, `enter`, `1`). `dump start 180 every 10 count 2` (after keys 18
  and 19).
- **Predicted:** after `f2` the window «Рынок» lists seven rows (car and house prices in the state table; names from
  car.md C1: ЛуАЗ-969, Москвич-412, Москвич-2141, ВАЗ-2106, ВАЗ-2109, ГАЗ-24, ГАЗ-3102); the cursor starts on car 1.
  `enter` buys it: `7918 < 43375 + 46029`, so `cash := 43375 + 46029 - 7918 = 81486`, `player_car := 1`, `car_value := 7918`.
  Draw 88 is the premium `RandomReal` = 0.88302, so `premium = 0.88302 * (7918/4) + 7918/10 = 2539.74`, stored percent
  `Round(100 * 2539.74 / 7918 + 70) = 102`. Dump 1: the box «Страховое агенство» «Вы не хотели бы застраховать машину за 2540 Гроблей [1- да]»
  (approximate: the box's money format is `Str(x:6:0)` with a unit word, bank 24, so the number may carry leading blanks). Key `1` answers yes, so `cash := 81486 - 2539.74 = 78946.26`.
  Dump 2 (main screen, k = 19, 7.03 s): the panel shows account 78946 and profit 35571 if it is redrawn (Open question 1); the
  date is 1-Jan-2000.
- **Rules:** market 1 to 4, 6, 8 to 10, 13 (the rows), 14; car C1; bank 21 (panel).
- **Draws:** 88 (the premium).
- **Observed (CL2, run `checklist-s05`, 2026-11-23 07:58:20, load1 2.37):** `f2` works. Dump 1 (after key 18, 180 s): the «Рынок» window with row «1. ЛуАЗ-969 - 7918 I 1-комн. - 6676», row 7 «7. ГАЗ-3102 - 65233 I 7-комн. - 35352», and the box «Страховое агенство» «Вы не хотели бы застраховать машину за   2540 Гроблей [1- да]» (three blanks before 2540: `Str(x:6:0)` as the prediction guessed). Match (the 2540 premium agrees with draw 88 = 0.88302). Dump 2 (after key 19, 190 s): main screen, date 1-Jan-2000, panel account still **43375**, «Итого прибыль» 0. The prediction was conditional ("account 78946 and profit 35571 if it is redrawn"); the condition did not hold, so this is not a mismatch: the panel was not redrawn by the end of key 19 (answers Open question 1 for a purchase, as far as this run goes; a later day step may redraw it). The purchase's cash change itself is not shown on any dump.

## S6. Property screen: sell the car, then the exchange rows lose their car

- **Script:** `enter 2 enter 6 0 7 8 1 enter a enter f1 f1 f1 f4 a f4 z` (18 keys; main screen at key 14 and again at key 16,
  both odd seconds; `f4` untried). `dump start 180 every 10 count 1`.
- **Predicted:** first `f4` shows «Ваша Собственность»: `D. Дом 1-комнатный` 6676, `A. Автомобиль ВАЗ-2109` 46029, `Z. Земли - 84 акров`,
  `N. Нефть - 177 баррелей`. Key `a` sells the car with no gate: `cash := 43375 + 46029 = 89404`, `car_value := 0`,
  `player_car := 0`, and the screen closes. The second `f4` lists no car row. Key `z` runs the gates; with no car the box
  «Секретарь» / «У Вас нет автомобиля, пешком до Биржи не дойти» appears (the place word «Биржи»). No draw is made.
- **Rules:** exchange 14 to 16, 22; car C4, C5; estate E2 (the property screen's keys).
- **Draws:** none (the no-car gate comes after the closed, Sunday tests and before the car roll).
- **Observed (CL3, run `checklist-s06` r2, 2026-11-23 08:19:00, load1 2.92):** `f4` works. The dump after key 18 shows the «Ваша Собственность» window with `D. Дом 1-комнатный 6676 Гроблей`, `Z. Земли - 84 акров`, `N. Нефть - 177 баррелей` and no car row, with the box «Секретарь» / «У Вас нет автомобиля, пешком до Биржи не дойти» over it (the place word «Биржи»). Match for the second `f4` (no car row; that the sale by `a` took effect is inferred from the missing row, the first screen is not on this dump) and for the `z` gate. The first screen's car row `A. Автомобиль ВАЗ-2109 46029` and the cash after the sale are not on this dump. Run r1 of this script was aborted by the stand itself (`EV CS IP: Resource temporarily unavailable`, no dumps) and is not a result.

## S7. Property screen: sell one acre of land

- **Script:** `P f4 z 1 enter` (14 keys; `f4` untried; main screen at key 14, 5.18 s, odd). `dump start 140 every 10 count 1`.
- **Predicted:** gates pass (car 5, `Round(15.16/38 - 1) = -1`, so the wealth test does not refuse). Draw 88 is the car-trouble roll
  0.88302, not below `0.01/26 = 0.000385`. «Сколько акров:» takes 1; `84 >= 1`. Draw 89 gives
  `L = (84/2) * R + 42`, which lies between 42 and 84, so `1 > L` is false, so no panic and no second draw. Sale: `cash := 43375 + 227 = 43602`,
  `player_land := 83`, `land_sold := 1`. The screen returns to the main screen (panel as in Open question 1).
- **Rules:** exchange 14 to 19; estate E4.
- **Draws:** 88, 89.
- **Observed (CL3, run `checklist-s07`, 2026-11-23 08:04:28, load1 2.88):** `f4` works. The dump after key 14 shows the main screen, date 1-Jan-2000, account **43375**, «Итого прибыль» 0, no box. The panel does not show the sale (43602 predicted in the state values); the checklist predicted the panel only as Open question 1, so this is not a mismatch: no panel redraw by 140 s. The sale itself (`player_land` 83, cash 43602) is not shown by any dump. The screen did return to the main screen.

## S8. Property screen: sell one barrel of oil

- **Script:** `P f4 n 1 enter` (14 keys; `f4` untried; main screen at key 14, 5.18 s, odd). `dump start 140 every 10 count 1`.
- **Predicted:** car-trouble roll (draw 88 = 0.88302, no trouble), wealth test passes; «Сколько баррелей:» takes 1; `177 >= 1`. Draw 89
  gives `R = 0.86046`, `L = (177/2) * R + 88.5 = 164.65`, and `1 > L` is false, so no panic and no second draw. Sale:
  `cash := 43375 + 36 = 43411` (oil price 36), `player_oil := 176`, `oil_sold := 1`. The screen returns to the main screen
  (panel as in Open question 1). To see the «У вас нет столько нефти» box instead, the request would have to exceed 177; that
  is a different script and is not in this checklist.
- **Rules:** exchange 16, 19; turn-calendar "Game start" draw 38 (the starting oil stock).
- **Draws:** 88, 89.
- **Observed (CL3, run `checklist-s08`, 2026-11-23 08:09:21, load1 3.78):** the dump after key 14 shows the main screen, date 1-Jan-2000, account **43375**, no box; same as S7. No panel redraw by 140 s; the sale (cash 43411, `player_oil` 176) is not shown by any dump. Match as far as a screen shows: back on the main screen, no panic box.

## S9. High-score table from the original file

- **Script:** `P f8` (11 keys; `f8` untried). `dump start 110 every 10 count 1`.
- **Predicted:** `ShowHighScores(year_number - 1)` with `year_number = 1` after the start year end, so the window title is
  «Лучшие коммерсанты 2000 года» over the 15 rows of `original/COMERS00.REC` (decoded with `tools/real48.py`; name, grobl, land, oil, time seconds, score, date):

  | row | name | grobl | land | oil | time | score | date |
  |---|---|---|---|---|---|---|---|
  | 1 | roma | 61434 | 19 | 1097 | 2352 | 291 | 24-12-92 |
  | 2 | Виктор | 111712 | 6 | 35 | 3005 | 266 | 30-12-92 |
  | 3 | BORIS | -13224 | 2170 | 41 | 2432 | 216 | 18-12-92 |
  | 4 | roma | 369660 | 6 | 3 | 2069 | 207 | 24-12-92 |
  | 5 | roma | 42177 | 3 | 100 | 2573 | 202 | 19-12-92 |
  | 6 | Виктоp (Latin p) | 14374 | 994 | 73 | 2135 | 201 | 2-01-93 |
  | 7 | vit | -2765 | 170 | 72 | 2605 | 198 | 31-12-92 |
  | 8 | roma | 33434 | 1 | 3195 | 2137 | 176 | 18-12-92 |
  | 9 | roma | 73812 | 60 | 69 | 2331 | 176 | 24-12-92 |
  | 10 | Viktor | 8710 | 4 | 2396 | 3182 | 168 | 31-12-92 |
  | 11 | Viktor | 13848 | 10 | 14 | 2425 | 167 | 31-12-92 |
  | 12 | Виктор | 1196 | 161 | 9 | 2301 | 139 | 30-12-92 |
  | 13 to 15 | `**********` | 0 | 0 | 0 | 0 | 0 | DD-MM-YY |

  The time column is shown as `FormatHMS` (rule 17), so compare the name, score and date columns literally and the rest by
  decoding. Row highlighting is not compared (`high_score_rank` is not initialised, high-scores fault 1). Rule 21 says the
  F8 view is the table loaded at the year end (`LoadScoreTable(0)`). The title and rows are an approximate prediction (Open question 2).
- **Rules:** high-scores 10, 11, 12, 17, 18, 21; formats § .REC.
- **Draws:** none.
- **Observed (CL3, run `checklist-s09`, 2026-11-23 08:11:44, load1 4.24):** `f8` works. The dump after key 11 shows the window «Лучшие коммерсанты 2000 года» with the 12 filled rows exactly as in the table above (name, grobl, land, oil, date and score; the time column reads 00:39:12, 00:50:05, 00:40:32, 00:34:29, 00:42:53, 00:35:35, 00:43:25, 00:35:37, 00:38:51, 00:53:02, 00:40:25, 00:38:21, which are 2352, 3005, 2432, 2069, 2573, 2135, 2605, 2137, 2331, 3182, 2425, 2301 s) and three `**********` rows with `00:00:00 DD-MM-YY` and 0. Negative amounts print as `- 13224` and `-  2765`. Match on all rows and on the title: F8 after the first tick shows 2000 (Open question 2: the 2000 title appears here; the 2255 title for F8 before the first tick was not run, because no script reaches F8 before the first main screen's tick).

## S10. Quit dialog

- **Script:** `P esc` (11 keys; `esc` untried). `dump start 110 every 10 count 1`.
- **Predicted:** the box «Коммерсантъ» / «a, Вы действительно хотите выйти [1 - Да]?» over the main screen (the name is `a`).
  The script stops here, so nobody confirms and the game state is unchanged.
- **Rules:** turn-calendar 12, 19; intro-credits 17 (first step).
- **Draws:** none.
- **Observed (CL3, run `checklist-s10`, 2026-11-23 08:13:37, load1 3.86):** `esc` works. The dump after key 11 shows the box «Коммерсантъ» / «a, Вы действительно хотите выйти [1 - Да]?» over the main screen (1-Jan-2000, account 43375). Match.

## S11. Insurance that bankrupts, and a collapse that is avoided (partly approximate)

- **Script:** `P f2 right down down down down down enter 1` (19 keys; `f2`, `right` and `down` untried). `dump start 190 every 10 count 1`.
- **Predicted:** the cursor moves to column 31 (houses) and row 8, so `k = 6`. `44711 < 43375 + 6676 = 50051`, so
  `house_rooms := 6`, `house_value := 44711`, `cash := 43375 + 6676 - 44711 = 5340`. Draw 88 is the premium roll 0.88302: premium
  `0.88302 * (44711/4) + 4471.1 = 14341.29`. Key `1` answers yes: `cash := 5340 - 14341.29 = -9001.29 < 0`, so `Bankruptcy` runs
  (market 10). The dump after key 19 shows the first box, «Банкрот!» «Простите, но Вы прогорели! Вы должны » + the cash; the sign and
  unit word of a negative amount are not fixed (bankruptcy open question 1), so that line is approximate («-9001 Гробль»
  expected). Later steps (draw 89 `Random(2) + 2 = 2`, then a collapse avoided because the car sells for about 23015, a `Round` half)
  are state values for a recording with more dumps to check, not part of this scenario's dump.
- **Rules:** market 4, 7 to 10; bankruptcy 1, 2 (the box shown), 14.
- **Draws:** 88 (premium), 89 (`Random(2)`).
- **Observed (CL3, run `checklist-s11`, 2026-11-23 08:15:30, load1 4.17):** `f2` works; `right` and `down` are inferred to work from the amount 9001: it fits the predicted chain only if the 6-room house was bought, and that row is reachable only with the moved cursor. The purchase itself is not on the dump. The dump after key 19 shows the «Рынок» window and the box «Банкрот!» / «Простите, но Вы прогорели! Вы должны -  9001 Гробль». Match: the box appears with the predicted amount. The line reads «Вы должны » + «-» + `  9001` + « Гробль»: bank 24 builds a negative amount below 1.0E6 as the sign «-», then `Str(|x|:6:0)` (width 6, so two blanks before the four digits of 9001), then the unit word «Гробль» (rule 24 gives « Гробл» plus the ending; the ending is «ь» because the last digit is 1) (Open question 5, negative amount). The cursor position, house purchase, cash 5340 and the later steps (draw 89, collapse avoided) are not shown by this dump and are not claimed.

## Not counted: capabilities that need more than the first day, or a forced seed

These have no prediction here and none counts toward the ten. Adding any of them is a new task (R8), not part of CL1.

| capability | why not here | what a future scenario needs |
|---|---|---|
| bank borrow, lend, maturity, interest | the bank is closed on day 1 (bank 3); a day passes only at an even second and the daily events then draw (not modelled) | idle to Monday 3-Jan-2000 (two ticks, k = 11 to 17), then `f1 1 <amount> enter <term> enter`; slots and `Random(0) = 0` are exact if no event box interrupts. On Sunday 2-Jan the bank answers «Сегодня Воскресенье!» (bank 3), the same condition |
| month end, year end after the start | about 160 key reads per month and every day draws events | `turn-calendar.md` rules 14 to 17 and taxes 1 to 10, once the event chain is modelled. Recorded since: `stand/runs/events-year-78563412/` (KOM-179) runs from 1-Jan-2000 through the year end to 2-Jan-2001; its rows are GD1's and GD2's, not CL1's |
| events, mafia, restaurant, races, casino | reached only through `DailyEvents` (races E34 at 0.002 per day, casino at 0.05/BC on Saturday and Sunday, birthday on 14 December), so the script needs a seed found by stepping the whole E4 to E34 chain | method: the seed finder `remake/komersant/examples/seedfind.rs` (SF1, KOM-181, R38) plays the whole game on each candidate seed through `komersant::play`, as a feed run does (37 hundredths per key read, `space` at every read unless a view calls for an answer), until a view showing the target's catalogue id, or the racetrack or casino, comes within a stated number of days, and prints the `run.in` `seed` and `keys` lines that reach it: `cargo run -q -p komersant --example seedfind -- TARGET DAYS FIRST COUNT [ID=KEY ...]`. The year recording `stand/runs/events-year-78563412/` (KOM-179) shows which arms fire on the checklist seed in 2000: E9, E11, E18, E32 and E33 (paid), and no racetrack or casino; the 14-December birthday passes unseen because the player is in hospital that day (`hospital_days_left` 11h at dump 1892; the chain runs only at 0 days, turn-calendar rule 4.8, 0000:1979-198C). Its `meta.txt` lists the arms by date. The targeted recordings of ST8 (KOM-185), one seed each from the finder, show the reached capabilities on their predicted day and key count: `stand/runs/events-mafia-68703412/` (the ransom refused on 15-Jan-2000, the mafia demand, freedom on 18-Mar), `events-stranger-ea563412/` (stolen oil bought from the restaurant stranger on 23-Jan, the police, the court, the verdict on 6-Mar), `events-race-19573412/` (a won bet of 100, 7-Jan), `events-slot-fe573412/` (a won spin of 10, 22-Jan) and `events-roulette-eb563412/` (a colour, a parity and a number bet of 10, 9-Jan). The targeted recordings of ST7 (KOM-184), one seed each from the finder, show the rare arms on their predicted day and key count: `stand/runs/events-relative-d7563412/` (E11, inheritance, 8-Jan-2000), `events-bankfail-99563412/` (E13 after lending on 3-Jan, 20-Jan), `events-decree-6a573412/` (E16, 2-Jan), `events-oilshock-ea563412/` (E17, the oil from E25 and the restaurant stranger, 24-Jan), `events-parcel-b25a3412/` (E31, the bomb, 5-Jan) and `events-phone-7f563412/` (E32 with a deal, 10-Jan) |
| races soft lock (cash ≤ 1.0, then pick a horse) | the cash can be spent down by script (a bank loan to another slot needs day 2 or later: lend `cash - 0.5`, bank 11), but the racetrack is entered only by event E34 | after the search above; prediction: `Сколько:` repeats and nothing leaves (races F2, RC3) |
| casino soft lock (negative cash, then F1) | cash goes negative only through a charge, and the next tick runs `Bankruptcy` (turn-calendar 4.9) before a player can reach the casino unless an earlier event of the same day drained the cash | recorded as **not reachable by script**: no key sequence from the start makes cash negative inside `DailyEvents` before the casino check. Casino CF3 therefore stays "reasoned" |
| credits `A` key, quit confirm to the advert | the check is for `41h` (intro-credits open question 3), and until KOM-249 the stand sent lowercase letters only; the quit end in the first year shows up to 256 tables (high-scores fault 3) | an uppercase key if the stand gains one; `esc 1` and Esc to leave the tables. The stand feeds uppercase letters since KOM-249, and `visits-78563412` records `A`, Enter, the author box, then `esc 1` through the 2000 table to the advert's last screen (dumps 210 to 217) |
| intro `Del` key (sound off) | not visible on any screen | a dump that shows the tune is silent; not decidable from text |

## Open questions

1. Does a purchase or sale on the main screen redraw the panel at once, or only at the next day step? The spec puts the panel in the
   day step (turn-calendar 4.7) while screen 14 shows it before any later day. S5, S7 and S8 read cash from the panel and depend on it.
2. What do F8 and the table title show, and what is `year_number`, at 1-Jan-2000? S9 predicts the 2000 table (`year_number` 1 after the
   start year end, turn-calendar 16.7); the reviewer's reading is that only F8 before the first tick shows the 2255 title.
3. Does every key of these scripts cost exactly one key read, with no extra box key? The scripts count the keys so that no main
   screen is reached at an even new second; a recording with another date refutes the count (KOM-62).
4. Do the untried keys (`f2`, `f3`, `f4`, `f8`, `esc`, `right`, `down`) work as typed through the stand?
5. How does `FormatMoney` print a negative amount and a premium in a box (S5, S11)?

### Answers from the CL2 runs (S1 to S5)

- Q1: after key 19 of S5 the panel still shows the old account 43375 at 190 s. A dump cannot tell "purchase done, no redraw" from "no purchase", so whether a purchase redraws the panel stays open.
- Q3: the date stayed 1-Jan-2000 in S1 to S5 (key counts 10, 14, 12, 11, 19), so no extra box key was needed and the key-per-read count held.
- Q4: `f2` (S5) and `f3` (S4) work as typed through the stand. `f4`, `f8`, `esc`, `right`, `down` are for CL3.
- Q5, premium in a box: `Str(x:6:0)` shows `  2540` with leading blanks and then «Гроблей» (S5). A negative amount is for CL3 (S11).

### Answers from the CL3 runs (S6 to S11)

- Q2: F8 after the first tick shows the 2000 table, title «Лучшие коммерсанты 2000 года» (S9). F8 before the first tick (title 2255) was not run.
- Q4: `f4` (S6 to S8), `f8` (S9), `esc` (S10), `right` and `down` (S11) work as typed through the stand, inferred from the amount 9001 (it fits the predicted chain only if the 6-room house was bought, which needs the moved cursor); the purchase is not on the dump.
- Q1 (also S7, S8): after the S7 and S8 scripts the panel shows 43375 at 140 s. The dumps cannot tell "sale done, no redraw" from "no sale", so whether the panel redraws after a sale is not answered by them.
- Q5, negative amount: «Вы должны -  9001 Гробль» (S11): «-», then `Str(|x|:6:0)` (bank 24), so `-  9001`, then the ending «Гробль» (the word for a last digit 1, not «Гроблей»).
