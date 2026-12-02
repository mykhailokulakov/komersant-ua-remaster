# DC7 notes: `U05D0.proc_19ce`, arms from `05D0:3A40` to the epilogue

Task KOM-13 (DC7). Listing `re/asm/05d0.asm` lines 4475-6441 (linear `05D0:3A40`-`05D0:4E5C`, code offsets `05D0:3A40`-`4E5C`).
Code is in `re/decomp/dc7.pas`; every number and every string address in that file is repeated from the listing.
Names are proposals for X1. Terms follow `spec/glossary.md` where it has one (acre, land, price, parcel, plane ticket,
terrorists, police, hospital, doctor, racetrack, insurance agency, earthquake, ransom). It has no entry for casino,
phone, wife or kidnapping; those English words are mine.

## Where this range sits

`proc_19ce` is the events procedure: MAIN calls it from the real-time tick body (`0000:19A6`, DR-1 F13). Its arms are a
chain: each arm tests its own condition and, if it does not fire, jumps to the start of the next arm; if it fires it ends
at the epilogue linear `05D0:4E59` (`05D0:4E59`). This range holds the last 11 arms (the listing prints 13 "arm start" labels, the last being the epilogue linear `05D0:4E59` (`05D0:4E59`); the one at
`05D0:44F6` is a loop continue point inside arm 4, not an arm). DC6's arms reach `05D0:3A40` by `jmp` from `05D0:3908` and `05D0:3920`.

Procedures: `re/procs.tsv` lists none inside the range; the only routine is this tail of `proc_19ce`.

## The 15 locals of `proc_19ce` seen here

Frame `sub sp, 0700h` (`05D0:19D9`). This range uses 13 of the 15 `[bp-..]` slots of DR-1 F12; the other two (`bp-0x120`, `bp-0x140`) are
used only by earlier arms (listing grep over the whole procedure). Names are mine, from this range; DC5 and DC6 name theirs.

| `[bp-..]` | name | type | use here |
|---|---|---|---|
| `0x100` | `s` | string[255] | the 7-digit phone number: length byte at `bp-0x100`, digits at `bp-0xFF..bp-0xF9` (`05D0:40B9`, `05D0:410E`, `05D0:4449`) |
| `0x101` | `ring_limit` | Byte | copy of the ring count, the FOR limit (`05D0:4513`) |
| `0x200` | `txt` | string[255] | `FormatReal` result and `CharToStr` temp (`05D0:3B39`, `05D0:40DA`) |
| `0x300` | `msg` | string[255] | message text being built (`05D0:3D8C`, `05D0:40C9`) |
| `0x400` .. `0x700` | `tmp4`..`tmp7` | string[255] | concatenation temporaries of the phone line (`05D0:41A9`, `05D0:41BE`, `05D0:41DD`, `05D0:41F2`) |
| `0xF9` .. `0xFC` | `s[7]`..`s[4]` | Char | aliases into `s` (`05D0:41AF`, `05D0:41C4`, `05D0:41E3`, `05D0:41F8`) |

## Routines

### `proc_19ce` part 3, `05D0:3A40`..`05D0:4E5C` (far, no arguments)

- **Purpose:** event dice for the current player (`DS:4695`).
- **Inputs:** `cur_player`, `oil_price_bc[]` (DS:44D4), `player_cash[]` (DS:44F2), `player_land[]` (DS:4510), `land_price` (DS:44CE),
  `owed_to_player[]` (DS:3FFA), `weekday` (DS:03A2), `sound_on` (DS:469E), the kidnap flags (DS:04EF, DS:0501).
- **Outputs:** changes to cash, land, hospital days, car/house, the clock origin, and message boxes.
- **Random rolls:** see the table. Every roll that has `BC` in it is `RandomReal < BC * k` or `RandomReal < k / BC`, so the
  stated chance is for BC = 1; a bigger BC makes arms 1, 2, 8 more likely and arm 11 less likely.

