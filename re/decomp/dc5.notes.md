# DC5 notes: U05D0 0000-19cd and proc_19ce's prologue and first arms (KOM-11)

Segment 05D0, linear address = 05D0:0000 + offset. Listing: `re/asm/05d0.asm` lines 1 to 2078 (the line before the first split at
`05D0:21F5`, 05D0:21F5, `re/procs.tsv`). Code is in `dc5.pas`, names of data in `dc5.globals.tsv`, names of far targets outside the
range in `dc5.calls.tsv`. Every address below is a linear address in `re/image.bin`. A name ending in `?` is a guess and has an
entry under Open questions. Players are 1 to 5 (prompt "Количество игроков [1..5]", `0AB6:1E1B..0AB6:1E45`, count stored at `DS:4694`).
Per-player arrays are keyed in `dc5.globals.tsv` by the true address of element 1; the code's operand is that address minus one element,
and the TSV evidence column gives it.

## What the range holds

| Routine | Linear | Kind | What it is |
|---|---|---|---|
| `U05D0.proc_0000` = Gain | 05D0:0000..05D0:00FD | far, entered as `push cs; call` | random amount, added to or taken from cash |
| `U05D0.proc_0100` = PlayJingle | 05D0:0100..05D0:01A6 | near, nested in proc_02e6 | fallback tune step when COMCASE.CMR is not open |
| `U05D0.proc_02e6` = RestaurantVisit | 05D0:02E6..05D0:0BCE | near, nested in proc_19ce | party, music, stranger's oil offer, bill |
| `U05D0.proc_19ce` = DailyEvents (part) | 05D0:19CE..05D0:21F4 | far | prologue and four stretches; the rest is DC6 and DC7 |
| data | 05D0:01A9..05D0:02E5 and 05D0:0BD1..05D0:19CD | strings, set literals | 14 string literals (05D0:01A9..05D0:02BD) and 150 (05D0:0BD1..05D0:19C0); in this part, proc_02e6 uses the first group and proc_19ce uses 28 operands of the second (two are set literals) |

Nesting is from the call sites: `push bp; call proc_0100` at 05D0:0436, 05D0:04F8, 05D0:0832, 05D0:09D0 and `push bp; call proc_02e6` at 05D0:1A1B, 05D0:1A8F, 05D0:20D0
hand the caller's frame to the callee as a hidden last argument at `[bp+4]`. Neither callee reads the parent's locals in this range.

Game code in the range is about 1,910 listing lines (2,078 minus 164 string-data lines), under the 2,000 line stop rule; no follow-up task is needed.

## Routines

**Gain(A, B, C) (05D0:0000).** Inputs: three Reals at `[bp+12h]`, `[bp+0Ch]`, `[bp+6]`. If B is not above zero, B becomes `|B| * A`.
`last_amount := RandomReal * B + A`; a zero result becomes 1.0. Then `player_cash[p] += C * last_amount`.
Writes: `DS:448C` last_amount, player_cash. Random: one `RandomReal`. Called with C = +1.0 (gift) and C = -1.0 (bill).

**PlayJingle(octave) (05D0:0100).** Eight `PlayNote` calls and two `Delay(100)`. Notes (octave, note, length): (o,1,2) (o,5,2) (o,8,4) (o+1,1,8), pause,
(o+1,8,2) (o+1,5,2) (o+1,1,4), pause, (o+1,1,8). No globals, no randomness. RestaurantVisit calls it only when `comcase_open` is 0.

**RestaurantVisit (05D0:02E6).** Reads `party_pending`, `anniversary_on`, `comcase_open`, `current_player`, `player_rank?[p]`, `player_cash[p]`,
`years_in_business?`, `stolen_oil_flag[p]`. Writes `restaurant_visits[p]`, `restaurant_active`, `colour_cycle_counter`, the oil offer fields,
`stolen_oil_timer[p]`, `timer_3c4[p]?`, `player_oil_barrels[p]`, `player_cash[p]`, `session_clock_offset?`, `party_pending`.
1. Counts the visit, sets `restaurant_active` to 1, clears `colour_cycle_counter`.
2. If `party_pending` (set by the birthday arm at 05D0:1A03 and the bride arm at 05D0:20CA, nowhere else in this range): friends give a gift
   `Gain(rank*years*500, -4.0, 1.0)`, so the gift is `A + Random*4*A` with `A = rank*years*500` (500.0 is `0089 0000 7A00`, -4.0 is `0083 0000 8000`);
   "Друзья: Прими скромную сумму в <amount>", a 1 s wait, then "Метрдотель: Добро пожаловать в наш ресторан!".
