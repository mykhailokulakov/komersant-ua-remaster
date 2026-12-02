# DR-4 — M4 plan: the player's own visits

**Status: Approved by owner, R49** (`tracker/rulings.md`, ed22b0a), revision 2 (22b756e). The 14 tasks of § 4 are filed as
KOM-243 to KOM-256 in wave order (`tracker/issues/INDEX.md` § Issues — M4): MK1 243, EX1 244, SC1 245, PA1 246, CR1 247, AD1 248,
ST9 249; MK2 250, EX2 251, PR1 252, ST10 253; EX3 254; GD4 255; GD5 256. The architect's R2-N1 (ST9's due-day cell DS:440C) and
R2-N2 (ST10's `memdump` of `year_number`, DS:03A3) are folded into KOM-249 and KOM-253.
Stories: `tracker/milestones/M4.md` (draft, committed with this record).

Revision history: revision 1 (2026-11-30, ec3b403, first draft); revision 2 (2026-11-30, the architect's review at 0f27952: B1, B2,
N1 to N11).

## Revision 2 — what changed and why (architect review, R23)

- **Q2 restated (B1).** Option (a), a two-player game ending in quits, does not reach the quit's year step (0000:5CAB) or
  `turn-calendar.md` fault 5: when the last player quits, `NextPlayer` leaves the index where it is (rule 18.1). § 3.2, ST10's
  rules and Q2 now say what each option reaches. Option (b) is redefined so that it does reach the year step; even (b) shows fault
  5 only in memory, not in the misnamed score file. The recommendation stays (a), for a reason now stated plainly.
- **ST9 runs into February (B2).** ST9 takes a one-month credit at a January bank visit, so F9 in February shows a due-date line,
  and GD4 has a stage on it (about 80 more keys). SC1's spec lens gets `re/asm/0000.asm` 0000:5294-5747 as its ground truth, not
  the rule SC1 writes.
- **Non-blocking items taken:** N1 (MK2 gets the main-loop writes), N2 (the missing spec writers), N3 (§ 3.1's reason corrected),
  N4 (the closing reason kept as a number in the domain), N5 (the purchases stay in `market.rs`; `estate.rs` is PR1's), N6 (Q5
  names both advert screens, with the background traced), N7 (the hint line's fallback is owner question Q6, not a coordinator
  call), N8 (grouping criteria in M4 S1.5 and S3.3), N9 (§ 5 counts authoring runs), N10 (MK1 and EX1 named as likely splits),
  N11 (the hour figure). The answers are in "Response to architect review" at the end.
- **Bounded contexts.** The architect's note is kept in § 4: market, exchange and estate are modules of one bounded context.
- **Count unchanged: 14 tasks, critical path 5 agent-days.** One new owner question, Q6.

## 1 · Context and problem

M3 built everything that *happens to* a player: the daily events, the mafia, the restaurant, the racetrack and the casino
(R38). What a player *does* from the main screen is still mostly missing. `remake/app/src/main_screen.rs` `handle_key` says it
plainly: "F2, F3, F4, F9, F10 and `A` are read and ignored with no draw and no game time (R26 item 2)", and
`remake/komersant/src/main.rs` says "the advert and its second wipe (0000:5CD9-5CDE) are not built (R26 item 2)". The gap
register (`tracker/gaps.md`, sweep of 2026-11-30) lists them as G2 to G8, all planned "M4 plan (DR-4)", and G15, a car lost in
play that can never be replaced, so the bank stays shut for the rest of the game. M3.md's "Later" line names the same work:
"the player's own visits (market, exchange, property, car), the secretary's report (F9), the pause screen (F10), more than one
player in golden tests".

What this milestone must build, by spec:

| gap | key (R36) | what the original does | spec |
|---|---|---|---|
| G2 | 2 / F2 | the market «Рынок»: buy a car or a house, trade in the old one, insurance offer and charge | `market.md` 1–10, F-1, F-2, F-3 |
| G3 | 3 / F3 | the exchange «Биржа»: seven gates, the broker's refusal, random closing, buying land and oil, panic | `exchange.md` 1–13, 20, 21, 25 |
| G4 | 4 / F4 | «Ваша Собственность»: sell the house and the car with no check, sell land and oil through the exchange's gates and panic | `exchange.md` 14–22; `estate.md` E2; `car.md` C5 |
| G5 | 9 / F9 | the secretary's report | **not yet specified**: `turn-calendar.md` open question 5, `exchange.md` open question 6; the decompile has it (`re/decomp/dc4.pas` `SecretaryReport`, 0000:5294) |
| G6 | 0 / F10 | the pause screen; the hint line then gains «0 Пауза» (R44) | `turn-calendar.md` 24, 25; departure "Pause screen draws: F11 (b)" |
| G7 | A | the «(c) 1991, Rada Ltd.» box, and on Enter the rising author box | `intro-credits.md` 13–15 |
| G8 | Esc → 1 | at a normal end, the advert «Rada Ltd. Предлагает...», «КРОМЕ ТОГО» and the second wipe | `intro-credits.md` 17, 18 |
| G15 | — | a player without a car buys one at the market | `market.md` 6; `car.md` C4 |

What already exists and is reused, not rebuilt: the market's price updates and the price histories at every month end
(`remake/domain/src/market.rs`, KOM-102, KOM-107); the year-end price charts; `CarBreakdown`, the car-trouble draw and the
no-car box (`remake/domain/src/car.rs`, `remake/app/src/bank_visit.rs`); `HolidayGreeting`; the line reads with their re-entry
point (KOM-158); `Bankruptcy`; `ShowYearResults` and `ScreenWipe` (KOM-175). Registration already takes 1 to 5 players, so the
remake plays more than one player today; only the golden tests are one-player.

Three facts shape the plan:

1. **The visits have already met the original once, on day 1.** The M1 checklist recorded F2, F3 and F4 on 1-Jan-2000
   (`spec/checklist.md` S4 to S8 and S11; runs `checklist-s04` to `s08`, `s11`). The market's rows, the premium 2540 from draw 88
   (0.88302), the property rows, the no-car box with «Биржи» and the holiday box all matched. Those runs are typed, timer-dumped
   and one dump each, so they cannot become golden stages, but they lower the risk that the spec is wrong at the first visit.
2. **Some arms cannot be reached on the stand early in a game** (reasoned from the formulas). A land purchase panics only when
   the amount exceeds `T` and `Random(10000) + 2000` (rule 7), so above 2,000 acres, while the start cash is about 40,000 to
   60,000 at 200 to 399 an acre (`turn-calendar.md` § Game start, draws 4 and 39): at most about 300 acres. Oil needs above
   100,000 barrels (rule 11); a sale panic needs above 2,000 acres or 100,000 barrels owned (rules 18, 19), against 50 to 99
   acres and 150 to 299 barrels at the start. The broker refuses only when `oil_price_bc[p]` is at least about
   `38 * (player_car[p] + 1.5)` (rule 3), 57 or more, while the start rating is `Sqr(Ln(50000..100000) / 3)`, about 13 to 15.
   These arms get unit tests with their Real48 groupings pinned; no recording is planned for them (§ 7).
3. **The pause cannot be golden-tested.** The original draws from the game's stream on every pass of its loop, a number of
   passes that depends on wall time, and the remake moves those draws to a presenter-local generator (departure "Pause screen
   draws: F11 (b)"). The key feed answers "ready" at the pause's `KeyPressed` (0000:599A), so a fed F10 ends the pause at once
   but still makes the original's draws. No recording may press F10.

M3 is not closed. Its wave 4 to 6 tasks are open: KOM-181 (SF1, seed finder) and KOM-182 (GD1, the year's golden stages) are
ready; KOM-183 (GD2) waits for GD1; KOM-184 (ST7) and KOM-185 (ST8) wait for SF1 and a stand window; KOM-186 (GD3) waits for
both. KOM-237 (any key closes a box, gap G14) is in review as PR-237. § 3.1 places them against M4.

## 2 · Decision drivers

- Value 1 (`docs/rules/project-rules.md` § Values): draws, order and faults as the original; faults stay (R18), except the one R48
  removed.
- Value 6: the smallest working core first. Each wave leaves something that runs and is checked.
- The owner sees these gaps today (`tracker/gaps.md`, R45 item 2). A key on the key bar that does nothing is what a player meets
  first.
- The golden replays are the only check of draw order across a visit; unit tests cannot see a draw a visit forgot.
- M3's lessons so far: the task that adds a screen draws it (DR-3 B1, the ‡ mark); Real48 grouping is pinned by the task that
  writes the arithmetic (KOM-160 practice); stand time is measured now, about 1 s a key with the feed (KOM-179 `meta.txt`: 1,997
  keys in 33 min 37 s, two runs identical).
- Cost: every code task gets two separate lenses (R23), a hunt follows every 3 merges (R9), a recording needs the whole machine
  (`build-process.md` § Stand), and the pace is two tasks at a time (R38 item 5).

## 3 · Choices this plan makes

### 3.1 M3's open tail and M4: which goes first (owner question Q3)

| | option | for | against |
|---|---|---|---|
| (a) | **Close M3 first**: no M4 task starts until KOM-181 to KOM-186 are Done | M3's Gate 2 report comes soonest and is clean. GD1, the first comparison of a whole year with the original, finds its spec errors before any M4 code builds on the month end and the market updates | M3's tail is serial and stand-bound: SF1, then a stand window, then ST7 and ST8, then GD3. One of the two slots idles for most of it, about 2 to 3 calendar days |
| (b) | **Interleave freely**: M4 tasks start at once and share the slots with M3's tail as they are ready | No idle slot; G2 to G8 close soonest | GD1 may find mismatches in the month end or the market updates after MK1 and EX1 have built on them, and then both are reworked. The M3 gate slips behind M4 work that competes for the same two slots |
| (c) | **M3 first by priority, M4 fills the free slot**: a ready M3 task always takes a free slot before an M4 task; an M4 wave-1 task takes a slot only when no M3 task is ready; M4's recordings (ST9, ST10) run in the same stand window as ST7 and ST8 | Keeps (a)'s order where it matters, GD1 before any M4 golden work (GD4 depends on KOM-182), and fills (a)'s idle slot with wave-1 tasks that do not touch the golden harness and touch the month end in one place only (EX1's flag clear). One stand window serves both milestones | The coordinator tracks two milestones at once; the M3 gate report must name which merges belong to M4 |

**Outcome: (c).** The wave-1 tasks (§ 4) read nothing that GD1 can change except `market.rs`'s price lists, which MK1 only
displays and buys from; a GD1 fix to the lists' arithmetic does not touch the purchase rules. One wave-1 task writes the month end:
EX1 adds the clear of `exchange_closed_this_month` to `month_end.rs` (`turn-calendar.md` rule 15), so a GD1 fix there and EX1
rebase against each other; the conflict is one line (architect N3). GD4, the first M4 golden task,
depends on KOM-182, so no M4 stage is written on an unverified month end.
**Confirmed by:** KOM-182 merging before GD4 starts, and the M3 report listing only M3 merges.
**Reopen (a) if:** GD1 finds a mismatch in `UpdateCarHouseMarket` or the month end's draw order; then MK2 and EX2 wait for its fix.
**Reopen (b) if:** the owner wants G2 to G8 closed sooner than M3's gate.

### 3.2 More than one player in golden tests (owner question Q2)

The remake already plays 2 to 5 players. What has never met the original is the multi-player path: setup leaving player N
current, the first year end wrapping to player 1, `NextPlayer`'s turn box, a quit handing the turn over (`turn-calendar.md`
rules 18, 19), the quit's year step (0000:5CA5-5CAB) with fault 5 that follows from it, and the shared market cells that a second player inherits (`market.md` F-3, `car.md` F2, `estate.md`
F2). M4 is where F-3 starts to matter, because only the market, the exchange's wealth test and the property screen read those
cells.

| | option | for | against |
|---|---|---|---|
| (a) | **A short two-player recording ending in quits** (ST10, GD5): player 1 visits and quits in January, player 2 meets the stale lists and values, visits, and quits; the game ends through the advert | Reaches: setup leaving player 2 current, the first year end's wrap to player 1 (rule 16.6, `round_wrapped`), the turn box, a quit that hands the turn on (rule 19, new index above the old one), F-3, the last quit with every player out (rule 18.1) and the advert, in about 500 keys (about 9 minutes a run) | Does **not** reach the quit's year step at 0000:5CAB or fault 5: player 1's quit moves the index up (1 to 2), and player 2's quit leaves it where it is, since `NextPlayer` returns unchanged when everyone is out (rule 18.1, 0DB6:14DE-14E5). Nor the hand-over at a full player-year end with two live players (rule 16) |
| (b) | **Player 1 plays his whole year 2000** to its year end, which hands the turn to player 2 (rule 16, no wrap); player 2 visits and quits, which wraps the turn to player 1 below him and runs the year step at 0000:5CAB; player 1 then quits and the game ends through the advert | Reaches all of (a)'s list, the year-end hand-over with two live players and the score file of a two-player year, and the year step at 0000:5CAB, so fault 5's split of `year` and `year_number` (DS:03A8, DS:03A3) is compared in the memory dumps | About 2,000 more keys (about 35 more minutes a run, about 1 h 45 min more machine time for two runs and one re-run, up to about 3 h more with § 5's authoring runs), and a larger GD5. Fault 5's visible effect, the score file named `00` at player 1's next year end, needs another player-year and is not reached |
| (c) | Not in M4 | 2 tasks fewer | F-3 ships untested against the original in the milestone that makes it visible |

**Outcome: (a).** It covers every multi-player rule that M4's visits read (the shared cells of F-3 and the turn order around
them) at the cost of one short recording. What it leaves out, the year step at 0000:5CAB, fault 5 and the year-end hand-over,
belongs to the turn and calendar, which M4 does not change; (b) buys them with about 1 h 45 min to 3 h more of exclusive machine time.
**Confirmed by:** GD5's stages. **Reopen (b) if:** the owner wants the turn rules compared now, GD5 finds a mismatch at the turn
hand-over, or a hunt finds a multi-player fault at a year end.

### 3.3 How the visits are golden-checked

| | option | for | against |
|---|---|---|---|
| (a) | **One one-player recording through every reachable visit** (ST9), plus unit tests for the unreachable arms | One script, one stand run of a few minutes; the visits' draws are checked in sequence with the daily events between them | The panic, the broker's refusal and a forced closing reason are unit-tested only (§ 1 fact 2) |
| (b) | One recording per visit | Each failure is isolated | Six or more scripts and runs for the same coverage; every script repeats the intro and registration |
| (c) | Unit tests only | No stand time | No visit's draw order ever meets the original; contrary to § 2's golden driver |

**Outcome: (a).** **Reopen (b) if:** ST9's script cannot reach a visit in January (for example, the random closing fires on every
try; the design note then splits the target). **Reopen for the panic arms if:** a later long recording or a seed found by SF1
reaches a panic.