| arm (linear) | gate | chance per call | effect |
|---|---|---|---|
| 1 `05D0:3A40` earthquake | land > 200 | `BC * 4E-5` | loses `Random(Round(land/2)) + land/100` acres |
| 2 `05D0:3BB5` atomic bomber | land > 600 | `BC * 2E-5` | loses `Random(Round(land/2)) + land/10` acres |
| 3 `05D0:3D2A` parcel | none | `5E-4` | delivery fee, then 80%: gift of `cash/land_price*0.5*Random + 40` acres; 20%: bomb (house and car gone, 10% hospital) |
| 4 `05D0:4076` phone call | none | `4E-3` | caller, dialling game, 3..9 rings, offer of land, flight |
| 5-7 `05D0:4675`.. | follow from 4 | see below | offer, ticket, deal or hijack |
| 8 `05D0:4BDA` kidnapping | `kidnap_flag = 0` and `ransom_refused = 0` | `BC * 4E-5` | ransom `Random*(owed/10 + cash/10) + cash/1000`; answer `1` or `Y` pays |
| 10 `05D0:4DEE` racetrack | none | `2E-3` | calls `Racetrack` (0DB6:225B) |
| 11 `05D0:4E0A` casino | weekday > 5 | `0.05 / BC` | calls `Casino` (0DB6:34CC) |

Because arms 1-3 jump to the next arm when they do not fire and arm 4 jumps to arm 8, one call can run several rolls, but
at most one arm acts.

**Arm 4 in detail (`05D0:4076`-`05D0:4BD7`).** A secretary announces a caller: surname from the table at DS:10C8 (1..18), an honorific
from DS:1091 (1..5), and a 7-digit number of digits drawn 0..9 whose first digit 0 becomes 9. A "Телефон" window shows the
line `surname.........ddd-dd-dd`; the player types the seven digits on a drawn keypad (digit pressed is flashed in red;
the beep is `Sound(Ord(key) * 50)`). A wrong digit shows "Вы неправильно набрали номер" until a key is pressed and ends the arm.
After seven digits the phone rings `RandomRange1(7)+2` times (1 s tone, 2 s silence). The caller then offers land: price
per acre `land_price / (Random(2) + 1.2)` (so /1.2 or /2.2), acres `(cash/4*Random + cash/10) / price`. If there were more than 7 rings, or the offer is under one
acre, "Никого нет дома" ends the arm. Otherwise the caller names a city (table DS:1960) and asks if the player can fly at
once; `1` or `Y` buys a ticket. Ticket: `BC*50 * (1 + 3*Random)`, deducted at once (`ApplyRandomAmount`). Then: 10% a plane
crash is announced (the player was on another flight; 10% of those: hospital for `RandomRange1(5)+5` days). Then 20%
a hijack to a table city (DS:19D1); the flight back costs `BC*100*(1+10*Random)`, the land is already sold, and with chance `BC*1E-3`
the terrorists steal `BC*1000 + Random*cash/10` (otherwise 10%: hospital `RandomRange1(7)+7` days). With the other 80% the
deal goes through, and the return ticket is charged twice: `ApplyRandomAmount(last_amount, -4.0, -1.0)` (`05D0:4AB4-4AD7`) first deducts `ticket*(1+4*Random)` from cash and stores it in `last_amount`; then `05D0:4ADA-4B4A` deducts `price * acres + last_amount` again. Example: cash 10000, `price*acres` 5000, return ticket 300 gives 10000 - 300 - (5000 + 300) = 4400, not 4700. Land rises by `acres`.
Each ticket message "Билет на самолет ... стоил" prints `last_amount`.

**Arm 3 bomb, in detail.** If `sound_on`, ten two-tone ticks, then a falling siren (`4040 - 20*i` Hz, i = 1..200). After
`WaitSeconds(1)` house and car are cleared (`DS:44C2..44cc` zeroed, `DS:4878` and `DS:487E` of the player zeroed),
a rising explosion sound plays, the insurance agency refuses, and with 10% the player goes to hospital for
`RandomRange1(12)+12` days. `clock_origin` (DS:4552) is always raised by 3 (see Open question 9).

## Mechanics summary

- All of these events are one-shot and exclusive within this range; probabilities are per call of `proc_19ce`.
- `BC` (DS:44D4) acts as the wealth scale of the player: arms 1, 2, 8 fire more often with a larger `BC`, the casino less
  often, and fees, tickets and thefts grow linearly with it.
- Costs are `a + Random * b` with `a` a multiple of `BC` and `b` either a multiple of `a` (when the argument is negative)
  or a given Real (`ApplyRandomAmount`).
