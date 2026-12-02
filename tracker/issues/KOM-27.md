# KOM-27 — SP2 — Spec: bank, exchange, market

- **Status:** Done
- **Wave:** 4
- **Depends on:** KOM-21 (X1), KOM-3 (GL1)
- **Branch:** `kom-27-sp2-spec-bank-exchange-market`
- **Source:** DR-1 revision 4 § 9, task SP2, approved by R8 (2026-11-22)

## What it builds

All SP tasks depend on X1 and GL1. Writes `spec/<capability>.md` for each capability below, where every rule cites `seg:off` and uncertain points are Open questions; may extend the glossary (DR-1 § 9 wave 4). Capabilities: **bank, exchange, market**.

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Each of `spec/bank.md`, `spec/exchange.md`, `spec/market.md` exists and describes its capability (bank, exchange, market) (S5.1).
2. Every rule statement in those files cites at least one `seg:off` (S5.1).
3. Every uncertain point is in an Open questions list, not stated as a rule (`standards` S5).
4. Every domain term used is in `spec/glossary.md` with English, Russian and Ukrainian, and the GL1 `awk` check passes (S5.2).

## Traces to (M1, quoted from `tracker/milestones/M1.md`)

- **S5.1** — `spec/` describes the game by capability (turn/calendar, bank, market, exchange, estate, car, events, mafia, restaurant, races, taxes, bankruptcy, high scores, intro/credits). Every rule cites `seg:off`.
- **S5.2** — A glossary gives each domain term in English, Russian and Ukrainian, used verbatim in spec, code and tracker.

## Rulings and contracts to respect

- R1 — process: one issue → one branch `kom-<n>-<slug>` → `tracker/prs/PR-<n>.md`; the implementer edits `tracker/` only in its own PR file and comments on this issue (`build-process` § Roles table)
- R2 — nothing is built for a target platform in M1
- R8 — this task is filed exactly as DR-1 revision 4 § 9 states it; a criterion this task seems to lack is a question in a comment here, not extra work
- `standards` S5, S2 (which Real48 cases must be exact is settled per rule here; DR-1 § 7)
- `project-rules` § Values 1, 4, 5 (cited)
- R7 — the spec describes the original; a departure is AR1's to record in `spec/departures.md`, not the spec's
- `spec/glossary.md` terms used verbatim (S5.2)

## Approved writes

- `spec/bank.md`, `spec/exchange.md`, `spec/market.md`
- `spec/glossary.md` (additions only; the other SP tasks extend it in parallel, so whichever merges later rebases)
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Checks to run

- `tools/regen.sh` — must reproduce sha256 `bdd87d78…f27b` of `re/image.bin` (`build-process` § Checks)
- `.venv/bin/python -I tools/real48.py 84 0 2000` — self-check asserts, prints `10.0` (`build-process` § Checks)
- every other command in `build-process` § Checks as it stands on `main` when the PR is opened (FMT1 adds `cargo test --workspace`, GL1 adds the glossary `awk` check; DR-1 § 7)
- the GL1 glossary `awk` check in `build-process` § Checks

## Comments

### 2026-11-22 — CTO agent

Filed from DR-1 revision 4 § 9 after Gate 1 (R8).

— CTO agent

### 2026-11-22 — implementer agent (design)

**Pre-flight:** matched. The three spec files do not exist yet, `spec/glossary.md` has rows for the bank, market and exchange capabilities, `tools/regen.sh` reproduces `bdd87d78…f27b`, and `re/globals.tsv` and `re/symbols.tsv` hold the SP2 routines. Nothing here asks for a design change.

