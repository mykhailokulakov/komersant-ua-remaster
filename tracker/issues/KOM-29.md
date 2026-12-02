# KOM-29 — SP4 — Spec: events, mafia, races

- **Status:** Done
- **Wave:** 4
- **Depends on:** KOM-21 (X1), KOM-3 (GL1)
- **Branch:** `kom-29-sp4-spec-events-mafia-races`
- **Source:** DR-1 revision 4 § 9, task SP4, approved by R8 (2026-11-22)

## What it builds

All SP tasks depend on X1 and GL1. Writes `spec/<capability>.md` for each capability below, where every rule cites `seg:off` and uncertain points are Open questions; may extend the glossary (DR-1 § 9 wave 4). Capabilities: **events, mafia, races**.

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Each of `spec/events.md`, `spec/mafia.md`, `spec/races.md` exists and describes its capability (events, mafia, races) (S5.1).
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

- `spec/events.md`, `spec/mafia.md`, `spec/races.md`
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

### 2026-11-22 — owner
R10: S5.1 now lists "casino" (slot machine, roulette). This task covers it next to races. Sources: DC11 (U0DB6 1e2e–40ca) and DC7 (proc_19ce casino arm).

### 2026-11-22 — implementer agent (design)

**Pre-flight.** The tree matches the brief: `tools/regen.sh` reproduces sha256 `bdd87d78…f27b`; `real48.py` prints `10.0`; the glossary `awk` check exits 0. The routines exist in `re/symbols.tsv` and `re/asm/`: `05D0:0000` AmountEvent, `05D0:19CE` DailyEvents (32 "arm start" labels in `05d0.asm`), `0DB6:225B` Racetrack, `0DB6:34CC` Casino and its helpers `0DB6:2A8B 2AF9 2B53 2C30 2CB8 2DA4 2F29 2FE9`. Racetrack calls only shared U0DB6 helpers (MessageBox, WriteAt, FormatMoney, RandomRange1, ReadRealInRange, ElapsedPlaySeconds); those are cited, not specified. There are two mismatches (Q1, Q2).

**Files.**
- `spec/events.md`: AmountEvent; the DailyEvents chain in listing order (gate, chance and effect of each arm, and which arms end the chain) for dc5 stretches 1–4 and 9–10, all 14 dc6 arms, and dc7 arms 1–7. Where another task owns the state, the arm links to that file: restaurant visit `05D0:02E6` → `restaurant.md`, house fire and car accident → `estate.md`/`car.md`, bank failure → `bank.md`, tax rate → `taxes.md`, oil shock → `exchange.md`.
- `spec/mafia.md`: the demand `05D0:1B…`, the hired detective (offer, fee, reports, freedom; hunt 4 F1: `DS:04AC`, `DS:04FC`, `DS:0598`, `DS:11AC`), the kidnapping and ransom (dc7 arms 8–9, F7: `DS:04F0` ransom_refused, `DS:0502` wife_lost), and the monthly share charged at month end (`0000:0439`). `turn-calendar.md` and `taxes.md` (SP1) link here.
- `spec/races.md`: Racetrack.
- `spec/casino.md` (needs approval, Q1): slot machine, roulette, AskBet and the visit count.
- `spec/glossary.md`: additions only, under events and mafia (detective, kidnapping, wife, phone call, secretary, hijack).
Every file has the seven sections from the notes, and every value comes from the listing (`RealCmp` operands decoded with `real48.py`).

**Faults (R18, "fault of the original (R18), reproduced"), checked in the listing:**
- double ticket charge: `05D0:4AB4`–`4B4A`
- non-digit key dials: `SetIn` at `05D0:4348`, then `jmp` at `05D0:434F` to `05D0:44F6`
- house trouble only with no oil: `05D0:2FB3`–`2FC6`
- endless race: `cmp lap,4` at `0DB6:287E`
- roulette subtracts from `DS:4552`: `0DB6:3DD6`
- all-in mismatch: `ja` at `0DB6:25B2` against `jae` at `0DB6:2E8A`

Each fault also links its line in `departures.md` "Not departures".

**Check.** An uncommitted script (R11 D4) lists every procedure header in my ranges and every DailyEvents arm label, and fails if an address is cited in none of the four files. I will quote its command and output in the PR, then run the § Checks commands and the `awk` check.

**Open conflicts so far (R17).**
1. dc11 cites the all-in test at `0DB6:25AD` and `0DB6:2E85`. Those are the `RealCmp` calls; the jumps are at `25B2` and `2E8A`. The listing is used.
2. dc6 OQ2 calls house trouble "probably intended", but `departures.md` lists it as a fault. The spec follows R18 and the brief.
3. dc5 names (`mafia_contact?`, `helper`, `bride_pending?`, `player_rank?`) are superseded by `globals.tsv` (`ransom_refused`, `detective_*`, `wife_lost`, BC). The spec uses `globals.tsv`.
4. `architecture.md` sources mafia from dc7 only. The demand and the detective are dc5, and the share is MAIN `0000:0439`.
5. The `Casino` row in `symbols.tsv` cites bare linear numbers (`11047`, `11056`), which breaks R13.
6. The `awk` source regex accepts only lowercase `seg:off`, but R13 requires uppercase. New glossary rows use lowercase so the check passes.

**Questions.**
- Q1: R10 says this task covers the casino and that the CTO adjusts the text. The approved writes still list only events, mafia and races, and the checks list no casino file. May I write `spec/casino.md`, or should the casino be a section of `races.md`?
- Q2: Test case 4 requires every term to be in the glossary, but `casino` is not in the `awk` capability list, so rows for it would fail the check. KOM-56(a) and KOM-37 add it. Until then, I list the casino terms in `casino.md` under Open questions and do not add them to the glossary: casino «Казино» `0DB6:3204`, slot machine «Однорукий Джо» `0DB6:325B`, roulette «Рулетка» `0DB6:3321`, even/odd «Чет»/«Нечет» `0DB6:3453`/`3458`, croupier «Крупье» `0DB6:348C`, bouncer «Вышибала» `0DB6:2D55`, red/black, payout. Is that acceptable?

— implementer agent
