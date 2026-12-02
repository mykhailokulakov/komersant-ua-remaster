# Casino

## Overview

The casino («Казино») is `U0DB6.Casino` (`0DB6:34CC`–`0DB6:3FB1`, far, no arguments), added to the capability list by
R10. The player does not choose to go: on Saturday and Sunday `DailyEvents` may call it ([events.md](events.md) rule E34). The
casino offers a slot machine («Однорукий Джо», F1) and a roulette («Рулетка», F2). Both take bets through one prompt, and each
visit allows 11 to 20 bet prompts (a bet of 0 uses one too, C3).

Nested helpers, all inside `0DB6:2A8B`–`0DB6:2FE8`: `DrawReelSymbol` (`0DB6:2A8B`), `DrawReels` (`0DB6:2AF9`),
`SpinAnimation` (`0DB6:2B53`), `PrintRouletteNumber` (`0DB6:2C30`), `DrawRouletteCell` (`0DB6:2CB8`), `AskBet` (`0DB6:2DA4`),
`ShowBalance` (`0DB6:2F29`), `SlotPayout` (`0DB6:2FE9`). Shared U0DB6 helpers: `DrawWindow` (`0DB6:0662`), `WriteAt`
(`0DB6:0458`), `ReadKeyExt` (`0DB6:01E4`; F1, F2, F3 return `$BB`, `$BC`, `$BD`), `ReadRealInRange` (`0DB6:02D8`),
`ReadIntInRange` (`0DB6:00E9`), `MessageBox` (`0DB6:0909`), `FormatMoney` (`0DB6:0B1E`), `RandomRange1` (`0DB6:19C0`, `Roll(n)`
= 1..n), `WaitSeconds` (`0DB6:1919`), `FillWindow` (`0DB6:5AAB`). `Random(n)` is 0..n-1.

## State

| global or local | name | use |
|---|---|---|
| `DS:4695` | `current_player` | `p` |
| `DS:44F8` (base `DS:44F2`) | `player_money` | bets taken, wins paid |
| `DS:448C` | `amount` | the bet |
| `DS:4552` | `play_time_origin` | slot time added, roulette time subtracted |
| `DS:1D0F` | `last_key` | menu and answers |
| `DS:469E` | `sound_on` | sounds only |
| `DS:034A` | `marker_chars` | reel glyphs 1..10 ([ds-typed-constants.md](ds-typed-constants.md) table 15); 10 is `$`, 3 is a heart |
| locals of `0DB6:34CC` | `tries_left`, `forced_exit`, `leave`, `r1`, `r2`, `r3`, `ball`, `mult`, bet kind flags | visit state |

## Rules

- **C1. Visit** (`0DB6:34CC`–`0DB6:3512`). Window «Казино» (3, 4, 77, 20), menu «F1 - Однорукий Джо    F2 - Рулетка  Esc -
  Выход»; `ball := 35` (`0DB6:34FF`); `tries_left := Roll(10) + 10` (11..20, `0DB6:3507`); `forced_exit := false`.