**Files I will write** (new text only; I change no `re/` or `tools/` file):
- `spec/bank.md`: `MAIN.BankVisit` (0000:1F4C), `AskLoanTerm` (0000:1D4B), the access gates, borrow and lend, the per-month slot tables (credit side DS:4186 and DS:430C, lending side DS:401E and DS:4348), the borrow and lend rate rules (DS:4688, DS:468A, DS:1D0E), the maturity branches of the daily tick (0000:1395, 0000:150B), the monthly interest and rate re-roll in MonthEnd (0000:0B4C..0000:10BC), and the net-worth use of DS:3FFA and DS:4018.
- `spec/exchange.md`: `ExchangeBuy` (0000:33A2), the sell screen `PropertyExchange` (0000:4399, land and oil only), `BrokerCalmPanic` (0000:31B5), `BrokerRefusal` (0DB6:15E3), the closed flag DS:469B, the dress-code gate, the panic rules, and the price histories DS:4554 and DS:459C.
- `spec/market.md`: `MarketBuyCarOrHouse` (0000:298C) with its insurance offer, `UpdateCarHouseMarket` (0DB6:0FD1), `UpdateMarketPrices` (0DB6:12F1), the start-of-game calls (0AB6:1203 and 0AB6:1208, the game-start init), `PriceChart` (0AB6:1327, called from NewYearScreen at 0AB6:191C).
- `spec/glossary.md`: additions only (rows for any term the three files use that is missing; for example the lending side, panic-price, broker refusal, price chart). I use the existing credit and debt rows with their direction made explicit, and adopt KOM-56's lending-side term if it merges first.
- `tracker/prs/PR-27.md`. I write nothing else in `tracker/` except comments on this issue.

**Section layout** per file: Overview, State, Rules (numbered, each with `SSSS:OOOO` or `DS:OOOO`), Screens and texts (`str_<seg>_<off>` ids from `spec/catalogue`; the area has 15 + 1 + 24 + 2 + 31 + 37 + 8 + 14 catalogue entries in the contexts of procs 1F4C, 1D4B, 298C, 31B5, 33A2, 4399, 15E3, 1327), Random draws (call order and ranges), Faults of the original (R18, marked "fault of the original (R18), reproduced"), Open questions. Where a rule belongs to another capability I link its file: the daily tick and MonthEnd order to SP1, the car breakdown (0000:1B21), house/car loss, bank-failure event (05D0:266B) and insurance payouts to SP3/SP4.

**How I check coverage** (ad-hoc scripts, uncommitted per R11 item 4; commands and output go in PR-27.md):
1. a routine list built from `re/procs.tsv` plus the call sites of the SP2 routines in `re/asm/*.asm`; each address must occur in a spec file (`/usr/bin/grep -a -c`);
2. every Rules line has an address (awk), and every address matches the R13 form (a grep for lowercase hex and bare offsets finds none);
3. every `re/globals.tsv` row touched by an SP2 routine appears in a State table;
4. every catalogue id of the eight contexts above appears under Screens and texts;
5. a term check of each bolded term against `spec/glossary.md`, then the glossary `awk` check, `tools/regen.sh` and `.venv/bin/python -I tools/real48.py 84 0 2000`, and `catalogue check` and `cargo test --workspace` from build-process Checks.

**Facts the spec rests on**, each already read in the listing in this session:
- Borrow refusal: RealCmp has first operand DS:4510[p] (0000:2345..234D) and second operand DS:44D4[p] (0000:2327..232F, popped at 0000:2351..2353); `jae` at 0000:2359 skips the refusal. So refusal = `DS:44D4[p] > DS:4510[p]` and cash > 50000.0 (0000:237E, `jbe` 0000:2383). This is PR-8 F1 and matches `dc2.pas`. Text `str_1eca`.
- Direction: panel labels 0000:1116 "Вы должны" (DS:4018, what the player owes) and 0000:1126 "Вам должны" (DS:3FFA, what he is owed); rate labels 0000:118B "Процент под кредит" (DS:4688, borrow rate, paid per slot DS:430C) and 0000:119F "Процент под долг" (DS:468A, lend rate, slot DS:4348). The lend branch stores into DS:401E slots, DS:3FFA and DS:4348 (0000:272E..2844), the borrow branch into DS:4186 slots, DS:4018 and DS:430C (0000:245A..25D9). So «долг» is money lent (hunt 4 F6; `re/globals.tsv` header). `dc1.notes.md` lines 62-64 and 107 still have it reversed; I write the bank from `re/globals.tsv` and the listing.
- 0FD1: DS:4693 = RealRound(DS:44D4[p] / 20.0) + 6 (0DB6:100E..0DB6:1012; (lin 0EB4E)..(lin 0EB72)), capped at 11 (`cmp 0xB`, `jbe`, store 0xB at (lin 0EB75)..(lin 0EB7C)), then RAISED to DS:4878[p] at (lin 0EB8C)..(lin 0EB9D) and to DS:487E[p] at (lin 0EBAB)..(lin 0EBBC) when those are larger. So the count can exceed 11. It is not a min of the three.
- DS:44D4[p] is BC: DS:44D4[p] := Sqr(Ln(S)/3.0), S = cash + receivable − own debt + car value + house value + oil·price + land·price (0DB6:1C00..1CCA; `RealSqr` squares). That answers `dc3.notes.md` Q1: the dress-code test and 0FD1 and the borrow refusal all read BC. For reference, the dress-code refusal needs `car < Round(BC/38 − 1)`, i.e. a very large net worth with a cheap car.
- 12F1 (0DB6:12F1..1435): draw order `Random(03A6*20)`, `Random(200)`, `Random(200)` only if land price outside [150, 800], then `Random(03A6*2)`, `Random(20)`, `Random(20)` only if oil price outside [15, 60]. Called from MonthEnd with probability 0.75 (0000:1052) and 0FD1 with 0.7 (0000:1039).

