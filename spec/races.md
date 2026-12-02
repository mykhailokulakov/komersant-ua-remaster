# Races

## Overview

The racetrack («Ипподром») is `U0DB6.Racetrack` (`0DB6:225B`–`0DB6:2A88`, far, no arguments). The player does not choose to
go: `DailyEvents` calls it with chance `0.0019999999999988916` (0.002) per day ([events.md](events.md) rule E34,
`05D0:4DEE`–`05D0:4E03`). Four horses are listed with odds; the player may leave or bet on one; the race runs as an
animation; a win pays `odds × bet`.

Racetrack uses only shared U0DB6 helpers, cited where they act: `DrawWindow` (`0DB6:0662`), `WriteAt` (`0DB6:0458`),
`ReadRealInRange` (`0DB6:02D8`), `MessageBox` (`0DB6:0909`), `FormatMoney` (`0DB6:0B1E`), `RandomRange1` (`0DB6:19C0`, written
`Roll(n)` = 1..n), `WaitSeconds` (`0DB6:1919`), `ElapsedPlaySeconds` (`0DB6:19E6`). `U` is one `System.RandomReal` in [0, 1);
`Random(n)` is 0..n-1.

## State

| global or local | name | use |
|---|---|---|
| `DS:4695` | `current_player` | `p` |
| `DS:44F8` (base `DS:44F2`) | `player_money` | bet taken, win paid |
| `DS:448C` | `amount` | the bet, later the win |
| `DS:4552` | `play_time_origin` | race time added (play time stands still) |
| `DS:469E` | `sound_on` | sounds only |
| `DS:027E` | `horse_name` | 12 names ([ds-typed-constants.md](ds-typed-constants.md) table 13) |
| `DS:030E` | `horse_mishap` | 3 mishap texts (table 14) |
| locals of `0DB6:225B` | `horse[1..4]`, `odds[1..4]`, `pos[1..4]`, `lap[1..4]`, `running[1..4]`, `mishap_pending[1..4]`, `finished`, `winner` | race state; lane = 1..4 |

## Rules

- **RC1. Field** (`0DB6:2278`–`0DB6:242E`). Window «Ипподром» (3, 5, 77, 21; `0DB6:229D`). For lane = 1..4 in order:
  `lap := 0`, `pos := 3.0`, `odds := (lane + 2) * U + 1.0` (`0DB6:22DC`–`0DB6:231B`; so lane 1 has odds 1.0..4.0 and lane 4
  1.0..7.0), then `horse := Roll(12)` drawn again until it is not already in the field (`0DB6:2324`–`0DB6:2381`). Each line
  prints `lane. name ставка  1:odds` (odds with 1 decimal), `running := true`, `mishap_pending := true`.
- **RC2. Choice** (`0DB6:2464`–`0DB6:249A`). «Вы ставите на : »; keys other than Esc and '0'..'4' are ignored. Esc or '0'
  leaves with no cost (`jmp 0DB6:2A85`). '1'..'4' picks that lane: «лошадь по кличке » + name.
- **RC3. Bet** (`0DB6:2504`–`0DB6:25DE`). In the colour 0 that RC2 set last (`0DB6:24FF`), the prompt
  `WriteAt(45, 6, «  Сколько:»)` (`0DB6:2504`–`0DB6:2510`, the entry of every retry); the bet is read by `ReadRealInRange(1.0, 1.7000000000007894e+37)` (`0DB6:252A`). If `player_money[p] < bet` (`jae` at
  `0DB6:2564`): «Секретарь» / «У Вас нет столько денег!» (`0DB6:2566`–`0DB6:2571`), then 12 blanks at (40, 6) (`0DB6:2577`–`0DB6:2583`;
  not written by the remake, [departures.md](departures.md)). The prompt repeats until `player_money[p] > bet` (strict; `RealCmp`
  at `0DB6:25AD`, `ja` at `0DB6:25B2`), so a bet equal to all the cash is refused with no message (fault F2). The bet is then
  taken from cash (`0DB6:25DE`), and the track line of 49 «+» is written with `WriteLn` (`0DB6:2604`–`0DB6:2616`).
