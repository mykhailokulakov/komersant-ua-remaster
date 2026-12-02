# dc2 — MAIN 11c9..298b (real-time tick, bank visit and helpers)

Pseudo-code: `re/decomp/dc2.pas`. Globals: `dc2.globals.tsv`. Far/near targets outside the range: `dc2.calls.tsv`.
Addresses are linear = offset in segment 0000 (`re/asm/0000.asm`). Notation: `p` = `DS:4695` (current player).

## Routines in range

| Address | Name | Purpose |
|---|---|---|
| `0000:11C9` | `WaitForKeyWithDailyTick` | Idle loop of a turn. Each second change (divisible by `DS:4672`) is one game day for player `p`: hospital bill, month end, loan and deposit maturities, date and account panel, daily events, bankruptcy and "poor player" check. Returns on a key press or on bankruptcy. |
| `0000:1A62` | `DrawMainScreen` | Title window "Коммерсантъ" filled with char `0xb1`, plus three inner boxes: (3,3)-(30,6), (3,9)-(30,14), (35,3)-(77,11). |
| `0000:1B21` | `CarBreakdownNotice` | Mechanic's message "У Вас сломалась/сломана машина". If the car was working: its price drops, it is marked broken and the player loses it. |
| `0000:1C73` | `NoCarNotice(where_to)` | Secretary: "У Вас нет автомобиля, пешком до <where_to> не дойти". |
| `0000:1D0D` | `HospitalNotice` | Doctor: "Из больницы не выходить! Вы не прошли еще курс лечения!". |
| `0000:1D4B` | `AskLoanTerm` (nested in `1f4c`) | Asks "На какой срок [1-11 месяцев]:" and stores the maturity month (current month + term, minus 12 if above 12) in the bank's local `term_month`. |
| `0000:1F4C` | `BankVisit` | The bank "Банк Ivanov & Co.": maturity table, access checks, borrow or lend for 1..11 months. |

## The real-time tick (F11 a, F13) — exact behaviour, for AR1

