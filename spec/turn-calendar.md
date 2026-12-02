# Turn and calendar (including the real-time tick and the speed toggle)

Capability `turn/calendar` (S5.1). Written by SP1 (KOM-26) from the listing, `re/globals.tsv` (names and keys of X1) and DR-1 F11.
Addresses: code `SSSS:OOOO` is an offset in the segment, so `0000:` is MAIN, `0DB6:` is U0DB6, `0AB6:` is U0AB6, `05D0:` is U05D0.
Data is `DS:OOOO`. Where a rule belongs to another capability it is linked, not repeated: bank maturities and rate redraws
(`bank.md`, `market.md`), events (`events.md`), high-score table and file (`high-scores.md`), the charges of the month end (`taxes.md`),
the sale of a bankrupt player's assets (`bankruptcy.md`). Departures of the remake: `spec/departures.md`, entries "Tick: F11 (a)",
"Pause screen draws: F11 (b)", "Play time: F11 (c)", "Date: F11 (d)", "Clock seed: F6".

## Overview

Time passes only while the current player sits at the main screen waiting for a key: the routine `MAIN.CalendarTick` (0000:11C9)
spins on the DOS clock and, at each qualifying second, advances the game by one day for the current player. A month ends on the
last day of its month length, a year ends for a player when the month passes 12, and then the turn goes to the next player
(`U0DB6.NextPlayer`, 0DB6:148B). The calendar is one shared date (`day_of_month`, `month`, `year`); each player plays a whole year
in turn, so the date runs through the year once for each player, and the calendar year advances when the turn order wraps. A
pause screen, a speed toggle and a quit dialog are keys of the same main loop (0000:5ABA). Play time is real time measured with the
DOS clock.

## State

| DS address | name (X1) | type | role here |
|---|---|---|---|
| DS:03A2 | `weekday` | Byte | 1..7, Monday = 1; initial 5 (Friday) |
| DS:03A3 | `year_number` | Byte | set only at a year end (0000:0B07) to `year - 1999`; `year` also changes at 0000:5CAB and 0DB6:5468 (rules 19, bankruptcy rule 12) |
| DS:03A4 | `day_of_month` | Word | initial 31 |
| DS:03A6 | `month` | Word | initial 12; 13 is transient inside the month end |
| DS:03A8 | `year` | Word | initial 1999 |
| DS:03C4 | `month_number` | Word | `year_number * 12 + month`, written at each month end |
| DS:03B1 | `round_wrapped` | Byte | set by `NextPlayer`: 1 when the new current player index is not above the old one |
| DS:03A0 | `quit_flag` | Byte | ESC pressed or quit confirmed |
| DS:04DE | `player_out` | array[1..6] of Byte | player left the game (quit or bankrupt) |
| DS:4694 | `player_count` | Byte | number of players at the start |
| DS:4695 | `current_player` | Byte | 1-based |
| DS:4672 | `game_speed_divisor` | Word | 1 or 2 |
| DS:1D10, 1D12, 1D16, 1D18 | `clock_hour`, `clock_minute`, `clock_second`, `clock_hundredths` | Word | result of `GetTime` |
| DS:1D14 | `last_tick_second` | Word | second of the last counted day, 0 at start |
| DS:4552 | `play_time_origin` | LongInt | seconds since midnight, moved by pauses and waits |
| DS:4556 | `elapsed_seconds` | LongInt | scratch |
| DS:04CA | `play_seconds` | array[1..5] of LongInt | a player's accumulated play time |
| DS:03BE | `hospital_days_left` | array[1..6] of Byte | player's remaining treatment days |
| DS:4876 | `score` | Word | written by `ComputeScore` on each tick |
| DS:469F | `party_pending` | Byte | cleared at each year end |
| DS:46A0 | `anniversary_on` | Byte | jubilee year flag |
| DS:1D0E | `borrow_count` | Byte | halved at each month end (rule 15; used by the bank) |
| DS:468D | `scratch_b` | Byte | shared scratch: holiday index here |
| DS:469E | `sound_on` | Byte | Del key toggles it; gates the eleven year-end tones (the month-end beep is not gated, 0000:109D-10B4) |
| DS:4674, DS:467E | `birthday_day`, `birthday_month` | array[1..5] of Word | secretary's birthday line |
| DS:0514, DS:0568 | `weekday_name`, `month_abbr` | arrays of strings | panel date |
| DS:00E4 | `shade_chars` | array[0..3] of byte | pause screen fill characters |

Initial values of `weekday`, `day_of_month`, `month`, `year`, `round_wrapped` are typed constants (`spec/ds-typed-constants.md`); the image holds 5, 31, 12,
1999, 1 at those keys, so the game starts on Friday 31 December 1999 with `month_number` 0.

## Rules

### The tick

1. `CalendarTick` is called once per pass of the main loop at 0000:5B51, before the key is read. It never waits: it calls `GetTime`
   (0000:11EC) and `KeyPressed` (0000:1A45) in a loop that ends at 0000:1A4E and returns when a key is pressed or after a bankruptcy
   (0000:1A51). Game days pass only inside it.
