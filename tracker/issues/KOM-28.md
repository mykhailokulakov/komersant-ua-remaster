# KOM-28 — SP3 — Spec: estate, car, restaurant

- **Status:** Done
- **Wave:** 4
- **Depends on:** KOM-21 (X1), KOM-3 (GL1)
- **Branch:** `kom-28-sp3-spec-estate-car-restaurant`
- **Source:** DR-1 revision 4 § 9, task SP3, approved by R8 (2026-11-22)

## What it builds

All SP tasks depend on X1 and GL1. Writes `spec/<capability>.md` for each capability below, where every rule cites `seg:off` and uncertain points are Open questions; may extend the glossary (DR-1 § 9 wave 4). Capabilities: **estate, car, restaurant**.

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Each of `spec/estate.md`, `spec/car.md`, `spec/restaurant.md` exists and describes its capability (estate, car, restaurant) (S5.1).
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

- `spec/estate.md`, `spec/car.md`, `spec/restaurant.md`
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

**Pre-flight:** matched. Branch `kom-28-sp3-spec-estate-car-restaurant` is on `main` 861755d (KOM-21 and KOM-3 merged). `tools/regen.sh` reproduces sha256 `bdd87d78…f27b`. `spec/estate.md`, `spec/car.md` and `spec/restaurant.md` do not exist yet. The routine names below are rows of `re/symbols.tsv`.