### 3.4 Where the secretary's rules are written

The secretary's report has no spec rule. Its reading is in `re/decomp/dc4.pas` (`SecretaryReport`, 0000:5294-5747) and
`dc4.notes.md`. Options: (a) **SC1 writes the rule into `spec/turn-calendar.md` first, from the listing, and posts it in its
design note before any code** (taken); (b) a separate spec task before SC1 (one more task and one more review for one routine
with no draw); (c) code from the decompile (the anti-pattern "porting the Pascal line by line"; `standards`). **Reopen (b) if:**
SC1's design note finds the routine reads state no module holds yet.

Under (a) SC1 writes both the rule and the code that follows it, so a spec lens that compares the code with that rule would find
what SC1 found (`conventions` § 7). **SC1's spec lens is therefore handed `re/asm/0000.asm` 0000:5294-5747 as the ground truth for
the new rule**, and checks the rule against the listing before it checks the code against the rule (architect B2). And because
the report reads the due days of the current month only (`DS:437E + 10*month + 2*p` and `DS:43F6 + 10*month + 2*p`,
0000:536B-5385 and 0000:53D5-53EF), and a January loan falls due in month 2 at the earliest (`bank.md` rule 8), ST9 runs into
February with a one-month credit, so a due-date line meets the original in GD4.

### 3.5 Key labels on a Ukrainian layout (owner question Q4)

The exchange reads Z and N, the property screen D, A, Z and N, the credits A (41h only). On a Ukrainian or Russian layout those
physical keys give Я, Т, В and Ф. The original's players switched the layout; R36 showed the owner wants keys "easy to use"
without changing system settings. This is a departure, so it is the owner's (Q4). The plan builds whichever is ruled; the
answer changes only the key mapping in EX1, PR1 and CR1.

### 3.6 R33 and the credit screens (owner question Q5)

The author box draws letters green on blue (12h) and digits white on blue (1Fh) (`intro-credits.md` rule 15). In the standard
VGA palette green on blue is about 4.27:1 (reasoned from the palette values), below R33's 4.5:1, so `render` would draw the
letters light grey and the box would lose most of its two-colour styling. Both advert screens change too (architect N6). The
first window takes the frame background `DS:48E6`, and the listing stores it only at 0000:1A8A (3, inside `DrawMainScreen`, whose
one call is 0000:5B33), at 0000:5ACB and 0000:5B3B (1) and at 0DB6:6328 (3, for the second screen) (a search of `re/asm/*.asm` for
`[0x48e6]`, run in this revision); so in play the first window is blue. In its mode 1 the digits are colour 0, black on blue
(1.64:1, R33's own example), the letters colour 2, green on blue (about 4.27:1), and the contact line is written in colour 0. The
second screen's colour 6 on background 3 is about 1.8:1. All ratios are reasoned from the standard VGA palette. R47 exempted the intro's animation from R33 for the same kind of
reason. The owner decides (Q5).

## 4 · Task list in waves (filed as `tracker/issues/KOM-<n>.md` only after the ruling)

Conventions as DR-3 § 4. Each task is about one agent-day; where a design note shows more, the coordinator splits it (R31).
"Rules" are `spec/` files and rule numbers. Tests: **U** unit tests with the strict fakes (R28), **G** a golden stage enabled,
**R** a render test that draws each new view into the 80 × 25 buffer. Every code task passes `build-process` § Checks, posts a
design note and stops before code (R11), and keeps to the bound standards:

- **Clean Architecture.** Rules with draws or arithmetic live in `remake/domain` (`market.rs`, `car.rs`, and new `exchange.rs` and
  `estate.rs`, one module per capability, `docs/architecture.md` § 2), take `&mut impl Rolls`, and emit no text. Use cases live in
  `remake/app` and talk only through the ports. The terminal, the clock and the generator for decoration stay in adapters.
  The credits and the advert have no domain module (architecture § 2: intro/credits has no rule).
- **Clean Code.** One rule in one place: the exchange's panic is one rule parameterised by a commodity (land or oil, each with
  its constants), not four copies; the trip gates shared by the bank, the exchange and the property screen (no-car box with its
  place word, car trouble, breakdown) move into one app module, not copied from `bank_visit.rs`. No flag arguments.