2. A day passes in one pass when `clock_second mod game_speed_divisor = 0` (0000:11F1-11FD) and `clock_second` differs from
   `last_tick_second` (0000:1202-1209). Then `last_tick_second := clock_second` (0000:1219). Hundredths and minutes are not read by the test. There is no catch-up:
   seconds that pass while a message box waits for a key are lost.
3. `game_speed_divisor` is 2 when the first tick can run (set at 0AB6:1021) and the Home key (scan code 0xC7) toggles it 2 to 1 and 1 to 2 (0000:5BD0-5BE3).
   So the day period is 2 real seconds at the start and 1 real second after the first toggle, with the clock as the only timer.
4. One day does, in this order for the current player `p`:
   1. `score := ComputeScore` (0000:120E; the routine is `0DB6:1B34`, rules in `high-scores.md`);
   2. `day_of_month += 1` (0000:121C); `weekday += 1`, and 8 becomes 1 (0000:1220-122B); these are the only writes of `weekday`, so a month or year end does not reset it;
   3. if `hospital_days_left[p] = 1` (0000:1237-123C) the hospital bill, rule 5;
   4. if `hospital_days_left[p] > 0`: it is decremented (0000:12FD-130B);
   5. the month-end test of rule 7 (0000:130F-137D);
   6. the credit maturity of `p` (0000:1380-14F3) and then the maturity of money lent of `p` (0000:150B-1638): rules in `bank.md` (tables used: `credit_due_day` DS:4402, `credit_balance` DS:41AA, `credit_rate` DS:4312 for credit; `lent_due_day` DS:438A, `lent_balance` DS:4042, `lent_rate` DS:434E for money lent); a credit maturity that leaves money below 0.0
      (test at 0000:14E7) calls `Bankruptcy` (0000:14EE) and the tick returns at once (0000:1A51);
   7. the main-screen panel is redrawn (rule 8);
   8. the daily events: if `day_of_month > 1` and `hospital_days_left[p] = 0` (0000:1979-198C) the screen is saved, `U05D0.DailyEvents` (0000:19A6) runs, the window is set to (2,3,79,23) (0000:19B7) and the screen is restored; the rules are in `events.md`;
   9. `p` is read again from `DS:4695` (0000:19D4), since a bankruptcy inside the daily events can move the turn (`restaurant.md` R7); if money of `p` is below 0.0 (test at 0000:19F5): `Bankruptcy` (0000:19FC) and return (0000:1A01); else if money is below 1000.0 (0000:1A21-1A26) and `RandomReal` < 0.1 (Real48 value 0.10000000000002274, 0000:1A2D-1A3B) the "poor player" message of rule 13 is shown (0000:1A42);
   10. if no key is pressed the loop continues at 0000:11D8, otherwise it returns with the key left in the buffer (0000:1A45-1A4E).
5. The hospital bill (tick step 4.3; owned by this file, `events.md` links here): `A = lent_total[p] / 100000.0 + player_money[p] / 1000.0` (0000:1241-1294; divisors are the Real48 values 91 0 4350 and 8A 0 7A00), then `AmountEvent(A, -20.0, -1.0)` (`05D0:AmountEvent`, 0000:129F-12B5; -20.0 is 85 0 A000 and -1.0 is 81 0 8000).
   `AmountEvent` (05D0:0000-00FD) replaces a non-positive second argument by `|B| * A` (05D0:000A-003D), so `amount = RandomReal * (20.0 * A) + A`, in that grouping: `20.0 * A` first (05D0:0029-0035), then `RealMul` by `RandomReal` (05D0:0043-0051, one draw) and `RealAdd` of `A` (05D0:0056-005F), stored at 05D0:0064. `amount := 1.0` when that is 0.0 (05D0:0085-0093); then `player_money[p] += -1.0 * amount` (05D0:0099-00EE). The box titled "Cчет за лечение" shows "Лечение стоило Вам " followed by `amount` in money format (0000:12BA-12EE).
6. After a bankruptcy return the main loop reads a key with `ReadKeyExt` (0000:5B6C): the key press is needed before play continues. (The state after it is in `bankruptcy.md`.)
7. The month ends, by calling `MonthEnd` (0000:020E), when `day_of_month` reaches the first day past the month length (0000:130F-137D; tests only run when `day_of_month > 28`):
   February: day 30 when `year mod 4 = 0` (0000:131E-1334), day 29 otherwise (0000:1338-134E); April, June, September and November: day 31 (0000:1354-136F);
   every other month: day 32 (0000:1375-137D). Month lengths are therefore 28 or 29, 30 and 31 days, and the leap rule is `year mod 4` only.
8. The panel (0000:163C-1969, no random draw): the date line is the literal "Сегодня :" followed by the day (width 2), '-' (0000:1679-167F), the month abbreviation from `month_abbr`, '-' (0000:169A-16A0) and the year (0000:165C-16B9);
   the weekday name from `weekday_name` (0000:16E9) is drawn in colour 4 when `weekday > 5` (Saturday, Sunday; 0000:16BE-16C5) and colour 5 otherwise (0000:16CF);
   when `day_of_month mod 7 = 0` rows 3..6 at column 52 are blanked first (0000:16F4-1726). The account, fee and rate lines are screen layout and are listed in `bank.md`.