3. If `comcase_open` (set by 0DB6 at 13021 after `FileExists('Comcase.cmr')`, `spec/comcase-cmr.md`): the "Color Music" panel opens.
   Music block 1: `roll = Rnd1(3)`; with `comcase_open`, `PlayComcaseNote` runs `roll*60` times (one note per call), else `PlayJingle(3..6)`.
4. With probability `9A7F 9999 1999` (= 0.3000000000001819) and when `stolen_oil_flag[p]` is false: a stranger approaches (the waiter announces him).
   Music blocks 2 to 4 happen only inside this branch (counts `roll*40`, `roll*20`, `roll*20`; jingle octaves 2..4, 1..2, 3..3), each with a new `Rnd1(3)`.
   Stolen flag: `Random < rank * 7179 0A3D 23D7` (= 0.005000000000002558).
   Price `oil_offer_price = oil_base_price? / (Random(3)+2)`; barrels `rank*2000*Random + rank*1000`; if barrels*price exceeds cash, barrels become
   `(cash*Random/3 + cash/50) / price`; zero barrels become 1.0. The title is `stranger_address[Rnd1(4)]`.
   Text: "<address>: Я могу продать Вам <barrels> баррл. нефти по <price>". Then "Думай скорее: Если согласен, нажми 1".
   Key `1` or `Y` (set literal at 05D0:028B) buys: if the oil is stolen, `stolen_oil_timer[p] = Rnd1(10) + 6` (7 to 16); barrels added, cost subtracted from cash.
   After the last block: `session_clock_offset? += (visit_total div 4) * 34`.
5. Bill: `last_amount = (rank/2)^2 * (10*Random) + (rank/2)^2`. If `party_pending` or `anniversary_on`: `Gain(last_amount*10, cash/1000, -1.0)`
   (the bill becomes `A + Random*B` with `A = 10*last_amount`, `B = cash/1000`, or `|B|*A` when `B` is not above 0); else `cash -= last_amount`.
   Text "Официант: С Вас по счету - <last_amount>". With `comcase_open`, `TextBackground(1)`. If cash is below 0: "Нечего ходить по кабакам если денег нет!" then `Bankrupt`.
   Finally `party_pending := 0; restaurant_active := 0`.
UI texts: str_01a9..str_02bd (addresses in `dc5.pas`).

**DailyEvents, prologue and four stretches (05D0:19CE..05D0:21F4).** Called once per game day for the current player (DR-1 F13). Events that end with
`jmp 05D0:4E59` skip the rest of the procedure; the others fall through to the next check (birthday, anniversary, fire roll, countdowns, detective offer, detective advice
without a repeat, and the freedom from the mafia fall through).
1. Birthday: `birthday_month?[p] = calendar_month?` and `birthday_day?[p] = calendar_day?`: `party_pending := 1`, "Секретарь: Поздравляю с днем рождения!", `RestaurantVisit`.
2. Anniversary: `anniversary_on` and `RandomReal < 717A 0A3D 23D7` (= 0.010000000000005116): "Друзья: Поздравляем с юбилем - <years_in_business?, width 3> лет в Бизнесе",
   1 s wait, `RestaurantVisit`. It does not set `party_pending`, so there is no gift; only the larger bill follows (step 5 of RestaurantVisit).