- **DDD Distilled.** The glossary's terms in code, spec and tracker (broker, panic, insurance agency, secretary, heating oil,
  pause); a term a task introduces gets its glossary row in that task (DR-3 § 8 practice). **Market, exchange and estate are
  capability modules inside one bounded context, not three contexts** (the architect's note, kept): they share one language (one
  glossary term per concept, Value 4); they share cells that must stay shared (`car_value`, `house_value`, `land_price` sit in one
  `Market` value, and copies would break the stale-value faults R18 keeps: `market.md` F-3, `exchange.md` F-2, `estate.md` F2);
  and one visit changes several of them at once (a sale on F4 changes the estate's or the car's cells, the exchange's trade arrays
  and the money). The debt is named, not fixed: `Market` is a set of shared cells, not an aggregate with an invariant, because
  that is the original's shape and F-3 requires it.
- **Who holds which rule (architect N5).** Buying a car or a house is `market.md`'s (rules 6, 7; the owner tables of `car.md` and
  `estate.md` say so), so MK1 and MK2 write `domain/src/market.rs` only. Selling the house is the estate's (E2) and selling the car
  the car's (C5), so PR1 creates `domain/src/estate.rs` and writes `car.rs`. The exchange's closing reason is kept in the domain as
  its number (0 for the empty text of F-2 at the start), and the app turns it into «У нас » plus `ds_152c`..`ds_16ca` (architect
  N4; `standards` S1).
- Every Real48 formula of more than one operation pins its grouping with bytes from `remake/domain/tests/gen/rtl_emu.py`, with
  inputs that separate the groupings (KOM-160). Every new text shown is a catalogue id. Every yes/no answer uses `{'1','Y'}`
  (`market.md` rule 9, `exchange.md` rule 8). Every sound site of a task, with its gate on `sound_on`, is in its tests.

**‡ Screen writes,** as DR-3: a ‡ task also writes its own `View` variants in `remake/app/src/ports/presenter.rs`, their drawing
in `remake/adapter-terminal/src/**`, `remake/adapter-terminal/tests/**`, and an **R** test for each new view. **Main-loop
writes:** a task that adds a main-screen key also writes `remake/app/src/main_screen.rs` (`handle_key`, `Action`) and
`remake/komersant/src/main.rs` (its dispatch); so does MK2, whose bankruptcy must end the game through the main loop
(architect N1). Six wave-1 tasks touch these files; whichever merges second rebases (R39 item 2). **Departure writes:** a task
whose behaviour follows Q4's or Q5's answer writes its entry in `spec/departures.md` (EX1, PR1 and CR1 for Q4; CR1 and AD1 for
Q5) (architect N2).

### Wave 1 — the doors, the reports, the pause, the credits, the advert, the visits recording

| id | goal | depends | rules | tests | approved writes | absorbs |
|---|---|---|---|---|---|---|
| MK1 ‡ | Market screen and purchases: 2/F2 opens «Ринок»; the treatment gate; the rows; the cursor on the arrow keys (Up, Down, Left, Right) within rows 3..`catalogue_size`+2 and columns 4 and 31; Esc leaves; Enter buys; a broken car refused; car and house purchases with the trade-in; the room count stored before the money check (F-1); a 0-row list drawn; G15's replacement | KOM-237 (the arrow keys) | `market.md` 1–7, 12, 14, F-1, F-3; `car.md` C1, C2, C4; `estate.md` E1; `turn-calendar.md` 12 | U: hospital shows the treatment box and draws nothing; the cursor stops at its bounds; Esc buys nothing; a broken model gives «Механік» / «Ця машина зламана!» and leaves; a car whose price equals cash + `car_value` is refused (strict `<`); the trade-in arithmetic; a refused house leaves `house_rooms[p]` at the row and cash unchanged (F-1); a 0-row list (KOM-122 F5); after E14 confiscates the car, a purchase makes the bank visit reach its car-trouble draw (G15); two players, player 2 current, E13 or E14 changes only player 2 (KOM-194). R: the window with 7 rows and the highlighted cell, from checklist S5's rows (7918 / 6676, 65233 / 35352) | `remake/domain/src/market.rs`, `remake/app/src/market.rs` (new), `remake/app/src/lib.rs`, main-loop writes, `remake/*/tests/**`; `spec/market.md`, `re/globals.tsv` (the DS:4693 row only) | KOM-120 S6; KOM-122 F5; KOM-124 SPEC 29, SPEC 30 (`market.md` parts); KOM-78 r2 QUAL 12 (`market.md` OQ-3 part); KOM-194 (second-player test) |
| EX1 ‡ | Exchange screen and gates: 3/F3 opens «Біржа» with the price table for months 1..`month`; gates (a) to (g) in order; the broker's wealth test and `BrokerRefusal`; the random closing with its reason's number (the domain's) and its text (the app's); `exchange_closed_this_month`, cleared by the month end; the key loop; the shared trip gates moved out of `bank_visit.rs` into one module used by the bank and the exchange | — | `exchange.md` 1–5, 21, 25; `car.md` C3, C4; `turn-calendar.md` 10, 15 | U: the gate order and each gate's draws (Sunday and holiday draw nothing; the refusal draws `Random(5)` before the no-car test; the closing `RandomReal` always, `Random(10)` only on closing; a set flag closes with a fresh reason; no car gives «Біржі»; the car-trouble draw comes before the broken test); refusal line 3 ends with the car name, trailing blanks kept; the month end clears the flag; the bank's gates and draws unchanged (its tests pass untouched). R: the window, from checklist S4 (land 227, oil 36, holiday box) | `remake/domain/src/exchange.rs` (new), `remake/domain/src/lib.rs`, `remake/app/src/exchange.rs` (new), the shared trip-gate module (new), `remake/app/src/bank_visit.rs`, `remake/app/src/month_end.rs`, `remake/app/src/lib.rs`, main-loop writes, `remake/*/tests/**`; `spec/exchange.md`, `spec/glossary.md`, `spec/departures.md` (per Q4) | KOM-76 r2 SPEC 4 |
| SC1 ‡ | Secretary's report: first the rule, from the listing 0000:5294-5747, into `spec/turn-calendar.md`, posted in the design note before code; then 9/F9: the «Секретар» frame (8, 9, 72, 19), the lines in order (heating in months 1–3 and 10–12, `oil_usage` width 3, the money owed to the player and by the player this month with their days, the court line, the birthday, the sick days with the plural by 1/21/31, 2–4/22–24, 5–20/25–30), the rule line, the table of oil and land bought, sold and result; a key ends it | — | `turn-calendar.md` 12 and the new rule, OQ5; `exchange.md` OQ-6, State (the six trade arrays) | Spec lens: the new rule against `re/asm/0000.asm` 0000:5294-5747 (ground truth), then the code against the rule. U: each line present only under its condition, the due days read at `[month, p]` (a test with a due day in another month or for another player shows no line); the day forms at 1, 2, 5, 21, 22, 25 and 30; no draw (strict `Rolls` fake with an empty script) and no game time; the table's widths 14, 14, 15. R: the report | `spec/turn-calendar.md`, `spec/exchange.md` (OQ-6), `spec/glossary.md` (heating oil), `remake/app/src/secretary.rs` (new), `remake/app/src/lib.rs`, main-loop writes, `remake/*/tests/**` | KOM-71 (the term heating oil only) |
| PA1 ‡ | Pause: 0/F10; the screen saved; `last_tick_second` written as rules 24.1 and 24.3 do; the seconds counted through `Clock`; the decoration from a presenter-local generator; the two texts and the counter; the ending key discarded; `play_time_origin += secs`; the screen restored. The hint line gains «0 Пауза» (R44) | — | `turn-calendar.md` 24, 25; departures "Pause screen draws: F11 (b)" and the hint line entry (R42, R44) | U: no `RandomSource` draw during a pause; the origin grows by the seconds counted; no day fires in the second the pause is left; 0 and F10 both pause; the key that ends it is not seen by the main loop. R: the pause view; the hint line «Tab Швидкість  ⌫ Звук  8 Рекорди  0 Пауза» inside columns 20 to 60 of row 1 | `remake/app/src/pause.rs` (new), `remake/app/src/lib.rs`, main-loop writes, `remake/*/tests/**`; `spec/catalogue/remake.tsv` (`rmk_hint_line`), `spec/departures.md`, `spec/glossary.md`, `spec/turn-calendar.md` (the pause fill's fault wording) | KOM-221 F3; KOM-71 (the pause fill marker item) |
| CR1 ‡ | Authors' credits: A (41h) opens «(c) 1991, Rada Ltd.» / « *** Commersant V1.0  ***   Kyiv, tel. 443-01-54 » (R32); Enter there runs the colour path of `ShowAuthorCredits`: the four rows, the 20 × 5 box with its shadow at columns 30 to 48, rising one row per `Delay(100)` from top row 30 to 16, only cells above row 26 drawn, the key wait at 16, then the rest of the loop to its end at 15; the main screen put back | — | `intro-credits.md` 13–15, OQ3; departures (monochrome path not built) | U: only 41h opens the box (and the Ukrainian-layout key if Q4 is (a)); any key but Enter closes it; the rise's steps and delays through the ports; no draw, no game time; `str_0000_5a28`'s inner blanks kept by `Line::box_text` (KOM-222 SPEC 1). R: the box at top row 16, digits and letters in the colours Q5 rules | `remake/app/src/credits.rs` (new), `remake/app/src/lib.rs`, main-loop writes, `remake/*/tests/**`; `spec/intro-credits.md` (OQ3), `spec/departures.md` (per Q4 and Q5) | KOM-222 SPEC 1 |
| AD1 ‡ | Quit advert: on the normal end only, after `ShowYearResults` and the wipe, `ShowToolkitAdvert`: the B2h fill on green, window (4, 2, 76, 22), `WriteStyledLine`'s mode-1 colours, the contact line plain, a key; window (3, 3, 77, 12) «КРОМЕ ТОГО» with mode-0 colours, a key; then the second `ScreenWipe` and the exit | — | `intro-credits.md` 17, 18; `turn-calendar.md` 19 | U: the order year results, wipe, advert 1, key, advert 2, key, wipe, exit; neither `Halt(1)` path (all bankrupt, one-player bankruptcy) shows it; `WriteStyledLine`'s colour per byte class in both modes, Cyrillic as "every other byte"; the second wipe's ungated tone. R: both screens | `remake/app/src/advert.rs` (new), `remake/app/src/quit.rs`, `remake/app/src/lib.rs`, `remake/komersant/src/main.rs`, `remake/*/tests/**`; `spec/catalogue/part2.tsv` (the advert's context notes), `spec/departures.md` (per Q5) | KOM-72; KOM-59 SPEC 6 |
| ST9 | Visits recording, one player. First the stand's key table gains uppercase letters as shifted BIOS words (`A` = 1E41h), with its test, because the credits read 41h only. Then, on a seed chosen in the design note, from the start into February 2000: F2 with a car bought and insured; a house refused (F-1); F3 tried through the holidays to a served visit with a small land and a small oil purchase; F4 with a small land and a small oil sale; A (the car sold), F3 (the no-car box), F2 (a new car), F1 (the bank past its no-car gate, and a one-month credit taken, `bank.md` rule 8 with a term of 1, due in February); on through January's charged month end; F9 on a February day before the credit's due day, so the due-date line shows; `A` then Enter; Esc then `1` through the year results and both advert screens, ending at the advert's last key wait. No F10. `memdump` rows for cash, land, oil, car, rooms, `car_value`, `house_value`, both prices, the exchange flag, the credit's due day (DS:4402 + 10 × month) and the key counter; `expect.tsv`. The design note writes the script against whichever of MK1, EX1 and PR1 are merged, and § 5 counts authoring runs (architect N9) | — (a stand window, § 6) | `test-strategy.md` § 2; `checklist.md` § Not counted | U (stand): the key table's words, uppercase included. Two runs alone on a quiet host give identical dumps; every `expect.tsv` row is transcribed from a screen or a dump; the run time is in `meta.txt` | `tools/stand/src/script.rs`, `docs/rules/build-process.md` § Stand (the key list), `spec/stand/runs/visits-<seed>/**` (new) | — |

