# DR-3 — M3 plan: daily events

**Status: Final, revision 3, 2026-11-24. Approved by R38** (`tracker/rulings.md`, b48d0b7). The 25 tasks of § 4 are filed as
KOM-162 to KOM-186 in wave order (`tracker/issues/INDEX.md` § M3 tasks); KOM-158 stays in wave 1.

Revision history: revision 1 (2026-11-24, 5b781fc, first draft); revision 2 (2026-11-24, 69e2057, the architect's review of 6cbbe6f:
B1 to B4, N1 to N10); revision 3 (2026-11-24, final, R38).

## Revision 3 — what changed and why (R38)

- **R38 approves** the stories and the 25 tasks as written: Q1 "Approve as written", Q2 yes (HS2, HS3, GD2), Q3 yes (SF1, ST7,
  ST8, GD3), Q5 yes (the VCLOCK key feed, extending R19; the hold directive is the fallback). Q4 is asked before wave 2 ends.
- **The architect's revision 2 notes are folded into the issues** (R38 item 1): R2-N1 (the stand stops to dump at each fed
  key) and R2-N2 (decode `Crt.KeyPressed` and `Crt.ReadKey` from `re/image.bin`; recognise the `MessageBox` loop at 0DB6:0940)
  go to ST4 (KOM-164), and R2-N3 (the feed's own risk) is ST4's risk. R2-N4: the parcel-bomb note of KOM-78 r2 moves from EV5
  to RS2, whose writes hold `spec/car.md` and `spec/estate.md` (§ 4 below).
- **Filed.** EV1 KOM-162, RS1 163, ST4 164, HS2 165; EV2 166, EV3 167, EV4 168, EV5 169, EV6 170, RS2 171, RC1 172, CS1 173,
  ST5 174, HS3 175; MF1 176, RC2 177, CS2 178, ST6 179; CS3 180, SF1 181, GD1 182; GD2 183, ST7 184, ST8 185; GD3 186.

## Revision 2 — what changed and why (architect review, R23)

- **Screens (B1).** Every task that adds a screen now writes its own `View` variants, their terminal drawing and a render test
  (the ‡ mark in § 4). HS3 adds `save` to the high-score port and wires it in the composition root.
- **Golden and seed-finder dependencies (B2).** Every arm the chain reaches draws, fired or not, so GD1 and SF1 depend on every
  arm task, and SF1 also on the year recording. The narrowing rule of § 3.2 is gone.
- **Long waits and machine time (B3, B4).** § 3.3 now recommends a key feed inside VCLOCK: the original reads each scripted key
  when it asks for one, so no key is typed during a wait and the run no longer moves at a typing pace. The hold directive of
  revision 1 is the fallback. Revision 1's fallback (a slower pace) does not exist, and the record now says so. The stand work is
  four tasks instead of two: ST4 (the feed), ST5 (a first-week recording on a seed whose birthday is in the first week, so the
  feed meets the restaurant music before the year run), ST6 (the year), ST7 and ST8 (the targeted runs, split to fit their
  windows). § 5 gives each recording's machine time as a bound, and § 6 the stand windows. Q3 states its cost in machine hours.
  The feed is a change to how the stand feeds the original, so it is a new owner question, Q5.
- **Non-blocking items.** N1 to N10 are applied (details in "Response to architect review"). Q1 now names the bets in a later
  milestone as an option (N5).
- **Count: 25 new tasks** (23 in revision 1, plus the ST4/ST5 split and the ST7/ST8 split). The critical path is still 6
  agent-days; the calendar estimate now includes stand time (§ 4, § 6).

## 1 · Context and problem

DR-2 § 4 wave 6 named one task, EV1: "Model the daily events' draws (`05D0:19CE`, tick step 4.8) so that golden replays can go
past day 1". R22 item 4 made it the first task after the skeleton, and R37 set the M3 order: sound (KOM-143, Done), then the
S3.1 test gaps (KOM-160, Done), then daily events. This record is the "next revision" DR-2 promised. It is a new record, because
M2 is closed (R37).

Today every golden replay stops on 1-Jan-2000, because the remake's tick step 4.8 calls nothing
(`remake/app/src/main_screen.rs`, "Step 4.8, the daily events, calls nothing until EV1"), and the original draws the events on
every day after the first (`spec/turn-calendar.md` rule 4.8, `0000:1979`-`198C`). EV1 as one task is too small a name for the
work, for three reasons the spec shows:

1. **The chain is 31 entries, 35 checks** (`spec/events.md` E4 to E34; E8 is five checks, `spec/mafia.md` M2 to M6), each with
   its own draws, texts and state, plus the shared `AmountEvent` (E1). The phone call alone (E32) reads seven keys and has
   seven steps.
2. **The chain reaches four other capabilities** that the player cannot reach any other way. It calls the restaurant (E4
   birthday, E5 jubilee, E25 invitation and the mafia's bride M6; `spec/restaurant.md` R1), the racetrack and the casino (E34;
   `spec/races.md`, `spec/casino.md`), and holds the mafia's and the ransom's checks inline (E8, E33; `spec/mafia.md`). The
   restaurant in turn can call `Bankruptcy` (R7). A replay that reaches any of them must make every draw it makes. The birthday
   has no draw and comes once a year unless the player is in hospital that day: for the checklist seed it falls on 14 December
   (`spec/checklist.md` "State after the start"), so a replay through December needs the restaurant, and the restaurant's music
   makes 4 to 408 draws a note (`spec/comcase-cmr.md` rule 2).
3. **The first year end** after the start runs the high-score insert and display, which wait for a key (`spec/high-scores.md`
   rules 13, 15, 20). R26 skipped them for the skeleton. A replay that crosses the year end needs them.

## 2 · Decision drivers

- Value 1 (`docs/rules/project-rules.md` § Values): draws, order and faults as the original; faults stay (R18, R22 item 3).
- Value 6: the smallest working core first. Each wave must leave something that runs and is checked.
- The golden replays are the only check of draw order across days; unit tests cannot see a draw an arm forgot.
- M2's lessons (`tracker/reports/M2-report.md` § 5): the owner should play early, so every new screen must be drawn by the task
  that adds it; Real48 grouping must be pinned by the task that writes the arithmetic, not found later by a hunt (KOM-127 F1,
  KOM-131 F1, fixed in KOM-160); process cost is high.
- Cost: every code task gets two separate lenses (R23), a hunt follows every 3 merges (R9), and a stand recording takes the
  whole machine (`docs/rules/build-process.md` § Stand: a quiet host, one run at a time).

## 3 · Choices this plan makes

### 3.1 What happens when an event calls another capability

| | option | for | against |
|---|---|---|---|
| (a) | **Build the four reached capabilities in M3**: restaurant, mafia, racetrack, casino, in full | Faithful (Value 1). Every replay can continue whatever fires. A player sees the whole of what "happens to you" | 8 more tasks than the chain alone (RS1, RS2, MF1, RC1, RC2, CS1–CS3); M3 is larger than M2 |
| (b) | Build the chain only; a call to an unbuilt capability shows nothing and returns | Smallest | A gameplay change with no ruling at M3's close (Value 1). The draws stop matching at the first call, so no replay passes the first birthday. The racetrack (0.002 a day) fires in about half of all game years |
| (c) | Build the chain, the restaurant, the mafia, and only the entry and leaving path of the racetrack and the casino; the bets in a later milestone | 3 tasks fewer (RC2, CS2, CS3); KOM-158 is then not needed in M3. Nothing ships (R24), and main already plays an incomplete chain between waves | If M3 closes this way, a player meets a racetrack and a casino that take no bet until the later milestone; the bets are never golden-tested in M3 |

**Outcome: (a).** (b) changes gameplay at its end state. (c) is a fair trade of size against completeness (N5), so Q1 offers it
to the owner plainly. The plan orders (a) so that the entry and leaving paths (RC1, CS1) land in wave 2, which gives the replays
(c)'s benefit early either way.
**Confirmed by:** M3 S1 to S4 below, and every golden stage passing through whatever the chain reaches in the recorded year.
**Reopen (c) if:** the owner wants M3 smaller; **reopen (b) if:** the owner accepts a recorded departure for a call that shows
nothing.

### 3.2 Who enables the golden stages

In M2 each use-case task enabled its own stage. Here a stage covers weeks of play, and every arm the chain reaches on a day
draws its chance whether it fires or not (`spec/events.md` § Random draws; for example E33's ransom `U` every day while
`wife_lost` is 0, and E34's racetrack `U` on every day it is reached). So a stage over any event day needs every arm task, and
the stage work is its own tasks (GD1 to GD3), each depending on every arm task (EV1 to EV6, RS2, MF1, RC1, CS1) and on its
recording. Options considered: (a) stage tasks of their own (taken); (b) each arm task enables the stages its arms reach, which
fails, because no single task owns a stage that every arm draws in. **Reopen if:** never on the current chain; the reach of
every arm on every event day makes this structural.

### 3.3 Recording long runs on the stand

**The problem.** `MessageBox` drops every key typed and not yet read before it draws (`0DB6:0940`-`0950`, `spec/events.md`
Overview). The stand types keys through DOSBox-X's AUTOTYPE at a fixed pace of 0.5 to 10 s (`docs/rules/build-process.md`
§ Stand). Several paths wait longer than 10 s before their next box: the restaurant's block 1 plays 60 to 180 notes at about
0.1 s a note (`restaurant.md` R4; `comcase-cmr.md`, 790 notes in about 80.7 s), the phone rings up to 9 times at 3 s
(`events.md` E32 step 3), the parcel bomb waits (E31). A key typed during such a wait is dropped by the next box, and the
recording and the replay then disagree on the key count. Every game draws a birthday, so every seed meets a restaurant visit
in every year. And at the 10 s pace every run so far used, a year of about 2,000 keys (about 5.4 keys a day at the start
speed) takes about 5.5 hours a run.

| | option | for | against |
|---|---|---|---|
| (a) | **A key feed in VCLOCK**: `VCLOCK.COM` holds the script's keys and answers INT 16h from them. AH=00h hands out the next key (the clock steps 37 hundredths, as now, R19). AH=01h answers "a key is ready", except where the original drains typed-ahead keys (the `MessageBox` flush at `0DB6:0940`-`0950`, and any other such loop ST4 finds in the listing), where it answers "none", as for a player who types only when asked. A word in VCLOCK counts the keys read; the stand dumps it with every screen | No key can be typed during a wait, whatever its length. The run moves as fast as the game reads keys, so a year is bounded by the game's own waits (music, rings, races), not by a typing pace. Any key, Home included, is a scan code in the feed. The dump's key count is read, not inferred from timing, so the dump-to-key rule of `test-strategy.md` § 2.3 becomes a fact in each dump | VCLOCK is hand-written machine code (`tools/vclock`); about one day of careful work. The list of drain loops must be complete, or a key is lost there; ST4's test is that list against the listing. It changes how the stand feeds the original, which R19 ruled on, so the owner is asked (Q5) |
| (b) | A `hold N` directive: the stand ends one AUTOTYPE batch and starts the next after N seconds | Small change to `tools/stand` | Where to hold is known only after a recording shows a long wait, and each discovery costs a full re-run; the year stays about 5.5 hours a run at pace 10; Home cannot be typed unless AUTOTYPE knows it (unverified) |
| (c) | Avoid long waits by seed | No stand change | Impossible: the birthday visit comes in every year on every seed |

**Outcome: (a), with (b) as the fallback.** If (a) cannot be made to work in ST4, the plan falls back to (b), and the year
recording then costs about 11 machine hours for two runs, plus a re-run per wait found (§ 5). There is no third fallback: if
neither works, no recording passes the first birthday, and GD1's 31-Dec-2000 stage, GD2, S5.2's last stage and S6.3 cannot pass.
**Confirmed by:** ST5, whose first-week recording on a seed with a first-week birthday crosses the restaurant music and a box
flush, run twice alone with identical dumps.
**Reopen (b) if:** ST4 finds that a drain loop cannot be told apart from a key wait by its caller.

### 3.4 Choosing seeds for rare arms

Most arms fire with chances from 0.00001 to 0.005 a day (`spec/events.md`), so a year on the checklist seed will show only a
few of them. A seed finder (SF1) steps the remake's own chain over candidate seeds and keys until a named arm fires early, and
ST7 and ST8 record those seeds on the stand. The finder only **chooses inputs**; every expected value still comes from the stand's
screens and memory dumps (`docs/test-strategy.md` § 2.4), so a wrong model shows up as a target that does not fire on the stand.
This is owner question Q3.

## 4 · Task list in waves (filed as `tracker/issues/KOM-<n>.md` only after the ruling)

Each task is about one agent-day; where a design note shows more, the coordinator splits it (R31). "Rules" are `spec/` files
and rule numbers unless another file is named. Tests: **U** unit tests with the strict fakes (R28), **G** a golden stage
enabled, **R** a render test that draws each new view into the 80 × 25 buffer. Every code task passes `build-process` § Checks.
Every task whose rule has a Real48 formula of more than one operation pins its grouping with bytes from
`remake/domain/tests/gen/rtl_emu.py`, with inputs that separate the groupings (the KOM-160 practice). Every new text shown is a
catalogue id (`spec/catalogue/`). Every yes/no question uses the set `{'1','Y'}` (E3), and digit answers keep their meaning
(R36, conflicts rule). Every sound site of a task's arms, with its gate on `sound_on`, is in that task's tests (`FakeSpeaker`).

**‡ Screen writes.** A task marked ‡ adds screens. Besides the writes listed, it writes its own `View` variants in
`remake/app/src/ports/presenter.rs`, their drawing in `remake/adapter-terminal/src/**`, and `remake/adapter-terminal/tests/**`,
and carries an **R** test for each new view. Two such tasks in flight both touch `presenter.rs` and `draw.rs`; the second to
merge rebases.

### Wave 1 — the chain's frame, the music, the key feed, the score display (parallel)

| id | goal | depends | rules | tests | approved writes | absorbs |
|---|---|---|---|---|---|---|
| EV1 ‡ | `DailyEvents` use case at tick 4.8: run only when `day_of_month > 1` and `hospital_days_left[p] = 0`, the screen saved and restored around it, window (2,3,79,23); `AmountEvent`; the end and fall-through mechanics; the yes set; the per-player and shared state of `events.md` § State that no M2 module holds; arms E6, E7, E9, E10 | — | `events.md` E1–E3, E6, E7, E9, E10, faults F4, F5; `turn-calendar.md` 4.8 | U: no draw on day 1 or in hospital; `AmountEvent` with B > 0, B = 0 and B < 0, and a zero amount becoming 1.0; E6 with 0 rooms draws once and sets nothing; E6 then E9 burn the house in the same call; E10 pays by `car_insured` but shows the insurer's box by `house_insured` and clears it (F5); one insurance byte shared by two players (F4); a Cyrillic «Д» is no; an arm that ends the chain leaves no later draw. R: the main screen comes back after the chain | `remake/domain/src/events.rs` (new), `remake/domain/src/lib.rs`, `remake/domain/tests/**`, `remake/app/src/daily_events.rs` (new), `remake/app/src/main_screen.rs`, `remake/app/src/lib.rs`, `remake/app/tests/**`; `spec/events.md`, `spec/departures.md` (Not departures: F4, F6), `spec/glossary.md` (BC) | KOM-70 events part (departures F4 and F6, dangling links); KOM-78 round 1 SPEC 12 (BC row) |
| RS1 ‡ | Restaurant music: the Color Music window and its coloured spots; `PlayMusicStep`'s colour draws (`colour_phase` steps by one and wraps at 16, `DS:3CDB := (colour_phase + semitone) mod 10` with 7 becoming 13, then `3CDD div 8` passes of four draws, only while `restaurant_active`); `PlayJingle` when no file is open; the file's record and read position as game state (R22 item 4); golden wiring loads `original/COMCASE.CMR` | — | `restaurant.md` R4; `comcase-cmr.md` rule 2; `test-strategy.md` § 4 | U: a note with `3CDD` 13 makes 4 draws and with 819 makes 408, in the order `Random(8)`, `Random(colour)`, `Random(4)`, `Random(3CDA)`; a note whose colour is 0 draws `Random(0)`, one whose colour is 7 draws `Random(13)`; no draw while `restaurant_active = 0`; the jingle makes none; the position and `colour_phase` carry from one note to the next and the position wraps at the file's end | `remake/app/src/sound.rs`, `remake/app/src/restaurant.rs` (new), `remake/app/tests/**`, `remake/komersant/src/**`, `remake/komersant/tests/support/**`; `spec/comcase-cmr.md` (rule 2's colour bound; C1–C3), `spec/departures.md` § Music file | KOM-159 r2 SPEC 3 and the `music: None` nit; KOM-39 owner comment (C1–C3) |
| ST4 | Stand: the VCLOCK key feed of § 3.3 (a): the script's keys, Home included, as scan codes in `VCLOCK.COM`; AH=00h hands them out; AH=01h answers "none" at every drain loop of the listing and "ready" elsewhere; a key counter dumped with every screen; `stand` keeps one dump per key count and states it in `expect.tsv`; the main-screen key that is neutral in both games (one key read, no action; a digit is a command in the remake, R36), confirmed | — | `build-process.md` § Stand; `test-strategy.md` § 2.2–2.4; R19 | U: the handler's bytes asserted whole, as for INT 21h (KOM-62's open test item); the drain-loop list equals the listing's `KeyPressed` callers that read and discard (a grep of `re/asm/*.asm`, kept in the test); the clock still steps 37 hundredths per AH=00h; a feed that runs out fails the run. If the feed cannot work: the `hold N` directive of § 3.3 (b) instead, with its own test, and the PR says so | `tools/vclock/**`, `tools/stand/**`, `docs/rules/build-process.md` § Stand, `docs/test-strategy.md` § 2.3, `docs/component-versions.md` | KOM-62 (the INT 16h handler test; the stale "not installed yet" line) |
| HS2 ‡ | Year-end scores shown: `InsertHighScore`, `TodayString` through `Clock`, `ShowHighScores` with its jingle, Space box and key; F8 on the main screen (R26 Q3); the main loop's Del (and ⌫, R36) sound toggle | — | `high-scores.md` 13–15, 17–21, faults 1, 2, 4; `turn-calendar.md` 12 (Del, `0000:5BBA`-`5BCB`) | U: insert ranks and the 15-row cut; the highlight rule; the key read and the Space box; F8 shows `year_number − 1`'s table; the jingle's notes and their gate; Del and ⌫ flip `sound_on` with no draw and no game time. R: the table | `remake/domain/src/high_scores.rs`, `remake/app/src/high_scores.rs` (new), `remake/app/src/month_end.rs`, `remake/app/src/main_screen.rs`, `remake/*/tests/**` | KOM-134 (display items) |

### Wave 2 — the rest of the chain, the restaurant visit, the visits' doors, the first-week recording

| id | goal | depends | rules | tests | approved writes | absorbs |
|---|---|---|---|---|---|---|
| EV2 | Arms E11 relative dies, E12 new income tax rate, E13 bank failure, E14 car confiscated, E15 house requisitioned | EV1 | `events.md` E11–E15; `taxes.md` 11 | U: E11 draws `Roll(12)` (discarded), `Roll(6)`, then the inheritance `U`; the debts' B is negated only when not 0; E12 with an unchanged rate ends with no box, and a rate above 255 wraps in the byte; E13 draws nothing when `lent_total = 0`, draws U1 before U2, zeroes the 12 slots; E14 and E15 fall through | `remake/domain/src/events.rs`, `remake/domain/src/taxes.rs`, `remake/app/src/daily_events.rs`, `remake/*/tests/**` | — |
| EV3 | Arms E16 banknote decree, E17 oil price shock, E22 shop bill, E23 parking fine, E24 lottery | EV1 | `events.md` E16, E17, E22–E24 | U: E16 draws `Roll(10)` before `Random(30)` and shows `speculator_remark[paper > 5]`; E17 draws its chance before it tests the oil, rounds the price, writes the month's history entry; E22's title only when `shop > 5` and its text by `wife_lost`; E23 draws before it tests the car | `remake/domain/src/events.rs`, `remake/app/src/daily_events.rs`, `remake/*/tests/**` | — |
| EV4 | Arms E18 homeless illness, E19 food poisoning, E20 alcoholism, E21 house trouble, E26 stolen oil found, E27 court verdict | EV1 | `events.md` E18–E21, E26, E27, fault F3, open question 3 | U: E20 draws `Roll(5)` before it tests the visits; E21 runs only with oil exactly 0.0 (F3), illness in months 1, 2, 10–12, else flood or burglary by `Roll(4)`; E26 takes only the digit `1` as the court answer; E27 reads `oil_offer_price` as it stands, so a later offer changes the costs (OQ3, reproduced) | `remake/domain/src/events.rs`, `remake/app/src/daily_events.rs`, `remake/*/tests/**` | — |
| EV5 | Arms E28 oil depot fire, E29 earthquake, E30 atomic bomber, E31 parcel (gift and bomb), with their sounds | EV1 | `events.md` E28–E31, faults F6, open question 1 | U: E29 and E30 bound `Random` by the low word of `Round(land/2)`, and at a multiple of 65536 it is `Random(0)` (F6); E31's bomb zeroes car and house, adds 3 to `play_time_origin` on both paths (OQ1, as listed); the bomb's ticks and siren, and the explosion sweep gated at `05D0:3FCC` | `remake/domain/src/events.rs`, `remake/app/src/daily_events.rs`, `remake/*/tests/**`; `spec/events.md` (sound sites) | KOM-159 r2 SPEC 4 (the explosion sweep) |
| EV6 ‡ | Arm E32 phone call and land deal, with the «Телефон» keypad window | EV1 | `events.md` E32, faults F1, F2 | U: the draw order of steps 1 to 3 as "Random draws" lists it; a wrong digit ends the chain; seven non-digit keys dial (F2); more than 7 rings or under 1 acre ends with «Никого нет дома»; the deal charges the return ticket twice (F1, cash 10000 → 4400); the dial, digit, ring, connect and ticket-sweep tones and their gates. R: the keypad | `remake/domain/src/events.rs`, `remake/app/src/daily_events.rs`, `remake/app/src/phone.rs` (new), `remake/*/tests/**`; `spec/events.md` (sound sites) | KOM-159 r2 SPEC 4 (the phone's sites) |
| RS2 | Restaurant visit: gift and greeting, stranger, offer, purchase, stolen-oil timer, play-time shift, bill, debt to bankruptcy; `colour_phase` cleared at each visit; its callers E4, E5 and E25 | EV1, RS1 | `restaurant.md` R1–R3, R5–R8; `events.md` E4, E5, E25 | U: no gift and no greeting without a party; the stranger's `U` is always drawn; the barrels cap and the zero count; the purchase has no cash check; the shift is `(sum div 4) * 34` s; the party or jubilee bill through `AmountEvent`; a bill that leaves cash below 0 shows the waiter's box and calls `Bankruptcy` inside the chain, and in a one-player game that ends the game (R7); E25's "no" ends the chain and "yes" goes on to E26 | `remake/domain/src/restaurant.rs` (new), `remake/app/src/restaurant.rs`, `remake/app/src/daily_events.rs`, `remake/*/tests/**`; `spec/restaurant.md`, `spec/car.md`, `spec/estate.md` | KOM-78 round 2 SPEC 29–34 (restaurant and bride notes, `car.md` O3 and `estate.md` O2 ranges, the parcel-bomb note, R2-N4) |
| RC1 ‡ | Racetrack field and leaving: the «Ипподром» window, lanes, odds, horses drawn again until new, the choice keys, Esc or `0` leaves; E34's first branch | EV1 | `races.md` RC1, RC2; `events.md` E34 | U: E34 draws the racetrack's `U` on every day it is reached; four lanes draw odds then `Roll(12)` with redraws; keys other than Esc and `0`–`4` are ignored; leaving costs nothing. R: the field | `remake/domain/src/races.rs` (new), `remake/app/src/racetrack.rs` (new), `remake/app/src/daily_events.rs`, `remake/*/tests/**` | — |
| CS1 ‡ | Casino visit, menu and leaving: the «Казино» window, tries drawn, the menu keys (1 and 2 as F1 and F2, R36), the leaving question; E34's casino branch on `weekday > 5` | EV1 | `casino.md` C1, C2, C13; `events.md` E34 | U: entry draws `Roll(10)` once; a weekday draws no casino chance; "no" at the leaving question returns to the menu with the same tries. R: the window and menu | `remake/domain/src/casino.rs` (new), `remake/app/src/casino.rs` (new), `remake/app/src/daily_events.rs`, `remake/*/tests/**` | — |
| ST5 | First-week recording on a seed whose birthday falls on 2 to 7 January (found with the M2 game-start model, draws 75 and 76), from the main screen of 1-Jan-2000 to about 8-Jan-2000; `memdump` rows for cash, BC, oil, land, hospital days, the date and the key counter; `expect.tsv`; the measured run time | ST4 | `test-strategy.md` § 2; `checklist.md` § Not counted | Two runs alone on a quiet host give identical dumps; the birthday's restaurant visit and the boxes after its music are in the dumps at the key counts the script predicts; the run time is recorded in `meta.txt` | `spec/stand/runs/events-week-<seed>/**` (new) | — |
| HS3 | Year-end scores written: `save` on the high-score port and the remake's UTF-8 score file with its read-back (R15, R29), wired in the composition root; the quit and one-player bankruptcy paths that insert and show (R26 Q3); `ScreenWipe`'s ungated tone | HS2 | `high-scores.md` 16, faults 3, 4; `turn-calendar.md` 16.2, 19; R15, R29; `ScreenWipe` `0DB6:4540`-`4552` | U: a table written and read back is equal, Ukrainian names included; an original `COMERSnn.REC` is still read; the file for `year_number − 1`; a write failure is reported, not a panic; game end in the first year shows the 256 tables (fault 3); `Sound(2000)`, `Delay(3)`, `NoSound` after the one-player bankruptcy and the all-out end, ungated | `remake/app/src/ports/high_scores.rs`, `remake/adapter-highscores/**`, `remake/app/src/high_scores.rs`, `remake/app/src/quit.rs`, `remake/app/src/bankruptcy.rs`, `remake/komersant/src/**`, `remake/*/tests/**`; `spec/formats.md`, `spec/departures.md`, `docs/architecture.md` § 4, § 6 | KOM-134 (write items, the port, the architecture lines); KOM-149 Q1 (old score names) |

### Wave 3 — the mafia, the bets, the year recording

| id | goal | depends | rules | tests | approved writes | absorbs |
|---|---|---|---|---|---|---|
| MF1 | Mafia and ransom: M2 to M6 at E8's place and M8 to M10 at E33's; the month end charges the share and the detective's fee from real state, with the detective's name as the fee box's title | EV1, RS2 | `mafia.md` M1–M10, OQ1; `taxes.md` 3; `events.md` E8, E33 | U: M3's draws for a free and a paid detective; M4's repeated report ends the chain with no box; M5 on the seventh new report in the same call; the fee survives M5 (OQ1); M8 draws between its two flag tests, every day while `wife_lost` is 0; a refused ransom sets both flags; a month end with a hired detective shows the fee box | `remake/domain/src/mafia.rs` (new), `remake/app/src/daily_events.rs`, `remake/app/src/month_end.rs`, `remake/*/tests/**` | KOM-161 DetectiveFee routing and SPEC 3 |
| RC2 ‡ | Racetrack bet, race and result, with the race's animation and tones | RC1, KOM-158 | `races.md` RC3–RC8, faults F1–F3 | U: a bet equal to the cash is refused with no box (F2); no way out at or below 1.0 (F3, R22 item 3); the sweep's draws; a higher lane wins a shared last sweep (F1); `play_time_origin` gains the race time; the start tone (`0DB6:2620`-`2637`), the lap tone with only `Sound` gated, and the lane tones with `Delay` and `NoSound` always run. R: a race frame | `remake/domain/src/races.rs`, `remake/app/src/racetrack.rs`, `remake/*/tests/**`; `spec/races.md`, `spec/departures.md`, `spec/glossary.md` | KOM-70 races part (soft lock entry, odds and bet rows, wrapping); KOM-159 r3 note |
| CS2 ‡ | Slot machine: `AskBet`, `ShowBalance`, reels, spin with its decoration draws, payout, result, with their sounds | CS1, KOM-158 | `casino.md` C3–C8, faults CF2, CF3 | U: a bet equal to the cash is taken (CF2); with negative cash no bet passes (CF3, R22 item 3); a spin draws `Random(300)`, `Random(n div 2)`, `Random(a div 2)` and the step pairs; each payout row of C7; zero cash ends the visit; the reel ticks (`0DB6:3742`-`3773`), the win tune (`0DB6:38F0`-`3976`) and the loss siren (`0DB6:3851`-`388F`) with their gates. R: the reels | `remake/domain/src/casino.rs`, `remake/app/src/casino.rs`, `remake/*/tests/**`; `spec/casino.md`, `spec/glossary.md` | KOM-159 r2 SPEC 28; KOM-70 casino part |
| ST6 | The year recording: seed `78563412` from the main screen of 1-Jan-2000 to 2-Jan-2001, with the neutral key, `0` at the racetrack, Esc then `1` at the casino, `1` (pay) at the ransom, and "no" to every other question; `memdump` rows as ST5; `expect.tsv`; the list of arms that fire, by date | ST5 | `test-strategy.md` § 2; `checklist.md` § Not counted | Two runs alone on a quiet host give identical dumps; every `expect.tsv` row is transcribed from a screen or a dump | `spec/stand/runs/events-year-78563412/**` (new), `spec/checklist.md` § Not counted | — |

### Wave 4 — the roulette, the seed finder, the year's golden stages

| id | goal | depends | rules | tests | approved writes | absorbs |
|---|---|---|---|---|---|---|
| CS3 ‡ | Roulette: board, bet kinds, number entry, spin and payout, with their sounds | CS2 | `casino.md` C9–C12, fault CF1; R36 addendum | U: the black set; ball 0 wins «Чет»; the clock moves the wrong way (CF1); a closing F2 (or 2) after a slot result opens the roulette; the ball ticks (`0DB6:3D3E`-`3D57`) and the ungated 2000 Hz tone. R: the board | `remake/domain/src/casino.rs`, `remake/app/src/casino.rs`, `remake/*/tests/**` | — |
| SF1 | Seed finder: steps game start and the chain over candidate seeds until a named arm fires within a stated number of days | EV1–EV6, RS2, MF1, RC1, CS1, ST6 | `test-strategy.md` § 2.1; `checklist.md` § Not counted (method) | U: for seed `12345678h` it predicts the first arm that ST6 recorded, on its day | `remake/komersant/examples/seedfind.rs` (new), `remake/komersant/tests/**` | — |
| GD1 | Golden stages on the first-week and year recordings: the first-week birthday visit, the first event day (2-Jan-2000), the first charged month end (into February), 1-Jul-2000 and 31-Dec-2000 | ST5, ST6, EV1–EV6, RS2, MF1, RC1, CS1 | `test-strategy.md` § 2.5 | G: the stages pass, with the `mem` rows; the M2 stages still pass | `remake/komersant/tests/golden.rs`, `remake/komersant/tests/support/**` | — |

### Wave 5 — the year end, the targeted recordings

| id | goal | depends | rules | tests | approved writes | absorbs |
|---|---|---|---|---|---|---|
| GD2 | Golden stage across the year end into 2-Jan-2001 | GD1, HS2, HS3 | `turn-calendar.md` 16; `high-scores.md` 15 | G: the stage passes, the table's key included | `remake/komersant/tests/golden.rs` | — |
| ST7 | Targeted recordings of the rare arms, one each, from SF1's seeds: relative dies, bank failure, banknote decree, oil shock, parcel, phone call with a deal | SF1 | `test-strategy.md` § 2; `checklist.md` § Not counted | Each run twice alone gives identical dumps; the target fires on the predicted day, or the run records that it did not | `spec/stand/runs/events-*/**` (new), `spec/checklist.md` | — |
| ST8 | Targeted recordings of the reached capabilities: the mafia from ransom to freedom, the restaurant's stranger with stolen oil, a race with a bet, the slot machine, the roulette | SF1 | as ST7 | as ST7 | as ST7 | — |

### Wave 6 — the targeted golden stages

| id | goal | depends | rules | tests | approved writes | absorbs |
|---|---|---|---|---|---|---|
| GD3 | Golden stages on ST7's and ST8's recordings | ST7, ST8, RC2, CS3 | `test-strategy.md` § 2.5 | G: every stage passes | `remake/komersant/tests/golden.rs` | — |

**Count: 25 new tasks** (wave 1: 4, wave 2: 10, wave 3: 4, wave 4: 3, wave 5: 3, wave 6: 1), plus the existing KOM-158 in
wave 1. Under the owner's answers: Q2 (b) removes HS2, HS3, GD2 (22); Q3 (a) removes SF1, ST7, ST8, GD3 (21); Q1 (b) removes
RC2, CS2, CS3 and the bet targets of ST8 (22). All three together: 15.

**Critical path:** ST4 → ST5 → ST6 → SF1 → ST7 → GD3, and EV1 → RS2 → MF1 → SF1 → ST7 → GD3, both **6 agent-days**. Next:
ST4 → ST5 → ST6 → GD1 → GD2 and EV1 → RS2 → MF1 → GD1 → GD2 end on day 5; KOM-158 → CS2 → CS3 and EV1 → CS1 → CS2 → CS3
end on day 4. Without Q3's tasks the path is 5 days. Total work is 26 agent-days with KOM-158.

**Calendar estimate, stand time included.** At two or three tasks in flight, as the usage limit allowed in M2, the 26
agent-days take about 9 to 13 working days. The stand adds three exclusive windows (§ 6): with the key feed, about 1 hour after
wave 2 (ST5), about 2 hours in wave 3 (ST6) and about 6 hours in wave 5 (ST7, ST8), each placed overnight or between waves, so
they add about 1 calendar day. With the fallback (hold directive at pace 10), the windows are about 1, 11 and 23 hours plus
re-runs, about 4 nights. **M3 is about 10 to 14 calendar days with the feed, 12 to 16 with the fallback.** These are reasoned
figures; ST5 measures the first real one, and the coordinator re-states them after it.

**Shared files.** Every arm task adds to `remake/domain/src/events.rs` and `remake/app/src/daily_events.rs`, in listing order,
and every ‡ task to `presenter.rs` and `draw.rs`, so whichever merges second rebases. Each arm task inserts its arms at their
place in the chain; an arm not yet built is a gap in the chain, so no golden stage runs over an event day until every arm task
is merged (§ 3.2). Main may play an incomplete chain between waves, as it played the skeleton.

**Traceability.** M3 S1: EV1–EV6, RS2 (E4, E5, E25), MF1 (E8, E33), RC1 and CS1 (E34) · S2: MF1 · S3: RS1, RS2 (EV4 for the
police and the court) · S4: RC1, RC2, CS1–CS3, KOM-158 · S5: ST4–ST6, GD1 (and SF1, ST7, ST8, GD3 under Q3) · S6: HS2, HS3,
GD2 (under Q2). No task adds a criterion.

## 5 · What the golden replays reach, and the stand time each needs

A day passes on the stand only at a key read (VCLOCK, R19): every 2 s of virtual time at the start speed, 37 hundredths per key,
so about 5.4 keys a day and about 2,000 keys a year; about half with Home, which only the key feed (or AUTOTYPE, if it knows
Home) can type. Machine times below are reasoned, not measured: with the feed a run is bounded by the game's own real-time waits
(box clicks of 2 ms, month beeps, a restaurant visit of up to about 2 minutes, a race of about a minute); with the fallback it
is the key count times the pace (10 s, the only pace confirmed so far).

| after | replays reach | stand runs | machine time, feed / fallback |
|---|---|---|---|
| today | 1-Jan-2000 (day 1); M2's stages | — | — |
| wave 1 | unchanged; the chain's frame and four arms have unit tests only | ST4's unit tests only | — |
| wave 2 | unchanged in golden | ST5: the first week on a first-week-birthday seed (about 40 keys), twice | under 1 h / about 15 min a run plus re-runs: about 1 h either way |
| wave 3 | unchanged in golden | ST6: the year, about 2,000 keys, twice | about 1 h a run, 2 h / about 5.5 h a run, 11 h plus one re-run per long wait found |
| wave 4 (GD1) | the first-week birthday, 2-Jan-2000, the first charged month end into February, 1-Jul-2000, 31-Dec-2000 | — | — |
| wave 5 (GD2, Q2) | the first year end into 2-Jan-2001, with the score table | ST7 and ST8 (Q3): 11 targets, twice each; ten fire within about a month, the mafia cycle may need most of a year | about 6 h / about 12 h, plus about 11 h for the two mafia runs, split across nights |
| wave 6 (GD3, Q3) | the rare arms, the mafia cycle, the stranger's oil, a race bet, the slot machine and the roulette, each on its own seed | — | — |

## 6 · Process and stand windows

As `docs/rules/build-process.md`, R22 item 4, R23 and R31: every code task posts a design note and gets two-lens rounds, each
lens a separate reviewer. ST5 to ST8 change only recordings and docs: one round, one lens, separate reviewer (R22 item 4, R23).
ST4 is code (VCLOCK and the stand): two lenses. QA records the runs. A hunt runs every 3 merges (R9). Commits use the role
identities (R20). Faults of the original stay reproduced (R18, R22 item 3). A follow-up a player could notice is fixed before
the next task starts; every other follow-up goes to the backlog (R30, R37).

**Stand windows.** A recording needs a quiet host: one stand run and nothing heavy (`build-process.md` § Stand). So no
recording runs while any other agent builds or tests on this Mac. The coordinator opens a window when no task is in flight:
after wave 2's code tasks for ST5, during wave 3 once MF1, RC2 and CS2 are in review (reviews read; they do not build) or
overnight for ST6, and overnight for ST7 and ST8. A run that does not fit its window is split at a target. ST4's own unit tests
run like any other task's.

## 7 · Risks

- **Spec errors past day 1.** Nothing after 1-Jan-2000 has been compared with the original. The first charged month end
  (February), the interest and maturities in later months and every arm meet the original for the first time in GD1. Each
  mismatch becomes a spec fix before the code, and none is in the count. Expect some.
- **The key feed (sensitivity point).** Golden reach past the first birthday, GD1's 31-Dec stage, GD2 and S6.3 depend on it or
  its fallback (§ 3.3). If a drain loop is missed, a key is lost there and the run shows it as a key-count mismatch; ST4's
  listing test exists to catch that first.
- **Machine time.** The hours in § 5 are reasoned. If ST5 measures more, the windows grow and the coordinator re-states the
  calendar before ST6.
- **Real48 grouping.** Many arms compute with more than one Real48 operation (for example E11, E13, E16, E27, E31, E32, M3, M8,
  R5, R6). The grouping pin is a test practice of every task (§ 4) and a check for the lenses.
- **Task size.** The ‡ tasks now draw their screens, so RS1, RC2 and CS2 may run past a day; the coordinator splits them under
  R31 when a design note shows it.
- **Soft locks reach play.** With RC2 and CS2 the racetrack and casino soft locks (`races.md` F3, `casino.md` CF3) can hang a
  game, as in the original. R22 item 3 keeps them until the fault review after migration.
- **Repository size.** With one dump per key count a year is about 8 MB of screens; ST6 keeps the dumps its `expect.tsv` cites
  and states the rule it used.
- **Cost.** 26 tasks with two separate lenses each, about 9 hunts, and stand windows that stop the machine.

## 8 · The spec's open questions on events, and how each is settled

None needs an owner ruling: each is settled by the listing (Value 1, R18) or by a recording.

| question | settled by | how |
|---|---|---|
| `events.md` OQ1: `play_time_origin += 3` after the bomb | EV5 | reproduced as listed at `05D0:4060`; ST7's parcel recording dumps `DS:4552` (Q3) |
| `events.md` OQ2: the tax rate's byte | EV2 | `taxes.md` rule 11 already states the wrap; EV2 tests it. Reasoned, source-backed |
| `events.md` OQ3: the court costs read an overwritten offer price | EV4 | reproduced; a test makes a second offer before the verdict. Stays reasoned: a recording would need two stranger offers |
| `events.md` OQ4, `mafia.md` OQ3, `races.md` OQ3, `casino.md` OQ1: glossary rows (BC, detective, odds, stake) | EV1, MF1, RC2, CS2 | rows added by the task that first uses the term; how to cite a term held only in a DS string is a technical question the coordinator decides at EV1's design note (R31) |
| `mafia.md` OQ1: the fee survives freedom | MF1 | reproduced, tested |
| `mafia.md` OQ2: how long the mafia cycle takes | ST8 (Q3) | the mafia recording shows one cycle; no rule depends on it |
| `comcase-cmr.md` rule 2: the second colour draw's bound (review N4) | RS1 | `Random(colour)` with `colour = (colour_phase + semitone) mod 10`, 7 as 13; rule 2 corrected |
| `restaurant.md` C1–C3 (KOM-39): `comcase-cmr.md` disagrees with the listing | RS1 | the listing wins; RS1 corrects `comcase-cmr.md` |
| `restaurant.md` O2: the visit clears `court_timer` | RS2 | reproduced |
| `races.md` OQ1, OQ2; `casino.md` OQ2, OQ3 | — | no rule depends on them; they stay open |

## 9 · KOM-158 and the backlog

- **KOM-158** (a line read saves its own re-entry point) is already an M3 issue that must be Done before any second
  typed-amount screen (`tracker/issues/INDEX.md` § M3). In this plan those screens are the race bet (`0DB6:252A`), `AskBet`
  (`0DB6:2E11`) and the roulette number (`0DB6:3CAD`), so RC2 and CS2 depend on it, and CS3 through CS2. It runs in wave 1 and
  has slack to day 2. Under Q1 (b) it leaves M3 with the bets.
- **Absorbed** (each item is done in that task's PR; the rest of the issue stays): KOM-70 (EV1, RC2, CS2), KOM-39's owner
  comment (RS1), KOM-62's INT 16h test and stale line (ST4), KOM-78 round 1 SPEC 12 (EV1), round 2 SPEC 29–34 (RS2),
  KOM-134 (HS2, HS3), KOM-149 Q1 (HS3), KOM-159 r2 SPEC 3, SPEC 4, SPEC 28, the r3 note and the `music: None` nit (RS1, EV5,
  EV6, CS2, RC2), KOM-161's DetectiveFee routing and SPEC 3 (MF1). Each absorbing task's approved writes cover its items.
- **Everything else stays backlog** under R30 and is worked between M3 tasks, as now. KOM-161's other items and KOM-159's
  other items stay where they are.

## 10 · Questions for the owner

**Q1.**
- **Question:** Do you approve the M3 stories in `tracker/milestones/M3.md` and the 25 tasks of § 4, adjusted by your answers to
  Q2, Q3 and Q5?
- **Why it blocks:** nothing is filed or built before Gate 1.
- **Options:** (a) approve as written; (b) approve, but move the bets (RC2, CS2, CS3, and ST8's bet targets) to a later milestone:
  3 tasks fewer, and until then the racetrack and the casino open and let the player leave but take no bet; (c) send back.
- **Recommendation:** (a). The bets are three tasks, KOM-158 is needed for them anyway, and a racetrack that takes no bet is
  what a player would notice first. The CTO then files exactly the approved list as issues from KOM-162 on, in wave order.

**Q2.**
- **Question:** Should M3 take a game through its first year end, which needs the high-score insert, the table display and the
  file write that R26 skipped for the skeleton?
- **Why it blocks:** without them no replay can cross 31-Dec-2000, because the original waits for a key on the table; it
  decides HS2, HS3 and GD2.
- **Options:** (a) yes, all three tasks (+3 tasks, no extra stand time: ST6 already records into 2001); (b) no, M3 stops at
  31-Dec-2000 and R26's skip stays; (c) insert and display only, the write later (+2 tasks; a player's year score is lost when
  the game ends).
- **Recommendation:** (a). The year end is where every M3 capability's money meets the score, a player sees it in every game
  that lasts a year, and the write is one task.

**Q3.**
- **Question:** Should M3 record targeted stand runs for the rare arms and the visits' games, chosen by a seed finder?
- **Why it blocks:** it decides SF1, ST7, ST8 and GD3, about 6 machine hours, and the critical path (6 days with them, 5
  without).
- **Options:** (a) no, the year recording only: the arms that fire in it are golden-tested, the rest unit-tested; (b) yes,
  11 targeted runs (+4 tasks, +1 agent-day on the path, about 6 machine hours with the key feed, about 23 with the fallback);
  (c) one recording for every arm (about 35 runs; about +6 tasks, about 20 machine hours with the feed).
- **Recommendation:** (b). The rare arms carry the most arithmetic (bank failure, banknote decree, phone deal, ransom), and
  without (b) the race bet, the slot machine and the roulette are never compared with the original at all.

**Q4.**
- **Question:** Will you play the build after wave 2, when the chain, the restaurant and the visits' doors are in and drawn,
  as well as before the M3 gate?
- **Why it blocks:** M2's first lesson was that your play found what the reviews did not (`M2-report.md` § 5); a play after
  wave 2 finds play-visible faults while the later tasks can still absorb them.
- **Options:** (a) yes, after wave 2 and before the gate; (b) only before the gate.
- **Recommendation:** (a).

**Q5.**
- **Question:** May VCLOCK feed the scripted keys to the original itself, answering "no key waiting" only where the original
  throws away keys typed ahead, so that the stand never types a key during a long wait?
- **Why it blocks:** without it or the fallback, no recording passes the first birthday's restaurant music; it decides how ST4
  is built and how many machine hours M3 needs. R19 ruled the virtual clock "changes only how the stand feeds the original,
  not the game", and this extends what VCLOCK does.
- **Options:** (a) yes, the key feed (about 9 machine hours in M3); (b) no, the hold directive at pace 10 (about 35 machine
  hours, plus a full re-run for each long wait a recording finds); (c) no long recordings: M3's golden stages stop before the
  first birthday on each seed.
- **Recommendation:** (a). It models a player who types only when asked, which is what the recordings already assume, and it
  removes the typing pace from every later recording too.

— CTO agent

## Architect review (R23), revision 1

**Reviewed:** revision 1 of this record and `tracker/milestones/M3.md`, both at 5b781fc, against `spec/events.md`,
`restaurant.md`, `comcase-cmr.md`, `mafia.md`, `races.md`, `casino.md`, `high-scores.md`, `turn-calendar.md`, `checklist.md`,
`departures.md` § Digit keys, `docs/test-strategy.md`, `docs/rules/build-process.md` § Stand, `tracker/rulings.md` (R18 to R37),
`tracker/reports/M2-report.md` § 5, `tracker/issues/INDEX.md` and the issues absorbed in § 9, and the tree at 5b781fc
(`remake/app/src/ports/presenter.rs`, `remake/app/src/main_screen.rs`, `remake/adapter-terminal/src/draw.rs`). Listing facts
were read from the committed `re/asm/05d0.asm` and `re/asm/0db6.asm` (linear addresses in parentheses); `tools/regen.sh` was
not run. Nothing that starts the game or the stand was run.

**Verdict: revision 2 first.** Four blocking points (B1 to B4) and ten non-blocking items (N1 to N10). The recommendation of
§ 3.1, option (a), is right; the blocking points are about what the plan leaves out and what it costs, not about that choice.

### Blocking

**B1. Risk (blocking): no task may write the screens, so the new capabilities cannot be seen in the game.**
- *Source:* every new screen is a `View` variant in `remake/app/src/ports/presenter.rs` (today: `MessageBox`, `MainScreen`,
  `Panel`, the chart views, `BankTable`, `LineAgain`), drawn by `remake/adapter-terminal/src/draw.rs`. In M2 one task, TU1
  (KOM-110), wrote the terminal adapter and the composition root, and its approved writes had to be widened to the ports
  (KOM-110 M1 and Q1). M3 stories S2 to S4 and S6 are player stories; M3's goal says the player sees the whole of what
  happens; Q4 asks the owner to play after wave 2; and M2's first lesson is to play early (`M2-report.md` § 5).
- *Failure:* no task in § 4 lists `remake/app/src/ports/**`, `remake/adapter-terminal/**` or `remake/komersant/src/**`
  (`grep -n "adapter-terminal\|ports/\|komersant/src" tracker/decisions/DR-3.md` finds none). Take RC1: the racetrack field
  (window 3,5,77,21, four lanes, the odds) needs a view and its drawing; RC1 may write only `domain/src/races.rs`,
  `app/src/racetrack.rs`, `app/src/daily_events.rs` and tests. The same holds for the phone's keypad window (EV6), the
  Color Music window and its coloured spots (RS1), the race animation (RC2), the casino window, reels and roulette board (CS1
  to CS3) and the score table (HS2). HS3 cannot add `save` to the load-only `HighScoreRepository` port (KOM-134 r1 SPEC 5).
  The unit and golden tests can all pass while the owner, playing after wave 2, sees no racetrack and no restaurant.
- *Correction:* give each task that adds a screen the port file and the terminal drawing of its own views in its approved
  writes (as KOM-158 already writes `draw.rs`), and HS3 the port and the composition root; or add one terminal task per wave.
  Say which in § 4 and recount.

**B2. Risk (blocking): the stage and seed-finder dependencies count only the arms that fire, but every arm the chain
reaches draws, fired or not.**
- *Source:* `events.md` § Random draws ("only for checks that are reached, and every check draws its chance"). In the
  listing, E20 draws `Roll(5)` before any test of the visit count (lin 08C1E-08C3C), E33's ransom check draws its `U` every
  day while `wife_lost` is 0 (lin 0A8DA-0A90F, `mafia.md` M8), and E34 draws the racetrack's `U` on every day it is reached
  (lin 0AAEE-0AB01).
- *Failure:* § 3.2 lets the coordinator narrow GD1's dependencies to the arms ST5 shows firing, and § 4 "Shared files"
  says a stage is safe where no unbuilt arm fires. On 2-Jan-2000 with seed `78563412`, if nothing fires, the original still
  draws E25's `U` (RS2), E33's `U` (MF1) and E34's `U` (RC1). A GD1 started without RS2, MF1 or RC1 desyncs on its first
  event day. SF1 has the same gap: it depends on EV2 to EV6, MF1 and RS2 but not on RC1 and CS1 (E34's draws), and its test
  needs ST5's recording but it does not depend on ST5.
- *Correction:* GD1 and SF1 depend on every arm task (EV2 to EV6, RS2, MF1, RC1, CS1); SF1 also on ST5. Drop the narrowing
  rule of § 3.2, or narrow only by arm tasks whose trigger draws another task already builds. The critical path does not
  move: GD1 and SF1 still start on day 4, after MF1.

**B3. Risk (blocking): the stand's machine time is not in the plan, and Q3's cost leaves it out.**
- *Source:* `build-process.md` § Stand: the pace is 0.5 to 10 s, every recorded run so far uses `pace 10` (all thirteen
  `spec/stand/runs/*/run.in`), the dump-to-key rule is confirmed only at 10 s (`test-strategy.md` § 2.3), identical dumps
  need a quiet host with one stand run and nothing heavy, and the stand's key names include no `home`.
- *Failure (reasoned):* a day passes every 2 s of VCLOCK time, 37 hundredths per key read, so about 5.4 keys a day and
  about 2,000 keys a year. The lower figure of § 5 (1,000) needs Home, which the stand cannot type, and Tab is Home only in
  the remake (`departures.md` § Digit keys). At 10 s a key, one ST5 run is about 5.5 hours, two runs about 11, and each
  hold found by a run (§ 3.3: the place of a long wait is known only after a recording) costs another full-length re-run.
  ST6's eleven targets, each run twice from the start of the game to its target day, add many more hours; a mafia cycle
  from ransom to freedom can take most of a game year (`mafia.md` OQ2). Through all of it no other task may build or test
  on this Mac, while § 4 puts ST4 beside four wave-1 tasks and ST5 beside nine wave-2 tasks. Neither ST5 nor ST6 is one
  agent-day. The critical path (6 agent-days), "8 to 12 calendar days", and Q3's "+3 tasks, +1 day" all omit these hours,
  so the owner would answer Q3 on a cost that is short by a large factor.
- *Correction:* ST4 measures the fastest pace that keeps two runs identical and adds `home` to the stand's keys if it
  works in the original; the record states each recording's hours at that pace, puts stand runs in windows when nothing
  else runs (for example overnight), splits ST5 and ST6 where a run cannot fit one window, and restates Q3's cost in
  machine hours as well as tasks.

**B4. Risk (blocking): the long-wait fallback of § 3.3 cannot be used, and ST4 can pass without meeting a long wait.**
- *Source:* `build-process.md` § Stand (pace at most 10 s, the AUTOTYPE cap); `restaurant.md` R4 (block 1 plays 60 to 180
  notes); `comcase-cmr.md` (790 notes in about 80.7 s, so about 0.1 s a note); `events.md` E32 step 3 (up to 9 rings of 3
  s); `turn-calendar.md` "Game start" (every game draws a birthday, so every seed has a restaurant visit in every year).
- *Failure:* option (b) of § 3.3 slows the run to the longest wait, but no pace above 10 s exists while block 1 alone
  waits about 6 to 18 s and the phone up to 27 s; option (c) cannot avoid the birthday visit on any seed. So if the hold
  does not work, no recording reaches 31-Dec-2000 and the 31-Dec stage of GD1, GD2 and S6.3 all fail; § 7's risk line
  ("needs option (b) ... and takes hours") names a fallback that does not exist. And ST4's Done-when is a stub test plus a
  first-week recording on a seed whose first week most likely has no long wait (birthday 14 December), so the hold first
  meets a real wait inside ST5, in wave 2.
- *Correction:* ST4 records its first week on a seed whose birthday falls in the first week (the M2 game-start model gives
  the birthday from draws 75 and 76 with no new code), so the hold is shown working across the restaurant music before ST5
  starts. § 3.3 and § 7 name a fallback that exists, or say that none does and that Q2 and S5.2's 31-Dec stage depend on
  the hold.

### Non-blocking

- **N1. issue (non-blocking): the count of 31 checks and S1's traceability.** E4 to E34 are 31 entries, but E8 is five
  checks (`mafia.md` M2 to M6). EV1 to EV6 build 22 of the 31 entries; E4, E5 and E25 are RS2's, E8 and E33 MF1's, E34
  RC1's and CS1's. S1.1 (every check runs in order) is met only with those tasks, while § 4's traceability gives S1 to EV1
  to EV6 alone. Add RS2, MF1, RC1 and CS1 to S1.
- **N2. issue (non-blocking): the birthday is certain unless the player is in hospital that day.** E4 has no draw and calls
  the visit (lin 076DD-0771B), but tick step 4.8 skips the chain while `hospital_days_left[p] > 0`. Say "certain unless in
  hospital on 14 December".
- **N3. Nit:** the mafia is not called; E8 and E33 are inline in `DailyEvents`. The restaurant also calls `Bankruptcy` (R7).
- **N4. issue (non-blocking): RS1's draw-order test names the wrong bound.** `PlayMusicStep` rewrites `DS:3CDB` before its
  draws: `colour_phase` (`DS:4696`) steps by one and wraps at 16, then `DS:3CDB := (colour_phase + semitone) mod 10`, and 7
  becomes 13 (lin 131BB-13216). So the second draw is `Random(colour)`, not `Random(semitone)`, and `Random(0)` happens.
  `comcase-cmr.md` rule 2 does not say this. RS1 should carry `colour_phase` as state, test a note whose colour is 0 and
  one whose colour is 7, and fix rule 2; RS2 clears the phase at each visit (`restaurant.md` R2). The 4 to 408 count holds
  (lin 1325C-132BA: `3CDD div 8` passes, four draws a pass).
- **N5. issue (non-blocking): (b) and (c) of § 3.1.** (b) is a gameplay change at its end state, and it stops every replay at
  the first birthday. (c) is a change only if M3 closes without the bets: nothing ships (R24), and § 4 already lets main play
  an incomplete chain between waves. So what (c) really trades is M3's size, 24 tasks against M2's 21, with M2's third
  lesson on process cost. (a) is still the right recommendation, because RC1 and CS1 give replays the doors and KOM-158 is
  needed anyway. Q1 could name the other option plainly: the bets (RC2, CS2, CS3) in a later milestone.
- **N6. issue (non-blocking): ST5's neutral answers.** At the casino's leaving question any key but `1` or `Y` returns to the
  menu (`casino.md` C13), so Esc then "no" never leaves. The ransom's "no" starts the mafia (M9, then M2), so GD1 will need
  MF1 in practice (see B2). Give ST5 the casino answer `1`, and name the main-screen key that is neutral in both games (a
  digit is a command in the remake, R36).
- **N7. issue (non-blocking): unassigned sound and key sites.** The main loop's Del toggle (0000:5BBA-5BCB) is still ignored
  (`handle_key` in `main_screen.rs`), so with M3's music and sirens a player cannot switch the sound off in play; HS2 edits
  `handle_key` for F8 and could take it. `ScreenWipe`'s ungated `Sound(2000)`, `Delay(3)`, `NoSound` (0DB6:4540-4552) after
  the one-player bankruptcy and the all-out end has no task; HS3 edits those paths. The casino and race sites of the
  PR-143 list (slot reel ticks 0DB6:3742-3773, the win tune 0DB6:38F0-3976, roulette ticks 0DB6:3D3E-3D57 and the ungated
  2000 Hz, race start 0DB6:2620-2637, the lap and lane tones) are in no test of RC2, CS2 or CS3, and PR files are history
  (KOM-159 r2 SPEC 4 says so for the events).
- **N8. issue (non-blocking): absorbed items outside their task's writes.** KOM-78 r2 SPEC 29 to 34 include the 80 to 105
  ranges of `car.md` O3 and `estate.md` O2 and the parcel-bomb note; RS2 may write only `spec/restaurant.md`. KOM-159 r2 SPEC
  3 targets `spec/departures.md` § Music file; RS1's writes do not include it. KOM-134's write items include
  `docs/architecture.md` § 4 and § 6 (see B1 for the port). Either widen those writes or leave those parts in the backlog.
  Checked and placed well: KOM-158 before RC2 and CS2, KOM-161's DetectiveFee routing in MF1, KOM-70's events part in EV1,
  KOM-39's owner comment in RS1, KOM-149 Q1 in HS3, KOM-159 r2 SPEC 4, SPEC 28 and the r3 note in EV5, EV6, CS2 and RC2.
- **N9. issue (non-blocking): RS2's tests omit R7.** A bill that leaves cash below 0 calls `Bankruptcy` inside the chain; in
  a one-player game that can end the game there. The goal names it; no test does.
- **N10. Nit:** S5 is the owner's story, not a player's. That is fine for a replay story; say so, as M2 did.

### Checked and sound (12)

1. The task count: 23 new tasks (4, 10, 3, 3, 2, 1 by wave), 20 without Q2's or Q3's tasks, 17 without both; 24 agent-days
   with KOM-158.
2. The critical path, recomputed from § 4's dependencies: EV1, RS2, MF1, SF1, ST6, GD3 is 6 agent-days; KOM-158 to GD3 and
   CS1 to CS3 end on day 4; ST4, ST5, GD1, GD2 on day 5; 5 days without Q3. With B2's dependencies it is still 6. These are
   agent-days only (B3).
3. KOM-158's placement: its list of typed-amount sites includes 0DB6:252A, 2E11 and 3CAD, so RC2 and CS2 depend on it and CS3
   through CS2; it has slack to day 2.
4. 4 to 408 draws a note: `3CDD` is 13 to 819 for the shipped file (`comcase-cmr.md`), and the loop makes `3CDD div 8` passes
   of four draws (lin 1325C-132BA). See N4 for the second bound.
5. The 14-December birthday on seed `12345678h`: draws 75 and 76 (`turn-calendar.md` "Game start", `checklist.md` state
   table), and E4 compares month and day with no draw and calls `RestaurantVisit` (lin 076DD-0771B).
6. E34: the racetrack's `U` is drawn on every reach and ends the chain; the casino tests `weekday > 5` before its `U`
   (lin 0AAEE-0AB57). The racetrack fires in about half of all years (0.002 a day) as § 3.1 says.
7. The year end: with `year_number > 0` it inserts, shows the table and waits for a key (`high-scores.md` 15, 20), and the
   first such year end is 2000 into 2001, so Q2's reason holds.
8. The rulings cited: R18 and R22 item 3 (faults and soft locks kept), R22 item 4 (music position as game state), R23, R26
   (the skip), R30 and R37 (play-visible follow-ups first), R34, R36 with its roulette addendum. The casino's digit labels
   are already in the catalogue (`str_0db6_320b`, `3329`, `3352`, `337b`, `344c`), so the new screens need no new R36 text.
9. The quotation of DR-2 § 4 wave 6 and of the comment at `main_screen.rs:143`.
10. Each story's Done-when can be failed by a test (S1 to S6), apart from player visibility (B1).
11. Each owner question has options and a recommendation; Q2 and Q4 are neutral. Q3's cost is short (B3); no question is
    missing once B3 restates Q3 and N5 is offered in Q1.
12. The open questions of § 8: each is settled by a task or left open with no rule depending on it, and none needs a ruling.

### Sensitivity and tradeoff points

- **Sensitivity point: the hold (ST4).** Golden reach past 14 December, the 31-Dec stage, GD2 and S6.3 all depend on it (B4).
- **Sensitivity point: the stand's pace.** Machine hours scale with it, and key loss rises as it falls (B3).
- **Tradeoff point: Q3 (b).** It buys golden coverage of the rare arms and of the bets, and spends exclusive machine hours,
  that is calendar time. The record spends the time without counting it.
- **Tradeoff point: § 3.1 (a).** It buys faithfulness and replay continuity, and spends milestone size and process cost.

### Not covered

`tools/regen.sh` was not run (the committed listing was read). No stand or game was run, so the hour figures in B3 and
B4 are reasoned from the pace, the VCLOCK step and the note lengths. `organization-rules`, `standards` and
`docs/architecture.md` were not read in full. The issues of the M1 backlog that § 9 does not name were not read.

— Architect agent

## Response to architect review — revision 2 — 2026-11-24

- **B1:** accepted. Every task that adds a screen carries the ‡ mark: it writes its `View` variants in
  `remake/app/src/ports/presenter.rs`, their drawing in `remake/adapter-terminal/src/**`, and a render test (§ 4 preamble). The ‡
  tasks are EV1, EV6, RS1, RC1, RC2, CS1, CS2, CS3 and HS2. HS3 writes `remake/app/src/ports/high_scores.rs` (`save`),
  `remake/komersant/src/**` and `docs/architecture.md` § 4, § 6. RS1 also writes `remake/komersant/src/**` for the music
  wiring. One terminal task per wave was the other option; it was not taken, because it would put every screen of a wave behind
  one task and delay the owner's play after wave 2. § 7 adds the task-size risk this creates.
- **B2:** accepted. § 3.2 is rewritten: every arm the chain reaches draws, so GD1 and SF1 depend on every arm task (EV1–EV6, RS2,
  MF1, RC1, CS1), and SF1 also on the year recording (ST6). The narrowing rule is gone. The critical path is still 6 agent-days.
- **B3:** accepted. § 3.3 now recommends a key feed in VCLOCK (option (a)), which removes the typing pace, makes Home typeable as
  a scan code, and states each dump's key count as a fact; the hold directive is the fallback. § 5 gives each recording's
  machine time, with the feed and with the fallback, as reasoned bounds; § 6 places the stand windows when nothing else runs;
  ST6 (the year) and ST7/ST8 (the targets) are split so each fits a window. Q3 states its cost in machine hours, and the
  calendar estimate includes the stand (§ 4). A new owner question, Q5, asks for the feed, because it extends what R19 ruled.
  ST4's measured pace is replaced by ST5's measured run time, since the feed has no pace.
- **B4:** accepted. The fallback of revision 1 (a slower pace) does not exist, and § 3.3 and § 7 now say so: if neither the feed
  nor the hold works, no recording passes the first birthday, and the stages that need it fail. ST5 records its first week on a
  seed whose birthday is on 2 to 7 January, found with the M2 game-start model, so the feed meets the restaurant music and a box
  flush before the year run starts.
- **N1:** accepted. § 1 says 31 entries, 35 checks; S1's traceability adds RS2, MF1, RC1 and CS1.
- **N2:** accepted. § 1 says "once a year unless the player is in hospital that day".
- **N3:** accepted. § 1 says the mafia's checks are inline and the restaurant can call `Bankruptcy`.
- **N4:** accepted. RS1 carries `colour_phase` and the rewritten `DS:3CDB`, tests a colour of 0 (`Random(0)`) and of 7 (`Random(13)`),
  and corrects `comcase-cmr.md` rule 2 (§ 8); RS2 clears the phase at each visit.
- **N5:** accepted. § 3.1 option (c) is rewritten as a size trade, and Q1 (b) offers the bets in a later milestone plainly. The
  recommendation stays (a).
- **N6:** accepted. ST6 answers `1` (pay) to the ransom, Esc then `1` at the casino and `0` at the racetrack; ST4 names and
  confirms the main-screen key that is neutral in both games.
- **N7:** accepted. HS2 takes the Del (and ⌫) toggle; HS3 takes `ScreenWipe`'s ungated tone; RC2, CS2 and CS3 test their PR-143
  sites with their gates; EV5 and EV6 keep theirs. § 4's preamble makes every task's sound sites part of its tests.
- **N8:** accepted by widening: RS2 writes `spec/car.md` and `spec/estate.md`, EV5 takes the parcel-bomb note, RS1 writes
  `spec/departures.md` § Music file, HS3 writes `docs/architecture.md` § 4 and § 6.
- **N9:** accepted. RS2 tests the bill that leaves cash below 0, the waiter's box, `Bankruptcy` inside the chain and the
  one-player game end.
- **N10:** accepted. `tracker/milestones/M3.md` S5 says it is the owner's story, as M2's S5 was.
- **Not applied:** none.

— CTO agent

## Architect review (R23), revision 2 check

**Checked:** revision 2 at 69e2057 (the record, its "Response to architect review", and `tracker/milestones/M3.md`) against
the points of revision 1's review, and the key feed of § 3.3 (a) against the committed listing (`re/asm/*.asm`; linear
addresses in parentheses). This is a check-only round: nothing new is raised except on the lines revision 2 changed. No stand,
game or `tools/regen.sh` was run.

**Verdict: ready for the owner.** B1 to B4 are closed, and so are N1 to N10. The four items below are non-blocking. They can go
into the issues at filing, and none of them changes a question the owner is asked.

### The blocking points of revision 1

- **B1, closed.** The ‡ preamble gives EV1, EV6, RS1, RC1, RC2, CS1, CS2, CS3 and HS2 their own `View` variants in
  `remake/app/src/ports/presenter.rs`, their drawing in `remake/adapter-terminal/src/**`, and a render test. HS3 writes
  `remake/app/src/ports/high_scores.rs` (`save`) and `remake/komersant/src/**`, and RS1 writes the composition root for the
  music. Every new screen I listed in B1 now has a task that may draw it.
- **B2, closed.** GD1 depends on ST5, ST6, EV1 to EV6, RS2, MF1, RC1 and CS1. SF1 depends on every arm task and on ST6. § 3.2's
  narrowing rule is gone, and EV4, RC1 and MF1 now test the always-made draws (E20's `Roll(5)`, E34's `U`, M8's daily `U`).
- **B3, closed.** § 5 gives each recording's machine time for the feed and for the fallback, and § 6 places the windows. Q3
  and Q5 state hours, and the calendar estimate includes the stand. The hours are labelled as reasoned and are re-stated
  after ST5 measures one. The sums agree: 1 + 2 + 6 = 9 hours with the feed, and 1 + 11 + 23 = 35 hours with the fallback.
- **B4, closed.** § 3.3 and § 7 say that no third fallback exists and name the stages that fail without one. ST5 meets the
  restaurant music in the first week, before the year run, on a seed whose birthday is 2 to 7 January (day 1 is rightly
  excluded, because no event runs on it).
- **Counts and path, recomputed.** Waves 4, 10, 4, 3, 3 and 1 give 25 tasks; without Q2's, Q3's or Q1's tasks 22, 21 and 22;
  15 with all three; 26 agent-days with KOM-158. Critical path: ST4 → ST5 → ST6 → SF1 → ST7 → GD3 and EV1 → RS2 → MF1 →
  SF1 → ST7 → GD3 are both 6 agent-days; GD1 lands on day 4 and GD2 on day 5.

### The key feed of ST4, against the listing

The game asks whether a key is waiting (`Crt.KeyPressed`) at exactly seven places. This comes from
`grep -n "KeyPressed\|int 0x16" re/asm/*.asm`, which finds seven `lcall Crt.KeyPressed` and no `int 0x16` in game code:

| site | what waits | is the key read? | what the feed should answer |
|---|---|---|---|
| 0000:1A45 (lin 01A45) | the day tick's loop | the main loop reads it next | ready |
| 0000:599A (lin 0599A) | the pause screen (F10) | read and discarded | ready (golden scenarios avoid the pause) |
| 0AB6:0BBB (lin 0B71B) | the intro's animation | read at 0AB6:0BCC | ready |
| 0AB6:1F27 (lin 0CA87) | the name prompt's tone, only with `sound_on` | no; `ReadLn` reads it next | ready |
| 05D0:44EA (lin 0A1EA) | the phone's repeated 600 Hz tone | no; the chain ends at 05D0:4E59 (lin 0AB59) and the main loop reads it | ready |
| 0DB6:0940 (lin 0E4A0) | `MessageBox`'s flush: `while KeyPressed do ReadKeyExt` | read and discarded | **none** |
| 0DB6:3888 (lin 113E8) | the slot machine's loss siren | read at 0DB6:397C | ready |

- **Sound.** The `MessageBox` flush is the only loop in game code that throws away keys typed ahead, so answering "none" there
  and "ready" everywhere else is right. None of the six waiting loops draws a random number: there is no `Random` call in the
  siren loop (lin 113B8-113EF) or the phone loop (lin 0A1C3-0A1F1). The intro loop calls `PlayMusicStep`, which draws nothing
  while `restaurant_active` is 0, and the intro runs before the reseed in any case. So a wait that now ends at once costs no
  draw.
- **Sound.** The day tick still passes one day per key read. VCLOCK's time moves only at a key read (R19), so a tick loop that
  sees a waiting key and returns at once passes the same days as one that spins until a typed key arrives.
- **Sound.** The game reads keys only through `ReadKeyExt` (0DB6:01E4, two `Crt.ReadKey` calls, lin 0DD52 and 0DD60) and
  through Crt's line editor (1400:0391), and both use `Crt.ReadKey`.

### Non-blocking

- **R2-N1. issue (non-blocking): the per-key dump needs a stop.** With the feed, a box is answered as soon as it is drawn. A
  dump taken on a timer, as `dump start … every …` takes them, will almost never show a box, so the dumps would miss most
  screens. "One dump per key count" therefore needs the stand to stop before each feed hand-out, for example at a breakpoint
  on the feed's AH=00h path: dump, then `RUN`. `build-process.md` § Stand says a debugger stop lasts about 1 s, and a stop over
  5 s aborts the run. So a year of about 2,000 keys costs about 2,000 stops. That roughly matches § 5's one hour a run, but
  only if each stop stays near 1 s. Correction: ST4 names the mechanism, and ST5's measured time includes the stops.
- **R2-N2. issue (non-blocking): the feed has to find its caller inside Crt, which is not listed.** The AH=01h request is made
  inside `Crt.KeyPressed` (segment 1400), so VCLOCK must look past KeyPressed's own frame to see the return address 0DB6:0945.
  KeyPressed also answers "ready" without INT 16h while an extended key's scan code is pending. The tree has no 1400 listing
  (KOM-122 F6, KOM-149 F2). Correction: ST4 decodes `Crt.KeyPressed` and `Crt.ReadKey` from `re/image.bin` and cites the frame
  and the scan-code shortcut in its test. The six-line `MessageBox` loop is the place to recognise, not a single return
  address in Crt.
- **R2-N3. Nit: Q5 gives the risks of (b) and (c) but not of (a).** Add one line to option (a): the feed is about a day of
  hand-written machine code, and a missed drain loop would lose a key. The table above shows the listing has one such loop,
  which makes that risk small. The question is otherwise fair: it cites R19 correctly, it says why it blocks, its hour
  figures match § 4 and § 5, and its recommendation gives its reason. Asking the owner rather than the coordinator is the
  cautious reading of R19 and R31.
- **R2-N4. Nit: the parcel-bomb note of KOM-78 r2 SPEC 29.** It moved to EV5, but if its target is `car.md` or `estate.md`
  (the files of PR-28), EV5 may write only `spec/events.md`. RS2 has both files; either task works if its writes cover the
  note's file.

### The non-blocking items of revision 1

N1 (31 entries, 35 checks; S1 traced to RS2, MF1, RC1 and CS1, and M3 S1.1 updated), N2 (hospital), N3 (inline mafia, R7),
N4 (RS1's goal, tests and § 8 carry `colour_phase` and the rewritten bound, with colours 0 and 7; RS2 clears the phase), N5
(option (c) as a size trade, and Q1 (b)), N6 (ST6's answers: `1` to the ransom, `0` at the racetrack, Esc then `1` at the
casino; ST4 names the neutral key), N7 (Del and ⌫ in HS2, `ScreenWipe` in HS3, the race and casino sound sites in RC2, CS2
and CS3), N8 (writes widened; see R2-N4), N9 (RS2 tests R7) and N10 (M3 S5) are each applied as the response says.

### Not covered

The feed's caller test and the per-key stop are reasoned from the listing and `build-process.md`; nothing was run. Crt (1400)
was not decoded, so the answer of its own Ctrl-Break handling to the feed is not checked; the feed never sends Ctrl-Break.

— Architect agent