3. Fire roll: `RandomReal < 7F7A BC6A 1374 / (n*n+1)` (7F7A BC6A 1374 = 0.009000000000000341), n = `house_rooms[p]`; a hit sets `house_fire_pending[p] := n > 0`.
4. Countdowns: `stolen_oil_timer[p]` and `timer_3c4[p]?` go down by 1 while above 1.
5. Mafia demand: needs `ransom_refused[p]` and not `mafia_extorting[p]`, then `RandomReal < rank * E274 1758 51B7` (= 0.00019999999999997797): "Мафия: Ты помнишь как ты не пожалел своей жены?",
   `mafia_extorting[p]`, `mafia_share_percent[p] = Rnd1(8) + 2` (3 to 10), "Теперь ежемесячно ты будешь платить нам N% от дохода!". Ends the procedure.
6. Arm at 05D0:1C27, detective offer: needs extorting and not hired; chance `717B 0A3D 23D7` (= 0.020000000000010232). With chance `CD7D CCCC 4CCC` (= 0.10000000000002274) a free detective
   (pick `Rnd1(4)`, fee 0.0); otherwise a paid one (pick `Rnd1(7)+4` = 5 to 11, fee `rank*Random*2000 + rank*1000`). Name from `detective_name`, greeting from `greeting_word`.
   Two messages; key `1` or `Y` (set literal at 05D0:0CF7) hires the detective.
7. Detective advice: hired, chance `717C 0A3D 23D7` (= 0.040000000000020464), advice `Rnd1(10)`; if it is already in `detective_advice_seen[p]` the procedure ends;
   else the arm at 07c14: counter +1, set updated, text from `detective_report`.
8. Freedom from the mafia: extorting and (`RandomReal < 7179 0A3D 23D7 / rank` or `detective_advice_count[p] = 7`): radio and police messages, all mafia fields cleared.
9. Bride: `wife_lost[p]` and chance `8D79 6E97 0312` (= 0.003999999999997783): "Соседи: У Вас невеста?...", `party_pending := 1`, `RestaurantVisit`, end.
10. Arm at 05D0:20D6, fire: payout `house_insurance_percent? * house_value? / 100` added to cash when `house_insured`; `house_value? := 0`, `house_rooms[p] := 0`; messages; `house_insured := 0`; end.
Control continues at 05D0:21F5 (DC6).

## Mechanics

- Restaurant: each visit costs `(rank/2)^2 * (1 + 10*Random)`; a birthday, bride news or an anniversary make the bill larger and random (`10*A + Random*cash/1000`).
  Only birthdays and bride news give the friends' gift.
- With the chance above per visit, a stranger sells oil in the restaurant; the oil is stolen with probability `0.005*rank`, which leads to police and court after the split.
- Mafia: daily chance `0.0002*rank` while `ransom_refused`; a monthly share of 3 to 10 percent of income; detective offers and advice; freedom after the seventh advice or by a `0.005/rank` roll.
- House fire: daily chance `0.009/(rooms^2+1)`; insurance pays `percent` of `house_value?`.

## Locals of `U05D0.proc_19ce` (15 offsets; DC6 and DC7 should match these)

Frame `sub sp, 700h` (05D0:19D1..05D0:19D9). Distinct `[bp-…]` operands in the whole procedure, counted with `awk` over listing lines 1259 to the end.
Only `[bp-0x100]` is a declared local: a `string[255]` (cleared 05D0:40B9, StrStore 05D0:40F8..05D0:4102, read by index later). The other offsets are compiler temporaries
for single statements; they overlap and are never live together, so nothing in them is carried from one arm to another.

| `[bp-…]` | Kind | Uses | First use |
|---|---|---|---|
| `-0x100` | declared local, `string[255]` (the dialled number, 7 digits) | 5 | 05D0:40B9 |
| `-0xff` | `s[1]` of `-0x100` | 2 | 05D0:410E |
| `-0xfc`, `-0xfb`, `-0xfa`, `-0xf9` | `s[4]`..`s[7]` of `-0x100` | 1 each | 05D0:41AF, 05D0:41C4, 05D0:41E3, 05D0:41F8 |
| `-0x101` | temp: for-loop bound (Byte) | 3 | 05D0:4513 |
| `-0x120` | temp: 32-byte set, for the `in` test at 05D0:1EEC | 3 | 05D0:1EEC |
| `-0x140` | temp: 32-byte set (SetLoad/SetEmpty/SetAdd/SetUnion) | 1 | 05D0:1F1F |
| `-0x200` | temp: string for a text under construction | 47 | 05D0:1A5A |
| `-0x300` | temp: string | 24 | 05D0:1DFB |
| `-0x400`, `-0x500`, `-0x600`, `-0x700` | temp: strings | 3, 1, 1, 1 | 05D0:32A4, 05D0:41BE, 05D0:41DD, 05D0:41F2 |