9. Sunday is `weekday = 7`; it is tested at 0000:2224 (bank), 0000:35F3 (exchange purchase) and 0000:4689 (property sale); the rules of those screens are in `bank.md` and `exchange.md`. `weekday > 5` colours the panel (rule 8); the events procedure also tests `weekday > 5` (05D0:4E0A, `events.md`).
10. `HolidayGreeting` (0000:0052) sets `scratch_b` from the calendar: `month = 1` and `day_of_month = 1` gives 1; `month = 1` and `day_of_month = 7` gives 2;
   `month = 3` and `day_of_month = 8` gives 3; otherwise 0 (0000:0061-0095). If it is not 0 it shows the box "С праздником!" with text `C ` followed by the greeting from `holiday_greeting` DS:0002
   (28-byte records; 0000:009A-00D2) and returns whether it was a holiday (0000:00D5-00E8). The first character of the text is a Latin C (byte 0x43, 0000:004F). The only caller used for a rule is the bank visit (0000:2240; see `bank.md`).
11. `scratch_b` is shared with the tax-rate event (`taxes.md`, rule 11): the holiday index is written at 0000:0061-0095 and the new tax rate at 05D0:25C6, so the holiday index is valid only inside this routine.
12. The speed toggle, the pause and the Delete key are keys of the main loop and cost no game time: key table at 0000:5B77-5C18 (F1 bank, F2 market, F3 exchange, F4 property, F8 high scores, F9 secretary, Delete sound toggle at 0000:5BBA-5BCB, Home speed toggle, F10 pause, upper-case `A` credits box, ESC quit).
13. `PoorPlayerTip` (0000:0111) shows the box "Дорогой <name>!" with text "На эти деньги Вы сможете " followed by the wish `money_wish[RandomRange1(3)]` (0000:0164-0178; strings 44 bytes apart from DS:0056). One draw, `Random(3) + 1`.

### The month end

14. `MonthEnd` runs for the current player `p` (0000:020E). If `month_number = 0` the charges are skipped (0000:021D-0224, jump to 0000:0933); this is the first call after the game starts. The charges, their order and amounts are in `taxes.md`.
15. After the charges (0000:0933-0968): `day_of_month := 1`; `exchange_closed_this_month := 0` (DS:469B, 0000:0939); `month += 1`; `month_number := year_number * 12 + month` (0000:0942-0950); if `borrow_count > 0` it is halved by signed division (0000:0953-0965).
16. If `month = 13` the player's year ends (0000:0968), in this order:
    1. `U0AB6.NewYearScreen` (0000:0972; the price-history charts);
    2. if `year_number > 0` (0000:0977): `elapsed_seconds := ElapsedPlaySeconds` (0000:0981); `play_seconds[p] += elapsed_seconds` (0000:098D-09AA); `InsertHighScore` (0000:09BD); `ShowHighScores(year_number - 1)` (0000:09C9);
       the 15 score records are written to `Comers<NN>.rec`, `NN` = `ZeroPad2(year_number - 1)` (0000:09DE-0A59; file layout in `high-scores.md`, `spec/formats.md`); `Window(2,3,79,23)` (0000:0A6A);
    3. `play_time_origin := hour*3600 + minute*60 + second` of `GetTime` (0000:0A83-0ABD) in every case, including year 0;
    4. `month := 1` (0000:0AC1); `NextPlayer` (0000:0AC7); `party_pending := 0` (0000:0ACC);
    5. `anniversary_on := 1` when `year > 2000` and `year mod 5 = 0`, else 0 (0000:0AD1-0AEE);
    6. if `round_wrapped <> 0`: `year += 1` (0000:0AF1-0AF8); then `round_wrapped := 0` (0000:0AFC);
    7. `year_number := year - 1999` (0000:0B01-0B07; this is the only write of `year_number`); `LoadScoreTable(year_number - 1)` (0000:0B0A-0B11);
    8. if `sound_on <> 0`, eleven tones, the i-th of `(13 - i) * 100` Hz for 100 ms each (i = 1..11; 0000:0B16-0B4A).