**Files I will write** (each with Overview · State · Rules · Screens and texts · Random draws · Faults of the original · Open questions):
- `spec/estate.md`: house (rooms) and land. Covers `0000:298C` MarketBuyCarOrHouse (house column), `0DB6:0FD1` UpdateCarHouseMarket, `0000:4399` PropertyExchange (land and oil exchange of F4, dc4), the house-fire arm and `DS:4698` in `U05D0.proc_19ce` (dc5, `05D0:210D`, `05D0:21B5`, `05D0:21ED`), and the estate-loss arms of dc6 and dc7 (requisition `05D0:28C7`, homeless illness `05D0:2E22`, trouble at home `05D0:2FA0`, earthquake and bomber `05D0:3A40`, parcel `05D0:3D2A`). Those event arms are described only as far as house or land changes. Their roll tables stay with SP4 (KOM-29), reached by link. The house and land bills in `0000:020E` MonthEnd are SP1's. I link them from the estate rules and do not copy them. I keep the fault "old rate charged, new rate shown" (dc1 OQ3, `DS:4480`/`DS:4486`) in `estate.md`, because it is the estate's rate. SP1 gets a link.
- `spec/car.md`: car. Covers MarketBuyCarOrHouse (car column, insurance offer `0000:2903`-`0000:3165`), `0000:1B21` CarBreakdown, `0000:1C73` NoCarCannotWalkTo and its call sites, the breakdown chance per visit (bank route per dc2, exchange route per dc3; addresses to be taken from the listing), the accident arm `05D0:21F5` with the payout (`05D0:2298`), the parking-fine and confiscation arms, and `DS:3FF4`, `DS:4879`, `DS:44C2`, `DS:45EA`, `DS:4691`, `DS:4697`.
- `spec/restaurant.md`: `05D0:02E6` RestaurantVisit (visit count, party, stranger's oil offer, bill, the stolen-oil flag and the later police arm by link to SP4), the Color Music window, and `0DB6:5488` OpenMusicFile and `0DB6:54D3` PlayMusicStep (dc12). `DS:469C`, `DS:46A1`, `DS:4696` and the PlayJingle fallback (dc5 line 32) are included. COMCASE.CMR rules are cited from `spec/comcase-cmr.md` and not rewritten, but the KOM-39 owner corrections are applied in `restaurant.md` (see Q below).
- `spec/glossary.md`: additions only (rows for terms I use that are missing, each with a real `seg:off`, in the table's 7-column format). Candidates are insurance premium, insured, breakdown, stranger, Color Music and land bill.
- `tracker/prs/PR-<n>.md` (the PR file). No other file.

**Faults, as R18 "fault of the original (R18), reproduced"** (each cited from the listing, which I have re-read):
1. Insurance flags (DC3 Q3): `DS:4697` is stored only at `0000:301C` and `DS:4698` at `0000:310A`. The test at `0000:310D`/`0000:3114` reads both. A stale flag from an earlier purchase makes the premium be charged although the player declines. Both are single bytes shared by all players. `DS:4697` is never cleared. `DS:4698` is cleared at `05D0:21ED` and `05D0:2378`.
2. House id before the affordability check (DC3 Q4): `0000:2DE9` stores `DS:487E[p]` first. The car branch stores at `0000:2D01`, after the check. The `NotEnoughMoney` call is at `0000:2DCF`. I have verified this against the listing (DC3 left it "to confirm in the stand").
3. Old rate charged, new rate shown (DC1): MonthEnd house bill (`0000:06CF`-`0000:0753`) adds `house_value * rate`, then redraws `Random(15)+7`/100 and shows `new rate * base`. The same holds for land (`DS:4486`).
4. Car accident (DC6): the payout at `05D0:2298` tests `DS:4697` (car flag). The message "Мы выплатим N% стоимости машины!" is gated by `DS:4698` (house flag, `05D0:2340`), and `DS:4698` is cleared at `05D0:2378`.

**How I will check coverage:** a table in the PR file lists every routine and arm in my area from `re/symbols.tsv`, `re/procs.tsv`, and the dc3/dc4/dc5/dc6/dc7/dc10/dc12 notes. Each row gives the spec section that covers it, or the SP file that owns it. A grep of every `DS:` address that `re/globals.tsv` ties to house, land, car, insurance or restaurant is run against the three files. A script (uncommitted per R11 D4, output quoted in the PR) checks that every rule line carries an `SSSS:OOOO` or `DS:OOOO` (R13), that no address form other than R13 appears, and that the GL1 `awk` check passes. I also run `regen.sh`, `real48.py 84 0 2000` and the other `build-process` § Checks.

**Facts it rests on:**
- R7 and the KOM-39 owner comment: rounds 2 to 4 of the restaurant tune happen only in the 30% stranger branch with `stolen_oil_flag[p] = 0` (dc5 Mechanics 4). The greeting shows only when `DS:469F <> 0`. `DS:46A1` means "COMCASE.CMR is present and open" (`0DB6:54C1`), and PlayJingle is the fallback when it is 0 (dc5 line 32).
- Hunt 4 F2/F8 (`tracker/hunts.md`): `DS:4693` is the market size, `DS:4878[p]` is the car number and `DS:487E[p]` the room count. Accident chance is `0.009/(k²+1)` (dc6 line 34).
- `DS:3FFA` is a receivable and `DS:4018` the player's debt (KOM-49 H2-1). It matters only for the MonthEnd link.

**Open conflicts so far (R17):**
- dc6 and dc5 call `DS:4878`/`DS:487E` "level" (dc3 and `globals.tsv` say car number and rooms). I follow `globals.tsv` and list it for dc6/dc5 follow-up.
- `DS:4691`/`DS:4692` are `?` in `globals.tsv` and "not read" in dc3. dc6 reads `DS:4691` at `05D0:227E` and dc5 reads `DS:4692` at `05D0:20F3`. I will state the payout percentage as read there. I have not yet settled the 80..105 range, which is computed and not observed (an Open question).
- `spec/comcase-cmr.md` says the restaurant always plays four rounds. It says `DS:46A1` is a Color Music switch. Both are wrong (KOM-39 owner comment). That file is KOM-39's. I will state the right rule in `restaurant.md`, list the conflict in the PR, and not edit `comcase-cmr.md`.
- dc5 and dc6 notes say "linear address" but the values written are `05D0:` offsets. The listing prints linear `5D00 + offset`, so I cite `05D0:OOOO` throughout (for example `07F98` is `05D0:2298`).

**Questions for the owner session:**
1. May the `estate.md` rules cover the PropertyExchange land and oil exchange (F4), or does SP2 (exchange) own it? I propose SP2 owns the oil and money side, and `estate.md` has land acreage rules that link SP2.
2. The brief gives "COMCASE.CMR per `spec/comcase-cmr.md`". I read that as citing its format and note rules. `restaurant.md` states only the restaurant's own use. Tell me if you want it restated in full.

— implementer agent