### Wave 2 — the insurance, buying on the exchange, the property screen, the two-player recording

| id | goal | depends | rules | tests | approved writes | absorbs |
|---|---|---|---|---|---|---|
| MK2 | Insurance offer and charge after each purchase: the premium draw, the percent byte, the «Страхове агентство» box, the answer, the flag of its kind written, the premium charged when either flag is set (F-2), `Bankruptcy` when cash falls below 0; the flags given one home with their writer | MK1 | `market.md` 8–10, F-2; `events.md` F4, F5; `bankruptcy.md` | U: checklist S5's numbers (car 7918, draw 0.88302 → premium 2539.74, percent 102, the box's «2540»); grouping pins for the premium and the percent; a declined car offer still charged when the house flag is set (F-2); a charge into negative cash calls `Bankruptcy`, and in a one-player game ends it; E9 and E10 read the moved flags unchanged | `remake/domain/src/market.rs`, `remake/domain/src/events.rs`, `remake/app/src/market.rs`, `remake/app/src/daily_events.rs`, main-loop writes (`main_screen.rs`, `remake/komersant/src/main.rs`), `remake/*/tests/**`; `spec/market.md`, `spec/glossary.md` | KOM-188 r1 QUAL 10; KOM-78 r1 QUAL 25 and r2 QUAL 9–11 (the insurance glossary rows) |
| EX2 | Buying land (Z) and oil (N): the amount read (`ReadRealInRange` with the listed bounds); not enough money; the panic test, its factor, the new price and history entry; the forced `'0'`; «Будете купувати?»; `BrokerCalmPanic` with the flag; the purchase and the trade arrays | EX1 | `exchange.md` 6–13, 20, F-1 | U: each draw in order, and no second draw when the amount is at most `T`; a refused panic leaves `old * f / 2` and closes the exchange for the month (F-1); an accepted panic price stays in the price and the history entry; the forced `'0'` path; grouping pins for `T`, `f` and the cost | `remake/domain/src/exchange.rs`, `remake/app/src/exchange.rs`, `remake/*/tests/**`; `spec/exchange.md` | — |
| PR1 ‡ | Property screen: 4/F4 opens «Ваша Власність» with its rows, each shown when its rule says; D and A sell with no check; N and Z run the gates of rule 16 in order (closed flag with `msg_text`, Sunday, no car, car trouble, the wealth test last); the keys in either case | EX1 | `exchange.md` 14–16, 22, F-2, F-3, OQ-4; `estate.md` E2; `car.md` C5 | U: D with no house adds the stale `house_value` and clears the rooms (E2); A clears the car and leaves `car_broken`; a closed exchange shows «Приходьте іншим разом! » with an empty `msg_text` at the start (F-2); the gate order and its draws; checklist S6's sequence (A, then F4 with no car row, then Z gives «Біржі»). R: the window, from checklist S6's rows | `remake/domain/src/estate.rs`, `remake/domain/src/car.rs`, `remake/domain/src/exchange.rs`, `remake/app/src/property.rs` (new), `remake/app/src/lib.rs`, main-loop writes, `remake/*/tests/**`; `spec/estate.md`, `spec/car.md`, `spec/exchange.md` (OQ-4), `spec/departures.md` (per Q4) | — |
| ST10 | Two-player recording (Q2 (a); under (b), as § 3.2 (b) describes): two players; setup leaves player 2 current on 31-Dec-1999; the first year end wraps to player 1 in 2000; player 1 uses F2, F3 and F9 and quits in January; the turn box; player 2 meets the lists and values player 1 left (F-3), uses F2 and F4, and quits; the year results and both advert screens, ending at the last key wait. No F10. `memdump` rows as ST9 plus `current_player`, `player_out` and `year` | ST9 | `test-strategy.md` § 2; `turn-calendar.md` 16, 18, 19 (under (b) also the year step 0000:5CA5-5CAB and fault 5); `market.md` F-3 | Two runs alone give identical dumps; every `expect.tsv` row is transcribed; the run time is in `meta.txt` | `spec/stand/runs/visits-two-<seed>/**` (new) | — |

### Wave 3 — selling on the exchange

| id | goal | depends | rules | tests | approved writes | absorbs |
|---|---|---|---|---|---|---|
| EX3 | Selling land (Z) and oil (N) on the property screen: the amount read; «У Вас немає стільки землі» or «… нафти»; the sale panic test, factor, price and history; «Будете продавати?»; `BrokerCalmPanic`; the sale and the trade arrays | EX2, PR1 | `exchange.md` 17–20, F-1 | U: checklist S7 and S8's numbers (177 barrels, draw 89 = 0.86046 → `L` = 164.65, no second draw); a refused panic leaves `2 * old / f`; grouping pins for `L`, `f` and the proceeds; both call sites of `str_0000_431c` cited (KOM-222 SPEC 2) | `remake/domain/src/exchange.rs`, `remake/app/src/property.rs`, `remake/*/tests/**`; `spec/exchange.md` | KOM-222 SPEC 2 |

### Wave 4 and 5 — the golden stages

| id | goal | depends | rules | tests | approved writes | absorbs |
|---|---|---|---|---|---|---|
| GD4 | Golden stages on ST9: the first purchase and its insurance, the first exchange purchase, the property sales, the G15 replacement and the bank after it, January's charged month end, the secretary's report in February with its due-date line, the credits, and the end at the advert's last screen | ST9, MK1, MK2, EX1, EX2, EX3, PR1, SC1, CR1, AD1, KOM-182 (GD1) | `test-strategy.md` § 2.5 | G: every stage passes with its `mem` rows; the M2 and M3 stages still pass | `remake/komersant/tests/golden.rs`, `remake/komersant/tests/support/**` | — |
| GD5 | Golden stages on ST10: the start with player 2 current, the wrap to player 1, the quit hand-over and its box, player 2's visits on the inherited lists and values, the game end | ST10, GD4 | `test-strategy.md` § 2.5 | G: every stage passes | `remake/komersant/tests/golden.rs`, `remake/komersant/tests/support/**` | — |

**Count: 14 new tasks** (wave 1: 7, wave 2: 4, wave 3: 1, wave 4: 1, wave 5: 1), 14 agent-days. Under Q2 (c): 12 (no ST10,
GD5). Under Q2 (b): still 14, with ST10 and GD5 larger.

**Critical path:** EX1 → EX2 → EX3 → GD4 → GD5 and EX1 → PR1 → EX3 → GD4 → GD5, both **5 agent-days**; 4 without Q2's tasks.
GD4 also waits for KOM-182 (GD1) and MK1 for KOM-237; both are M3 work that § 3.1 runs first, so neither should be on the path.
Next: MK1 → MK2 → GD4 ends on day 3.

**Calendar estimate.** M3's open tail is 6 agent-days (KOM-181 to KOM-186) and M4 is 14: about 20 agent-days, which at two
tasks at a time (R38 item 5) is about 10 to 12 working days for both milestones, plus one stand window (§ 5). These are reasoned
figures.

**Shared files.** The main-loop writes (six wave-1 tasks, MK2 and PR1), `presenter.rs` and `draw.rs` (every ‡ task),
`domain/src/market.rs` (MK1, MK2), `domain/src/exchange.rs` (EX1, EX2, PR1, EX3), `domain/src/estate.rs` and `car.rs` (PR1),
`month_end.rs` (EX1, and any GD1 fix), `spec/departures.md` (EX1, PR1, PA1, CR1, AD1), and `golden.rs` (GD4, GD5). Whichever merges second rebases (R39 item 2). Main may
play with some keys still ignored between waves, as it does today.