17. The rest of the month end runs for the player who is now current (it may be the next player), in this order (0000:0B4C-10B4): interest on the credit and lending slots, new `lent_rate_percent` then `credit_rate_percent` (0000:0E81-0F44, 0000:0F47-100A),
    `UpdateCarHouseMarket` with probability 0.7, `UpdateMarketPrices` with probability 0.75, the month entry of the land and oil price histories, and a beep of `month * 100` Hz for 100 ms. The rules are in `bank.md` (interest on `credit_balance` DS:41AA and `lent_balance` DS:4042 at `credit_rate` DS:4312 and `lent_rate` DS:434E; the two rate words) and `market.md` (the two market updates and the month entries of `land_price_history` DS:45A2 and `oil_price_history` DS:455A).
    The probability tests are `RandomReal < 0.6999999999998181` (0000:1024-1032, constant 3380 3333 3333) and `RandomReal < 0.75` (0000:103E-104B); the draws happen in this order: four `RandomReal` for the two rate computations, the first two for `lent_rate_percent` (0000:0EB7, 0000:0EF1, 0000:0F7D, 0000:0FB7); `RandomRange1(9)` only when `lent_rate_percent` (DS:468A) is above 40 (it then sets the new value to that draw + 30; 0000:100D-1021); `RandomReal` (the 0.7 test, 0000:1024); if it fires, the draws of `UpdateCarHouseMarket` (below); `RandomReal` (the 0.75 test, 0000:103E); if it fires, the draws of `UpdateMarketPrices` (below). A seeded replay depends on this order.
    `UpdateCarHouseMarket` (0DB6:0FD1) is a loop: the index `DS:468C` runs 1 to N (0DB6:1065-106F; the back-edge is `jmp` at 0DB6:1272 (lin 0EDD2)), where N is `catalogue_size` (DS:4693) as the routine leaves it after its two raises (0DB6:102C, 0DB6:104B). Each pass draws, in this order: `RandomReal` at 0DB6:1090 (lin 0EBF0) only when the index is 8 or more (0DB6:1078-107D); then `RandomReal` at 0DB6:10BF, 0DB6:1113, 0DB6:11A0 and 0DB6:11DA (lin 0EC1F, 0EC73, 0ED00, 0ED3A), always. So a call draws 4N + max(0, N - 7) times. The rest of the routine after the loop (0DB6:1275-12F0) draws nothing.
    `UpdateMarketPrices` (0DB6:12F1) has no loop and draws, in this order: `Random` at 0DB6:1304 and 0DB6:1317 (lin 0EE64, 0EE77), always; `Random` at 0DB6:137F (lin 0EEDF) only when `land_price` (DS:44CE) is below 150.0 or above 800.0 (0DB6:1352-1379); `Random` at 0DB6:139F and 0DB6:13B2 (lin 0EEFF, 0EF12), always; `Random` at 0DB6:141F (lin 0EF7F) only when `oil_price_bc[0]` (DS:44D4) is below 15.0 or above 60.0 (0DB6:13F2-1419). So a call draws 4 to 6 times. The constants are Real48 `88 0 1600` = 150.0, `8A 0 4800` = 800.0, `84 0 7000` = 15.0, `86 0 7000` = 60.0 (`tools/real48.py`).

### Turns

18. `NextPlayer` (0DB6:148B), far, no arguments, returns the turn to the next player:
    1. over players `1..player_count` it tests `player_out` (0DB6:14AB-14D8); if all are set: with `quit_flag = 0` it shows "Коммерсант" / "Увы, Вы обанкротились, прощайте!" (0DB6:14E8-14F6), `ScreenWipe` (0DB6:14FA), `Halt(1)` (0DB6:1500); with `quit_flag <> 0` it returns without changing anything (0DB6:14DE-14E5);
    2. otherwise `quit_flag := 0` (0DB6:1505); the old index is kept; `current_player` is incremented, wrapping from `player_count` to 1, until a player with `player_out = 0` is found (0DB6:150A-1530);
    3. `round_wrapped := 1` when the new index is not above the old one, else 0 (0DB6:1532-1540; equal indices, one player left, count as a wrap);
    4. when `player_count > 1` it shows the box "Коммерсантъ" / `<name>, теперь Ваша очередь` (0DB6:1543-157A);
    5. the player's money is copied into `money_snapshot` (DS:447A; 0DB6:157D-159F).
19. A player quits with ESC in the main loop (0000:5C18 tests the key, 0000:5C1C sets `quit_flag := 1`). The confirmation box "Коммерсантъ" / `<name>, Вы действительно хотите выйти [1 - Да]?` (0000:5C2B-5C57) accepts `1` or `Y` (set at 0000:5A90); any other key sets `quit_flag := 0` (0000:5C75). On confirmation (none of the other year-end steps of rule 16 run here, so `year_number` is not recomputed): `player_out[p] := 1` (0000:5C86), `month := 1`, `day_of_month := 1` (0000:5C8B, 5C91), the old index is stored in DS:468E, `NextPlayer` runs (0000:5C9D), and `year += 1` when the new index is below the old one (0000:5CA5-5CAB).
    The loop ends when `quit_flag <> 0` after that (0000:5CC7). At the end `MAIN.proc_5748` (dc name `ShowYearResults`, 0000:5748) and the exit sequence run (0000:5CD1-5CED; `high-scores.md`, `intro-credits.md`).
20. The calendar year is the same for all players; each player's year starts at `month = 1` (0000:0AC1) and `day_of_month = 1` (0000:0933). The tick makes the first day of a player's year day 2 (rule 4.2), so the 1st is never "played".

### Clock and play time