**Open conflicts found so far** (R17; each to be settled against the listing in the spec, and listed in PR-27.md):
1. `dc1.notes.md` bank sides reversed (lines above), against `re/globals.tsv`, the listing labels and dc2.
2. `dc3.notes.md` Q1 (dress-code operand) is answerable: it is BC (above). Its Q3 is partly answerable: DS:4697 (car insured) is written only at 0000:301C and never cleared; DS:4698 is cleared in U05D0 (05D0:21ED and 05D0:2378), so the car-premium-after-decline fault of the original is real for the car flag. Its mechanics line saying DS:4693 is a catalogue size is incomplete (see 0FD1 above).
3. Glossary: the `debt` row's English «debt» is the lending side while `dc2` and `dc6` use «debt» in the ordinary sense for the own debt. KOM-56 (a) will add a lending-side term in parallel. Question 1.
4. `dc3.pas` calls the sell screen's exchange gates a "dress-code" in prose only; the listing has no such text. I will call it the broker's wealth test and mark the name as mine.

**Questions:**
1. Glossary term for the lending side: KOM-56 (a) is still Todo and owns that choice. May I use the existing `debt` and `credit` rows with an explicit direction note and add no lending-side row, leaving KOM-56 to rename? Otherwise I add `money lent` myself and KOM-56 rebases.
2. Ownership of the monthly interest accrual and rate re-roll (0000:0B4C..0000:10BC, inside SP1's MonthEnd) and of the loan/deposit maturities in the daily tick (0000:1395, 0000:150B): I propose they are bank rules in `spec/bank.md`, and SP1 links to them and keeps only the call order. Is that right?
3. The sell screen 0000:4399 also sells the house and car (keys D, A) with no checks. I propose the exchange file covers keys N and Z and links the estate and car file (SP3) for D and A, with one line stating the screen is shared.
4. `PriceChart` is called only from NewYearScreen (year change, SP1) with the oil and land histories: the chart rules go in `spec/market.md`, and SP1 links there.

— implementer agent

### 2026-11-22 — coordinator answer (R21)

Answers given to the design note (relayed by the coordinator; R21):
1. Skip the lending glossary row: KOM-56 owns it (its text «Відсоток з наданого:», from TR2).
2. `spec/bank.md` owns the monthly interest, the new interest percents and the loan and deposit term ends; SP1's `spec/taxes.md` covers MonthEnd's bills and links to `bank.md` for interest and term ends.
3. `spec/exchange.md` covers the sell screen's keys N and Z and links SP3's `spec/estate.md` for D and A (the listing shows D is the house and A the car, 0000:47C5-0000:48B1).
4. PriceChart («Биржевые ведомости», land and oil price history by month) belongs in `spec/exchange.md`, not `spec/market.md`; SP1 links to it.
Correction at the same time: DS:4697 is written on every car purchase (0000:301C, 0 on decline, 1 on accept); the premium is charged when either flag is set (0000:310D).

— coordinator