- **C2. Menu** (`0DB6:3516`–`0DB6:3535`). Keys other than Esc, F1, F2 are ignored (set `0DB6:323B`). The key accepted,
  `FillWindow($B2)` fills the window with `▓` (`0DB6:3531`–`0DB6:3535`), over the menu. F1 opens the slot machine (C5), F2 the
  roulette (C9), Esc goes to the leaving question (C13). The menu is drawn only at entry (C1), so after a "no" at C13 the
  window shows `▓` and no menu. The remake reads this key through `command_key`, so 1 and 2 work as
  F1 and F2 ([departures: Digit keys](departures.md#digit-keys-r36), R36).
- **C3. AskBet** (`0DB6:2DA4`–`0DB6:2EDF`). If `tries_left = 0`: «Вышибала» / «Уже поздно, закрываем», `forced_exit := true`,
  and the casino is left at once, without the leaving question. Otherwise «Ваша Ставка:» and `bet := ReadRealInRange(0.0,
  1.7000000000007894e+37)` (`0DB6:2E11`); if `player_money[p] < bet`: «Секретарь» / «У Вас нет столько денег!»; repeat until
  `player_money[p] >= bet` (`jae` at `0DB6:2E8A`; a bet equal to the cash is accepted). Then `player_money[p] -= bet`
  (`0DB6:2EB6`) and `tries_left -= 1` (`0DB6:2EDF`), also for a bet of 0.
- **C4. ShowBalance** (`0DB6:2F29`–`0DB6:2FD8`). «У Вас на счету :» + money. If the money is exactly 0: «Секретарь» / «Вы
  проигрались вчистую, пошли домой!», `last_key := Esc`, `leave := true`. Only the roulette reads `leave` (`0DB6:3CC1`,
  `0DB6:3F81`); every menu pass clears it (`0DB6:3516`), and so does opening the roulette (`0DB6:3A4F`). The slot machine's loop ends only on a bet of 0 (`je` at
  `0DB6:3A01`), so after this box the slot machine asks for a bet again; with no cash only 0 passes (C3), and then C9 runs,
  with `last_key` still Esc unless a refused bet's box changed it.
- **C5. Slot machine** (`0DB6:3538`–`0DB6:3A01`). Window «Однорукий Джо» (8, 6, 72, 18); `r1, r2, r3 := Roll(10)` each
  (`0DB6:355F`–`0DB6:3573`); the payout table and the reel frame are drawn; `DrawReels`, `ShowBalance`. Then repeat: AskBet;
  if the bet is above 0, spin (C6), pay (C7, C8); until the bet is 0 (`0DB6:39EB`–`0DB6:3A01`).
- **C6. Spin** (`0DB6:3696`–`0DB6:381C`). `n := Random(300) + 300` (300..599), `a := n - Random(n div 2)`, `b := a - Random(a
  div 2)` (`0DB6:36A9`–`0DB6:36D2`). For step k = 1..n: the right reel `r3` advances (10 wraps to 1); the middle reel `r2`
  advances while `k < a`; the left reel `r1` while `k < b` (`0DB6:36FD`–`0DB6:3737`); `SpinAnimation`, `DrawReels`; delays of
  2 or 4 ms, then `k div 10 + 8` ms, plus 25 ms at `k = a` and 50 ms at `k = b`. An estimate `acc := Σ (3.0 + k div 10 +
  8)` ms is kept, and `play_time_origin += Round(acc / 1000.0)` (`0DB6:37F6`–`0DB6:381C`), so the spin does not count as play
  time.
- **C7. Slot payout** (`0DB6:2FE9`–`0DB6:31F8`). With `s` the three glyphs and `$` the glyph of 10:
  1. `s = '$$$'` → `mult := 1000.0`;
  2. else all three equal → `50.0`;
  3. else some two reels equal: with no `$` in `s`, a pair of hearts (3) → `10.0`, any other pair → `0`; with a `$`, a pair
     of `$` → `50.0`, any other pair → `10.0`;
  4. else (no pair) → `2.0` if `s` holds a `$`, else `0`.
  These match the table drawn at entry («$$$ - 1:1000    $$ - 1:50    $ - 1:2», «Три одинаковых     - 1:50», «Две
  одинаковых + $ - 1:10», and a hearts row «- 1:10»).
- **C8. Slot result** (`0DB6:3821`–`0DB6:39E8`). `mult = 0`: «ВЫ ПРОИГРАЛИ!» and, if `sound_on`, the siren until a key is
  waiting: `Sound(500)` to `Sound(2500)` with no delay, `Delay(20)`, `NoSound`, `Delay(40)` (`0DB6:3851`–`0DB6:388F`).
  Otherwise «ВАШ ВЫИГРЫШ : » + `FormatMoney(bet * mult, 1)` and, if `sound_on`, the tune: `n := 400`, six times
  `n := n + n div 12`, `Sound(n)`, `Delay(200 - 10k)`, `NoSound`, `Delay(40 - 2k)`, then `Sound(k)`, `Delay(1)` for k = n
  down to 400 and `NoSound` (`0DB6:38F0`–`0DB6:3976`). Each spin step ticks `Sound(n + 40 - k)` if `sound_on`; its `NoSound`
  and delays always run (`0DB6:3742`–`0DB6:37A8`). A key is read (`0DB6:397C`) and kept in `last_key`, then `NoSound`
  (`0DB6:3982`) whatever `sound_on` is; then `player_money[p] += bet * mult` (`0DB6:399B`, adds 0 on a loss); `ShowBalance`.
  The stake was taken in C3, so a `1:2` win nets one stake.
- **C9. After the slot machine** (`0DB6:3A06`). When the slot loop ends, the roulette opens if `last_key` is F2.
  `last_key` then holds the key that closed the last slot result (C8), or F1 from the menu if there was no spin, or Esc
  from C4, or the key that closed a refused bet's box (`0DB6:2E5B`, C3). From the menu, F2 reaches this test directly (C2).
  So pressing F2 to close a result and then betting 0 goes straight to the roulette. Otherwise control goes to the leaving
  question (C13). The C8 read takes no digit as an answer, so `last_key` is kept as the raw key read and mapped through
  `command_key` only at this test: 2 works as F2 here ([departures: Digit keys](departures.md#digit-keys-r36), R36), and the
  Esc that C4 stores stays Esc.
- **C10. Roulette board** (`0DB6:3A10`–`0DB6:3AEE`). Window «Рулетка» (9, 6, 71, 18) (`0DB6:3A22`); `DrawRouletteCell(i)`
  for i = 0..35 (`0DB6:3A2C`–`0DB6:3A3D`, counter `DS:468C`); `leave := false` (`0DB6:3A4F`). 36 cells 0..35, six per row,
  cell n written `n:3` at column `(n mod 6)*3 + 44`, row `n div 6 + 1` (`PrintRouletteNumber`, `0DB6:2C30`). The black set
  is `{0,1,2, 6,7,8, 12,13,14, 18,19,20, 24,25,26, 30,31,32}` (`0DB6:2C98`, and its copy `0DB6:346C` for the payout); every
  other number is red, so 18 are black (0 among them) and 18 red. `DrawRouletteCell(n)` (`0DB6:2CB8`) writes cell n in
  colour 2 (4 for 0), the ball, then the cell before it (35 before 0) in colour 15, each on background 0 if black, else 4;
  after the loop every cell is in colour 15 but 35. Then background 1, colour 2, and from (1, 1) by `WriteLn` the help lines
  «F1 -  Цвет 1 - Черный  0 - Красный > 1:2», «F2 -       1 - Нечет   0 - Чет     > 1:2», «F3 - Число     > 1:36», «Esc -
  Выход» and a separator of 36 dashes (`str_0db6_339d`, `0DB6:3A5E`–`0DB6:3AE5`). `ball := 35` (`0DB6:3AEA`). The uk help
  lines name the digits for both steps (R36 addendum).
- **C11. Roulette bet** (`0DB6:3AEE`–`0DB6:3CCE`). Each round: background 1, `ShowBalance` (`0DB6:3AF7`); 34 blanks, then
  «Вы ставите на » at (2, 7) (`0DB6:3B0A`–`0DB6:3B25`); keys Esc, F1, F2, F3 only (set `0DB6:33F4`). F1 colour: « цвет - »,
  then '0' (red, «Красный» in colour 4) or '1' (black, «Черный» in colour 0) or Esc (set `0DB6:341D`). F2 parity: « F2 - »,
  then '0' («Чет», even) or '1' («Нечет», odd) or Esc. F3 number: «Число:      » at (16, 7), the cursor to (23, 7) and
  `ReadIntInRange(0, 35)` (`0DB6:3CAD`), which has no way out by Esc. Esc at the bet kind or at a colour or parity answer
  sets `leave`; so does the zero box of C4 at either balance of the round. A `leave` set by the first balance does not skip
  the bet kind, which is still read; then the round skips AskBet (`0DB6:3CC1`). One kind per round. If not leaving: AskBet
  (`0DB6:3CCB`); with no tries left its bouncer box ends the casino at once, with no balance and no leaving question
  (`forced_exit` at `0DB6:3CCE`, C3). The bet kind is read as a command key, so 1, 2 and 3 work as F1 to F3; the colour and
  parity answers and the number are answers, so their digits stay answers ([departures: Digit keys](departures.md#digit-keys-r36),
  R36 addendum).
- **C12. Roulette spin and payout** (`0DB6:3CD7`–`0DB6:3F81`). A bet of 0 spins nothing, and the round ends as below. If the
  bet is above 0 (`0DB6:3CED`): `n := Random(200) + 200` (200..399, `0DB6:3CF6`); the ball moves one cell per step,
  `ball := (ball + 1) mod 36`, n times, from where it stopped last (35 when the board opened, `0DB6:3D29`–`0DB6:3D32`). Each
  step: `DrawRouletteCell(ball)` (`0DB6:3D3B`), `Sound(100)` if `sound_on` (`0DB6:3D3E`–`0DB6:3D49`), `Delay(2)`,
  `NoSound` (`0DB6:3D57`), `Delay(k div 2)`, whatever `sound_on` is. `acc := (acc + 2.0) + (k div 2)` ms
  (`0DB6:3D6C`–`0DB6:3D98`); then `play_time_origin -= Round(acc / 1000.0)` (`sub` at `0DB6:3DD6`, fault CF1); then
  `Sound(2000)` with no `sound_on` test (`0DB6:3DE1`), `WaitSeconds(1)` (`0DB6:3DEE`, which adds 1 to `play_time_origin`,
  [turn-calendar.md](turn-calendar.md) rule 22) and `NoSound` (`0DB6:3DF1`). Wins (stake already taken), each
  `player_money[p] + bet * mult`: number bet and `ball = number` → `mult = 36.0` (`0DB6:3DF6`–`0DB6:3E5F`); parity bet and
  `(choice + 1) mod 2 = (ball + 1) mod 2` → `2.0` (`0DB6:3E63`–`0DB6:3EE6`; 0 counts as even, so ball 0 wins «Чет»); colour
  bet '0' and `ball` not in the black set, or '1' and in it → `2.0` (`0DB6:3EF3`–`0DB6:3F79`). Then `ShowBalance`
  (`0DB6:3F7D`) and, unless `leave` (`0DB6:3F81`), the next round (C11), whose first `ShowBalance` shows the balance again;
  with `leave` the leaving question (C13).
- **C13. Leaving** (`0DB6:3F8A`–`0DB6:3FAB`). «Крупье» / «Вы уже уходите? [1 - Да]». Yes (`{'1','Y'}`, set `0DB6:34AC`) leaves
  the casino; any other key returns to the menu (C2) with the same `tries_left`.

## Screens and texts

Catalogue ids: «Казино» `str_0db6_3204`, menu `str_0db6_320b`, «Однорукий Джо» `str_0db6_325b`, payout table
`str_0db6_3269`, `str_0db6_328e`, `str_0db6_32a8`, `str_0db6_32c2`, reel frame `str_0db6_32dc`, `str_0db6_32e6`,
`str_0db6_32f0`, `str_0db6_32fa`, the reel's blank `str_0db6_2a89`, the lamp and sparkle glyph `str_0db6_2b51`, «ВЫ ПРОИГРАЛИ!»
`str_0db6_3304`, «ВАШ ВЫИГРЫШ : » `str_0db6_3312`, «Рулетка» `str_0db6_3321`, help lines `str_0db6_3329`, `str_0db6_3352`,
`str_0db6_337b`, `str_0db6_3391`, «Вы ставите на » `str_0db6_33e5`, « цвет - » `str_0db6_3414`, «Красный» `str_0db6_343d`,
«Черный» `str_0db6_3445`, « F2 - » `str_0db6_344c`, « Чет» `str_0db6_3453`, « Нечет» `str_0db6_3458`, «Число:      »
`str_0db6_345f`, «Крупье» `str_0db6_348c`, «Вы уже уходите? [1 - Да]» `str_0db6_3493`, «Вышибала» `str_0db6_2d55`, «Уже
поздно, закрываем» `str_0db6_2d5e`, «Ваша Ставка:» `str_0db6_2d74`, «Секретарь» `str_0db6_2d81`, «У Вас нет столько денег!»
`str_0db6_2d8b`, «У Вас на счету :» `str_0db6_2ee9`, «Секретарь» `str_0db6_2efa`, «Вы проигрались вчистую, пошли домой!»
`str_0db6_2f04`. The reel glyphs are bytes, not text: `marker_chars` (`DS:034A`, [ds-typed-constants.md](ds-typed-constants.md)
table 15).

## Random draws

At entry: `Roll(10)` (tries). Each time the slot machine opens: three `Roll(10)` (r1, r2, r3). Each slot spin:
`Random(300)`, `Random(n div 2)`, `Random(a div 2)`, then per step `SpinAnimation`'s three pairs `Random(7)`, `Random(14)`
(decoration only, but they advance the generator). Each roulette spin: `Random(200)`. No other draw; the roulette result
is `(ball + n) mod 36`.

## Faults of the original

- **CF1. The roulette moves the clock the wrong way** (`sub ax, cx` at `0DB6:3DD6`). The racetrack and the slot machine add
  their time to `play_time_origin` (`0DB6:2954`, `0DB6:381C`), so play time stands still; the roulette subtracts its
  estimate, so play time keeps running through the spin and also gains the estimate: the spin counts about twice. Fault of the original (R18), reproduced; listed in
  [departures.md](departures.md#play-time-f11-c).
- **CF2. All-in mismatch.** AskBet accepts a bet equal to the cash (`jae` at `0DB6:2E8A`); the racetrack refuses it
  (`ja` at `0DB6:25B2`, [races.md](races.md) fault F2). Fault of the original (R18), reproduced.
- **CF3. No way out with negative cash** (reasoned, source-backed). Fault of the original (R18), reproduced. Listed in the
  departures list (KOM-73). AskBet reads the bet with `ReadRealInRange(0.0,
  1.7000000000007894e+37)` (`0DB6:2E11`) and repeats while `player_money[p] < bet` (`jae` at `0DB6:2E8A`). `ReadRealInRange`
  loops until the value is in range (back-edges `0DB6:0362` and `0DB6:037D` to `0DB6:02F6`) and `ReadReal` loops until the
  text parses (`0DB6:02B4`); neither tests a key to leave. With negative cash no bet passes, so the game cannot continue:
  - slot machine: AskBet is the first input after F1 (`0DB6:365B`; `DrawReels` `0DB6:3653` and `ShowBalance` `0DB6:3657`
    come first), so opening it with negative cash locks the game;
  - roulette: AskBet is reached at `0DB6:3CCB` once a bet kind is chosen (C11); only Esc at the kind prompt (or at the
    colour or parity prompt) avoids it; after F3 and a number, the lock follows.

## Open questions

1. Glossary terms (R10). KOM-56 added the `casino` capability with casino, slot machine, roulette, croupier, bouncer,
   secretary, odd, even, black and red. KOM-178 settled the slot machine's: «Ставка» (`0DB6:2D74`) is the `bet` row's concept
   (races, «ставка» `0DB6:20D7`), so it has no row of its own; winnings «ВЫИГРЫШ» (`0DB6:3312`) has a row; payout (the `1:N`
   ratios of `0DB6:3269`) has no Russian word, so it has no row. KOM-180 added the roulette's colour «Цвет» (`0DB6:3329`) and
   number «Число» (`0DB6:345F`).
2. The roulette's red/black layout is not a real wheel's (it is three black, three red by row); stated as the code does it.
3. The racetrack (`0DB6:2954`) and slot machine add their elapsed time, but the slot machine adds an estimate from its
   delays, not a measured time; whether the estimate matches the real delay is not measured on the stand.