Only `-0x120`, `-0x140`, `-0x200`, `-0x300` occur before the split. `proc_02e6` has its own frame: `[bp-1]` (Byte) is live only in the loop-limit statements
(05D0:0404..05D0:0422, 05D0:04C6..05D0:04E4, 05D0:0800..05D0:081E, 05D0:099E..05D0:09BC), whose bodies are one call that does not touch the frame, and the string temps at `-0x100`, `-0x200`, `-0x300`
are used in other statements; nothing conflicts.

## Tables and literals in the range (data, not code)

- Sets at 05D0:028B (cs:028b) and 05D0:0CF7 (cs:0cf7): bytes `00 00 00 00 00 00 02 00 00 00 00 02 ...`, i.e. `{'1','Y'}` (bit 0x31 and bit 0x59, Latin Y).
  05D0:0D75 (cs:0d75): all zero, the empty set. 05D0:1662 (cs:1662): `{'0'..'9'}`, used after the split.
- DS tables read here (true a[1] addresses in `dc5.globals.tsv`): `stranger_address`, `detective_name`, `greeting_word`, `detective_report`.

## Open questions

- Q1. `player_rank?` (`DS:44DA`): meaning. It scales every formula (gift, bill, oil, mafia, detective fee) and only a small number fits `(rank/2)^2` and `0.0002*rank`; nothing in the range says what it is.
- Q2. `oil_base_price?` (`DS:44D4`): a separate Real that sits just below `player_rank?[1]`; the name rests on its one use (oil price divisor); its writer is outside the range.
- Q3. `calendar_day?`, `calendar_month?`, `birthday_day?`, `birthday_month?`: which word is the day and which the month rests on the pairing at 05D0:19EA..05D0:19FD and on DR-1 F11 (`03a4` incremented per tick); no writer in range.
- Q4. `years_in_business?` (`DS:03A3`): a Byte used as a gift factor and printed as "N лет в Бизнесе"; no writer in range, so it may be the game year or the years since the start.
- Q5. `timer_3c4?` (`DS:03C6[p]`): cleared at a new oil offer and counted down; no reader in range, purpose unknown.
- Q6. Closed: `ransom_refused` (DS:04F0), `wife_lost` (DS:0502) and `anniversary_on` (DS:46A0) are settled in `re/globals.tsv` (F7, hunt 4); their writers are outside this range.
- Q7. `OpenPanel?` (0DB6:0662) takes four unnamed Bytes (first one is divided by 4 for a colour); I read its first 40 lines only. DC10 to DC12 own the contract.
- Q8. `house_rooms` (`DS:487F[p]`): used as n in `0.009/(n*n+1)` and set to 0 after a fire; it counts rooms (F8, hunt 4; globals.tsv house_rooms).
- Q9. In the bill's `Gain` call, B is `cash/1000`; with negative cash B is not above 0 and becomes `|B|*A`, so the bill then depends on `|cash|`. A consequence of the code; nothing shows it was intended.
- Q10. `session_clock_offset?` (`DS:4552`): the additions look like removal of waits from the elapsed play time (DR-1 F11 (c)); the sign convention at 0DB6:1A08 was not re-read here.
- Q11. `house_insurance_percent?` (`DS:4692`): used as a percent in the payout and the message; its writer is outside the range.
- Q12. `Msg` (0DB6:0909) is described from its callers and first lines; that it returns the key pressed is inferred from the stores to `DS:1D0F` and the set tests that follow.