- **RC4. Start** (`0DB6:2620`–`0DB6:2641`). Sound 400 Hz if `sound_on` (`0DB6:2620`–`0DB6:262B`), `WaitSeconds(2)` (adds 2 to
  `play_time_origin`, `0DB6:2634`), `NoSound`, which always runs (`0DB6:2637`), `finished := false`, `t0 := ElapsedPlaySeconds`
  (`0DB6:2641`).
- **RC5. Sweep** (`0DB6:264A`–`0DB6:2941`). The race repeats sweeps over lanes 1..4 until `finished` is true after a whole sweep.
  For a running lane: `TextColor(lane + 1)` and the horse drawn where it stands, `WriteAt(Round(pos) - 2, lane + 8, "  " + #$0B)`
  (`0DB6:2665`–`0DB6:26A4`), so the two blanks erase its last glyph and the marker lags the move by one tick; then
  `pos := (pos + Random(2)) + (U / odds) * 0.3000000000001819` (RealDiv, RealMul, RealAdd, RealAdd at `0DB6:26CA`–`0DB6:2716`,
  stored at `0DB6:2736`); then `running := U > 0.000300000000000189` (`0DB6:2739`–`0DB6:275D`), so the horse drops out with
  chance 0.000300000000000189 per tick; then, still in the same tick and whether it still runs, if `Round(pos) >= 70`
  (`0DB6:2778`): rows `lane + 8` and 14 are cleared (`0DB6:279B`–`0DB6:27D8`), `pos := 3.0`, `lap += 1` (Byte), «Круг N» at
  (1, 14) (`0DB6:27DD`–`0DB6:2804`), a tone of `lap*1000` Hz (16-bit `imul`) for 400 ms: only the `Sound` is gated by `sound_on`
  (test at `0DB6:2813`, `Sound` at `0DB6:282C`), and `Delay(400)` and `NoSound` always run (`0DB6:2835`, `0DB6:283A`); then «На
  очередной круг вышла лошадь » + name at (9, 14) (`0DB6:283F`–`0DB6:2874`), `finished := (lap = 4)` (`0DB6:287E`–`0DB6:288A`),
  `winner := lane` (`0DB6:2890`). For a lane that is not running and still has `mishap_pending`: «Лошадь » + name +
  `horse_mishap[Roll(3)]` at (9, 15), in the colour last set, then `mishap_pending := false` (`0DB6:2895`–`0DB6:28FC`).
  Each lane then sounds a tone of `lane*20` Hz if `sound_on` (`0DB6:2900`–`0DB6:2912`); `Delay(lane)`, `NoSound` and
  `Delay(lane*10)` always run (`0DB6:291D`, `0DB6:2922`, `0DB6:2932`; KOM-159 r3 note).
- **RC6. End condition** (`0DB6:287E`–`0DB6:288A`, `0DB6:2890`, `0DB6:2941`–`0DB6:2947`). At every lap of every horse,
  `finished := (lap = 4)` and `winner := lane`; after a whole sweep, `finished` is tested (`cmp [bp-43h],0` at `0DB6:2941`,
  `jmp 0DB6:264A` at `0DB6:2947` to sweep again). So the race ends after a sweep in which the last lap completed was a
  fourth lap. A later lap of another horse in the same sweep resets `finished`; a horse already past its fourth lap can
  never set it again until its Byte lap counter wraps to 4 (after 256 more laps). When two horses complete a fourth lap in
  the same sweep, the higher lane wins, as `winner` is overwritten. Fault F1.
- **RC7. Time** (`0DB6:294B`–`0DB6:295F`). `play_time_origin += ElapsedPlaySeconds - t0`, so the race does not count as play
  time.