**Traceability.** M4 S1: MK1 (S1.1, S1.2, S1.4, S1.5), MK2 (S1.3, S1.5) · S2: EX1 (S2.1, S2.3), EX2 (S2.2), both S2.4 · S3: PR1
(S3.1, S3.2 gates), EX3 (S3.2 sales), both S3.3 · S4: SC1 · S5: PA1 · S6: CR1 (S6.1, S6.3), AD1 (S6.2, S6.3) · S7: ST9 and GD4
(S7.1, S7.2), ST10 and GD5 (S7.3, under Q2). No task adds a criterion.

## 5 · Stand recordings and machine time

Measured rate: about 1.0 s a key with the feed and a stop at every key (KOM-179: 1,997 keys in 2,020 s of wall time; KOM-174:
52 keys in 67 s, restaurant music included). At the start speed a day is about 5.4 keys (DR-3 § 5). The key counts below are
reasoned from the scripts' content; each design note states its real count. **Authoring runs (architect N9):** the year
recording needed none because every arm it met was already modelled (`events-year-78563412/meta.txt`, "corrective runs: none").
ST9's visits may not all be merged when its script is written, so a key can land off its predicted screen; the budget below
allows up to three authoring runs before the two identical runs.

| recording | content | keys (reasoned) | a run | up to 3 authoring runs, then two runs alone |
|---|---|---|---|---|
| ST9 | one player, start into February 2000 with every reachable visit and a one-month credit, F9 in February, out through the advert | about 330 to 480 (about 215 for 40 days, about 150 for the visits, the rest the intro, registration, quit and advert) | 6 to 8 min | up to about 40 min |
| ST10 (Q2 (a)) | two players, quits in January, out through the advert | about 400 to 600 | 7 to 10 min | up to about 50 min |
| ST10 (Q2 (b)) | player 1's whole year 2000, player 2's quit with the year step, player 1's quit, the advert | about 2,400 to 2,600 | about 40 to 45 min | up to about 3 h 45 min |