**Where it runs.** Only inside `WaitForKeyWithDailyTick`. Its only caller in MAIN is the main loop at `0000:5B51` (DC4's range), which draws the screen (`0000:5B33`) before the first pass. When the routine returns, `0000:5B6C` reads the key (`U0DB6.proc_01e4`) and dispatches it (`0xbb` = F1 calls the bank, `0000:5B7B`). Nothing in the menus, the bank or `ShowMessage` calls the tick, so **game days pass only while the player sits idle on the main screen**; a bank visit or any other menu action takes no game time (reasoned from the call graph of the range; the dispatch of the other keys is in DC4).

**How often.** The loop never waits: it calls `U13F2.GetTime` (INT 21h AH=2Ch, `11ec`) and `Crt.KeyPressed` (`1a45`) as fast as the CPU allows (`1a4e jmp 11d8`). A day passes in an iteration when both hold:
1. `DS:1D16` (seconds) `mod` `DS:4672` = 0 (`11f1-11fd`; `DS:4672` is the tick divisor and nothing else: it is set to 2 at `0AB6:1021 (0AB6:1021)` (`U0AB6.proc_0d4d`, called from MAIN at `0000:5B2E`) before the first tick and toggles 1 <-> 2 on key `0xC7` (`0000:5BD4-5BE3`), so the game starts at one day per 2 seconds, and a day passes at every second change only after the toggle), and
2. `DS:1D16` ≠ `DS:1D14`, the second of the previous tick (`1202-1209`); `DS:1D14` is then set to it (`1219`), so a second counts once.

So the pace is **one game day per 2 real seconds at start, and per 1 real second after the toggle (divisor 1)**, measured on the DOS wall clock. There is no catch-up: if a tick body blocks (every `ShowMessage` waits for a key, and `DailyEvents` may too), the seconds that pass meanwhile are lost, and the next tick fires at the next qualifying second change. Hundredths (`DS:1D18`) and minutes (`DS:1D12`) are read and ignored. `DS:1D14` is 0 at program start; `DS:4672` is set to 2 before the first tick (above).

**What one tick does, in order** (all on player `p` only; every address is in `dc2.pas`):
1. `DS:4876` := `ComputeRating` (`U0DB6.proc_1b34`) (`120e`). `DS:1D14` := second (`1219`).
2. `day_of_month` (`DS:03A4`) += 1; `weekday` (`DS:03A2`) += 1, 8 wraps to 1 (`121c-122b`).
3. Hospital: if `hospital_days[p]` = 1 the player is billed `X*(1+20*RandomReal)` with `X = owed_to_player/100000.0 + cash/1000.0` and a message box "Cчет за лечение" / "Лечение стоило Вам <amount>" is shown (`1237-12f3`, through `U05D0.proc_0000(X, -20.0, -1.0)`). Then `hospital_days[p]` is decremented if above 0 (`12fd-130b`).
4. Month end: when `day_of_month` > 28 and the day exceeds the month's length (Feb: 30 in a year divisible by 4, else 29; Apr, Jun, Sep, Nov: 31; other months: 32) the tick calls `MonthEnd` (`MAIN.proc_020e`, DC1) (`130f-137d`). The leap rule is `year mod 4` only.
5. Loan maturity: if `loan_due_day[month,p]` = `day_of_month`, the loan is repaid out of cash and out of `owed_by_player`, the slot is cleared, and if cash is then below 0 the player goes bankrupt (`U0DB6.proc_4796`) and the routine returns (`1395-14f3`).
6. Deposit maturity: if `deposit_due_day[month,p]` = `day_of_month`, the deposit returns to cash and leaves `owed_to_player`, slot cleared (`150b-1638`).
7. Panel: date line `Сегодня : D-Mon-YYYY`, weekday name (colour 4 on Saturday and Sunday, 5 otherwise), account lines, fee and rate lines (`163c-1969`). When `day_of_month mod 7` = 0, rows 3..6 at column 52 are blanked first (`16f4-1726`).
8. Daily events: if `day_of_month` > 1 and `hospital_days[p]` = 0: save the screen, call `U05D0.proc_19ce` (DC5-DC7), set the window to (2,3,79,23), restore the screen (`1979-19cf`). So **the events procedure runs once per game day**, every tick, on days 2..end of month; its own probabilities are in DC5-DC7.
9. If cash < 0: bankruptcy and return. Else if cash < 1000.0 and `RandomReal` < 0.1: `PoorPlayerTip` (`MAIN.proc_0111` (`PoorPlayerTip`), a "Дорогой <name>! На эти деньги Вы сможете ..." message) (`19d4-1a42`).
10. If no key is pressed, loop (`1a45-1a4e`); otherwise return, leaving the key in the buffer.

## Mechanics found (bank and car)

- **Bank visit** (F1 from the main loop, `0000:5B7B`). Refusals, each ending the visit: ESC after the table (`21ea`); player in hospital (`21f4`); first day of the month (`2208`); Sunday (`2224`); holiday greeting shown (`2240`, `MAIN.proc_0052`: 1 Jan, 7 Jan, 8 Mar); player has no car (`224a`, the secretary: the bank is not reachable on foot); car breaks down on the way (`227f`).
- **Car breakdown on the way to the bank**: chance `0.01/(k*k+1)` where `k` = `player_car[p]` (a car number), or certain if `car_broken[k]` is already 1 (`2263-22c7`). On breakdown, if `car_broken[k]` = 0: `car_price_a := car_price_a/(RandomReal*16+4)`, copied to `used_car_price[k]`; `car_broken[k] := 1`; `player_car[p] := 0`; message "Ее только можно по дешевке сдать" (`1b96-1c37`).
- **Borrow** (key `1`, or `Y`): refused with "Мы не можем Вам помочь, Вы бедны, у Вас мало земли!" when `bc_rating[p] > asset_4510[p]` and cash > 50000.0 (`2327-2394`; the first `RealCmp` operand is `asset_4510`, `jae 239a` skips the refusal when it is not below `bc_rating`). Otherwise the amount must satisfy `1.0 <= amount <= 1.0e29` (the input routine) and `cash*2.0 > amount`, else "Это многовато!" and ask again (`239a-2457`). Cash and `owed_by_player` rise by the amount; the term is 1..11 months; maturity day is today minus 1 (28 if the term month is February and today is after the 28th) unless that month's slot already has a day; `loan_amount[term_month,p]` rises by the amount; `loan_rate[term_month,p]` := low byte of `borrow_rate_pct`. Then `borrow_rate_pct := borrow_rate_pct + (borrow_rate_pct div 2)*borrow_count + Random(borrow_count*borrow_rate_pct)` and `borrow_count` += 1 (`245a-261c`).
- **Lend** (key `0`, or `N`): the amount needs `cash > amount`, else "Простите / У Вас нет столько денег" and ask again (`267c-26c2`). Same term and maturity-day rules; cash falls and `owed_to_player` rises by the amount; `deposit_amount[term_month,p]` rises; `deposit_rate[term_month,p]` := low byte of `lend_rate_pct` (`26c5-2844`). The lend rate is not changed here.
- **Interest is not applied in this range.** Both maturities move exactly the stored principal (`13bd`, `1533`). The rates stored per slot (`430c`, `4348`) are read elsewhere (by `MonthEnd`? DC1 settles it).
- **Keys**: the choice prompt accepts ESC, `0`, `1`, with `Y` read as `1` and `N` as `0` (uppercase only; the set at `cs:1ea1` is bytes `00 00 00 08 00 00 03 ...`, i.e. {27, 48, 49}).

## Array layout (reasoned)

Every per-player array is indexed by `DS:4695` with stride 6 (Real), 2 (Word) or 1 (Byte). Players are taken as 1..5: `U0DB6.proc_1b34` reads `DS:44D4` as a scalar (`0DB6:1BBF`), so `DS:44D4` cannot also be element 0 of the player array that the tick reads as `[di+0x44d4]`; the compiled address of element p of an `array[1..5]` is `base - stride + stride*p`. `dc2.globals.tsv` names each array by the address the code adds the index to (a base constant, so ten keys lie inside another row's storage; element 1 starts at key+stride). The month-indexed tables are `array[1..12,1..5]`: Real at `base + 30*m + 6*p`, Word at `base + 10*m + 2*p`, Byte at `base + 5*m + p` (`1395`, `1533`, `25d9`).

## Constants (S3.2)

Every Real48 immediate in the range, found by an ad-hoc script (a scan of the listing for three consecutive immediate loads into ax,bx,dx or cx,si,di; its command and output are in the pull request) and decoded with `tools/real48.py` (arguments are the immediates in the order ax bx dx, or cx si di for a second operand):

| Address | Use | Immediates | `real48.py` prints |
|---|---|---|---|
| `0000:125C` | owed_to_player / x | `91 0 4350` | 100000.0 |
| `0000:1287` | cash / x | `8a 0 7a00` | 1000.0 |
| `0000:129F` | arg 2 of `proc_0000` | `85 0 a000` | -20.0 |
| `0000:12AA` | arg 3 of `proc_0000` | `81 0 8000` | -1.0 |
| `0000:180A`, `0000:185C` | fee rate * x | `87 0 4800` | 100.0 |
| `0000:1A1E` | cash < x test | `8a 0 7a00` | 1000.0 |
| `0000:1A32` | RandomReal < x test | `cd7d cccc 4ccc` | 0.10000000000002274 |
| `0000:1B9B` | RandomReal * x | `85 0 0` | 16.0 |
| `0000:1BA7` | + x | `83 0 0` | 4.0 |
| `0000:228B` | x / (k*k+1) | `717a a3d 23d7` | 0.010000000000005116 |
| `0000:2376` | cash > x test | `90 0 4350` | 50000.0 |
| `0000:23C6`, `0000:2656` | input minimum | `81 0 0` | 1.0 |
| `0000:23D0`, `0000:2660` | input maximum | `37e1 7d7 218f` | 1.0000000000003994e+29 |
| `0000:2407` | cash * x | `82 0 0` | 2.0 |
| `0000:14E1`, `0000:19EF` | cash < 0 test | `0 0 0` | 0.0 |

Real48 cannot hold 0.1 or 0.01 exactly: the values above are what the original's Real48 operations compute with, not 1/10 and 1/100. Integer constants and thresholds are written in `dc2.pas` next to their use: day limits 28/29/30/31/32, `mod 7`, the term range 1..11 and the wrap at 12, the colours 0..7 and `0xb1`, the box and window coordinates, the screen save of 4000 (`0xfa0`) bytes, the fee display `:2:1` with `%`, the table widths `:10:0`.

## Open questions

1. **Settled (review round 1):** `DS:4672` is the tick divisor only, set to 2 at `0AB6:1021 (0AB6:1021)` before the first tick; birthday days live in `array[1..5] of Word` at `4672+2p`, p >= 1, so nothing aliases it. Kept here for the record.
2. **Settled (review round 1): loans and deposits do not get lost.** `DS:03A4` is written only at `0000:121C` (+1) and three resets to 1; the due day is today-1 (1..30, February capped at 28); the current player changes only at year end (`proc_148b` via `MonthEnd` month 13, quit, bankruptcy), so every date recurs in each player's year. **One small gap in the original:** after a quit or bankruptcy the date is set to 1 Jan outside the tick and the next tick makes it day 2, so a 1 Jan due date is not tested that year.
3. **Refusal rule of the bank (corrected in round 1).** The test is `bc_rating[p] > asset_4510[p]` and cash > 50000.0: `RealCmp` is called with `asset_4510` as first operand (`0000:2345-234D`) and `bc_rating` as second (`0000:2351-2353`), `jae 239a` skips the refusal when `asset_4510 >= bc_rating`, and the cash test is `RealCmp(cash, 50000.0)` with `jbe 239a` (`0000:237E-2383`). With this reading the "мало земли" half can fit if `DS:4510` is land; the message "Вы бедны" for cash above 50000.0 is as compiled and still odd. Meanings of the two arrays remain unconfirmed (question 4).
4. **Meaning of `DS:4510`, `DS:44D4`, `DS:44C2`, `DS:447A`, `DS:4480`, `DS:4486`, `DS:449E`.** Names follow panel labels where there is one ("BC:", "Плата за дом", "Плата за землю", "Подоходный налог", "Итого прибыль") and are marked `?` otherwise. "BC" is not expanded anywhere in the listing.
5. **`borrow_rate_pct` is a Word, but only its low byte is stored** in `loan_rate` (`25c2`, `mov byte ptr [di+430c], bl`). After many loans the rate can pass 255 (`25dd-2619` grows it by `(rate div 2)*borrow_count` each loan) and the stored byte then wraps. Not checked against the consumer of `430c`.
6. **`borrow_count` (`DS:1D0E`)** is a Byte, never reset in this range. Outside it, it is halved at month end (`0000:0953-0965`) and zeroed at `0000:5ADA`, per the review; not traced by me.
7. **`U0DB6.proc_1b34` result.** Called once per tick and stored in `DS:4876`; I named it `ComputeRating` from its body (net-worth terms, `Ln`, `RealRound`), not from a use of `DS:4876` (no read in this range).
8. **`proc_1b21`: is `DS:3FF3` per car or per player?** It is indexed by `player_car[p]` and set to 1, while the player's own slot is cleared, so it behaves as a flag on the car number itself; the market (DC3) must be read to confirm that cars are a shared pool.
9. **`U0DB6.proc_0b1e` (`FormatMoney`)** was traced to the choice of currency word, not to the end of the number formatting. The exact output of amounts above a million (" млн", " млрд", " трлн") is DC10-DC12's.
10. **First tick.** `DS:1D14` starts at 0, so a tick cannot fire during second 0 of the first minute until another second has been seen; irrelevant in play, recorded because the compare is exact.
11. **Misdisassembled data inside the listing.** `0000:1EA1-1EC0` is the 32-byte set constant of `BankVisit`; `0000:2947-2966` is one of `proc_298c` (DC3). Their bytes print as `add byte ptr [bx+si], al` lines; they are data, not code.
12. **Far-target names** in `dc2.calls.tsv` are proposals from what the bodies do. Game or library classification of `U0DB6` routines is left to DC10, and names may be revised by X1.