21. `ElapsedPlaySeconds` (0DB6:19E6), far, no arguments, returns a LongInt: `now - play_time_origin`, with `now = hour*3600 + minute*60 + second` from `GetTime` (0DB6:1A08-1A41); if the result is negative, 86400 is added (0DB6:1A4B-1A67).
22. `WaitSeconds(n)` (0DB6:1919): `Delay(n * 1000)` and then `play_time_origin += n` (0DB6:1923-1945), so a wait does not count as play time.
23. `play_time_origin` is set at every player's year end (rule 16.3, 0000:0A83-0ABD) and not at the game start only; `ElapsedPlaySeconds` is added to the player's `play_seconds` at each of his year ends (rule 16.2), measured from the previous year end of any player. `play_seconds` is not a plain sum: `ComputeScore` (0DB6:1B34), which every tick calls (0000:120E), first sets `play_seconds[p] := 800` (0x320) whenever its value, read as a signed LongInt, is below 370 (0x172) (0DB6:1B4D-1B6F). So a new game starts at 800 on the first tick, and a year end with 600 s elapsed gives 1400, not 600. The score and the high-score rows are in `high-scores.md` and `spec/formats.md` (row 0x1D).
24. The pause screen is `MAIN.proc_57B9` (0000:57B9), entered on F10 (scan code 0xC4; 0000:5BEF):
    1. saves the screen (4000 bytes; 0000:57C8-5800); `last_tick_second := 0` (0000:580F); `secs := 0` (0000:5812);
    2. before the loop it draws `Random(8) shl 4 + Random(16)` as the attribute (0000:5818-5833) and `shade_chars[Random(2)]`, table DS:00E4 = B0 B1 DB 00 (0000:5837-5846): three draws, in that order;
    3. one pass of the loop (0000:5849-599A): `GetTime`; if `clock_second <> last_tick_second` then `last_tick_second := clock_second` and `secs += 1` (0000:5862-5871); `cell := Random(2000) + 1` (0000:5875-587E);
       `RandomReal < 0.0019999999999988916` (constant 8D78 6E97 0312; 0000:5883-5891) then new attribute with `Random(8)` and `Random(16)` (0000:589C-58B1);
       a second independent `RandomReal < 0.0019999999999988916` (0000:58B7-58C5) then new character `shade_chars[Random(2)]` (0000:58D0-58D7);
       the cell `cell*2-2` of the colour page B800 or the mono page B000 (`IsColorAdapter`) gets the character and the attribute (0000:58DE-5943);
       "` К О М Е Р С А Н Т Ъ `" at column 28 row 10 in colour 15, "` П А У З А  `" at column 32 row 12 in colour 0x8F, `secs` in colour 14 (0000:5943-598B);
    4. the loop ends when `KeyPressed` (0000:599A); the key is read and discarded (0000:59A6); `play_time_origin += secs` (0000:59AE-59BF); colours are restored (0000:59C3-59CE) and the screen is put back (0000:59D3-5A10).
    Draws per pass: always one `Random(2000)` and two `RandomReal`; with probability near 0.002 also `Random(8)` and `Random(16)`; with probability near 0.002 also `Random(2)`. The number of passes depends on wall time (F11 b).
25. After the pause (0000:586E, 0000:5A10) `last_tick_second` holds the last second seen by the pause, so a tick can fire in the next main-loop pass only when the second then differs from it and passes rule 2.
26. `U0DB6.proc_1e2e` (dc name `TodayString`, 0DB6:1E2E) returns the DOS date as `D-MM-YY`, the day not padded; the year is `year - 1900` below 2000 and `year - 2000` from 2000 (`GetDate` 0DB6:1E5A, 0DB6:1E79-1E92). It is only a label on a high-score row.

27. Program start (`MAIN.proc_5ABA`, 0000:5ABA): `Init`, `HideCursor` (0000:5AC1); `frame_text_colour` DS:48E5 `:= 2`, `frame_background` DS:48E6 `:= 1`, `frame_title_colour` DS:48E7 `:= 15`, `frame_style` DS:48E8 `:= 1` (0000:5AC6-5AD5; frame colours, `intro-credits.md`); `borrow_count := 0` (0000:5ADA);
    the text screen is copied to `screen_backdrop` (0000:5ADF-5B15); `sound_on := 0` (0000:5B1A); then `Intro` (0000:5B1F), `DrawCreditsAndKeyBar` (0000:5B24), `TitleAndRegistration` (0000:5B29), `InitRandomGameData` (0000:5B2E; sets `game_speed_divisor := 2`, rule 3),
    `DrawMainScreen` (0000:5B33), frame colours `DS:48E5 := 2`, `DS:48E6 := 1` (0000:5B36-5B3B), the window (2,3,79,23) (0000:5B4C), and the main loop of rule 1. The screens of the intro and the registration are in `intro-credits.md`.

### The secretary's report