**M4's machine time: up to about 1.5 hours with Q2 (a)** (about 50 minutes if each script is right first time), up to about
4.5 hours with (b). One window serves both recordings, and by § 3.1 (c) it
is the same window as M3's ST7 and ST8. If SF1 (KOM-181), and so ST7 and ST8, are not ready when ST9's script is, ST9 and ST10 take a
short window of their own rather than wait (the architect's sensitivity point: GD4 does not depend on SF1). A recording needs a quiet host: no agent builds or tests on this Mac during it
(`build-process.md` § Stand).

**What the recordings cannot show:** the pause (§ 1 fact 3); the panic, the broker's refusal and any closing reason the seed
does not draw (§ 1 fact 2); the second wipe and the exit after the advert's last key, because a fed run ends at the game's last
key wait (`build-process.md` § Stand, "Key feed"). These have unit tests only.

## 6 · Process and stand windows

As `docs/rules/build-process.md`, R22 item 4, R23 and R31: every code task posts a design note and gets two-lens rounds, each
lens a separate reviewer. ST9 changes `tools/stand`, so it is code: two lenses. ST10 changes only recordings: one round, one
lens, separate reviewer. QA records the runs. A hunt runs every 3 merges (R9), so about 5 in M4. Commits use the role
identities (R20). Faults of the original stay reproduced (R18), except R48's. A follow-up a player could notice is fixed before
the next task starts; every other follow-up is backlog (R30, R37). The gap register is swept at every wave end and before the
owner's play (R45 item 2).

**The owner's play (Q1).** As M3 did after wave 2 (R38 item 5), the owner plays after M4's wave 2, when the market, the
insurance, buying on the exchange, the property screen, the secretary, the pause, the credits and the advert are in; the
findings become fixes before wave 3.

**Stand window.** One window, opened by the coordinator when no task builds: ST9's stand change merged first, then ST7, ST8
(M3), ST9 and ST10 in one sitting or one night.

## 7 · Risks

- **Unreachable arms (the biggest).** The exchange's four panics and the broker's refusal cannot be reached on the stand early in
  a game (§ 1 fact 2). Their Real48 arithmetic and draw order are checked against the listing only, through grouping pins and
  the lenses, never against a run. A wrong grouping there would ship unseen until a long game reaches it. Mitigation: the pins,
  and SF1's seed finder kept for a later targeted run (reopen condition of § 3.3).
- **M3's GD1 may move the ground.** GD1 is the first comparison of a whole year with the original. A mismatch in the month end or
  `UpdateCarHouseMarket` changes what the market shows; § 3.1 (c) keeps GD4 behind GD1 for that reason.
- **KOM-237 holds MK1.** The remake's `Key` has no arrow keys today (`remake/app/src/ports/input.rs`); PR-237 adds them. If it
  stalls, the coordinator moves the arrow mapping into MK1 (R31).
- **Rebase churn.** Six wave-1 tasks and PR1 all change `handle_key`, the `Action` enum and the composition root's dispatch.
  Each conflict is small, but each rebase is checked by `git range-diff` and every check reruns (R39 item 2).
- **The hint line has no spare column.** «Tab Швидкість  ⌫ Звук  8 Рекорди  0 Пауза» is 41 characters (counted with Python `len`) for the
  41-column span of row 1 (columns 20 to 60, `rmk_hint_line`'s context). A terminal font that draws ⌫ two cells wide breaks it.
  PA1's render test measures it. Any change to the line's wording is the owner's, not the coordinator's, because R44 rules the
  text and delegates no form (R45 item 1, R31; architect N7); Q6 asks it now, so PA1 does not stop for it.
- **Uppercase keys on the stand.** The credits read 41h only, and the stand's key table has no uppercase letters
  (`tools/stand/src/script.rs` `key_word`); ST9 adds them first. A shifted word the feed hands out has not been tried.
- **Shared cells across players.** Market F-3 and the stale `car_value` and `house_value` show only with two players. Without
  Q2 (a) or (b) they are unit-tested only.
- **Task size.** MK1 (a screen, a cursor loop, two purchase rules, G15, a two-player test and five absorbed items) and EX1 (a
  screen, seven gates, the trip gates moved out of the bank) each read as more than a day (architect N10); expect the coordinator
  to split them at their design notes (R31), for example MK1's G15 and KOM-194 tests into a second task, and EX1's trip-gate move
  first. CR1's rising box is animation. None of these splits moves the critical path, which runs through EX1 only once.
- **Cost.** 14 tasks with two lenses each, about 5 hunts, and one stand window.

## 8 · The specs' open questions, and how each is settled

| question | settled by | how |
|---|---|---|
| `market.md` OQ-1 (the player loop's bound) | MK1 | closed from the listing as KOM-124 SPEC 30 says |
| `market.md` OQ-2 (the percent byte's meaning) | MK2 | already settled by `car.md` and `estate.md` State; the OQ points there |
| `market.md` OQ-3 (`car_value` after a breakdown) | MK1 | answered by market 14, 21, F-3 and car C3 (KOM-78 r2 QUAL 12) |
| `exchange.md` OQ-1 (the refusal region on the stand) | — | stays open: unreachable early (§ 1 fact 2); no rule depends on it |
| `exchange.md` OQ-4 (D and A rows at a value of 0.0) | PR1 | reproduced as listed (0000:4417, 0000:44AC) |
| `exchange.md` OQ-6, `turn-calendar.md` OQ5 (the secretary) | SC1 | the new rule, from the listing |
| `intro-credits.md` OQ3 (lowercase `a`) | CR1 | reproduced as listed: 41h only; Q4 decides the layout alias |
| `exchange.md` OQ-2, OQ-3, OQ-5 | — | unchanged; the chart and `RealRound` are M2's and stay as built |

## 9 · The backlog

**Absorbed** (each item is done in that task's PR; the rest of the issue stays open): KOM-120 S6, KOM-122 F5, KOM-124 SPEC 29
and 30 (market parts), KOM-78 r2 QUAL 12 (market part) and KOM-194 (MK1); KOM-188 r1 QUAL 10 and KOM-78 r1 QUAL 25, r2 QUAL 9
to 11 (MK2); KOM-76 r2 SPEC 4 (EX1); KOM-71's heating-oil term (SC1); KOM-221 F3 and KOM-71's pause-fill item (PA1); KOM-222
SPEC 1 (CR1); KOM-72 and KOM-59 SPEC 6 (AD1); KOM-222 SPEC 2 (EX3). Each absorbing task's approved writes cover its items.

**Searched and not absorbed:** a search of the 131 open issues for the M4 areas (`market.md`, `exchange.md`, `estate.md`,
`car.md`, secretary and 5294, pause, 57B9 and F10, the advert and 61CC, the author box and 57AE, `ShowYearResults`, insurance,
two players) also found KOM-47, KOM-60, KOM-70, KOM-88, KOM-127, KOM-133, KOM-136, KOM-153, KOM-154, KOM-188's other items,
KOM-193, KOM-202, KOM-219 and KOM-240. Their items are wording, naming or catalogue passes no M4 task's writes need, or
another capability's. They stay backlog (R30). KOM-240 item 5 (README naming G2 to G8 as unbuilt) is overtaken once M4's code
tasks merge; the coordinator decides then (R31).

## 10 · Questions for the owner

**Q1.**
- **Question:** Do you approve the M4 stories in `tracker/milestones/M4.md` and the 14 tasks of § 4, as adjusted by your answers to
  Q2 to Q6, with your play of the build after wave 2?
- **Why it blocks:** nothing is filed or built before Gate 1.
- **Options:** (a) approve as written; (b) approve, but leave the golden stages (ST9, ST10, GD4, GD5) to a later milestone: 4 tasks
  fewer, and no visit's draws are compared with the original in M4; (c) send back.
- **Recommendation:** (a). The visits make draws every replay will meet from M5 on, and the recording costs at most about 1.5
  machine hours.

**Q2.**
- **Question:** Should M4's golden tests include a game with two players, and how much of the turn order should it reach?
- **Why it blocks:** it decides ST10 and GD5, and the critical path (5 days with them, 4 without).
- **Options:**
  - (a) A short game that ends in quits (+2 tasks, up to about 50 machine minutes). Reaches the start with player 2 current, the
    wrap to player 1, the turn box, a quit that passes the turn on, the shared market cells a second player inherits (F-3) and the
    game end with everyone out. Does **not** reach the quit's year step (0000:5CAB), fault 5, or a year-end hand-over between two
    live players.
  - (b) Player 1 plays his whole year 2000 first (+2 larger tasks, up to about 3 h 45 min). Reaches all of (a), the year-end
    hand-over, a two-player score file, and the quit's year step, so fault 5's split of `year` and `year_number` is compared in
    memory; its visible effect (the score file named `00`) needs one more player-year and is not reached.
  - (c) None in M4 (2 tasks fewer): the shared cells are unit-tested only.
- **Recommendation:** (a). It compares every multi-player rule the visits read. What only (b) reaches belongs to the turn and
  calendar, which M4 does not change; choose (b) if you want those rules compared now, at about 3 more machine hours.

**Q3.**
- **Question:** Should M3's open tasks (KOM-181 to KOM-186) finish before any M4 task starts, or may M4's tasks share the slots?
- **Why it blocks:** it sets the order of the next two weeks and when M3's gate comes.
- **Options:** (a) M3 first, then M4 (about 2 to 3 calendar days with one slot idle); (b) interleave freely (no idle slot; M4
  may rework after GD1's fixes; M3's gate later); (c) M3 first by priority, an M4 wave-1 task takes a slot only when no M3 task
  is ready, GD4 waits for GD1, and one stand window serves ST7, ST8, ST9 and ST10.
- **Recommendation:** (c), for the reasons of § 3.1.

**Q4.**
- **Question:** On a Ukrainian or Russian keyboard layout, should the keys at the places of Z, N, D and A (Я, Т, В, Ф) work as
  those letters on the exchange and property screens, and Shift+Ф as A for the credits?
- **Why it blocks:** it decides the key mapping of EX1, PR1 and CR1; without it a player on the Ukrainian layout presses Z and
  nothing happens, as R36's owner complaint described for F-keys.
- **Options:** (a) yes, both letters work, labels unchanged (a departure); (b) no, Latin letters only, as the original; (c) (a),
  and the labels show both letters (wider rows, each checked against its window).
- **Recommendation:** (a). It costs a few lines in one key map, changes no rule, and keeps the original's labels.

**Q5.**
- **Question:** Should the author box and the quit advert keep their original colours, as R47 kept the intro's, or follow R33's
  readable colours?
- **Why it blocks:** it decides how CR1 and AD1 draw, and their departures entry.
- **Options:** (a) R33 applies to both: the author box's green letters become light grey (digits stay white); on the advert's
  first screen the black digits, the green letters and the black contact line on blue are all redrawn, and on its second screen
  the brown letters on cyan are too, so both advert screens lose their two-colour styling (§ 3.6); (b) both keep the original
  colours, as R47 did for the intro; (c) the author box keeps them, and both advert screens follow R33 as in (a).
- **Recommendation:** (a). All three screens are text meant to be read: the advert's black digits on blue (1.64:1) are R33's own
  example of unreadable text. Reopen if your play finds the lost styling matters more.

**Q6.**
- **Question:** If the four-key hint line «Tab Швидкість  ⌫ Звук  8 Рекорди  0 Пауза» does not fit its 41 columns on this Mac's
  terminal, may it put one space instead of two between its items?
- **Why it blocks:** R44 rules the line's text and delegates no form, so PA1 would otherwise stop for an answer (architect N7). The
  text is 41 characters for a 41-column span, and a font that draws ⌫ two cells wide makes it 42.
- **Options:** (a) yes, single spaces, only if PA1's render test shows it does not fit (38 characters); (b) single spaces always;
  (c) keep two spaces and drop «Tab» to «⇥» or another shorter label, which the owner names.
- **Recommendation:** (a). The text stays as ruled wherever it fits, and the fallback changes spacing only.

— CTO agent

## Architect review (revision 1)

**Reviewed:** revision 1 of this record and `tracker/milestones/M4.md`, both at ec3b403, against `spec/market.md`, `exchange.md`,
`estate.md`, `car.md`, `turn-calendar.md`, `intro-credits.md` rules 13 to 18, `bank.md` rules 3, 8, 9 and 12, `checklist.md` S4 to
S8 and S11, `high-scores.md` fault 3, `departures.md` § Pause screen draws, `docs/architecture.md`, `docs/test-strategy.md`,
`docs/rules/build-process.md` § Stand, `standards`, `tracker/rulings.md` (R1 to R48), `tracker/gaps.md`, `re/decomp/dc4.pas` and
`dc4.notes.md` (`SecretaryReport`, `PauseScreen`), `re/decomp/dc12.notes.md` § `61cc`, `spec/stand/runs/events-year-78563412/meta.txt`,
the tree at ec3b403 (`remake/domain/src/` `lib.rs`, `market.rs`, `car.rs`, `events.rs`, `start.rs`, `bank.rs`; `remake/app/src/`
`main_screen.rs`, `bank_visit.rs`, `ports/input.rs`; `remake/komersant/src/main.rs`; `tools/stand/src/script.rs`) and the
branch `kom-237-any-key-closes-box` (`remake/app/src/ports/input.rs`). Listing facts are from the committed `re/asm/0000.asm`;
`tools/regen.sh` was not run. Nothing that starts the game, the stand or a cargo build was run.

**Verdict: revision 2 first.** Two blocking points (B1, B2) and eleven non-blocking items (N1 to N11). The shape of the plan is
sound: option (c) of § 3.1, one visits recording with unit tests for the unreachable arms, and the secretary's rule written by
SC1. The blocking points are about what the two recordings can reach and how Q2 is put to the owner.

### Blocking

**B1. Risk (blocking, class (c)): Q2 (a) is credited with the quit's year step at 0000:5CAB and with fault 5, which its script
cannot reach; only (b) reaches them.**
- *Source:* `turn-calendar.md` rule 19 (`year += 1` only when the new index is below the old one, 0000:5CA5-5CAB) and rule 18.1
  (every player out with `quit_flag` set: `NextPlayer` returns without changing anything, 0DB6:14DE-14E5); fault 5 arises only
  through that step. § 3.2 (a) lists "the year step at 0000:5CAB" among what it covers, and ST10's rules column lists fault 5.
- *Failure:* ST10 under (a): setup leaves player 2 current; the first year end's `NextPlayer` (0000:0AC7) wraps to player 1, which
  is rule 16.6's `round_wrapped` step, not 5CAB. In January player 1 confirms Esc: `NextPlayer` moves to player 2, new index 2
  above old index 1, no step. Player 2 confirms Esc: everyone is out, `quit_flag` is set, `NextPlayer` returns with the index
  unchanged, 2 is not below 2, no step, and the loop ends (0000:5CC7). No run of (a) passes 5CAB, and the `year` /
  `year_number` split of fault 5 never appears, so GD5 passes with neither compared. Under (b), player 1's year end hands the
  turn to player 2, and player 2's quit wraps to player 1 below him: 5CAB runs and fault 5 shows at the next year end. The owner
  weighs (a) against (b) on coverage, and the record gives (a) coverage that only (b) has.
- *Correction:* strike the 5CAB step and fault 5 from § 3.2 (a) and from ST10's rules, add them to (b)'s "for", and restate Q2's
  options with that difference. Nothing is added to the plan.

**B2. Risk (blocking, class (c)): ST9 cannot show the secretary's due-date lines it claims, so no conditional line of the one
routine M4 specifies from scratch meets the original.**
- *Source:* `SecretaryReport` reads the due days of the **current** month only: the word at `DS:437E + 10*month + 2*p`
  (0000:536B-5385; for month 1, player 1 that is DS:438A, `lent_due_day`) and at `DS:43F6 + 10*month + 2*p` (0000:53D5-53EF;
  DS:4402, `credit_due_day`), `re/decomp/dc4.pas`. `bank.md` rule 8: the term is 1 to 11 months and its slot is `month + n`, minus
  12 above 12; rules 9 and 12 are the only writers of those days (a search of `spec/*.md`, `remake/domain/src` and
  `remake/app/src` for `credit_due_day`, `lent_due_day`, DS:4402 and DS:438A finds no other). ST9's script ends in January 2000
  and includes "F9 on a day with a due date".
- *Failure:* in January the slot is `1 + n`, 2 to 12, never 1, and no bank visit is possible before 1-Jan-2000. So F9 in ST9 shows
  the heating and oil lines, the birthday and the table, and never a due-date line; the court and sick-day lines need event arms
  the script does not plan. Every conditional line of the new rule is then checked only by SC1's unit tests, whose expected values
  come from the rule SC1 itself writes into `turn-calendar.md` (§ 3.4 (a)), reviewed by a spec lens that § 6 sends to compare the
  code with that same rule. That is the case `conventions` § 7 warns of: a reviewer whose specification comes from the work finds
  that the work matches it. A misread condition, for example the `[month, p]` index read as `[p, month]`, ships unseen, and GD4's
  "secretary" stage still passes.
- *Correction:* run ST9 on into February: a one-month credit or lend at its January bank visit (rule 8 with `n = 1`, slot 2), then
  F9 on a February day before the due day, with a GD4 stage on that screen. That is about 80 more keys, about a minute and a half
  a run at § 5's rate, and it crosses January's charged month end, which GD4 already waits for through KOM-182. And brief SC1's
  spec lens with `re/asm/0000.asm` 0000:5294-5747 as the ground truth for the new rule. Nothing is removed; without these, S4.2's
  conditions have no check that does not start from SC1's own reading.

### Non-blocking

- **N1. issue (non-blocking): MK2 cannot end the game it is tested to end.** Its test "a charge into negative cash calls
  `Bankruptcy`, and in a one-player game ends it" needs the market's outcome to reach the main loop. A visit is dispatched at
  `remake/komersant/src/main.rs:125` and returns `Result<(), GameError>` (`bank_visit.rs:29`); only `TickEnd::GameOver`
  (main.rs:120) ends play. MK2's writes hold neither `main.rs` nor `main_screen.rs`. Either MK1 gives the market visit an outcome
  that carries a bankruptcy's end, or MK2 gets the main-loop writes (R31).
- **N2. issue (non-blocking): two settlements of § 8 and Q4's departure have no writer.** PR1 settles `exchange.md` OQ-4 but may
  not write `spec/exchange.md`; CR1 settles `intro-credits.md` OQ3 but may not write `spec/intro-credits.md`. Under Q4 (a) the key
  alias is a departure (§ 3.5), but EX1 and PR1 may not write `spec/departures.md`; only CR1 and AD1 may, and only "per Q5".
- **N3. issue (non-blocking): § 3.1 (c)'s reason is not true of EX1.** It says the wave-1 tasks touch neither the month end nor
  the golden harness, and that GD1 can change nothing they read but the price lists. EX1's writes include
  `remake/app/src/month_end.rs` (the flag clear, `turn-calendar.md` rule 15), so a GD1 fix in the month end rebases against EX1.
  The conflict is small; say so, or move the clear to EX2.
- **N4. suggestion (non-blocking): keep the closing reason out of the domain as text.** EX1's goal stores "its reason in
  `msg_text`", a string[80] in the original (`exchange.md` State). Under `standards` S1 and the anti-pattern list, the domain keeps
  the reason's number (0 for F-2's empty text at the start), and the app turns it into «У нас » plus `ds_152c`..`ds_16ca`. One line
  in EX1's goal.
- **N5. suggestion (non-blocking): the purchases belong to the market module.** The owner tables of `estate.md` and `car.md` give
  buying a house and a car to `market.md` (rules 6, 7); the estate's own rule is E2, the sale, which is PR1's. MK1 creating
  `domain/src/estate.rs` and writing `car.rs` invites splitting rules 6 and 7 over three modules. Say what MK1 puts in each, or
  leave `estate.rs` to PR1. The shared-files list also leaves out `estate.rs` and `car.rs` (MK1, PR1) and `market.rs` (MK1, MK2).
- **N6. issue (non-blocking): Q5 understates (a) and (c).** *Reasoned:* the advert's first window is drawn in the frame background
  `DS:48E6`, which the main loop sets to 1, blue (0000:5B36-5B3B), unless a store between there and 0DB6:621A changes it
  (`re/globals.tsv` counts four stores; not traced). In mode 1 the digits are colour 0, black on blue (1.64:1, R33's own example),
  the letters colour 2, green on blue (about 4.27:1), and the contact line is written after `TextColor(0)` (`intro-credits.md`
  rule 18). So under (a) or (c) both advert screens lose their styling, not the second only. Confirm it from the listing and
  restate (a) and (c).
- **N7. issue (non-blocking): the hint line's fallback goes to the wrong decider.** § 7 lets the coordinator decide another form if
  «Tab Швидкість  ⌫ Звук  8 Рекорди  0 Пауза» does not fit. R44 rules that text and when «0 Пауза» joins it, and delegates no form;
  R45 item 1 has a ruling say "form decided by the coordinator on KOM-n (R31)" when it leaves one open, and R31 sends a change of
  what the player sees to the owner. Ask it now under Q1 (for example, one space instead of two before «0 Пауза»), or send the
  fallback to the owner.
- **N8. suggestion (non-blocking): S1.5 and S3.3 carry no grouping criterion.** S2.4 asks for a grouping test of every Real48
  formula of more than one operation; S1.5 and S3.3 do not, although MK2 (premium, percent) and EX3 (`L`, `f`, the proceeds) pin
  theirs. Once the stories bind, a reviewer cannot hold MK2 or EX3 on a missing pin. Add S2.4's sentence to S1.5 and S3.3.
- **N9. note: ST9's machine time assumes a script that is right first time.** The year recording's `meta.txt` says "corrective
  runs: none; run 1 used the predicted script": predicted, because every arm it met was modelled. ST9 is in wave 1, so none of the
  visits' draws (the closing roll, the car-trouble roll, the panic tests, the premium) is modelled when its script is written,
  and a desynchronised key lands on the main screen, where a digit is a command (R36). § 5's "two runs alone, plus one re-run"
  may become several stand windows. Either count the authoring runs in § 5, or let ST9's design note write the script against
  the merged MK1, EX1 and PR1 and take the window after them.
- **N10. note: task size.** MK1 (a screen, a cursor loop, two purchase rules, G15, a two-player test and five absorbed items)
  and EX1 (a screen, seven gates, the trip-gate module moved out of the bank) each read as more than a day; § 7's split route
  covers them. The other twelve read as about a day, ST9 at the edge.
- **N11. Nit:** § 3.2 (b) says "about 1.5 more machine hours"; § 5 gives about 2 h 15 min against 30 min, that is 1 h 45 min.

### Bounded contexts

Market, exchange and estate are **capability modules inside one bounded context**, not three contexts, and the record is right
to make them modules (`docs/architecture.md` § 2). The reasons:
1. **One language.** The glossary binds one term per concept across code, spec and tracker (Value 4). No term means one thing in
   one capability and another in the next, which is DDD Distilled's line for a context ("translate between contexts when
   meanings differ").
2. **Shared cells that must stay shared.** `car_value` has writers in the market, the car, the events and the bankruptcy;
   `land_price` is walked by the market and moved by the exchange's panics; both sit in one `Market` value today
   (`remake/domain/src/market.rs`). Separate contexts would need copies and translation, and a copy would break the stale-value
   faults R18 keeps (`market.md` F-3, `exchange.md` F-2, `estate.md` F2).
3. **One visit changes several.** A sale on F4 changes the estate's or the car's cells, the exchange's trade arrays and the
   money in one step.

The debt to name, not to fix: `Market` is a set of shared cells rather than an aggregate with an invariant. That is the
original's shape, and F-3 requires it.

### Checked and sound (16)

1. **Gap coverage.** G2 by MK1 and MK2, G3 by EX1 and EX2, G4 by PR1 and EX3, G5 by SC1, G6 by PA1 (with the hint line), G7 by CR1,
   G8 by AD1, G15 by MK1 (its bank test after E14). None is left out; G14 (KOM-237) and G17 (backlog) are rightly outside.
2. **Market rules in MK1 and MK2.** The strict `<` (rule 6, 0000:2CEB), F-1's order (rule 7), the treatment as the only gate
   (rule 3). From checklist S5's car 7918 and draw 0.88302: premium 0.88302 × 1979.5 + 791.8 = 2539.74, percent Round(32.08 + 70)
   = 102, as MK2 states.
3. **Exchange gates in EX1 and EX2.** The order (a) to (g) of rule 2; the refusal's `Random(5)` before the no-car test (rules 2,
   21); the closing `RandomReal` whenever gate (e) is reached and `Random(10)` only on closing (rule 4); the second panic draw only
   above `T` (rules 7, 11).
4. **PR1 and EX3.** Rules 14 to 20 and 22, F-2, `estate.md` E2, `car.md` C5. EX3's `L` = 88.5 × 1.86046 = 164.65 from checklist S8.
5. **SC1's lines** against `dc4.pas` 0000:5294-5747, and every cell it reads already exists in the tree: DS:438A and DS:4402 are
   `Accounts::lent_due_day` and `credit_due_day`, DS:04E4 is `EventState::court_case_pending`, DS:03BE the hospital days,
   DS:44B6 `oil_usage`. The plural's "else" arm (days above 31) is unreachable: the longest stay is `Roll(10) + 20`
   (`events.md`), and each sets, not adds.
6. **PA1** against rules 24, 25 and the departure F11 (b). Fact 3 holds: under the feed one pass runs, but its draws are the ones
   the departure moves off the stream, so a fed F10 would desynchronise the replay.
7. **CR1** against `intro-credits.md` 13 to 15 (41h only, Enter, the rise from 30 to 16, the key wait, the end at 15), and **AD1**
   against 17 and 18, including that neither `Halt(1)` path shows the advert.
8. **Fact 2, recomputed.** The start rating `Sqr(Ln(50000..100000) / 3)` is 13.0 to 14.7; with no car the refusal needs
   `Round(bc/38 - 1) >= 1`, so `bc >= 57`. A land purchase panic needs more than 2,000 acres; the sale panics need more than
   2,000 acres or 100,000 barrels.
9. **Figures.** Green on blue about 4.27:1 and colour 6 on 3 about 1.83:1, from the standard VGA values. The hint line is 41
   characters for columns 20 to 60.
10. **Count and path.** 14 tasks (7, 4, 1, 1, 1). From § 4's dependencies: EX1 day 1, EX2 and PR1 day 2, EX3 day 3, GD4 day 4,
    GD5 day 5; MK1, MK2, GD4 ends on day 3 once KOM-237 is merged.
11. **KOM-237.** `Key` on main has no arrow keys (`remake/app/src/ports/input.rs`); the PR-237 branch adds `Key::Other(u8)` with an
    arrow as its scan code plus 80h (Up C8h), which the market's cursor reads, so MK1's dependency is the right one. PR-237 is in
    review round 2 with changes requested; § 7's fallback covers a stall.
12. **KOM-182.** It is ready (`tracker/issues/INDEX.md`, "Now ready ... KOM-181 (SF1) and KOM-182 (GD1)"), and GD4 behind it is
    right; with B2's February it is needed, since GD1 holds the first charged month end.
13. **Clean Architecture.** Every rule write is under `remake/domain/src`, every use case under `remake/app/src`, every drawing a
    ‡ write under `remake/adapter-terminal`, the dispatch in `remake/komersant`. No task adds a port, a crate, a manifest entry or
    a § Checks line, so checks 1 to 6 of architecture § 9 stand. The credits and the advert have no domain module (§ 2), the pause
    decoration's generator is the adapter's (departure F11 (b)), and SC1 is a read-only use case over existing state.
14. **The stand.** `key_word` (`tools/stand/src/script.rs:56-76`) knows lowercase letters only, so ST9's first step is needed;
    1E41h is scan code 1Eh with ASCII 41h; `f9` and the arrows are already there. § 5's rate matches the year recording's
    `meta.txt`: 1,997 keys, 2,020.1 s.
15. **Quotations.** The `handle_key` comment in `main_screen.rs` and the comment at `main.rs:132` read as § 1 quotes them.
16. **Rulings cited.** R18 and R48, R23, R26 item 2, R31, R33 and R47, R36, R38 item 5, R39 item 2, R42 and R44, R45 item 2 say what
    the record says they do, apart from R44's form (N7). Q1, Q3 and Q4 each give options with their cost and a recommendation;
    the exceptions are Q2 (B1) and Q5 (N6).

### Sensitivity and tradeoff points

- **Sensitivity point: when ST9's script is written.** Machine time and the number of stand windows (N9).
- **Sensitivity point: PR-237's merge date.** MK1, MK2 and GD4 have two days of slack; a longer slip puts them on the critical path.
- **Sensitivity point: the one stand window (§ 6).** It ties ST9 and ST10 to M3's SF1 (KOM-181) through ST7 and ST8, so GD4 waits
  for SF1 although it does not depend on it.
- **Tradeoff point: Q2.** (b) buys multi-player faithfulness (5CAB, fault 5, a year-end hand-over with two live players) with
  about 1 h 45 min more of exclusive machine time; after B1, (a) covers less than the record says.
- **Tradeoff point: Q5.** Faithfulness (Value 1) against readability (R33); (a) spends the original styling of three screens
  (N6).

### Not covered

No stand run, cargo build or `tools/regen.sh` was run; every figure above is reasoned from the specs, the listing and the
recorded `meta.txt`. The absorbed issues of § 9 (KOM-120, 122, 124, 78, 188, 76, 221, 222, 72, 59, 194, 71) were not opened, so
whether each item fits its task's writes is not checked. `tracker/issues/INDEX.md` was read by search only. The advert window's
background (N6) was not traced in the listing. The holiday table of `turn-calendar.md` rule 10 and DR-3's revision-2 review
were not read in full.

— Architect agent

## Response to architect review — revision 2 — 2026-11-30

- **B1:** accepted. § 3.2, ST10's rules and Q2 now say what each option reaches. (a) reaches setup, the wrap, the turn box, the
  passing quit, F-3 and the end with everyone out, and not the year step at 0000:5CAB or fault 5, because `NextPlayer` returns
  unchanged when the last player quits (rule 18.1). (b) is redefined (player 1's year, then player 2's quit, which wraps to player
  1 below him) so that it reaches the year step; fault 5 is then compared in memory, and its visible effect (the score file `00`)
  needs one more player-year, which the record says. The recommendation stays (a), with the reason restated: what only (b)
  reaches belongs to the turn and calendar, which M4 does not change.
- **B2:** accepted. ST9 takes a one-month credit at its January bank visit and runs into February, F9 on a February day before
  the due day, with a `memdump` of the due day and a GD4 stage on the report. SC1's spec lens is handed `re/asm/0000.asm`
  0000:5294-5747 as ground truth and checks the rule against it before the code against the rule (§ 3.4, SC1's tests), and SC1
  tests the `[month, p]` index with a due day in another month and for another player.
- **Non-blocking items:**

| item | answer | where |
|---|---|---|
| N1 (MK2 cannot end the game) | accepted: MK2 gets the main-loop writes, `main_screen.rs` and `main.rs` | § 4 preamble, MK2 |
| N2 (no writer for two settlements and Q4's departure) | accepted: PR1 writes `spec/exchange.md` (OQ-4), CR1 `spec/intro-credits.md` (OQ3); EX1, PR1 and CR1 write `spec/departures.md` per Q4 | § 4 preamble, EX1, PR1, CR1 |
| N3 (§ 3.1's reason not true of EX1) | accepted: § 3.1 names EX1's one-line flag clear in `month_end.rs`; it stays in EX1, because the flag is EX1's state | § 3.1 |
| N4 (the closing reason as text in the domain) | accepted: the domain keeps the reason's number, the app the text | § 4 standards, EX1 |
| N5 (the purchases belong to the market module) | accepted: MK1 writes `market.rs` only; PR1 creates `estate.rs` and writes `car.rs`; the shared-files list is completed | § 4 standards, MK1, shared files |
| N6 (Q5 understates (a) and (c)) | accepted, and the background traced: `[0x48e6]` is stored only at 0000:1A8A (inside `DrawMainScreen`, one call, 0000:5B33), 0000:5ACB, 0000:5B3B and 0DB6:6328, so the advert's first window is blue in play; Q5 names both advert screens | § 3.6, Q5 |
| N7 (the hint line's fallback) | accepted: any wording change is the owner's; asked now as Q6 | § 7, Q6 |
| N8 (grouping criteria in S1.5 and S3.3) | accepted: M4.md S1.5 and S3.3 carry S2.4's sentence | `tracker/milestones/M4.md` |
| N9 (ST9's machine time) | accepted: § 5 allows up to three authoring runs per recording; ST9's design note writes the script against whichever visits are merged; ST9 and ST10 may take their own window if SF1 is late | § 5, ST9 |
| N10 (task size) | agreed: MK1 and EX1 are named as likely splits, with the split each would take; neither moves the critical path | § 7 |
| N11 (the hour figure) | accepted: § 3.2 now says about 1 h 45 min, up to about 3 h with authoring runs | § 3.2 |
| Bounded contexts | kept as written: market, exchange and estate are modules of one bounded context, with the named debt | § 4 standards |
| Sensitivity: PR-237's date | noted: § 7's fallback stands (the coordinator moves the arrow mapping into MK1, R31) | § 7 |

- **Not applied:** none. The count (14 tasks) and the critical path (5 agent-days) are unchanged; Q6 is new.

— CTO agent

## Architect check (revision 2)

**Checked:** revision 2 at 22b756e (`git diff 0f27952 22b756e` over this file and `tracker/milestones/M4.md`), against the sources
of the revision-1 review. This check asks only whether B1 and B2 are closed and whether the changed lines bring a new blocker.
`re/asm/*.asm` was searched for `[0x48e6]` and `DrawMainScreen`. Nothing was run.

**Verdict: ready for the owner.** B1 and B2 are closed. Nothing new blocks. Two non-blocking items follow (R2-N1, R2-N2).

### The blocking points of revision 1

- **B1, closed.** § 3.2, ST10's rules and Q2 now say that (a) reaches neither the year step at 0000:5CAB nor fault 5, with the reason
  (rule 18.1). Redefined (b) does reach the step: player 1's year end hands the turn from 1 to 2 with no wrap, so `year` stays 2000
  and `year_number` becomes 1 (rule 16.7). Then player 2's quit makes `NextPlayer` return to player 1, below him, and 0000:5CAB
  makes `year` 2001 while `year_number` stays 1. That is fault 5's split, as the record says. It also says honestly that fault 5's
  visible effect (the `00` file name) needs one more player-year. The options now state their costs in machine time
  (up to 50 min against up to 3 h 45 min). The recommendation stays (a), and its reason now matches what (a) reaches.
- **B2, closed.** ST9 takes a one-month credit in January and runs into February, with F9 before the due day, so the line shows
  (bank rule 8: slot 2; rule 9: day `day_of_month - 1`). GD4 has a stage on that line. SC1's spec lens is handed 0000:5294-5747 as
  ground truth, and that is now in S4.2 as well. SC1 also tests the `[month, p]` index against a due day of another month and of
  another player. ST9's 40 days at about 5.4 keys a day give about 215 keys, as § 5 says.

### The non-blocking items of revision 1

N1 to N9 and N11 are applied where the response table says. N10 is acknowledged in § 7. N6's trace holds: the listing stores
`[0x48e6]` at 0000:1A8A (3, inside `DrawMainScreen`), 0000:5ACB and 0000:5B3B (1) and 0DB6:6328 (3, lin 13E88). `DrawMainScreen` has
one call, at 0000:5B33, before 0000:5B3B, so the advert's first window is blue. Q6 is in the question form. Its options are fair
and its figure is right: 41 minus 3 is 38.

### Non-blocking

- **R2-N1. issue (non-blocking): ST9's due-day memdump address is one month off.** ST9 gives it as "DS:4402 + 10 × month". By
  `dc4.pas` 0000:53D5-53EF the cell is `DS:43F6 + 10*month + 2*p`. For February and player 1 that is DS:440C. The record's formula
  gives DS:4416, the March slot, which would record 0 and back a wrong `mem` row. Write it as `DS:43F6 + 10*month + 2*p` (DS:440C).
  ST9's design note can also fix it.
- **R2-N2. Nit:** § 3.2 (b) says fault 5 is compared in memory through DS:03A8 and DS:03A3. ST10's `memdump` list names `year`
  but not `year_number` (DS:03A3). Under (b), add it.

### Not covered

As in revision 1. The unchanged parts of the record were not read again.

— Architect agent