- Hospital time is stored as days in `hospital_days_left[]`; MAIN decrements it and charges a bill while it is non-zero.
- The money word and number formatting is done by `FormatReal` (0DB6:0B1E): mode 0 for acres, mode 1 for money.

## UI texts

All literals are given with their code offset in `dc7.pas`. Titles used: Секретарь, Сводка, МетеоСлужба, Министерство
Обороны, Почтальон, Дедушка, Берегитесь, Саперы, Страховое агенство, Доктор, Телефон, Внимание!, Голос Америки,
Не волнуйтесь, Стюардесса, Полиция, Акт, Спокойно!, Выкуп!, Последнее предупреждение, Молодец!. The annotated listing
also shows spurious strings after instructions such as `mov ax, 0x258 ; "на машине в Вашем положении СМЕШ"`: the
annotator matches an immediate to a string at the same offset, but those instructions load a Sound frequency (600) or
a Delay (600 or 400 ms), as the following `lcall Crt.Sound` / `Crt.Delay` shows.

## Open questions

1. **A non-digit key counts as a correct digit while dialling** (`05D0:434D jne 05D0:4352`, `05D0:434F jmp 05D0:44F6`): the digit test
   skips the comparison with `s[i]` and goes to the same place as a correct digit, so seven presses of Enter dial the
   number. Unresolved whether this is intended or a bug of the original; the spec must say what the game does.
2. **`Random(Word(Round(land/2)))`** (`05D0:3B0F`, `05D0:3C84`): only the low word of the rounded LongInt is used (`push ax`). For
   land above about 131,070 acres the bound wraps; at an exact multiple of 65,536 it is `Random(0)`. Not tested.
3. **Meaning of `DS:04EF` and `DS:0501`.** Here both are set to "answer was not 1 or Y" and `0501` blocks the arm, but
   `04ef` is also written at `05D0:2084` and `0501` at `05D0:20B3` (DC5/DC6 ranges), so who clears them and what a refused ransom
   does later is not decided here.
4. **What `BC` (DS:44D4) is.** The daily panel prints it after the Latin label `BC:` (`0000:11C5`, `0000:194F`). It is
   used here as a wealth scale; nothing in this range says what it counts.
5. **`DS:44C2`, `DS:44C8`, `DS:487E`** are only zeroed here. Their names (`car_value`, `house_value`, `house_kind`) come from the
   message "дом и машину" and from MAIN's use near the car-breakdown strings; X1 should settle them.
6. **`0DB6:0662` (`DrawBox`)** takes `x1 div 4 + 1` as the colour when `DS:4699` is non-zero (`0DB6:069B-06B7`). The four coordinate arguments are named from call
   values only; DC10/DC11 own that routine.
7. **`FormatReal` mode** (`0DB6:0B1E`): the rules for the plural endings and for million/billion/trillion were not
   read to the end; this range only needs "mode 0 acres, mode 1 money".
8. **Answer set `{'1','Y'}`** (`05D0:0CF7`): the prompts print "[1 - Да]" but the set holds the digit and the Latin letter Y, not
   the Cyrillic Д. A player pressing Д is treated as refusing.
9. **`clock_origin += 3`** (`05D0:4060`): done on both paths of the parcel bomb. `WaitSeconds` adds its argument to the same
   variable, so +3 likely means "do not count 3 seconds"; the bomb arm already waits 2 s through `WaitSeconds` calls
   at `05D0:3F71` and `05D0:4000`, which add 1 s each. The extra 3 is unexplained.
10. **Weekday numbering.** `weekday > 5` is read as Saturday and Sunday only if `1` is Monday; the table at `0000:0508` that
    `0000:16DD` indexes was not read here.
11. **Real48 values** are the stored ones (for example `5E-4` stores as `0.0004999999999997229`). The intended decimal is the one in the
    short form of each `dc7.pas` comment.

12. **Double charge of the return ticket in the land deal** (`05D0:4AB4-4B4A`): the ticket is deducted by `ApplyRandomAmount` and again in the cash formula. Unresolved whether the original intends the player to pay it twice (likely a source bug: the second term reuses `last_amount`); the spec must state what the game does, not what was meant.

## Far-call targets (S1.3)

Ten U0DB6 targets and one U05D0 near-style target are called in this range; none is in `re/symbols.tsv`. All eleven have a
proposed name in `dc7.calls.tsv`; `Racetrack` and `Casino` are only entered, not read. No U0AB6 target is called.