28. `SecretaryReport` (0000:5294), entered on F9 (scan code 0xC3; 0000:5BB1-5BB8), shows reminders and trade totals for the current player `p` (DS:4695). It makes no draw and reads no clock, so it takes no game time. It stores two cells: `text_scratch` (DS:46A2, `StrStore` at 0000:552D, 0000:5552 or 0000:5577) when the sick-day count `n` is in one of the three sets of rule 28.2.7, and `last_key := ReadKeyExt` (DS:1D0F, 0000:573C-5741), which the main loop overwrites at its next key read (0000:5B71).
    1. `DrawWindow(8, 9, 72, 19, «Секретарь»)` (`U0DB6.DrawWindow`, 0000:52A3-52B4), `ClrScr`, `TextColor(3)` (0000:52BE-52C1). `DrawWindow` draws one row down (0DB6:0662), so the frame is on screen rows 10 to 20 and the inside is `Window(9, 11, 71, 19)`: 63 columns, 9 rows.
    2. The lines, each ended by `WriteLn`, in this order:
       1. «На » (0000:52C6-52DD); «отопление дома и » only when `month` is in {1, 2, 3, 10, 11, 12} (the set at 0000:50EB is `0E 1C`; 0000:52E2-5309); «энергетическую установку в этом месяце» (0000:530E-5325).
       2. «понадобится » + `oil_usage` (DS:44B6, one cell for all players, `taxes.md` rule 7) as `Str(x:3:0)` + « баррл. нефти» (0000:532A-5366).
       3. When the word at DS:437E + 10·`month` + 2·`p` (`lent_due_day[month, p]`, written by `bank.md` rule 12) is above 0: «Вам должны вернуть деньги » + that day (width 0) + «-числа.» (0000:536B-53D0).
       4. When the word at DS:43F6 + 10·`month` + 2·`p` (`credit_due_day[month, p]`, written by `bank.md` rule 9) is above 0: «Вы должны вернуть деньги » + that day + «-числа.» (0000:53D5-543A).
       5. When the byte DS:04E3 + `p` (`court_case_pending[p]`, `events.md` E26) is not 0: «Ваше дело находится на рассмотрении в суде» (0000:543F-5464).
       6. Always «Ваш день рождения » + `birthday_day[p]` + `-` + `birthday_month[p]` (words DS:4672 + 2·`p` and DS:467C + 2·`p`, width 0; 0000:5469-54BD).
       7. When `hospital_days_left[p]` (DS:03BD + `p`) is above 0: «Доктор говорит, что Вам нужно полежать еще » + `n` (0000:54C2-5503), then a word stored into `text_scratch` (DS:46A2) and written (0000:550F-5593): « денек.» for `n` in {1, 21, 31}, « денька.» for 2 to 4 and 22 to 24, « деньков.» for 5 to 20 and 25 to 30. Any other `n` leaves `text_scratch` as it was and prints its old text; no stay is longer than 30 days (`events.md` E20, `Roll(10) + 20`), so that arm is not reached.
       8. «---------------------------------------------» (0000:5598-55AF); then `TextColor(0)` (0000:55B4).
       9. «              Куплено       Продано        Результат» (0000:55BC-55D3).
       10. «Нефти  » + `FormatMoney(oil_bought[p], 0)` in 14 columns + `FormatMoney(oil_sold[p], 0)` in 14 + `FormatMoney(oil_result[p], 1)` in 15 (`bank.md` rule 24; widths 0Eh, 0Eh, 0Fh; 0000:55D8-5685).
       11. «Земли  » and the land arrays the same way (0000:568A-5737).
       A width pads on the left and never cuts.
    3. The window has 9 rows, so a report of `N` lines (7 to 11) loses its first `N - 8` lines: each `WriteLn` on the last row scrolls the window. The remake shows every line ([departures: The secretary's report shows every line](departures.md#the-secretarys-report-shows-every-line-r57); owner, R57).
    4. Any key ends it (0000:573C); the main loop puts the screen back (0000:5CAF-5CC2).
    5. The six trade arrays (`exchange.md` § State) are written only by `exchange.md` rules 9, 13 and 19 (stores at 0000:3C20, 0000:3C6A, 0000:40BA, 0000:411D, 0000:4C56, 0000:4CB9, 0000:506A, 0000:50CD), are zero in the image (the 180 bytes from DS:03F8) and are never reset, so the table totals the whole game.

## Game start

`InitRandomGameData` (`0AB6:0D4D`, called at `0000:5B2E`, rule 27) is the whole start state of a game; the draws below are in the order of the listing, which is the order of the stream (`docs/test-strategy.md` § 3). It begins with `OpenMusicFile` (`0DB6:5488`, called at `0AB6:0D5B`, no draw). With one player (N = 1) it makes 75 draws at 21 call sites (`0AB6:0D64`..`0AB6:12B0`); the welcome box's `RandomReal` (`intro-credits.md` rule 9) is draw 1, so these are draws 2 to 76. With N players the 5 per-player rows, the two market rows (calls `0AB6:1203` and `0AB6:1208`) and the birthday rows repeat for p = 1..N (the player loop is `0AB6:10B2`..`0AB6:12DA`, (lin 0BC12) to (lin 0BE3A); its rows are in the order of the table, p after p), and row 6 is N draws, so rows 7 to 36 shift by N - 1; from row 37 on, the rows of player p follow the market and birthday draws of players 1..p-1. The cash of player p uses the land price as the walk of player p - 1 left it (`DS:44CE` is read at `0AB6:118E`): the total is 34 + N + the sum over p of (7 + the draws of the two market calls).

| draw | address (call) | what it sets | rule |
|---|---|---|---|
| 2 | `0AB6:0D64` `Random(15)` | `house_fee_rate := (Random(15) + 7) / 100.0` | taxes 12 |
| 3 | `0AB6:0D8F` `Random(7)` | `land_fee_rate := (Random(7) + 1) / 100.0` | taxes 12 |
| 4 | `0AB6:0DB8` `Random(200)` | `land_price := 200 + Random(200)` | market 20 |
| 5 | `0AB6:0DD6` `Random(20)` | `oil_price_bc[0] := 20 + Random(20)` | market 20 |
| 6 (N draws) | `0AB6:0E06` `RandomReal` | for p = 1..N `oil_price_bc[p] := Sqr(Ln(RandomReal * 50000.0 + 50000.0) / 3.0)` | bank 20 |
| 7 | `0AB6:0E65` `RandomReal` | `oil_usage` (DS:44B6) `:= oil_price_bc[1] * RandomReal / 4.0 + oil_price_bc[1] / 4.0` (`0AB6:0E65`-`0AB6:0EA9`) | here |
| 8 to 31 | `0AB6:0EC3`, `0AB6:0EF7` | for month i = 1..12, in this order: `land_price_history[i] := 200 + Random(200)`, `oil_price_history[i] := 20 + Random(20)` | exchange 24 |
| 32 | `0AB6:102B` `Random(3)` | `income_tax_rate := Random(3) + 1` (also `game_speed_divisor := 2`, `0AB6:1021`, with no draw) | taxes 12, rule 3 |
| 33, 34 | `0AB6:1047`, `0AB6:1056` `Random(10)` | `credit_rate_percent := Random(10) + 8`, then `lent_rate_percent := Random(10) + 8` | bank 16 |
| 35, 36 | `0AB6:1065`, `0AB6:1074` `Random(50)` | `car_insurance_percent := Random(50) + 50`, then `house_insurance_percent := Random(50) + 50` | market 21 |
| 37 | `0AB6:10FC` `Random(50)` | `player_land[p] := Random(50) + 50` (acres; stored at `[6p + 4510]`) | here |
| 38 | `0AB6:1130` `Random(150)` | `player_oil[p] := 150 + Random(150)` (barrels) | here |
| 39 | `0AB6:1164` `Random(20000)` | `player_money[p] := player_land[p] * land_price + Random(20000) + 20000` | here |
| 40, 41 | `0AB6:11D9`, `0AB6:11F0` `Random(7)` | `player_car[p] := Random(7) + 1`, then `house_rooms[p] := Random(7) + 1` | market 21 |
| 42 to 69 (28) | `0AB6:1203` | `UpdateCarHouseMarket`: 4M + max(0, M - 7) draws, M = `catalogue_size` after its raises (7 here) | market 11, rule 17 |
| 70 to 74 (5) | `0AB6:1208` | `UpdateMarketPrices` with `month = 12`: `Random(240)`, `Random(200)`, then the land reset `Random(200)` (it fires: the walk leaves land below 150.0), `Random(24)`, `Random(20)`; the oil reset does not fire | market 15 to 17 |
| 75 | `0AB6:126C` `RandomRange1(12)` | `birthday_month[p] := RandomRange1(12)` (`[2p + 467C]`) | here |
| 76 | `0AB6:1295` `RandomRange1(28)` if `birthday_month[p]` is 2 (`0AB6:128B`), else `0AB6:12B0` `RandomRange1(30)` | `birthday_day[p]` (`[2p + 4672]`) | here |

Then `car_value`, `house_value` are read from the price lists (`0AB6:120D`-`0AB6:1265`, no draw), and `0AB6:12CD` sets `mafia_share_percent[p] := 0` (`[p + 403B]`, DS:403C for p = 1, a Byte store; `mafia.md`). For a game with one player and the seed `12345678h` the stream gives (steps checked against the listing, `docs/test-strategy.md` § 3): draw 6 `RandomReal` 0.88500 (BC 14.576), draw 37 `Random(50)` 34 (84 acres), draw 38 `Random(150)` 27 (177 barrels), draw 39 `Random(20000)` 2879 (money `84 * 244 + 2879 + 20000 = 43375`), draws 70 to 74 land 230 and oil price 16, draws 75 and 76 month 12 and day 14 (14 December). Draw 77 is the first `RandomReal` of the first month end (rule 17).

## Screens and texts (catalogue ids)

| text | address | id | note |
|---|---|---|---|
| С праздником! / `C ` + greeting | 0000:0041, 0000:004F, DS:0002 table | `str_0000_0041`, `str_0000_004f` | rule 10 |
| Дорогой … / На эти деньги Вы сможете … | 0000:00EC, 0000:00F5, 0000:00F7, DS:0056 table | `str_0000_00ec`, `str_0000_00f7` | rule 13 |
| Сегодня : | 0000:10E3 | `str_0000_10e3` | rule 8 |
| Cчет за лечение / Лечение стоило Вам | 0000:10BF, 0000:10CF | `str_0000_10bf` | rule 4.3; first letter is Latin C |
| Коммерсант / Увы, Вы обанкротились, прощайте! | 0DB6:143D, 0DB6:1448 | `str_0db6_143d`, `str_0db6_1448` | rule 18.1 |
| Коммерсантъ / , теперь Ваша очередь | 0DB6:1469, 0DB6:1475 | `str_0db6_1469`, `str_0db6_1475` | rule 18.4 |
| Коммерсантъ / , Вы действительно хотите выйти [1 - Да]? | 0000:5A5A, 0000:5A66 | `str_0000_5a5a`, `str_0000_5a66` | rule 19 |
| ` К О М Е Р С А Н Т Ъ `, ` П А У З А  ` | 0000:5796, 0000:57AC | `str_0000_5796`, `str_0000_57ac` | rule 24.3 |
| Секретарь and the report's lines | 0000:50DD to 0000:528C | `str_0000_50dd`, `str_0000_50e7`, `str_0000_510b`, `str_0000_511d`, `str_0000_5144`, `str_0000_5151`, `str_0000_515f`, `str_0000_517a`, `str_0000_5182`, `str_0000_519c`, `str_0000_51c7`, `str_0000_51da`, `str_0000_5206`, `str_0000_520e`, `str_0000_5217`, `str_0000_5221`, `str_0000_524f`, `str_0000_5284`, `str_0000_528c` | rule 28 |

Ids follow the `str_<seg>_<off>` form of `spec/catalogue/part*.tsv`.

## Random draws

| rule | draw | what it decides |
|---|---|---|
| 4.9 | `RandomReal` < 0.1 | poor player message |
| 5 | `RandomReal` (05D0:0043, in `AmountEvent`), only when `hospital_days_left[p] = 1` | hospital bill amount |
| 13 | `Random(3) + 1` | wish text |
| 17 | four `RandomReal`; `RandomRange1(9)` only when `lent_rate_percent` > 40; `RandomReal` (0.7), and if it fires `UpdateCarHouseMarket`: 4N + max(0, N - 7) `RandomReal` (N = `catalogue_size`); `RandomReal` (0.75), and if it fires `UpdateMarketPrices`: four `Random`, plus one when `land_price` is outside 150.0 to 800.0, plus one when `oil_price_bc[0]` is outside 15.0 to 60.0 | rates and market updates (bank, market) |
| 24 | see rules 24.2 and 24.3 | pause screen |

## Faults of the original

1. Month end shows the house and land rates of the next bill, not the one charged: see `taxes.md` (fault of the original (R18), reproduced).
2. Credit maturity and the maturity of money lent compare the due day with `day_of_month` by equality only (0000:1399, 0000:150F): after a quit or a bankruptcy the day is reset to 1 outside the tick (0000:5C91) and the next tick makes it 2, so a maturity on day 1 of that year is not tested (fault of the original (R18), reproduced).
3. The leap rule is `year mod 4` only (0000:1321-1334), so a year divisible by 100 but not by 400 is treated as a leap year (fault of the original (R18), reproduced).
4. The text of the holiday greeting starts with a Latin C and the hospital bill title with a Latin C (0000:004F, 0000:10BF) (fault of the original (R18), reproduced).
5. `year` and `year_number` come apart after a quit or a bankruptcy wrap: `year` goes up at 0000:5CAB and at 0DB6:5468 but `year_number` only at 0000:0B07. Scenario: two players in 2000 (`year_number` 1); player 2 quits in March, `NextPlayer` returns to player 1 (index below), `year` becomes 2001; at player 1's year end the file name is `ZeroPad2(year_number - 1)` = 00 (rule 16.2), so his score goes to `Comers00.rec` and the table is shown for index 0 instead of 1 (fault of the original (R18), reproduced).

6. `ReadKeyExt` (0DB6:01E4) swallows a key after a chord whose scan code is above 7Fh. For an extended key it reads #0, then the scan code with a second `Crt.ReadKey` (0DB6:0200), and returns scan + 80h (0DB6:0219). A scan code above 7Fh stores 0 in the loop byte `[bp-2]` (0DB6:0208-020E), and the loop test (0DB6:022B) goes back to the second `Crt.ReadKey` as if a scan code were still to come. So that press does nothing, and a plain next key up to 7Fh is returned as its code + 80h: Alt+9 and then `;` (3Bh) give BBh, which is F1. A plain next key above 7Fh is swallowed the same way, and an extended next key gives #0 there and is then read as itself. INT 16h AH=00h returns such a scan code for Alt+9, Alt+0, Alt+- and Alt+= (80h to 83h) and Ctrl+PgUp (84h). This is a fault of the original. The remake does not reproduce it (owner, R48): those five chords give no key ([departures: Keys the original reads as any key](departures.md#keys-the-original-reads-as-any-key-kom-237); coordinator, R31, on KOM-237).

## Open questions

1. Whether the date and the weekday are meant to stay in step: they do not after a year end (rule 4.2), and nothing in the listing resynchronises them.
2. Whether `year_number` can exceed 255: `year_number` is a Byte written from the low byte of `year - 1999` (0000:0B07); the game cannot reach 256 rounds in play, but the listing has no guard.
3. The exact panel columns, rows and the account lines of the main screen (rule 8, 0000:163C-1969) are not listed here; they are screen layout for the architecture, not rules, and are read from `re/decomp/dc2.pas`.
4. The first month end of a game (`month_number = 0`, `month = 12`) skips the charges (rule 14), takes the year-end branch with `year_number = 0` (no score, no file) and calls `NextPlayer`. The decompile (`re/decomp/dc1.notes.md`) says the setup loops of `U0AB6.proc_0D4D` (0AB6:0E02, 0AB6:0F3C, 0AB6:10B2) leave the last player current, so `NextPlayer` wraps to player 1, `round_wrapped` is 1 and the first year is 2000; this was not re-read in the listing here.
5. Closed by rule 28 (KOM-245): the secretary's report, read from the listing 0000:5294-5747.
6. Real clock behaviour of `GetTime` at midnight: rule 21 adds 86400 once when the difference is negative; a player-year longer than 24 hours gives that result, as in the original.
7. Whether the keys F1..F10 and Home arrive as the scan codes of rule 12 on a stand keyboard (`ReadKeyExt`, 0DB6:01E4, adds 0x80 to an extended scan code) is a stand check.