- **RC8. Result** (`0DB6:2969`–`0DB6:2A7F`). Row 14 cleared, then «Победила лошадь по кличке » + winner's name at (1, 14)
  (`0DB6:2969`–`0DB6:29A8`). If `winner` is the lane bet on:
  `win := odds[winner] * bet` (`0DB6:29DB`), «Поздравляю!» / «Вы выиграли » + `FormatMoney(win, 1)`, `player_money[p] += win`
  (`0DB6:2A4C`). The stake was taken in RC3, so the net gain is `(odds - 1) * bet`. Otherwise «Увы!» / «Вы проиграли!».

## Screens and texts

Window «Ипподром» `str_0db6_20ce` (`0DB6:20CE`). Texts: « ставка  1:» `str_0db6_20d7`, the rule line `str_0db6_20e3`, «Вы
ставите на : » `str_0db6_2112`, «лошадь по кличке » `str_0db6_2163`, «  Сколько:» `str_0db6_2175`, «Секретарь»
`str_0db6_2180`, «У Вас нет столько денег!» `str_0db6_218a`, «Круг » `str_0db6_21e6`, «На очередной круг вышла лошадь »
`str_0db6_21ec`, «Лошадь » `str_0db6_220c`, «Победила лошадь по кличке » `str_0db6_2214`, «Поздравляю!» `str_0db6_222f`, «Вы
выиграли » `str_0db6_223b`, «Увы!» `str_0db6_2248`, «Вы проиграли!» `str_0db6_224d`. Horse names and mishaps: DS tables 13 and
14.

## Random draws

In order: per lane 1..4, one `U` (odds) then one or more `Roll(12)` until a new horse. During the race, per running lane
per tick: `U` for the move (`System.RandomReal` at `0DB6:26C2`), then `Random(2)` (`0DB6:26E4`), then `U` for the drop-out
(`0DB6:2739`); per stopped lane once, on its first tick after it stopped: `Roll(3)` (`0DB6:28DA`). Nothing is drawn if the player
leaves at RC2.

## Faults of the original

- **F1. The race can run forever** (`0DB6:287E`–`0DB6:288A`, RC6). `finished := (lap = 4)` is assigned at every lap, not set
  once. If all four horses drop out (RC5) no lap is ever completed again and the race never ends; if every running horse is
  past its fourth lap, it ends only when a lap counter wraps to 4. Fault of the original (R18), reproduced. The remake ends the game
  on Ctrl-C during the race ([departures.md](departures.md#ctrl-c-during-a-race-kom-230)).
- **F2. All-in refused at the racetrack** (`ja` at `0DB6:25B2`). The bet must be strictly less than the cash, and an equal
  bet repeats the prompt with no message; the casino's bet prompt accepts an equal bet (`jae` at `0DB6:2E8A`,
  [casino.md](casino.md) rule C3 and fault CF2). Fault of the original (R18), reproduced.

- **F3. No way out with little cash** (reasoned, source-backed: RC3 reads the bet with `ReadRealInRange(1.0,
  1.7000000000007894e+37)` at `0DB6:252A` and accepts it only if `bet < player_money[p]` (`ja` at `0DB6:25B2`);
  `ReadRealInRange` loops until the value is in range (back-edges `0DB6:0362` and `0DB6:037D` to `0DB6:02F6`) and `ReadReal`
  until the text parses (`0DB6:02B4`), and neither tests a key to leave). The smallest bet is 1.0 and the bet must be below
  the cash, so once a horse is picked (RC2) with `player_money[p] <= 1.0` no bet passes and the game cannot continue. Fault
  of the original (R18), reproduced.

F1 and F2 are listed in [departures.md](departures.md#not-departures-faults-of-the-original); F3 is too (KOM-73).

## Open questions

1. The game does not limit the race's length in time; how long a typical race lasts (a lap is about 67 position units at
   about 0.5 + 0.15/odds per tick) is not measured on the stand.
2. `odds` is shown rounded to one decimal but paid at full precision (RC8); whether the display ever misleads by a visible
   amount is not checked.
3. Settled (KOM-70, coordinator R31 on KOM-177 Q3): the glossary has no `odds` row. The original has no word of its own for
   the odds; it prints them after « ставка  1:» (`0DB6:20D7`), the source of the existing `bet` row, and one source does not
   carry two concepts. The code and this spec call them `odds`.
