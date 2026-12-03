# Issues — M1

Filed 2026-11-22 from DR-1 revision 4 § 9, approved by R8 (Gate 1). 34 issues, numbered in wave order.

| ID | task | title | wave | depends on | status |
|---|---|---|---|---|---|
| [KOM-1](KOM-1.md) | RE1 | Procedure map, data regions and proc_19ce arms in annotate.py; regen.sh fails on mismatch | 1 | — | Done |
| [KOM-2](KOM-2.md) | RE2 | Names and contracts for every Crt, System and Dos routine the game calls | 1 | — | Done |
| [KOM-3](KOM-3.md) | GL1 | Glossary draft (English, Russian, Ukrainian) with its awk check | 1 | — | Done |
| [KOM-4](KOM-4.md) | FMT1 | .REC format spec, Cargo workspace and the tools/rec reader | 1 | — | Done |
| [KOM-5](KOM-5.md) | FMT2 | COMCASE.CMR and the DS typed-constant tables | 1 | — | Done |
| [KOM-6](KOM-6.md) | ST0 | Spike: DOSBox-X stand feasibility (five checks) | 1 | — | Done |
| [KOM-7](KOM-7.md) | DC1 | Decompile MAIN 0000–11c8 | 2 | KOM-1, KOM-2, KOM-3 | Done |
| [KOM-8](KOM-8.md) | DC2 | Decompile MAIN 11c9–298b (real-time tick) | 2 | KOM-1, KOM-2, KOM-3 | Done |
| [KOM-9](KOM-9.md) | DC3 | Decompile MAIN 298c–4398 | 2 | KOM-1, KOM-2, KOM-3 | Done |
| [KOM-10](KOM-10.md) | DC4 | Decompile MAIN 4399–end (main body, pause screen) | 2 | KOM-1, KOM-2, KOM-3 | Done |
| [KOM-11](KOM-11.md) | DC5 | Decompile U05D0 0000–19cd and proc_19ce's first arms | 2 | KOM-1, KOM-2, KOM-3 | Done |
| [KOM-12](KOM-12.md) | DC6 | Decompile proc_19ce, middle arms | 2 | KOM-1, KOM-2, KOM-3 | Done |
| [KOM-13](KOM-13.md) | DC7 | Decompile proc_19ce, last arms to the epilogue | 2 | KOM-1, KOM-2, KOM-3 | Done |
| [KOM-14](KOM-14.md) | DC8 | Decompile U0AB6 0000–1326 | 2 | KOM-1, KOM-2, KOM-3 | Done |
| [KOM-15](KOM-15.md) | DC9 | Decompile U0AB6 1327–end (code only) | 2 | KOM-1, KOM-2, KOM-3 | Done |
| [KOM-16](KOM-16.md) | DC10 | Classify U0DB6 procedures; contracts for 0000–1e2d | 2 | KOM-1, KOM-2, KOM-3 | Done |
| [KOM-17](KOM-17.md) | DC11 | Decompile U0DB6 1e2e–40ca | 2 | KOM-1, KOM-2, KOM-3 | Done |
| [KOM-18](KOM-18.md) | DC12 | Decompile U0DB6 40cb–end | 2 | KOM-1, KOM-2, KOM-3 | Done |
| [KOM-19](KOM-19.md) | ST1 | Reference stand: run command, input scripts, screen decoder, one recorded run | 2 | KOM-6, KOM-4 | Done |
| [KOM-20](KOM-20.md) | TR1 | String extractor crate and catalogue skeleton | 2 | KOM-1, KOM-5, KOM-4 | Done |
| [KOM-21](KOM-21.md) | X1 | Merged globals table and final S1.3 check | 3 | KOM-7, KOM-8, KOM-9, KOM-10, KOM-11, KOM-12, KOM-13, KOM-14, KOM-15, KOM-16, KOM-17, KOM-18, KOM-48 | Done |
| [KOM-22](KOM-22.md) | TR2 | Ukrainian translation, first third, and the credits block | 3 | KOM-20, KOM-3, KOM-48 | Done |
| [KOM-23](KOM-23.md) | TR3 | Ukrainian translation, second third | 3 | KOM-20, KOM-3, KOM-48 | Done |
| [KOM-24](KOM-24.md) | AR1 | Remake architecture and spec/departures.md | 3 | KOM-3, KOM-7, KOM-8, KOM-9, KOM-10, KOM-11, KOM-12, KOM-13, KOM-14, KOM-15, KOM-16, KOM-17, KOM-18 | Done |
| [KOM-25](KOM-25.md) | AR2 | Test strategy and the M2 walking-skeleton plan | 4 | KOM-24, KOM-19 | Done |
| [KOM-26](KOM-26.md) | SP1 | Spec: turn/calendar, taxes, bankruptcy | 4 | KOM-21, KOM-3 | Done |
| [KOM-27](KOM-27.md) | SP2 | Spec: bank, exchange, market | 4 | KOM-21, KOM-3 | Done |
| [KOM-28](KOM-28.md) | SP3 | Spec: estate, car, restaurant | 4 | KOM-21, KOM-3 | Done |
| [KOM-29](KOM-29.md) | SP4 | Spec: events, mafia, races | 4 | KOM-21, KOM-3 | Done |
| [KOM-30](KOM-30.md) | SP5 | Spec: high scores, intro/credits | 4 | KOM-21, KOM-3 | Done |
| [KOM-31](KOM-31.md) | TR4 | Ukrainian translation, last third, and the completeness check | 4 | KOM-20, KOM-3, KOM-7, KOM-8, KOM-9, KOM-10, KOM-11, KOM-12, KOM-13, KOM-14, KOM-15, KOM-16, KOM-17, KOM-18 | Done |
| [KOM-32](KOM-32.md) | CL1 | Comparison checklist: at least 10 scenarios | 5 | KOM-26, KOM-27, KOM-28, KOM-29, KOM-30 | Done |
| [KOM-33](KOM-33.md) | CL2 | Run checklist scenarios 1–5 on the stand (QA) | 6 | KOM-32, KOM-19 | Done |
| [KOM-34](KOM-34.md) | CL3 | Run checklist scenarios 6 to the last on the stand (QA) | 6 | KOM-32, KOM-19 | Done |
| [KOM-35](KOM-35.md) | — | Follow-up to PR-4: non-blocking review items | — | — | Done |
| [KOM-36](KOM-36.md) | — | Follow-up to PR-1: non-blocking review items | — | — | Todo |
| [KOM-37](KOM-37.md) | — | Follow-up to PR-3: non-blocking review items | — | — | Todo |
| [KOM-38](KOM-38.md) | — | Follow-up to PR-2: non-blocking review items | — | KOM-2 | Todo |
| [KOM-39](KOM-39.md) | — | Follow-up to PR-5: non-blocking review items | — | — | Todo |
| [KOM-40](KOM-40.md) | — | Follow-up to PR-9: non-blocking review items | — | — | Todo |
| [KOM-41](KOM-41.md) | — | Follow-up to PR-15: non-blocking review items | — | — | Todo |
| [KOM-42](KOM-42.md) | — | Follow-up to PR-18: non-blocking review items | — | — | Todo |
| [KOM-43](KOM-43.md) | — | Follow-up to PR-13: non-blocking review items | — | — | Todo |
| [KOM-44](KOM-44.md) | — | Hunt 1 fixes | — | — | Done |
| [KOM-45](KOM-45.md) | — | Follow-up to PR-14: non-blocking review items | — | — | Todo |
| [KOM-46](KOM-46.md) | — | Follow-up to PR-17: non-blocking review items | — | — | Todo |
| [KOM-47](KOM-47.md) | — | Follow-up to PR-10: non-blocking review items | — | — | Todo |
| [KOM-48](KOM-48.md) | — | Follow-up to PR-20: non-blocking review items (two items hold TR2) | — | — | Done |
| [KOM-49](KOM-49.md) | — | Hunt 2 fixes: cross-file contradictions | — | — | Done |
| [KOM-50](KOM-50.md) | — | Follow-up to PR-7: non-blocking review items | — | — | Todo |
| [KOM-51](KOM-51.md) | — | Follow-up to PR-8: non-blocking review items | — | — | Todo |
| [KOM-52](KOM-52.md) | — | Follow-up to PR-11: non-blocking review items | — | — | Todo |
| [KOM-53](KOM-53.md) | — | Follow-up to PR-16: non-blocking review items | — | — | Todo |
| [KOM-54](KOM-54.md) | — | Follow-up to PR-12: non-blocking review items | — | — | Todo |
| [KOM-55](KOM-55.md) | — | Hunt 3 fixes: dc8 stride, typed-constant ranges, spec intro jingle and table 10 | — | — | Done |
| [KOM-56](KOM-56.md) | — | Hunt 4 fixes: glossary lending term, dc1/dc2/dc5/dc6/dc10 prose | — | — | Done |
| [KOM-57](KOM-57.md) | — | Follow-up to PR-48: non-blocking review items | — | — | Todo |
| [KOM-58](KOM-58.md) | SK1 | Re-scoped as M2 task SK1 (see Issues — M2); its PR-24 items are kept in it | 1 (M2) | — | Done |
| [KOM-59](KOM-59.md) | — | Follow-up to PR-23: non-blocking review items | — | — | Todo |
| [KOM-60](KOM-60.md) | — | Follow-up to PR-22: non-blocking review items | — | — | Todo |
| [KOM-61](KOM-61.md) | — | Follow-up to PR-21: non-blocking review items | — | — | Todo |
| [KOM-62](KOM-62.md) | — | Follow-up to PR-6: non-blocking review items | — | — | Todo |
| [KOM-63](KOM-63.md) | — | Hunt 5 fixes (security) | — | — | Todo |
| [KOM-64](KOM-64.md) | — | Follow-up to PR-55: non-blocking review items | — | — | Todo |
| [KOM-65](KOM-65.md) | — | Follow-up to PR-31: non-blocking review items | — | — | Todo |
| [KOM-66](KOM-66.md) | — | Follow-up to PR-49: non-blocking review items | — | — | Todo |
| [KOM-74](KOM-74.md) | — | Follow-up to PR-19: non-blocking review items | — | — | Todo |

## Critical path (DR-1 § 9)

RE1 → DC1–DC12 (all) → X1 → SP1–SP5 (all) → CL1 → CL2 ∥ CL3

KOM-1 → KOM-7…KOM-18 → KOM-21 → KOM-26…KOM-30 → KOM-32 → KOM-33 ∥ KOM-34

**6 agent-days after Gate 1** if every DC task fits its day; **7–9** if one overruns (DR-1 R-a), because X1 waits for all twelve. Off the path: the stand branch ST0 → ST1 (KOM-6 → KOM-19, slack to day 5), the architecture branch AR1 → AR2 (KOM-24 → KOM-25), and translation TR1 → TR2–TR4 (KOM-20 → KOM-22, 23, 31).

— CTO agent
| [KOM-67](KOM-67.md) | — | Follow-up to PR-44: non-blocking review items and R17 conflicts | — | — | Todo |
| [KOM-68](KOM-68.md) | — | Follow-up to PR-56: non-blocking review items and R17 conflicts | — | — | Todo |
| [KOM-69](KOM-69.md) | — | Hunt 6 fixes (process documents) | — | — | Todo |
| [KOM-70](KOM-70.md) | — | Follow-up to PR-29: non-blocking review items | — | — | Todo |
| [KOM-71](KOM-71.md) | — | Follow-up to PR-26: glossary terms and non-blocking review items | — | — | Todo |
| [KOM-72](KOM-72.md) | — | Catalogue: toolkit advert notes say "likely not shown" (found in PR-30) | — | — | Done |
| [KOM-73](KOM-73.md) | — | Hunt 7 fixes (RE tooling and spec corrections) | — | — | Done |
| [KOM-75](KOM-75.md) | — | Follow-up to PR-30: non-blocking review items | — | — | Done |
| [KOM-76](KOM-76.md) | — | Follow-up to PR-27: non-blocking review items | — | — | Todo |
| [KOM-77](KOM-77.md) | — | Follow-up to PR-73: non-blocking review items | — | — | Todo |
| [KOM-78](KOM-78.md) | — | Follow-up to PR-28: non-blocking review items | — | — | Todo |
| [KOM-79](KOM-79.md) | — | Follow-up to PR-25: non-blocking review items | — | — | Todo |
| [KOM-80](KOM-80.md) | — | Hunt 8 fixes (stand safety, re/ inputs, departures list) | — | — | Done |
| [KOM-81](KOM-81.md) | — | Follow-up to PR-32: non-blocking review items | — | — | Todo |
| [KOM-82](KOM-82.md) | — | Follow-up to PR-80: non-blocking review items | — | — | Todo |
| [KOM-83](KOM-83.md) | — | Follow-up to PR-33: non-blocking review items | — | — | Todo |
| [KOM-84](KOM-84.md) | — | Hunt 9 fixes (checks, game start, music draws) | — | — | Done |
| [KOM-85](KOM-85.md) | — | Follow-up to PR-34: non-blocking review items | — | — | Todo |
| [KOM-86](KOM-86.md) | — | Follow-up to PR-84: non-blocking review items | — | KOM-84 | Todo |
| [KOM-87](KOM-87.md) | — | Follow-up to PR-69: non-blocking review items | — | — | Todo |
| [KOM-88](KOM-88.md) | — | Follow-up to PR-71: cash, loan, deposit leftovers and wording nits | — | KOM-71 | Todo |
| [KOM-89](KOM-89.md) | — | Hunt 10 fixes (stand guard, checks, record) | — | — | Todo |
| [KOM-90](KOM-90.md) | — | Hunt 11 fixes (security: stand peer, terminal filter, .REC read contract) | — | — | Todo |

# Issues — M2

Filed 2026-11-23 from DR-2 revision 3 § 4, approved by R26. 21 issues: KOM-58 (SK1, re-scoped from the PR-24 follow-up) and
KOM-91 to KOM-110, in wave order. EV1 (daily events) is named in DR-2 § 4 wave 6 and is filed in a later revision.

**Done when (R30):** the 21 tasks are Done and the hardening wave below (KOM-131 F2, KOM-135 F2 and F3) is merged. Every other
follow-up and hunt-fix issue is backlog, worked between M3 tasks (Backlog (R30) below).

| ID | task | title | wave | depends on | status |
|---|---|---|---|---|---|
| [KOM-58](KOM-58.md) | SK1 | Workspace, crate skeleton and architecture checks 1–6 | 1 | — | Done |
| [KOM-91](KOM-91.md) | ST2 | Stand: peer check, clean failure on silence, real kill guard | 1 | — | Done |
| [KOM-92](KOM-92.md) | CK1 | Shared printable() filter, fault and R13 checks, catalogue temp file | 1 | — | Done |
| [KOM-93](KOM-93.md) | RL1 | Real48 number type in the domain | 2 | KOM-58 (SK1) | Done |
| [KOM-94](KOM-94.md) | PT1 | Ports, their fakes and adapter-clock | 2 | KOM-58 (SK1) | Done |
| [KOM-95](KOM-95.md) | ST3 | First M2 stand recording: dump alignment and expect.tsv | 2 | KOM-91 (ST2) | Done |
| [KOM-96](KOM-96.md) | RN1 | Rolls, RandomSource and the original LCG | 3 | KOM-93 (RL1), KOM-94 (PT1) | Done |
| [KOM-97](KOM-97.md) | RL2 | Real48 text: StrReal and ValReal | 3 | KOM-93 (RL1) | Done |
| [KOM-98](KOM-98.md) | RP1 | Golden harness and the replay fake | 3 | KOM-94 (PT1), KOM-95 (ST3) | Done |
| [KOM-99](KOM-99.md) | HS1 | adapter-highscores, read side | 3 | KOM-94 (PT1), KOM-92 (CK1) | Done |
| [KOM-100](KOM-100.md) | MS1 | adapter-messages (Ukrainian catalogue) | 3 | KOM-94 (PT1) | Done |
| [KOM-101](KOM-101.md) | UC1 | Intro key reads and registration | 4 | KOM-96 (RN1), KOM-98 (RP1) | Done |
| [KOM-102](KOM-102.md) | UC2 | Market price updates (domain) | 4 | KOM-96 (RN1) | Done |
| [KOM-103](KOM-103.md) | UC3 | Game start: InitRandomGameData | 4 | KOM-102 (UC2) | Done |
| [KOM-104](KOM-104.md) | UC4 | Bankruptcy and the poor-player tip | 4 | KOM-103 (UC3), KOM-97 (RL2) | Done |
| [KOM-105](KOM-105.md) | UC5 | Monthly charges | 4 | KOM-103 (UC3) | Done |
| [KOM-106](KOM-106.md) | UC6 | Main screen: tick, panel, speed toggle | 4 | KOM-103 (UC3), KOM-104 (UC4) | Done |
| [KOM-107](KOM-107.md) | UC7 | Month end and year end | 4 | KOM-101 (UC1), KOM-102 (UC2), KOM-105 (UC5), KOM-106 (UC6), KOM-98 (RP1), KOM-99 (HS1) | Done |
| [KOM-108](KOM-108.md) | UC8 | Bank visit | 4 | KOM-107 (UC7), KOM-97 (RL2) | Done |
| [KOM-109](KOM-109.md) | UC9 | Esc to quit | 4 | KOM-107 (UC7) | Done |
| [KOM-110](KOM-110.md) | TU1 | Terminal adapter and composition root on this Mac | 5 | KOM-100 (MS1), KOM-99 (HS1), KOM-92 (CK1), KOM-101 (UC1), KOM-107 (UC7), KOM-108 (UC8), KOM-109 (UC9) | Done |
| [KOM-111](KOM-111.md) | — | PR-58 follow-up: non-blocking review items | backlog (R30) | KOM-58 | Todo |
| [KOM-112](KOM-112.md) | — | PR-92 follow-up: non-blocking review items | backlog (R30) | KOM-92 | Todo |
| [KOM-113](KOM-113.md) | — | PR-94 follow-up: non-blocking review items | backlog (R30) | KOM-94 | Todo |
| [KOM-114](KOM-114.md) | — | PR-93 follow-up: non-blocking review items | backlog (R30) | KOM-93 | Todo |
| [KOM-115](KOM-115.md) | — | Hunt 12 fixes (architecture checks, fakes, filter, process documents) | backlog (R30) | KOM-58, KOM-92, KOM-94 | Todo (F3 done; F5 done in PR-110a, b000abf) |
| [KOM-116](KOM-116.md) | — | PR-100 follow-up: non-blocking review items | backlog (R30) | KOM-100 | Todo |
| [KOM-117](KOM-117.md) | — | PR-96 follow-up: non-blocking review items | backlog (R30) | KOM-96 | Todo |
| [KOM-118](KOM-118.md) | — | Hunt 13 fixes (Real48 vectors, catalogue escapes, fakes, message scan) | backlog (R30) | KOM-93, KOM-96, KOM-100 | Todo |
| [KOM-119](KOM-119.md) | — | PR-91 follow-up: non-blocking review items | backlog (R30) | KOM-91 | Todo |
| [KOM-120](KOM-120.md) | — | PR-102 follow-up: non-blocking review items | backlog (R30) | KOM-102 | Todo |
| [KOM-121](KOM-121.md) | — | PR-97 follow-up: non-blocking review items | backlog (R30) | KOM-97 | Todo |
| [KOM-122](KOM-122.md) | — | Hunt 14 fixes (stand overrides, MCP stub, test lock, vector counts, market size, Crt listing) | backlog (R30) | KOM-91, KOM-97, KOM-102 | Todo |
| [KOM-123](KOM-123.md) | — | Stand misses the intro Randomize stop since KOM-91 (one seed write, not two) | — | KOM-91 | Done |
| [KOM-124](KOM-124.md) | — | PR-103 follow-up: non-blocking review items | backlog (R30) | KOM-103 | Todo |
| [KOM-125](KOM-125.md) | — | PR-95 follow-up: non-blocking review items | backlog (R30) | KOM-95 | Todo |
| [KOM-126](KOM-126.md) | — | PR-105 follow-up: non-blocking review items | backlog (R30) | KOM-105 | Todo |
| [KOM-127](KOM-127.md) | — | Hunt 15 fixes (Real48 grouping tests, current player after setup, ST3 BC golden test, tax-rate width) | backlog (R30) | KOM-102, KOM-103, KOM-105 | Todo |
| [KOM-128](KOM-128.md) | — | PR-104 follow-up: non-blocking review items | backlog (R30) | KOM-104 | Todo |
| [KOM-129](KOM-129.md) | — | PR-98 follow-up: non-blocking review items | backlog (R30) | KOM-98 | Todo |
| [KOM-130](KOM-130.md) | — | PR-106 follow-up: non-blocking review items | backlog (R30) | KOM-106 | Todo |
| [KOM-131](KOM-131.md) | — | Hunt 16 fixes (bankruptcy-sale grouping tests, MessageBox key flush and click, panel view model, FakeMonthEnd and FakeClock) | hardening (R30) | KOM-98, KOM-104, KOM-106 | Done |
| [KOM-132](KOM-132.md) | — | PR-123 follow-up: non-blocking review items (stand, MCP stub; debugbox key loss, s03 channel fault) | backlog (R30) | KOM-123 | Todo |
| [KOM-133](KOM-133.md) | — | PR-101 follow-up: non-blocking review items (UC1 delays, unpinned views, replay control-code check, KOM-75 leftovers) | backlog (R30) | KOM-101 | Todo |
| [KOM-134](KOM-134.md) | — | PR-99 follow-up: non-blocking review items (HS1: UC7 caller half, Unreadable in the spec, Open question 1, deferred write and display items, libc row) | backlog (R30) | KOM-99 | Todo |
| [KOM-135](KOM-135.md) | — | Hunt 17 fixes (stand peer check before any command, one player-name character rule (R29), the score file's exact name) | hardening (R30) | KOM-91, KOM-123, KOM-101, KOM-99 | Done |
| [KOM-136](KOM-136.md) | — | PR-107 follow-up: non-blocking review items (UC7: bill and halt tests, untrue docs, helper copies, calendar-bank cycle, rule 30 wording) | backlog (R30) | KOM-107 | Todo |
| [KOM-137](KOM-137.md) | — | PR-109 follow-up: non-blocking review items (UC9: latest-panel pin, id-only quit row, test-strategy § 2.5, next_player_box placement, quit nits) | backlog (R30) | KOM-109 | Todo |
| [KOM-138](KOM-138.md) | — | PR-108 follow-up: non-blocking review items (UC8: catalogue scan gaps, `Loan` name, HolidayGreeting second caller, shared `current`/`TEXT_MAX`, golden harness notes, nits) | backlog (R30) | KOM-108 | Todo |
| [KOM-139](KOM-139.md) | — | Hunt 18 fixes (golden panel rows on their own line and not under a box, design note before answers, R31, R30 in the schedule) | backlog (R30) | KOM-98, KOM-108, KOM-109 | Todo |
| [KOM-140](KOM-140.md) | — | PR-110a follow-up: non-blocking review items (typed views: catalogue scans, presenter field ranges, `message_box` home, doc drift, chart heading, nits) | backlog (R30) | KOM-110 | Todo |
| [KOM-141](KOM-141.md) | — | PR-110b follow-up: non-blocking review items (smoke harness and Home check margin, stubs under R28, Ctrl-C in flush, signal and render race, text-view tables, MAIN loop as a use case, component-versions and architecture § 6) | backlog (R30) | KOM-110 | Todo |
| [KOM-145](KOM-145.md) | — | PR-135 follow-up: non-blocking review items (name-rule boundary probes, Coptic in the Greek block, R32 against standards S6, the KYIV_IDS record, test gaps, nits) | backlog (R30) | KOM-135 | Todo |
| [KOM-146](KOM-146.md) | — | PR-144 follow-up: non-blocking review items (a wrong width note, a stale glossary credit, the panel width table, «барелей» against «барелів», owner questions, nits) | backlog (R30) | KOM-144 | Todo |
| [KOM-147](KOM-147.md) | — | PR-142 follow-up: non-blocking review items (palette oracle as literal outcome tables, the 23h slip and other visible-change list details, test and code nits, DrawWindow naming) | backlog (R30) | KOM-142 | Todo |
| [KOM-149](KOM-149.md) | — | Hunt 19 fixes (Crt line editor listed and its Ctrl-D/Ctrl-F arms settled, smoke games die with the harness, old score names with «№» or box characters) | backlog (R30) | KOM-110, KOM-122, KOM-134, KOM-135 | Todo |
| [KOM-150](KOM-150.md) | — | PR-148 follow-up: non-blocking review items (Crt addresses, the sale act's car row, Val's hex digits, scroll and editor tests, nits) | backlog (R30) | KOM-148 | Todo |
| [KOM-152](KOM-152.md) | — | Bank amount and term retry re-enters at the saved point (Hunt 20 F1) | hardening (R30) | KOM-148 | Done |
| [KOM-153](KOM-153.md) | — | Hunt 20 fixes (21 procedures missing from symbols.tsv and their double names, `[no-fit]` notes that switch the width check off, wrong act windows, one message box limit) | backlog (R30) | KOM-21, KOM-144, KOM-148 | Todo |
| [KOM-154](KOM-154.md) | — | PR-151 follow-up: non-blocking review items (key bar «Tab» and «⌫», remake-only catalogue text, fmt and long lines, roulette notes and column wording, guard and doc nits; Hunt 21 F3: casino.md sentences about remake code) | backlog (R30) | KOM-151 | Todo |
| [KOM-155](KOM-155.md) | — | PR-152 follow-up: non-blocking review items (Beep-before-re-entry pin, stale PR summary, `Canvas.entry` as an Option, scroll wording, address labels, nits) | backlog (R30) | KOM-152 | Todo |
| [KOM-156](KOM-156.md) | — | Align the rate panel: one colon column, values right-aligned in a field of 6 (owner) | hardening (R30) | — | Done |
| [KOM-157](KOM-157.md) | — | PR-156 follow-up: non-blocking review items (BC lower bound, stale `stats` doc, `LABEL_WIDTHS` in open issues, departures citation, nits) | backlog (R30) | KOM-156 | Todo |

## Critical path (DR-2 § 4)

SK1 → RL1 → RN1 → UC2 → UC3 → UC4 → UC6 → UC7 → UC8 → TU1

KOM-58 → KOM-93 → KOM-96 → KOM-102 → KOM-103 → KOM-104 → KOM-106 → KOM-107 → KOM-108 → KOM-110

**10 agent-days.** Off the path: the stand branch ST2 → ST3 → RP1 → UC1 (KOM-91 → KOM-95 → KOM-98 → KOM-101) ends on day 4.

Ready after PR-107 (c761bf5), every dependency Done: KOM-108 (UC8) and KOM-109 (UC9). PR-109 (8d5455f) unblocks nothing new: KOM-110 (TU1) still waits for KOM-108 (UC8). PR-108 (307bc2e) makes KOM-110 (TU1) ready: every dependency is Done.

## Pre-M2 wave (R22 item 2)

The wave's items are done; the issues stay Todo only for their residue.

- **KOM-84:** Done.
- **KOM-69:** F6 (`debt_*` → `lent_*`) is Done (PR-69, 9b3b44b). Residue: the process-document items still open in the issue. M2 does not depend on them.
- **KOM-71:** the glossary terms are Done (PR-71, 08ed119 and 3065fb5). Residue: the stand wording, the `turn-calendar.md` items
  (the rule-5 draw row, fault 5's readers, the rule-17 `RandomRange1(9)+30` name), the `taxes.md` rule 4 snapshot, and nits.
  KOM-88 carries the cash, loan and deposit leftovers. UC5 (KOM-105) and UC6 (KOM-106) read these rules, so a mismatch found there goes back to KOM-71.
- **KOM-81:** the spec fixes are Done (PR-81, 86f8bfd). Residue: the checklist wording and small items. M2 does not depend on them.

— CTO agent

## Hardening wave (R30)

M2 is done when the 21 DR-2 tasks are Done and this wave has fixed the follow-ups a player could notice (R30):
- **KOM-131 F2:** MessageBox key flush and click (KOM-110's Q2 answer takes the code part into PR-110a). **Done:** code in PR-110a (b000abf), spec text in `spec/events.md` with the merge notes.
- **KOM-135 F2 and F3:** one name-character rule with Ukrainian letters (R29), and the `COMERSnn.REC` file name. **Done:** PR-135 (f9f59ad).
- **KOM-135 R32:** Kyiv in the credits. **Done:** PR-135 (f9f59ad).
- **[KOM-142](KOM-142.md):** readable colours, text below 4.5:1 drawn in light grey (R33). **Done:** PR-142 (e813e9c); follow-up [KOM-147](KOM-147.md).
- **[KOM-144](KOM-144.md):** apply the owner's 17 translation-review fixes, the bank name «Шевченко і Партнери» included. **Done:** PR-144 (e2bf1f2); follow-up [KOM-146](KOM-146.md).
- **[KOM-148](KOM-148.md):** window text wraps like the original, the bank entry is filtered, «барелів» (owner), and Ctrl-C survives a box. Added after the hunts and reviews of 2026-11-24 found play-visible faults. **Done:** PR-148 (5ba3863); follow-up [KOM-150](KOM-150.md).
- **[KOM-151](KOM-151.md):** digit keys for commands (1–9, 0 = F1–F10), Tab as Home and ⌫ as Del (R36, supersedes R35). **Done:** PR-151 (aae7eab); follow-up [KOM-154](KOM-154.md).
- **[KOM-156](KOM-156.md):** align the rate panel: one colon column, values right-aligned to one column (owner, 2026-11-24). **Done:** PR-156 (4013999); follow-up [KOM-157](KOM-157.md).
- **[KOM-152](KOM-152.md):** a refused bank amount or term is re-read at the saved point with the rest of that row cleared and no second prompt, as `ReadReal` and `ReadInt` do, so a short refused line no longer scrolls the bank table away (an echo that reaches the window's last row scrolls it, as in the original) (Hunt 20 F1). **Done:** PR-152 (0528cca); follow-up [KOM-155](KOM-155.md).

After M2: **[KOM-143](KOM-143.md)**, real sound (R34), the first M3 task.

KOM-131 F3 (the panel view model) went with TU1 (KOM-110). **Done:** typed view in PR-110a (b000abf), screen placement in PR-110b (e727750). KOM-131 F1 and F4 and KOM-135 F1 are backlog.

**State after PR-110b (e727750):** all 21 DR-2 tasks are Done. The hardening wave still has KOM-135 (F2 and F3). The owner's S4.2 key check on this Mac is pending on KOM-110.

**State after PR-135 (f9f59ad):** KOM-135 F2, F3 and R32 are Done. The hardening wave still has KOM-142 and KOM-144.

**State after PR-144 (e2bf1f2):** KOM-144 is Done. Its follow-up KOM-146 is backlog (R30).

**State after PR-142 (e813e9c):** KOM-142 is Done, so every issue in the hardening wave is Done. Its follow-up KOM-147 is backlog (R30).

**State after PR-156 (4013999):** KOM-156 is Done, so every issue in the M2 hardening wave is Done (KOM-131 F2, KOM-135 F2, F3 and R32, KOM-142, KOM-144, KOM-148, KOM-151, KOM-152, KOM-156). The owner's S4.2 key check is recorded on KOM-110 (3249848). Its follow-up KOM-157 is backlog (R30).

## Backlog (R30)

Every other follow-up and hunt-fix issue, worked between M3 tasks: each Todo issue marked "backlog (R30)" in the M2 table
(KOM-111 to KOM-122, KOM-124 to KOM-130, KOM-132 to KOM-134, KOM-136 to KOM-141, KOM-145, KOM-146, KOM-147, KOM-149, KOM-150, KOM-153, KOM-154, KOM-155, KOM-157, KOM-159, KOM-161, KOM-188, KOM-189, KOM-190, KOM-191, KOM-193, KOM-194, KOM-195, KOM-196, KOM-197, KOM-198, KOM-199, KOM-200, KOM-201, KOM-202, KOM-203, KOM-204, KOM-206, KOM-213, KOM-214, KOM-215, KOM-216, KOM-219, KOM-220, KOM-221, KOM-222, KOM-223, KOM-224, KOM-225, KOM-226, KOM-227, KOM-228, KOM-229, KOM-231, KOM-233, KOM-234, KOM-235, KOM-236, KOM-239, KOM-240, KOM-241, KOM-242, KOM-258, KOM-260, KOM-261, KOM-265, KOM-266, KOM-267, KOM-268, KOM-269, KOM-270, KOM-271, KOM-272, KOM-273, KOM-274, KOM-275, KOM-276, KOM-277, KOM-278, KOM-279, KOM-280, KOM-281, KOM-282, KOM-283, KOM-284, KOM-287, KOM-288, KOM-289, KOM-290, KOM-291, KOM-292, KOM-293, KOM-294, KOM-295, KOM-296, KOM-297, KOM-298, KOM-299, KOM-300, KOM-301, KOM-302, KOM-303, KOM-304, KOM-305, KOM-306, KOM-309, KOM-310, KOM-312, KOM-313, KOM-314, KOM-316, KOM-317, KOM-319, KOM-320, KOM-321, KOM-322, KOM-323, KOM-324, KOM-325, KOM-326, KOM-327, KOM-328, KOM-329, KOM-330, KOM-332, KOM-333, KOM-336, KOM-337, KOM-342, KOM-343, KOM-344, KOM-345), and each Todo follow-up and hunt-fix issue in
the M1 table. A new follow-up issue goes here unless the coordinator says otherwise.

— tech lead agent


**State after 60efa98:** the hardening wave gains KOM-148 (wrap, bank filter, «барелів», Ctrl-C). M2 closes when it is Done and the owner's S4.2 key check is recorded on KOM-110.

**State after Hunt 19:** Hunt 19 recorded; its F1 and F4 are in KOM-148 (hardening), and F2, F3 and KOM-134's name question are KOM-149, backlog (R30).

**State after PR-148 (5ba3863):** KOM-148 is Done, so every issue in the hardening wave is Done and the R30 wave is complete. KOM-141 B1, B9 and C6 are done by it. Its follow-up KOM-150 is backlog (R30). M2 now waits only for the owner's S4.2 key check on this Mac, recorded on KOM-110.

**State after Hunt 20:** Hunt 20 recorded. Its F1 is KOM-152, added to the hardening wave (R30), so M2 also waits for KOM-152 (with KOM-151 and the owner's S4.2 key check on KOM-110). F2 and F3 are KOM-153, backlog (R30).

**State after PR-151 (aae7eab):** KOM-151 is Done (digit keys, Tab as Home, ⌫ as Del, R36 with its roulette addendum). Its follow-up KOM-154 is backlog (R30). M2 now waits for KOM-152 and the owner's S4.2 key check on KOM-110.

**State after PR-152 (0528cca):** KOM-152 is Done (`View::LineAgain` re-enters at the saved point, Hunt 20 F1). Its follow-up KOM-155 is backlog (R30). Every issue in the hardening wave is Done again; M2 now waits only for the owner's S4.2 key check on KOM-110.

— tech lead agent

# Issues — M3

M3 starts after the M2 gate (R37). Order (R37): KOM-143 sound (R34), then the S3.1 test gaps (KOM-127 F1, KOM-131 F1, KOM-136), then daily events.

| ID | task | title | wave | depends on | status |
|---|---|---|---|---|---|
| [KOM-143](KOM-143.md) | — | Real sound (R34) | M3, first task (R37) | — | Done |
| [KOM-158](KOM-158.md) | — | A line read saves its own re-entry point, as the original's readers do (Hunt 21 F2; with KOM-155 r2 QUAL 2, the point as an `Option`) | M3, before any second typed-amount screen | KOM-152 | Done |
| [KOM-160](KOM-160.md) | — | S3.1 test gaps: Real48 grouping pins (KOM-127 F1, KOM-131 F1) and one `bill_box` test per kind (KOM-136 r1 QUAL 4) | M3, second (R37) | KOM-143 | Done |
| [KOM-161](KOM-161.md) | — | PR-160 follow-up: non-blocking review items (third groupings of the land bill and lent share, DetectiveFee routing, box tests at the use case, test headers, nits) | backlog (R30) | KOM-160 | Todo |
| [KOM-159](KOM-159.md) | — | PR-143 follow-up: non-blocking review items (DeviceChanged ignored, reopen health test, full-queue NoSound, departures wording, Events sites, nits; Hunt 22 F1: the music read opens before it checks the type) | backlog (R30) | KOM-143 | Todo |
| [KOM-187](KOM-187.md) | — | PR-158 follow-up: non-blocking review items (the read line's untested save, the first-pass ClrEol before KOM-177/178, the `LineAgain` port doc, a test assertion that cannot fail) | backlog (R30) | KOM-158 | Done |
| [KOM-188](KOM-188.md) | — | PR-162 follow-up: non-blocking review items (Real48 `abs` copies, the chain and bankruptcy, DS:2CBA in two fields (Hunt 23: a third reader, two restores of different reach), `Ports` home, insurance flags' home, two R17 corrections, nits) | backlog (R30) | KOM-162 | Todo |
| [KOM-189](KOM-189.md) | — | PR-163 follow-up: non-blocking review items (the intro-draw R17 conflict, departures wording, the jingle's R18 label, the flag argument, the untested rewind, `random(0)` check, nits) | backlog (R30) | KOM-163 | Todo |
| [KOM-190](KOM-190.md) | — | PR-164 follow-up: non-blocking review items (the `feed` flag, the unnamed non-Crt stop, the rtl.md R17 correction, nits; Hunt 23 F1: no bound on a feed script's key count) | backlog (R30) | KOM-164 | Todo |
| [KOM-191](KOM-191.md) | — | PR-165 follow-up: non-blocking review items (the missing-file `own` test, `own` at the 5773 load, Window at the year end, ZeroPad2's Word, the fakes' dates, spec rule 19, nits) | backlog (R30) | KOM-165 | Todo |
| [KOM-192](KOM-192.md) | — | Leftovers moved out of KOM-131 and KOM-135 (the FakeClock half of F4, the stand peer-check test) | backlog (R30) | KOM-131, KOM-135 | Todo |
| [KOM-193](KOM-193.md) | — | PR-171 follow-up: non-blocking review items (the smoke seed's guard and parse (Hunt 24: its January claim unproven on the longer chain), module cycle, chance rules in app (= KOM-194 QUAL 4), nits) | backlog (R30) | KOM-171 | Todo |
| [KOM-194](KOM-194.md) | — | PR-166 follow-up: non-blocking review items (second-player test, inheritance name, stale comments, nits) | backlog (R30) | KOM-166 | Todo |
| [KOM-195](KOM-195.md) | — | PR-176 follow-up: non-blocking review items (test helper copies, comments, nits) | backlog (R30) | KOM-176 | Todo |
| [KOM-196](KOM-196.md) | — | PR-167 follow-up: non-blocking review items (E17's rounding tie, stale comments, a flag argument, nits) | backlog (R30) | KOM-167 | Todo |
| [KOM-197](KOM-197.md) | — | PR-168 follow-up: non-blocking review items (E27's proof sentence, DR-3's stale OQ3 lines, E3's yes set, untested E18/E19 order, nits) | backlog (R30) | KOM-168 | Todo |
| [KOM-198](KOM-198.md) | — | PR-169 follow-up: non-blocking review items (stale PR text, a wrong MessageBox address, the overflow boundary, stale test comments, nits) | backlog (R30) | KOM-169 | Todo |
| [KOM-199](KOM-199.md) | — | Hunt 25 fixes (annotate.py sizes set literals as strings; a string note on a Real48 operand) | backlog (R30) | KOM-44 | Todo |
| [KOM-200](KOM-200.md) | — | PR-170 follow-up: non-blocking review items (an arrow key does not end the wrong-number loop, untested fake rejections, the doctors' draw order, nits) | backlog (R30) | KOM-170 | Todo |
| [KOM-201](KOM-201.md) | — | PR-172 follow-up: non-blocking review items (untested `View::ids()` arms of the racetrack views, the `Rows` stub's param check, small cleanups, wording) | backlog (R30) | KOM-172 | Todo |
| [KOM-202](KOM-202.md) | — | PR-175 follow-up: non-blocking review items (the quit's wipe test, the reader's line number, the bankruptcy text order, the ScreenWipe name, stale comments, small cleanups) | backlog (R30) | KOM-175 | Todo |
| [KOM-203](KOM-203.md) | — | PR-173 follow-up: non-blocking review items (C13's jump source in PR-173, the app's module cycle, the casino shortcut on KOM-178/180, the terminal stub's params, the menu read) | backlog (R30) | KOM-173 | Todo |
| [KOM-204](KOM-204.md) | — | PR-174 follow-up: non-blocking review items (the catalogue-id row count, the seed search's first hit, the reader claim, the fault-1 range, two Nits) | backlog (R30) | KOM-174 | Todo |
| [KOM-206](KOM-206.md) | — | PR-205 follow-up: non-blocking review items (stale doc comments on `save` and `set_aside`, the unwritable set-aside fallback, the unit test's leftover folder, the architecture row, nits) | backlog (R30) | KOM-205 | Todo |
| [KOM-213](KOM-213.md) | — | PR-208 follow-up: non-blocking review items (the every-field placeholder test, two vacuous "unlit" halves, fault 2's departure link, KOM-191's moot items, nits) | backlog (R30) | KOM-208 | Todo |
| [KOM-214](KOM-214.md) | — | PR-207 follow-up: non-blocking review items (the detective box's blank after the money word, stale PR text, the Messages fakes' contract, box_text's placement, nits) | backlog (R30) | KOM-207 | Todo |
| [KOM-215](KOM-215.md) | — | PR-209 follow-up: non-blocking review items (PhoneTyped's ids() untested, the unchecked place, the recomputed layout, the space key, nits) | backlog (R30) | KOM-209 | Todo |
| [KOM-216](KOM-216.md) | — | PR-210 follow-up: non-blocking review items (save_main untested, the window-and-colours test, the unpinned cut, standards S6 for rmk_ rows, nits) | backlog (R30) | KOM-210 | Todo |
| [KOM-217](KOM-217.md) | — | PR-212 follow-up: non-blocking review items (push_row's condition unpinned, the notice's centring and tail colour, names folded at a join, rule 8's link, nits) | backlog (R30) | KOM-212 | Todo |
| [KOM-219](KOM-219.md) | — | Hunt 27 F1: one window routine, two names (`DrawWindow` / `DrawWindowBox`) | backlog (R30) | — | Todo |
| [KOM-220](KOM-220.md) | — | Hunt 27 F2: the phone departures contradict each other on the keypad column | backlog (R30) | KOM-209 | Todo |
| [KOM-221](KOM-221.md) | — | Hunt 27 F3: the glossary does not know the hint line's three words (R44) | backlog (R30) | KOM-210 | Todo |
| [KOM-222](KOM-222.md) | — | PR-218 follow-up: non-blocking review items (str_0000_5a28 is box text kept by R32, 431c's second call site, assert_box_text's comment, an unused import, a nit) | backlog (R30) | KOM-218 | Todo |
| [KOM-223](KOM-223.md) | — | PR-187 follow-up: non-blocking review items and KOM-187's open items (the shared read loop, the `LineAgain` port doc, an assertion that cannot fail, two issue-text slips, symbols.tsv reader-loop ranges) | backlog (R30) | KOM-187 | Todo |
| [KOM-224](KOM-224.md) | — | Flaky test: `early_kill`'s SIGKILL sweep can miss its 5 s wall-clock deadline under load (found in the PR-178 review) | backlog (R30) | — | Todo |
| [KOM-225](KOM-225.md) | — | PR-178 follow-up: non-blocking review items (departures CF3 wording, the shared readers and LINE_MAX, the duplicated spin step delay, wrap and wording nits) | backlog (R30) | KOM-178 | Todo |
| [KOM-226](KOM-226.md) | — | PR-180 follow-up: non-blocking review items (departures R36 box key, dc11 ReadInt name, two test gaps, wording nits) | backlog (R30) | KOM-180 | Todo |
| [KOM-227](KOM-227.md) | — | PR-177 follow-up: non-blocking review items (one WaitSeconds helper, Gambler doc, dc11 addresses, test and wording nits) | backlog (R30) | KOM-177 | Todo |
| [KOM-228](KOM-228.md) | — | Hunt 29 F1: the slot machine's loss siren overflows adapter-sound's event queues (a steady ~1.5 kHz tone instead of the siren; a player hears it) | moved to wave 3, before KOM-179 (R31, aae8dba) | — | Done (PR-228, 256f53b) |
| [KOM-229](KOM-229.md) | — | Hunt 29 F2: a fourth hand-written `WaitSeconds` (the roulette), missing from KOM-227 item 1 | backlog (R30) | — | Todo |
| [KOM-231](KOM-231.md) | — | PR-228 follow-up: non-blocking review items (KOM-159's stale full-queue item, architecture.md's "own sample", nits) | backlog (R30) | KOM-228 | Todo |
| [KOM-233](KOM-233.md) | — | Hunt 30 F1: coordinator decisions in the owner's rulings register, and R31 decisions called "rulings" (owner question) | backlog (R30) | — | Todo |
| [KOM-234](KOM-234.md) | — | Hunt 30 F2: two coordinator records on KOM-228 committed by the implementer under the coordinator's identity (R20) | backlog (R30) | — | Todo |
| [KOM-235](KOM-235.md) | — | Hunt 30 F3: PR-228's round-2 quality-lens report is in no tracker file; round 3 relied on a relay | backlog (R30) | — | Todo |
| [KOM-236](KOM-236.md) | — | Hunt 30 F4: the gap register and gap-sweep duty bound by no key and no ruling; § Gaps calls a gap an unclassed "finding" | backlog (R30) | — | Todo |
| [KOM-239](KOM-239.md) | — | PR-232 follow-up: non-blocking review items (signal race, after_key test, display debt in Screen, nits) | backlog (R30) | KOM-232 | Todo |
| [KOM-240](KOM-240.md) | — | PR-238 follow-up: non-blocking review items (credit order untested, R47 test below render, README scope, nits) | backlog (R30) | KOM-238 | Todo |
| [KOM-241](KOM-241.md) | — | PR-237 follow-up: non-blocking review items (FakeInput's scripted line bypasses Input's buffer) | backlog (R30) | KOM-237 | Todo |
| [KOM-242](KOM-242.md) | — | The `Key::Other` byte set is written three times; tie the copies together (PR-237 r2 QUAL 5) | backlog (R30) | — | Todo |
| [KOM-258](KOM-258.md) | — | Hunt 31 F1: the R46 and R47 departures sit under "Not departures: faults of the original", and check_faults reads them as part of the fault list | backlog (R30) | — | Done |
| [KOM-260](KOM-260.md) | — | PR-182 follow-up: non-blocking review items (KOM-257's text, test-strategy § 2.5, out-of-range marks, nits) | backlog (R30) | KOM-182 | Todo |
| [KOM-261](KOM-261.md) | — | golden.rs's header says stages are ignored; none is (PR-182 QUAL 4) | backlog (R30) | — | Todo |
| [KOM-265](KOM-265.md) | — | PR-257 follow-up: non-blocking review items (draws before the box, test helpers, domain-test overclaim, nits) | backlog (R30) | KOM-257 | Todo |
| [KOM-266](KOM-266.md) | — | The message box lives in the bankruptcy use case; give it its own module (PR-257 r2 QUAL 4) | backlog (R30) | — | Todo |
| [KOM-267](KOM-267.md) | — | PR-259 follow-up: non-blocking review notes (design-note record, rulings with no State line) | backlog (R30) | KOM-259 | Todo |
| [KOM-268](KOM-268.md) | — | PR-262 follow-up: non-blocking review items (four-key hint line in M4 and DR-4, stale test doc, nits) | backlog (R30) | KOM-262 | Todo |
| [KOM-269](KOM-269.md) | — | PR-263 follow-up: non-blocking review items (debug log: balances, game ends, intro draws, the music-hash sentinel, fake and test gaps, nits) | backlog (R30) | KOM-263 | Todo |
| [KOM-270](KOM-270.md) | — | Move the replay's null ports out of the composition-root library (PR-263 R1 QUAL 8, lens proposal) | backlog (R30) | KOM-263 | Todo |
| [KOM-271](KOM-271.md) | — | Hunt 32 F1: the debug log names the bank's accounts `debt` and `deposit`, against the glossary | backlog (R30) | — | Todo |
| [KOM-272](KOM-272.md) | — | Hunt 32 F2: the golden stages and the smoke-seed scan run their own copies of the main loop, not `komersant::play` | backlog (R30) | — | Done |
| [KOM-273](KOM-273.md) | — | Hunt 32 F3: two different things are both called "replay" (`ReplayInput`, `ReplayClock`, `replay`) | backlog (R30) | — | Todo |
| [KOM-274](KOM-274.md) | — | PR-181 follow-up: non-blocking review items (seed finder: override guards, a test's start offset, a checklist column, nits) | backlog (R30) | KOM-181 | Todo |
| [KOM-275](KOM-275.md) | — | PR-272 follow-up: non-blocking review items (golden's read-only scores, the month-end probe, DR-2 wording, nits) | backlog (R30) | KOM-272 | Todo |
| [KOM-276](KOM-276.md) | — | PR-243 follow-up: non-blocking review items (the second compare regrouping, stand wording, a sixth arrow-byte text, nits) | backlog (R30) | KOM-243 | Todo |
| [KOM-277](KOM-277.md) | — | One `TEXT_MAX` for the `str_real` callers (PR-243 R1 QUAL 10, lens proposal) | backlog (R30) | KOM-243 | Todo |
| [KOM-278](KOM-278.md) | — | PR-183 follow-up: non-blocking review items (an unapproved test file, KOM-270 wording, the title year, evidence notes) | backlog (R30) | KOM-183 | Todo |
| [KOM-279](KOM-279.md) | — | PR-185 follow-up: non-blocking review items (a missing detective row, run 2's exit status, two spec open questions, nits) | backlog (R30) | KOM-185 | Todo |
| [KOM-280](KOM-280.md) | — | PR-184 follow-up: non-blocking review items (host load above "quiet", PR wording nits) | backlog (R30) | KOM-184 | Todo |
| [KOM-281](KOM-281.md) | — | Hunt 33 F1: the rig that replays a script through `komersant::play` is written out by hand in five test files, and the copies differ | after KOM-186, before M4 wave 1 code (R31) | — | Done |
| [KOM-282](KOM-282.md) | — | Hunt 33: a loader test over every stand recording in spec/stand/runs/ (dumps, memdumps, final.txt), not only the rows an expect.tsv cites | 6 (M3), beside KOM-186 (R31) | — | Done |
| [KOM-283](KOM-283.md) | — | PR-282 follow-up: non-blocking review items (two feed-rule inputs and the walk's breadth without a plant, output parameters, nits) | backlog (R30) | KOM-282 | Todo |
| [KOM-284](KOM-284.md) | — | PR-186 follow-up: non-blocking review items (the ransom's digits, the own-key guards without a committed test, the E13 split's API, stale texts, nits) | backlog (R30) | KOM-186 | Todo |
| [KOM-287](KOM-287.md) | — | PR-250 follow-up: non-blocking review items (the kind switch in the app, the untested game-over arm, rule 10 wording, nits) | backlog (R30) | KOM-250 | Todo |
| [KOM-288](KOM-288.md) | — | One hex-to-Real48 helper for the domain tests (PR-250 R1 QUAL 5, lens proposal) | backlog (R30) | KOM-250 | Todo |
| [KOM-285](KOM-285.md) | — | M3 gate test gaps: E27's money grouping, the music carried across visits, E17's .5 tie (R56) | M4, before M4's golden stages (R56) | — | Done |
| [KOM-286](KOM-286.md) | — | Two fixes a player can notice: the detective box's doubled blank, a tone left on by a full sound queue (R56) | M4, before the owner's play after wave 2 (R56) | — | Done |
| [KOM-289](KOM-289.md) | — | PR-286 follow-up: non-blocking review items (case (b) of the full-queue tone test, KOM-159's stale test name, a nit) | backlog (R30) | KOM-286 | Todo |
| [KOM-290](KOM-290.md) | — | PR-281 follow-up: non-blocking review items (the finder takes an arrow it cannot print, golden's dead-code allow, two doc comments, nits) | backlog (R30) | KOM-281 | Todo |
| [KOM-291](KOM-291.md) | — | One quiet speaker for the tests: bank_retry.rs keeps its own `Quiet` (PR-281 R1 QUAL 4, lens proposal) | backlog (R30) | KOM-281 | Todo |
| [KOM-292](KOM-292.md) | — | PR-285 follow-up: non-blocking review items (the old won E27 pin's `v*(U/20)` order, two wording nits) | backlog (R30) | KOM-285 | Todo |
| [KOM-293](KOM-293.md) | — | PR-244 follow-up: non-blocking review items (test names, the car-name lookup, gate names, the stub's parameters, doc slips) | backlog (R30) | KOM-244 | Todo |
| [KOM-294](KOM-294.md) | — | One car-name table: bankruptcy.rs keeps its own copy of `CAR_NAMES` (PR-244 R1 QUAL 3, lens proposal) | backlog (R30) | KOM-244 | Todo |
| [KOM-295](KOM-295.md) | — | The `Rows` message stubs ignore their parameters (PR-244 R1 QUAL 6, lens proposal) | backlog (R30) | KOM-244 | Todo |
| [KOM-296](KOM-296.md) | — | bank_visit.rs keeps its own `current` (PR-244 R1 QUAL 7, lens proposal) | backlog (R30) | KOM-244 | Todo |
| [KOM-297](KOM-297.md) | — | PR-245 follow-up: non-blocking review items (the `WriteReal` limit copies, the trade-totals docs, rule 28's wording, globals.tsv DS:0416, nits) | backlog (R30) | KOM-245 | Todo |
| [KOM-298](KOM-298.md) | — | `app::bankruptcy` as the shared toolbox: `Ports` and the flag argument of `money` (PR-245 R1 QUAL 23, lens proposal) | backlog (R30) | KOM-245 | Todo |
| [KOM-299](KOM-299.md) | — | PR-251 follow-up: non-blocking review items (re/symbols.tsv BrokerCalmPanic callers, `accepts_panic_price` naming, `set_price` in app, nits) | backlog (R30) | KOM-251 | Todo |
| [KOM-300](KOM-300.md) | — | PR-246 follow-up: non-blocking review items (the pause threshold pin, the R33 exemption lists, two test reaches, nits) | backlog (R30) | KOM-246 | Todo |
| [KOM-301](KOM-301.md) | — | Hunt 35 F1: `catalogue generate` writes the screen image through a symlink (plain `fs::write`, against the writer's create_new rule) | backlog (R30) | — | Todo |
| [KOM-302](KOM-302.md) | — | Hunt 35 F2: `komersant --replay` reads any file a debug log names as its music file and prints its sha256 | backlog (R30) | — | Todo |
| [KOM-303](KOM-303.md) | — | Hunt 35 F3: two domain types named `Exchange` (the stock exchange and E16's banknote exchange) | backlog (R30) | — | Todo |
| [KOM-304](KOM-304.md) | — | Hunt 35 F4: `NotEnoughMoney` (0000:0021) written out three times in app (bank, market, exchange) | backlog (R30) | — | Todo |
| [KOM-305](KOM-305.md) | — | PR-252 follow-up: the review's non-blocking items (property screen) | backlog (R30) | — | Todo |
| [KOM-306](KOM-306.md) | — | The wealth gate and the Sunday test repeated across visits (PR-252 R1 QUAL 5, lens proposal) | backlog (R30) | — | Todo |
| [KOM-309](KOM-309.md) | — | PR-307 follow-up: the refused-`.TXT` limit overstates the loss; two wording nits | backlog (R30) | — | Todo |
| [KOM-310](KOM-310.md) | — | PR-247 follow-up: author box doc comments, two nits, three out-of-scope notes | backlog (R30) | — | Todo |
| [KOM-312](KOM-312.md) | — | PR-308 follow-up: CI wording in build-process, checkout credentials, four nits | backlog (R30) | — | Done (absorbed by KOM-315) |
| [KOM-313](KOM-313.md) | — | The § Checks list and the CI workflow can drift apart unnoticed (PR-308 QUAL 2, lens proposal) | backlog (R30) | — | Done (absorbed by KOM-315) |
| [KOM-314](KOM-314.md) | — | binding.md still says there is no remote forge (PR-308 QUAL 3, lens proposal) | backlog (R30) | — | Todo |
| [KOM-316](KOM-316.md) | — | PR-254 follow-up: the review's non-blocking items (property-screen sales) | backlog (R30) | — | Todo |
| [KOM-317](KOM-317.md) | — | One helper for a recording's keys in the play tests (PR-254 R1 QUAL 22, lens proposal) | backlog (R30) | — | Todo |
| [KOM-319](KOM-319.md) | — | Hunt 36 F1: earlier builds' score tables refused after the rename, shown empty, set aside (a player sees it; owner question) | backlog (R30) | — | Todo |
| [KOM-320](KOM-320.md) | — | Hunt 36 F2: the implementer rewrote KOM-307's coordinator-signed scope and widened its approved writes | backlog (R30) | — | Todo |
| [KOM-321](KOM-321.md) | — | Hunt 36 F3: PR-247 changed the Presenter port under one lens (R55 keeps both) | backlog (R30) | — | Todo |
| [KOM-322](KOM-322.md) | — | Hunt 36 F4: R61 states coordinator choices as the owner's ruling (R45) | backlog (R30) | — | Todo |
| [KOM-323](KOM-323.md) | — | Hunt 36 F5: no procedure reads CI results; the first red run is not on KOM-308 | backlog (R30) | — | Todo |
| [KOM-324](KOM-324.md) | — | Hunt 36 F6: PR-254 round 2 approved with no § Checks on the reviewed head | backlog (R30) | — | Todo |
| [KOM-325](KOM-325.md) | — | Hunt 36 F7: the land/oil holding mapping written twice; read-only domain questions take `&mut` | backlog (R30) | — | Todo |
| [KOM-326](KOM-326.md) | — | Public repository: the owner's email in commit metadata, a 13th local path (owner question) | backlog (R30) | — | Todo |
| [KOM-327](KOM-327.md) | — | PR-248 follow-up: the review's non-blocking items (quit advert) | backlog (R30) | — | Todo |
| [KOM-328](KOM-328.md) | — | PR-315 follow-up: check_ci blind spots, the stub spin list, build.rs index write, nits | backlog (R30) | — | Todo |
| [KOM-329](KOM-329.md) | — | PR-249 follow-up: the 2540 premium for GD4, the feed-test assertion, expect.tsv wording, nits | backlog (R30) | — | Todo |
| [KOM-330](KOM-330.md) | — | PR-253 follow-up: the two-player market lists and premium for GD5 (player-visible), meta.txt wording, nits | backlog (R30) | — | Todo |
| [KOM-332](KOM-332.md) | — | PR-255 follow-up: tighter GD4 lookups (Amount, Entered, unnamed pins), two wrong attributions, nits | backlog (R30) | — | Todo |
| [KOM-333](KOM-333.md) | — | The `unused variable: car` warning in golden.rs (PR-255 R1 QUAL 15, lens proposal) | backlog (R30) | — | Todo |
| [KOM-335](KOM-335.md) | — | Hunt 37 F1: the exchange's and property screen's amount prompts on the wrong rows (a player sees it) | M4, after KOM-331 (R31) | — | Done |
| [KOM-336](KOM-336.md) | — | Hunt 37 G20: the price chart's heading not right-aligned (a player sees it; for gaps.md) | M4, after KOM-331 (R31) | — | Done |
| [KOM-337](KOM-337.md) | — | PR-331 follow-up: the toggle note's early hides, untested midnight and stub checks, stale phone docs, nits | backlog (R30) | — | Todo |
| [KOM-341](KOM-341.md) | — | PR-256 follow-up: duplicate start_year call, quit year step after a halt, Panel prefix match, app tests of the box order | backlog (R30) | — | Todo |
| [KOM-342](KOM-342.md) | — | PR-335 follow-up: the fake's sticky Esc cancel, the redundant `cancelled` flag, an Esc-scope test, the R69 departure's wording | backlog (R30) | — | Todo |
| [KOM-343](KOM-343.md) | — | PR-334 follow-up: catalogue context cells that still name the Russian setting; the money-ending context; the design-note waiver record | backlog (R30) | — | Todo |
| [KOM-344](KOM-344.md) | — | PR-336 follow-up: the « у » catalogue context (year, not month); a Russian quote in a test comment | backlog (R30) | — | Todo |
| [KOM-345](KOM-345.md) | — | PR-338 follow-up: one column base in the property departure | backlog (R30) | — | Todo |

**KOM-158 comes before any second typed-amount screen.** Every issue that builds a line read at 0000:3827, 3CB6, 48F1 or 4D05, or 0DB6:252A (race bet), 2E11 (casino `AskBet`) or 3CAD (roulette number) depends on KOM-158 and cannot start until it is Done.

**State after Hunt 21:** Hunt 21 recorded (area 3 taken, area 4 next). No finding is visible to a player today. F1 (the hunt log) is fixed in the recording commit. F2 is KOM-158 (M3, before any second typed-amount screen). F3 is in KOM-154, backlog (R30). KOM-149 F2 is one address worse (35 Crt citations).

— tech lead agent

**State after PR-143 (69d4c18):** KOM-143 (real sound, R34) is Done, the first M3 task. Next in the R37 order are the S3.1 test gaps (KOM-127 F1, KOM-131 F1, KOM-136), then daily events; KOM-158 comes before any second typed-amount screen. The follow-up KOM-159 is backlog (R30). The owner's listening check (PR-143 owner steps 1-4) is collected by the coordinator. Pending window: 1 merge.

— tech lead agent

**State after PR-160 (cdac486):** KOM-160 is Done, the second M3 task. **S3.1's test gaps are closed:** KOM-127 F1, KOM-131 F1 and KOM-136 r1 QUAL 4 are done (R37), and the M2 report's "S3.1 partly met" no longer holds. Next in the R37 order are the daily events; KOM-158 comes before any second typed-amount screen. The follow-up KOM-161 is backlog (R30) and holds the DetectiveFee routing gap. Pending window: 2 merges.

— tech lead agent

## M3 tasks (DR-3 revision 2 § 4, R38)

Filed 2026-11-24 from DR-3 revision 2 § 4, approved by R38. 25 issues, KOM-162 to KOM-186, in wave order, plus KOM-158 (already filed) in wave 1. Stories: `tracker/milestones/M3.md`.

### Wave 1 — the chain's frame, the music, the key feed, the score display

| ID | task | title | wave | depends on | status |
|---|---|---|---|---|---|
| [KOM-158](KOM-158.md) | — | A line read saves its own re-entry point (Hunt 21 F2) | 1 | KOM-152 | Done |
| [KOM-162](KOM-162.md) | EV1 | Daily events: the chain at tick 4.8, AmountEvent, and the fire and accident arms (E6, E7, E9, E10) | 1 | — | Done |
| [KOM-163](KOM-163.md) | RS1 | Restaurant music: Color Music window, PlayMusicStep's colour draws, the fallback jingle | 1 | — | Done |
| [KOM-164](KOM-164.md) | ST4 | Stand: VCLOCK key feed (keys handed out when read; none at the MessageBox flush), one dump per key | 1 | — | Done |
| [KOM-165](KOM-165.md) | HS2 | Year-end scores shown: insert, table display, F8, and the Del sound toggle | 1 | — | Done |

### Wave 2 — the rest of the chain, the restaurant visit, the visits' doors, the first-week recording

| ID | task | title | wave | depends on | status |
|---|---|---|---|---|---|
| [KOM-166](KOM-166.md) | EV2 | Events E11-E15: relative dies, new income tax rate, bank failure, car confiscated, house requisitioned | 2 | KOM-162 (EV1) | Done |
| [KOM-167](KOM-167.md) | EV3 | Events E16, E17, E22-E24: banknote decree, oil price shock, shop bill, parking fine, lottery | 2 | KOM-162 (EV1) | Done |
| [KOM-168](KOM-168.md) | EV4 | Events E18-E21, E26, E27: illnesses, house trouble, stolen oil found, court verdict | 2 | KOM-162 (EV1) | Done |
| [KOM-169](KOM-169.md) | EV5 | Events E28-E31: oil depot fire, earthquake, atomic bomber, parcel | 2 | KOM-162 (EV1) | Done |
| [KOM-170](KOM-170.md) | EV6 | Event E32: phone call and land deal, with the keypad window | 2 | KOM-162 (EV1) | Done |
| [KOM-171](KOM-171.md) | RS2 | Restaurant visit and its callers (birthday, jubilee, invitation) | 2 | KOM-162 (EV1), KOM-163 (RS1) | Done |
| [KOM-172](KOM-172.md) | RC1 | Racetrack: field, choice and leaving; E34's racetrack branch | 2 | KOM-162 (EV1) | Done |
| [KOM-173](KOM-173.md) | CS1 | Casino: window, menu and leaving; E34's casino branch | 2 | KOM-162 (EV1) | Done |
| [KOM-174](KOM-174.md) | ST5 | First-week recording on a seed with a first-week birthday | 2 | KOM-164 (ST4) | Done |
| [KOM-175](KOM-175.md) | HS3 | Year-end scores written: save on the port, UTF-8 file, quit and bankruptcy paths, ScreenWipe tone | 2 | KOM-165 (HS2) | Done |

### Before wave 3

Done before any wave-3 task starts (coordinator ruling, R31), together with the fixes from the owner's play check after wave 2
(R38 item 5, R39 item 1).

| ID | task | title | wave | depends on | status |
|---|---|---|---|---|---|
| [KOM-205](KOM-205.md) | — | Hunt 26 fix (a signal during the score write leaves a temp file that can block a later save) | before wave 3 (R31) | KOM-175 (HS3) | Done |
| [KOM-207](KOM-207.md) | — | Numbers in message boxes without padding (owner) | before wave 3 (R40) | — | Done |
| [KOM-208](KOM-208.md) | — | Score table without placeholder rows (owner) | before wave 3 (R40) | KOM-165 (HS2) | Done |
| [KOM-209](KOM-209.md) | — | Phone window: shade fill and the typed digits (owner) | before wave 3 (R41) | KOM-170 (EV6) | Done |
| [KOM-210](KOM-210.md) | — | Hint line for the hidden keys on the main screen (owner) | before wave 3 (R42) | KOM-151 | Done |
| [KOM-211](KOM-211.md) | — | Racetrack field: separate the horse's name from its odds (owner) | before wave 3 (R43) | KOM-172 (RC1) | Done |
| [KOM-212](KOM-212.md) | — | Notice box at the start: one sentence on one line (owner) | before wave 3 (R43) | — | Done |
| [KOM-218](KOM-218.md) | — | Doubled blanks inside a box text row (owner, R40; from KOM-217 SPEC 3) | before wave 3 (R40) | KOM-207, KOM-212 | Done |

### Wave 3 — the mafia, the bets, the year recording

| ID | task | title | wave | depends on | status |
|---|---|---|---|---|---|
| [KOM-176](KOM-176.md) | MF1 | Mafia and ransom (E8, E33) and the month end's share and detective fee | 3 | KOM-162 (EV1), KOM-171 (RS2) | Done |
| [KOM-177](KOM-177.md) | RC2 | Racetrack: bet, race and result | 3 | KOM-172 (RC1), KOM-158 | Done |
| [KOM-178](KOM-178.md) | CS2 | Casino: slot machine | 3 | KOM-173 (CS1), KOM-158 | Done |
| [KOM-228](KOM-228.md) | — | Slot loss siren overflows adapter-sound's queues (Hunt 29 F1, heard by a player) | 3, before KOM-179 (R31) | KOM-178 | Done (PR-228, 256f53b) |
| [KOM-230](KOM-230.md) | — | Ctrl-C quits during a race that never ends (Hunt 29 design question) | 3, before KOM-179 (R31) | KOM-177 | Done |
| [KOM-179](KOM-179.md) | ST6 | Year recording on seed 78563412, 1-Jan-2000 to 2-Jan-2001 | 3 | KOM-174 (ST5) | Done (PR-179, 2b37db1) |
| [KOM-232](KOM-232.md) | — | Opening picture: the full «CONTRACT HOUSE» screen and its transition (owner) | 3, after KOM-179's stand window (R31) | KOM-101 | Done (PR-232, d35edde) |
| [KOM-237](KOM-237.md) | — | Any key closes a box, as in the original (Hunt 30 N1, gap G14) | 3, next (R31) | — | Done (PR-237, f095982) |
| [KOM-238](KOM-238.md) | — | Credit for the remaster and the translation (owner, R46) | 3, after KOM-232 (R46) | KOM-232 | Done |

### Wave 4 — the roulette, the seed finder, the year's golden stages

| ID | task | title | wave | depends on | status |
|---|---|---|---|---|---|
| [KOM-180](KOM-180.md) | CS3 | Casino: roulette | 4 | KOM-178 (CS2) | Done |
| [KOM-181](KOM-181.md) | SF1 | Seed finder for the targeted recordings | 4 | KOM-162 (EV1), KOM-166 (EV2), KOM-167 (EV3), KOM-168 (EV4), KOM-169 (EV5), KOM-170 (EV6), KOM-171 (RS2), KOM-176 (MF1), KOM-172 (RC1), KOM-173 (CS1), KOM-179 (ST6) | Done |
| [KOM-182](KOM-182.md) | GD1 | Golden stages: first-week birthday, 2-Jan-2000, first charged month end, 1-Jul-2000, 31-Dec-2000 | 4 | KOM-174 (ST5), KOM-179 (ST6), KOM-162 (EV1), KOM-166 (EV2), KOM-167 (EV3), KOM-168 (EV4), KOM-169 (EV5), KOM-170 (EV6), KOM-171 (RS2), KOM-176 (MF1), KOM-172 (RC1), KOM-173 (CS1) | Done |
| [KOM-257](KOM-257.md) | — | State changes after the box, not before it (GD1 probe) | 4, after GD1 merges; removes its 13 marks (R31) | KOM-182 | Done |
| [KOM-259](KOM-259.md) | — | Departures filed under faults; opening picture in original colours (Hunt 31 F1, R50) | 4, next (R31, R50) | KOM-258 | Done |
| [KOM-262](KOM-262.md) | — | Start notice: a blank row before and after the credit (R51); hint line with dashes (R52) (owner) | 4, after KOM-259 (R51) | KOM-238 | Done |
| [KOM-263](KOM-263.md) | — | Debug mode: a gameplay log that the team can replay (owner, R53) | 4, small (R31) | — | Done |
| [KOM-264](KOM-264.md) | — | Two restaurant invitations (E25) within a minute of the start (owner report) | 4, next (R31) | — | Done |

### Wave 5 — the year end, the targeted recordings

| ID | task | title | wave | depends on | status |
|---|---|---|---|---|---|
| [KOM-183](KOM-183.md) | GD2 | Golden stage across the year end into 2-Jan-2001 | 5 | KOM-182 (GD1), KOM-165 (HS2), KOM-175 (HS3) | Done |
| [KOM-184](KOM-184.md) | ST7 | Targeted recordings: the rare event arms | 5 | KOM-181 (SF1) | Done |
| [KOM-185](KOM-185.md) | ST8 | Targeted recordings: mafia cycle, stranger's oil, race bet, slot machine, roulette | 5 | KOM-181 (SF1) | Done |

### Wave 6 — the targeted golden stages

| ID | task | title | wave | depends on | status |
|---|---|---|---|---|---|
| [KOM-186](KOM-186.md) | GD3 | Golden stages on the targeted recordings | 6 | KOM-184 (ST7), KOM-185 (ST8), KOM-177 (RC2), KOM-180 (CS3) | Done |

### Critical path (DR-3 § 4)

ST4 → ST5 → ST6 → SF1 → ST7 → GD3 and EV1 → RS2 → MF1 → SF1 → ST7 → GD3

KOM-164 → KOM-174 → KOM-179 → KOM-181 → KOM-184 → KOM-186 and KOM-162 → KOM-171 → KOM-176 → KOM-181 → KOM-184 → KOM-186

**6 agent-days**; 26 agent-days of work in all, with KOM-158. Next: ST4 → ST5 → ST6 → GD1 → GD2 and EV1 → RS2 → MF1 → GD1 → GD2
end on day 5; KOM-158 → CS2 → CS3 and EV1 → CS1 → CS2 → CS3 end on day 4. The recordings (ST5 to ST8) run only in stand
windows the coordinator opens when nothing else builds or tests (DR-3 § 6), about 9 machine hours with the key feed (R38 item 4).
DR-3 Q4: the owner plays after wave 2 merges (R38 item 5, answered 2026-11-24); wave-3 tasks may start early (R39 item 1).

Ready now, every dependency Done: KOM-158, KOM-162 (EV1), KOM-163 (RS1), KOM-164 (ST4), KOM-165 (HS2).

**State after PR-158 (d289c30):** KOM-158 is Done, the first wave 1 task to finish. A line read now saves its own re-entry point (Hunt 21 F2), and KOM-155 r2 QUAL 2 is done. KOM-177 (RC2) and KOM-178 (CS2) still wait for KOM-172 and KOM-173. Their follow-up KOM-187 SPEC 1 (clear the row at the first pass of a read) must be done before they build their reads. The follow-up KOM-187 is backlog (R30). Wave 1 still open: KOM-162, KOM-163, KOM-164, KOM-165. Pending window: 3 merges, **Hunt 22 due**.

**State after PR-162 (27d3fea):** KOM-162 (EV1) is Done: the daily events chain runs at tick 4.8 with E6, E7, E9 and E10. Its follow-up KOM-188 is backlog (R30). The absorbed KOM-70 events part and KOM-78 round 1 SPEC 12 (BC) are marked. Now ready, every dependency Done: KOM-166 (EV2), KOM-167 (EV3), KOM-168 (EV4), KOM-169 (EV5), KOM-170 (EV6), KOM-172 (RC1), KOM-173 (CS1). KOM-171 (RS2) still waits for KOM-163 (RS1). Wave 1 still open: KOM-163, KOM-164, KOM-165. Pending window: 1 merge, no hunt due.

**State after PR-163 (ae01c0e):** KOM-163 (RS1) is Done. It adds the restaurant music (`PlayMusicStep`'s colour draws, the Color Music views, `PlayJingle`) and `GameState::music`. Its follow-up KOM-189 is backlog (R30). The absorbed items KOM-39 C1–C3 and KOM-159 r2 SPEC 3 (with the `music: None` nit) are marked. Now ready, every dependency Done: KOM-171 (RS2), since EV1 and RS1 are both in. Wave 1 still open: KOM-164, KOM-165. Pending window: 2 merges, no hunt due.

**State after PR-164 (c551c70):** KOM-164 (ST4) is Done. The stand has a VCLOCK key feed: keys are handed out at each INT 16h AH=00h read, "none" is answered at the 0DB6:0940 MessageBox flush, and there is one dump per key, `dumps/k.keys`. Its follow-up KOM-190 is backlog (R30). KOM-62's two absorbed items are marked. Now ready, every dependency Done: KOM-174 (ST5), which needs a stand window. Pending window: 3 merges, **Hunt 23 due**.

**State after PR-165 (1dfd4a5):** KOM-165 (HS2) is Done. A year end with `year_number > 0` inserts the score and shows `year_number − 1`'s table (with the jingle when `sound_on`, and the Space box), 8/F8 shows it from the main screen, and Del/⌫ toggles the sound in the main loop. The table and rank live in `GameState::high_scores`, and a table the game made without a file shows the catalogue placeholder date (departure, coordinator Q2). No file is written yet (HS3). Its follow-up KOM-191 is backlog (R30). KOM-134's display items are marked. Now ready, every dependency Done: KOM-175 (HS3). **Wave 1 is complete** (KOM-158, KOM-162 to KOM-165 all Done). Pending window: 4 merges, **Hunt 23 due**.

**State after PR-171 (afbda0a):** KOM-171 (RS2) is Done. The restaurant visit runs R2 to R7 (gift, stranger, offer, purchase, stolen-oil timer, play-time shift, bill, and the R7 bankruptcy inside the chain), called by E4, E5 and E25; the chain is E4, E5, E6, E7, E9, E10, E25 and returns `ControlFlow<Stop>`. The main loop's key after a bankruptcy is read in `pass_day`, and the current player is read again after the chain. The smoke test plays a fixed seed (`KOMERSANT_SEED`). Its follow-up KOM-193 is backlog (R30). KOM-78 round 2 SPEC 29–33 and the parcel-bomb note are marked; SPEC 34 is not applicable. Now ready, every dependency Done: KOM-176 (MF1). Wave 2 still open: KOM-166 to KOM-170, KOM-172 to KOM-175. Pending window: 1 merge, no hunt due.

— tech lead agent

— CTO agent

**State after Hunt 22:** Hunt 22 recorded (area 4 taken, area 5 next). No finding is visible to a player today. F1 (the music read checks the path's type before it opens, so a swapped-in FIFO can block the start) is in KOM-159, backlog (R30). Hunt 21 F1 and F2 (KOM-158) are resolved. KOM-149 F2 is worse (37 Crt citations); KOM-153 F2 is worse (`ScreenTransition` in remake code).

— tech lead agent

**State after Hunt 23:** Hunt 23 recorded (area 5 taken, area 6 next; window PR-162 to PR-165). No finding is visible to a player today. F1 (a feed script's key count has no bound, and `vclock::build` can write a COM file DOS will not load) is in KOM-190, backlog (R30). Hunt 22's open VCLOCK handler pin and its Del note are resolved. KOM-149 F2 is partly resolved (vclock's tests check Crt's bytes; 34 Crt citations in remake/ and spec/ are still unchecked). KOM-153 F2 is worse (`PlayJingle`, `TodayString` in remake code); KOM-188 r1 QUAL 8 is worse (a third reader of DS:2CBA, two restores of different reach). Pending window: 0 merges.

— tech lead agent

**State after PR-166 (e79c243):** KOM-166 (EV2) is Done. The chain now runs E4, E5, E6, E7, E9, E10, E11, E12, E13, E14, E15, E25. E11 (relative dies, with its estate), E12 (the tax rate, `taxes.md` rule 11; an unchanged rate ends the chain with no box) and E13 (the bank failure) end the chain; E14 and E15 fall through. Rebased onto PR-171 by the tech lead at the coordinator's request. Its follow-up KOM-194 is backlog (R30). No absorbed items. No issue is newly ready (KOM-181 and KOM-182 still wait for others). Wave 2 still open: KOM-167 to KOM-170, KOM-172 to KOM-175. Pending window: 2 merges, no hunt due.

— tech lead agent

**State after PR-176 (9b3bd9d):** KOM-176 (MF1) is Done, the first wave-3 task.
- The chain now runs E4, E5, E6, E7, E8, E9 to E15, E25 and E33.
- E8 is M2 to M6 of `mafia.md` (the demand, the detective's offer, his report, freedom, the bride), and E33 is the ransom (M8 to M10).
- The demand, a repeated report, the bride and both ransom answers end the chain. The bride passes on a game over from the restaurant visit.
- The month end charges the detective's fee from the player's state, titled with the hired detective's name (`taxes.md` rule 3).
- `wife_lost` lives in `EventState.mafia`, and KOM-167 (EV3) rebases onto this merge to read it for E22.
- KOM-161's absorbed items (the DetectiveFee routing gap and SPEC 3) are done and marked there; KOM-161 stays Todo for its other items.
- Its follow-up KOM-195 is backlog (R30).
- No issue is newly ready: KOM-181 and KOM-182 still wait for others.
- Wave 2 still open: KOM-167 to KOM-170, KOM-172 to KOM-175. Wave 3 still open: KOM-177, KOM-178, KOM-179.
- Pending window: 3 merges, **Hunt 24 due**.

— tech lead agent

**State after PR-167 (837cd44):** KOM-167 (EV3) is Done.
- The chain now runs E4, E5, E6, E7, E8, E9 to E17, E22, E23, E24, E25 and E33.
- E16 (the banknote decree), E17 (the oil price shock), E22 (the shop bill), E23 (the parking fine) and E24 (the lottery) end
  the chain when they fire.
- E17's chance is drawn before its oil test, and E23's before its car test. E24 draws only when `month_number` > 3, and its
  `0.01 / BC` halts with DivZero at BC 0 before the draw.
- E22 reads `events.mafia.wife_lost`.
- E18 to E21 (EV4) go between E17 and E22.
- KOM-194 SPEC 1 (E15 falls through) is covered and marked there; KOM-194 stays Todo.
- Its follow-up KOM-196 is backlog (R30).
- No issue is newly ready: KOM-181 and KOM-182 still wait for others.
- Wave 2 still open: KOM-168 to KOM-170, KOM-172 to KOM-175. Wave 3 still open: KOM-177, KOM-178, KOM-179.
- Pending window: 4 merges, Hunt 24 due (it was due at 3 and is deferred).

— tech lead agent

**State after Hunt 24:** Hunt 24 recorded (area 6 taken, area 1 next; window PR-171, PR-166, PR-176). No finding is visible to a player today. F1 (coordinator answers cite design-note commits that a rebase rewrote) is resolved by R39 item 3, and the nine issues (KOM-143, KOM-151, KOM-152, KOM-162 to KOM-165, KOM-171, KOM-166) carry their old→new pairs. F2 (a) is resolved by R39 item 2, F2 (b) by the coordinator's late record on KOM-171 (f4caf43), F2 (c) by R39's note on R38, and F3 by R39 item 1. KOM-193 r2 QUAL 1 is worse (the smoke seed's January claim is unproven on the longer chain). KOM-193 r1 QUAL 4 and KOM-194 QUAL 4 are one item (13 copies) and are cross-linked. Hunt 12 F8 (KOM-115) is left for the retro. Pending window: 1 merge (PR-167).

— tech lead agent

**State after PR-168 (16f97c4):** KOM-168 (EV4) is Done.
- The chain now runs E4 to E27, then E33 (E28 to E32 are not built yet): 29 checks. E18 (homeless illness), E19 (food
  poisoning), E20 (alcoholism) and E21 (house trouble) end the chain when they fire; E26 (stolen oil found) and E27 (court
  verdict) fall through.
- E20 draws its `Roll(5)` every day. E21 runs only with oil exactly 0.0 (fault F3).
- `spec/events.md` E27 and open question 3 now say that the court costs reached in play are always 1.0 or 10.0 (coordinator,
  KOM-168 Q1 option b). DR-3's two OQ3 lines are stale (KOM-197 SPEC 2).
- The branch was rebased by the implementer after approval (R39 item 2). The range-diff showed no content change, and the
  old→new pairs are on KOM-168 (R39 item 3).
- Its follow-up KOM-197 is backlog (R30).
- No issue is newly ready: KOM-181 and KOM-182 still wait for others.
- Wave 2 still open: KOM-169, KOM-170, KOM-172 to KOM-175. KOM-169 (EV5, E28 to E31) goes after E27 and rebases onto this
  merge if it merges second.
- Pending window: 2 merges (PR-167, PR-168), no hunt due.

— tech lead agent

**State after PR-169 (3a0f1ae):** KOM-169 (EV5) is Done.
- The chain now runs E4 to E31 except E32 (not yet built), then E33: 33 checks.
- E28 (oil depot fire), E29 (earthquake), E30 (atomic bomber) and E31 (parcel: a gift of land, or the bomb) end the chain when
  they fire. E31's U is drawn on every day the chain reaches it.
- The `Messages` port gained `param`, a bare parameter for a box text that starts with a number (`Piece::Param`).
- The branch was rebased by the implementer onto 8bd4aa8 with its fix round (R39 item 2). The range-diff check is in PR-169.md.
- KOM-159 r2 SPEC 4's explosion sweep is marked. Its follow-up KOM-198 is backlog (R30).
- No issue is newly ready: KOM-181 and KOM-182 still wait for others.
- Wave 2 still open: KOM-170, KOM-172 to KOM-175.
- Pending window: 3 merges (PR-167, PR-168, PR-169). **Hunt 25 is due.**

— tech lead agent

**State after Hunt 25:** Hunt 25 recorded (area 1 taken, area 2 next; window PR-167, PR-168, PR-169). No finding is visible to a player today.
- F1 (annotate.py sizes every set literal by its first byte, as a string, and puts a string note on the Real48 at DS:1C98) is
  KOM-199, backlog (R30). Hunts 7, 13 and 19 missed it.
- F2 (KOM-167 had no old→new pairs; R39's back-fill missed it) is resolved by the coordinator's note on KOM-167 (9cd94d2).
- For the retro, with Hunt 12 F8 (KOM-115): rtl_emu.py has no `__main__` guard, so its two loaders (str_val_emu.py,
  rand_emu.py) patch or slice its source, and the grouping pins are recomputed through uncommitted drivers.
- Pending window: 0 merges.

— tech lead agent

**State after PR-170 (0b404c3):** KOM-170 (EV6) is Done.
- The chain now runs E4 to E33: 34 checks. E32 (the phone call and land deal) follows E31. Its U is drawn on every day the
  chain reaches it, and every branch that fires ends the chain.
- New screens: the «Телефон» keypad and the wrong-number window. The input port gained `PlayerInput::key_pressed`, a poll that
  keeps the key (KOM-170 Q1).
- The smoke seed is now `2e5aa50b`, guarded by the January scan `smoke_seed.rs`. KOM-193 r2 QUAL 1 is done; `2e5aa50a` had
  already opened a box on 16 January on main.
- KOM-159 r2 SPEC 4 is fully done (the phone's sites). The follow-up KOM-200 is backlog (R30).
- No issue is newly ready: KOM-181 and KOM-182 still wait for others.
- Wave 2 still open: KOM-172 to KOM-175. KOM-172 (E34) goes after E33 and rebases onto this merge.
- Pending window: 1 merge (PR-170), no hunt due.

— tech lead agent

**State after PR-172 (0942f5d):** KOM-172 (RC1) is Done.
- The chain now runs E4 to E34's racetrack branch: 35 checks. E34's `U < 0.0019999999999988916` is drawn on every day the
  chain reaches it, and when it fires the racetrack runs and ends the chain.
- New screens: the «Ипподром» field (four lanes, odds `U*(lane+2)+1`, each horse redrawn until it is new) and the chosen horse.
  Esc or `0` leaves at no cost.
- **Interim (coordinator Q2 (a)):** `1` to `4` shows the horse and then leaves, behind a `shortcut:` comment, until KOM-177
  builds the bet. The owner sees this at the wave-2 play check.
- The smoke seed is now `2e5aa50d`. With E34's draw, `2e5aa50b` meets E12's box on 6 January.
- The follow-up KOM-201 is backlog (R30). No absorbed items.
- Now ready, every dependency Done: KOM-177 (RC2). It must still do KOM-187 SPEC 1 before it builds its read. KOM-181 and KOM-182
  still wait for others.
- Wave 2 still open: KOM-173 to KOM-175. KOM-173 (CS1) is built on the PR-172 branch and rebases onto this merge (R39).
- Pending window: 2 merges (PR-170, PR-172), no hunt due.

— tech lead agent

**State after PR-175 (f0e83bd):** KOM-175 (HS3) is Done.
- A year end with `year_number > 0` shows the table of `year_number − 1`, writes it to `COMERSnn.TXT` (UTF-8, R29), and then reloads it, so a two-player year end keeps player a's row.
- The load reads the `.TXT` first, then the `.REC`, then the empty table.
- The write is safe: the temp file is created exclusively, synced, and renamed over the name. A refused file or a symlink at the name is set aside as `.bad`, `.bad.1`, and so on. A failed write is dropped (departure).
- The last quit shows every year's table (fault 3: 256 tables in the first year; Esc stops), then the wipe tone.
- A one-player bankruptcy shows the table a year ahead with no row lit (fault 4), then the wipe tone.
- ScreenWipe's 2000 Hz, 3 ms tone plays whatever `sound_on` is.
- The absorbed items are marked on KOM-134, KOM-149 (Q1) and KOM-191 (r2 SPEC 4). The follow-up KOM-202 is backlog (R30).
- No issue is newly ready: KOM-183 (GD2) still waits for KOM-182.
- Wave 2 still open: KOM-173, KOM-174.
- Pending window: 3 merges (PR-170, PR-172, PR-175), **Hunt 26 due**.

— tech lead agent

**State after PR-173 (fd546ec):** KOM-173 (CS1) is Done.
- E34 is now complete. When the racetrack stays shut, on Saturday or Sunday the casino's chance is `U < 0.05 / BC`, using the
  current player's BC. The division comes before the draw, so a BC of 0 halts with DivZero. On weekdays nothing is drawn.
- New screens: the «Казино» window with its menu, read through `command_key` (1 and 2 = F1 and F2, R36), and the `▓` fill.
  The croupier asks «Вы уже уходите? [1 - Да]». "No" goes back to the menu's key read with no redraw and no new draw (N6).
- **Interim (coordinator Q4 (a)):** F1 and F2 go straight to the leaving question, behind a `shortcut:` comment, until
  KOM-178 and KOM-180. The owner sees this at the wave-2 play check.
- `spec/casino.md` C2 now states the fill, and C13 starts at 0DB6:3F8A. The smoke seed stays `2e5aa50d`. The scan's self-test
  now meets E11 on 6 January with `2e5aa50b`.
- The follow-up KOM-203 is backlog (R30). No absorbed items.
- Now ready, every dependency Done: KOM-178 (CS2). It must still do KOM-187 SPEC 1 before it builds its read. KOM-181 and
  KOM-182 still wait for others.
- Wave 2 still open: KOM-174.
- Pending window: 4 merges (PR-170, PR-172, PR-175, PR-173), **Hunt 26 due** (since PR-175).

— tech lead agent

**State after PR-174 (9980b70):** KOM-174 (ST5) is Done.
- `spec/stand/runs/events-week-2c573412/` is the first-week recording. Seed 2c573412 has its birthday on 3-Jan. A 52-key VCLOCK feed runs from 1-Jan to 8-Jan-2000.
  - The visit shows four music blocks (60, 40, 40 and 40 notes), the stranger's offer and the bill.
  - Two runs are identical, and expect.tsv has 120 rows.
  - The recording confirms E34's weekend casino draw on Sunday 2-Jan.
  - No golden.rs stage yet; that is GD1 (KOM-182).
- The follow-up KOM-204 is backlog (R30). No absorbed items.
- Now ready, every dependency Done: KOM-179 (ST6), which needs a stand window. KOM-182 (GD1) still waits for KOM-179.
- **Wave 2 is complete.** Every wave-2 task is Done: KOM-166 to KOM-175.
  - The owner's play check after wave 2 is now due (R38 item 5, DR-3 Q4). Its findings become fixes before wave 3, and they take priority over early wave-3 work (R39 item 1).
- Pending window: Hunt 26 is running on PR-170, PR-172, PR-175 and PR-173. PR-174 is the first merge of the next window: 1 merge, no hunt due.

— tech lead agent

**State after Hunt 26:** Hunt 26 recorded (area 2 taken, area 3 next; window PR-170, PR-172, PR-175, PR-173). No finding is
visible to a player today.
- F1 (a signal during the score write leaves `.COMERSnn.TXT.<pid>.tmp`; a later game with the same pid cannot create its temp
  file and silently skips that year's save) is KOM-205, M3, **before wave 3** (coordinator ruling, R31), with the owner's
  play-check findings.
- KOM-193 r2 QUAL 1 is resolved (PR-170's `smoke_seed.rs`). KOM-154 F3 is resolved in part: C2 is true; C9 and C11
  (casino.md:71, :81) still describe roulette code that is not built.
- KOM-153 F2 is worse: PR-175 brings `ShowYearResults` (0000:5748) into remake code with no symbols.tsv row, and
  `ScreenWipeOut` as a second name for `ScreenWipe` (KOM-202).
- For the retro, with Hunt 12 F8 (KOM-115), beside Hunt 25's rtl_emu.py note: back-fill re/symbols.tsv before the next wave
  (KOM-153 F2's 21 rows), or add a rule that a remake doc comment names a routine as symbols.tsv does, with the dc name in
  brackets (KOM-71).
- Pending window: 1 merge (PR-174), no hunt due.

— tech lead agent

**State after PR-205 (2defaad):** KOM-205 is Done (Hunt 26 F1).
- Each save now first clears the fixed temp name `.COMERSnn.TXT.tmp`. An entry that cannot be removed is set aside to `.COMERSnn.TXT.tmp.bad[.n]`.
- A temp left by a killed save no longer blocks a later save.
- The exclusive create is pinned again under the truncate plant.
- **Before wave 3:** KOM-205 was the only issue in the table, and it is Done. Wave 3 still waits for the fixes from the owner's play check after wave 2 (R38 item 5, R39 item 1).
- No issue depends on KOM-205.
- The follow-up KOM-206 is backlog (R30).
- Pending window: 2 merges (PR-174, PR-205), no hunt due.

— tech lead agent

**State after PR-208 (ff01378):** KOM-208 is Done (R40 item 2).
- The score view shows only rows that hold an entry. The original's empty entry (`'**********'`, zeros, `'DD-MM-YY'`) and the
  zero-bytes blank row of fault 2 are hidden, in every table, the shipped `COMERSnn.REC` files included. The table, the file, the
  insert and the ranking are unchanged. The highlight sits at the lit row's place among the rows shown.
- No issue depends on KOM-208.
- **Before wave 3:** KOM-207, KOM-209, KOM-210, KOM-211 and KOM-212 are still Todo.
- The follow-up KOM-213 is backlog (R30).
- Pending window: 3 merges (PR-174, PR-205, PR-208). **Hunt 27 is due** (area 3, spec/).

— tech lead agent

**State after PR-207 (c3b7a69):** KOM-207 is Done (R40 item 1).
- In a message box, a number prints without its width padding, with exactly one blank before it. Panels, tables, the score table, the racetrack field and the bankruptcy act keep their widths.
- No issue depends on KOM-207.
- **Before wave 3:** KOM-209, KOM-210, KOM-211 and KOM-212 are still Todo.
- The follow-up KOM-214 is backlog (R30).
- Pending window: 4 merges (PR-174, PR-205, PR-208, PR-207). **Hunt 27 is due** (area 3, spec/).

— tech lead agent

**State after PR-209 (9d356dc):** KOM-209 is Done (R41).
- The «Телефон» window is filled with «░», and each dial key shows under the digit it is compared with. A key that types nothing, or a character outside the line rule, shows as «·». The keypad moves one column left for lines shorter than 25.
- No issue depends on KOM-209.
- **Before wave 3:** KOM-210, KOM-211 and KOM-212 are still Todo.
- The follow-up KOM-215 is backlog (R30).
- Pending window: 5 merges (PR-174, PR-205, PR-208, PR-207, PR-209). **Hunt 27 is due** (area 3, spec/).

— tech lead agent

**State after PR-210 (6340f82):** KOM-210 is Done (R42, R44).
- The main screen shows «Tab Швидкість  ⌫ Звук  8 Рекорди» on row 1, centred in columns 20 to 60, from the new remake-only catalogue part `spec/catalogue/remake.tsv` (`rmk_*`), which closes KOM-154 item 1.
- No issue depends on KOM-210.
- **Before wave 3:** KOM-211 and KOM-212 are still Todo.
- The follow-up KOM-216 is backlog (R30).
- Pending window: 6 merges (PR-174, PR-205, PR-208, PR-207, PR-209, PR-210). **Hunt 27 is due** (area 3, spec/).

— tech lead agent

**State after PR-211 (a4cbfcf):** KOM-211 is Done (R43 item 1).
- Each racetrack lane reads «1. Пеггі...... ставка 1:1.7»: the name left-aligned, a dot leader to one past the longest horse name of the catalogue's language, so « ставка» starts in one column. The uk label `str_0db6_20d7` has one blank before «1:» (coordinator, R31); the Russian row is unchanged.
- No issue depends on KOM-211. KOM-177 (RC2) draws no lane line again, so it reuses nothing of this.
- **Before wave 3:** KOM-212 is still Todo.
- No follow-up issue: every non-blocking item of round 1 was fixed in round 2, and round 2 raised only stale process facts (R2426).
- Pending window: 7 merges (PR-174, PR-205, PR-208, PR-207, PR-209, PR-210, PR-211). **Hunt 27 is due** (area 3, spec/).

— tech lead agent

**State after PR-212 (d01a5eb):** KOM-212 is Done (R43 item 2, R40 item 1).
- The notice's first sentence is on one row, «КОМЕРСАНТ - некомерційна програма, вільна для поширення.», centred, red then cyan; the rows below move up one.
- In a message box, a join before a catalogue row has exactly one blank when either side has one (the detective's «-1 Гробль [1 - Так]»).
- **Before wave 3:** every task is Done (KOM-205, KOM-207 to KOM-212), so wave 3 may start (R39 item 1); KOM-177 and KOM-178 still wait on KOM-158.
- The follow-up KOM-217 is backlog (R30).
- Pending window: 1 merge (PR-212). No hunt due.

— tech lead agent

**State after Hunt 27:** Hunt 27 recorded (area 3 taken, area 4 next; window PR-174, PR-205, PR-208, PR-207, PR-209, PR-210, PR-211). No finding is a fault a player sees.
- F1 (0DB6:0662 named `DrawWindow` and `DrawWindowBox`) is KOM-219; F2 (departures.md's phone entries disagree on the keypad column) is KOM-220; F3 (the glossary does not record the hint line's «Швидкість», «Звук», «Рекорди», R44) is KOM-221. All three are backlog (R30) until the coordinator places them (R31).
- Hunt 26 F1 (KOM-205) is resolved. The symbols.tsv naming item for the retro (beside KOM-115) gains F1 as its third instance.
- Pending window: 1 merge (PR-212), no hunt due.

— tech lead agent

**State after PR-218 (ef106e1):** KOM-218 is Done (R40 item 1). The phone question reads «… вилетіти? [1 - Так]» and the broker's «Будете продавати? [1 - так]», one blank each; the ru cells are unchanged. The other 25 uk rows with an inner doubled blank keep it (layout, or verbatim credits under R32).
- **Before wave 3:** every task is Done (KOM-205, KOM-207 to KOM-212, KOM-218), so wave 3 may start (R39 item 1); KOM-177 and KOM-178 still wait on KOM-158.
- The follow-up KOM-222 is backlog (R30).
- Pending window: 2 merges (PR-212, PR-218). No hunt due.

— tech lead agent

**State after PR-187 (00e3385):** KOM-187 is Done (SPEC 1, as ordered by the coordinator's wave 3 order). A line read now clears the rest of its row on the first pass and draws it before the key wait, as `ReadInt` and `ReadReal` do (0DB6:0091, 0DB6:0264).
- KOM-177 (RC2) may build its race-bet read: KOM-187 SPEC 1, its last condition, is Done. KOM-178 (CS2) no longer depends on it (3052513). KOM-179 still runs after them, alone in a stand window.
- The follow-up KOM-223 is backlog (R30). It holds the PR-187 review items and KOM-187's open QUAL 1 to 3.
- Pending window: 3 merges (PR-212, PR-218, PR-187). **Hunt 28 due.**

— tech lead agent

**State after Hunt 28:** Hunt 28 recorded (area 4 taken, area 5 next; window PR-212, PR-218, PR-187). No finding, so no issue is filed and nothing is a fault a player sees.
- `cargo test --workspace` at ecb40b6: 962 passed, 0 failed; `tools/check_arch.sh` 1 to 6 pass.
- KOM-219 gains three test sites of `DrawWindowBox` (Hunt 28 misses). The symbols.tsv naming item for the retro (beside KOM-115) gains `NoSound` at 0DB6:194F (`PlayNote`) in remake/app/tests/high_scores.rs:255.
- Pending window: 0 merges.

— tech lead agent

**State after the PR-178 review, round 1:** KOM-224 (the flaky `early_kill` test, reproduced in 1 of 4 solo runs) is backlog (R30). PR-178 has changes requested.

— tech lead agent

**State after PR-178 (d874118):** KOM-178 (CS2, the slot machine) is Done after three review rounds. Its absorbed items, KOM-159 r2 SPEC 28 and KOM-70's casino part, are marked, and KOM-203 QUAL 8 is marked done. Now ready, every dependency Done: KOM-180 (CS3, the roulette). The follow-up KOM-225 is backlog (R30). § Checks on main at d874118: 18 of 18 exit 0, and `cargo test --workspace` gave 987 passed, 0 failed. Pending window: 1 merge, no hunt due.

— tech lead agent

**State after PR-180 (a46041a):** KOM-180 (CS3, the roulette) is Done after one review round with no blocking Finding. KOM-154 F3 (C9 and C11 parts) is marked closed by the PR, and KOM-225 items 2 (the shared `read_int_in_range`; `LINE_MAX` stays open) and 5, and KOM-203 QUAL 6, are marked done. No dependent is unblocked: KOM-186 still waits for KOM-177, KOM-184 and KOM-185. The follow-up KOM-226 is backlog (R30). § Checks on main at a46041a: 18 of 18 exit 0, and `cargo test --workspace` gave 1005 passed, 0 failed. Pending window: 2 merges, no hunt due.

— tech lead agent

**State after PR-177 (8f904bc):** KOM-177 (RC2, the racetrack's bet, race and result) is Done after two review rounds (round 1: SPEC 1, class (b), fixed; rebased onto a6c1fe0 under R39). Its absorbed items, KOM-70's races part and KOM-159's r3 note, are marked. No dependent is unblocked: KOM-186 still waits for KOM-184 and KOM-185. The follow-up KOM-227 is backlog (R30). § Checks on main at 8f904bc: 18 of 18 exit 0, and `cargo test --workspace` gave 1016 passed, 0 failed. Pending window: 3 merges, **Hunt 29 due**.

— tech lead agent

**State after Hunt 29:** Hunt 29 recorded (area 5 taken, area 6 next; window PR-178, PR-180, PR-177).
- F1, the slot machine's loss siren overflows adapter-sound's 1024-event queues, so a steady ~1.5 kHz tone sounds instead of the siren: KOM-228. **A player hears it** on every lost slot spin with the sound on.
- F2, a fourth hand-written `WaitSeconds` (the roulette) that KOM-227 item 1 leaves out: KOM-229. A player sees nothing of it.
- Both are backlog (R30) until the coordinator places them (R31). KOM-219 gains one `DrawWindowBox` site from PR-178.
- Pending window: 0 merges.

— tech lead agent

### 2026-11-30 — tech lead, PR-228 merged
- KOM-228 is Done: PR-228 merged at 256f53b after three review rounds. The loss siren plays 2500 Hz for 20 ms, then a 40 ms gap, through adapter-sound's queues (QUEUE 8192, oldest `Sound` dropped first). Follow-up: KOM-231 (backlog, R30).
- KOM-179 still waits for KOM-230, the other issue placed before it (R31).

### 2026-11-30 — tech lead, PR-230 merged
- KOM-230 is Done: PR-230 merged at 6fbc6b3 after three review rounds. The race flushes the keys after each sweep that does not end it, so Ctrl-C ends the game in a race that never ends (departure "Ctrl-C during a race"). No follow-up issue was filed: every non-blocking item was fixed, and only a nit in the PR description is left (R2426).
- KOM-179 no longer waits for any issue placed before it (KOM-228 and KOM-230 are Done, R31). Its dependency, KOM-174, is unchanged.
- § Checks on main at 6fbc6b3: every check exits 0, and `cargo test --workspace` gave 1023 passed, 0 failed. Pending window: 2 merges, no hunt due.

— tech lead agent

### 2026-11-30 — tech lead, PR-179 merged
- KOM-179 (ST6) is Done: PR-179 merged at 2b37db1 after two review rounds with one lens. The year recording is `spec/stand/runs/events-year-78563412/`, 450 rows. No follow-up issue was filed.
- Now ready, every dependency Done: KOM-181 (SF1) and KOM-182 (GD1). The stand window for ST6 is closed, so KOM-232 may start (it was placed after it, R31).
- § Checks on main at 2b37db1: every check exits 0, and `cargo test --workspace` gave 1023 passed, 0 failed. Pending window: 3 merges, **Hunt 30 due**.

— tech lead agent

**State after Hunt 30:** Hunt 30 recorded (area 6 taken, area 1 next; window PR-228, PR-230, PR-179).
- Four process findings, none visible to a player: F1 coordinator text in rulings.md and R31 decisions called "rulings" (KOM-233, an owner question); F2 two coordinator records committed by the implementer (KOM-234); F3 PR-228's round-2 quality report never recorded (KOM-235); F4 the gap duty bound by no key or ruling (KOM-236).
- All four are backlog (R30) until the coordinator places them (R31). Two new gaps went to the coordinator for tracker/gaps.md (arrow and other extended keys dropped where the original takes any key; a lost car shuts the bank for the rest of the game).
- Pending window: 0 merges.

— tech lead agent

**State after PR-232 (d35edde):** KOM-232 is Done: the full opening picture by ScreenTransition, the whole intro animation (gaps G1, G9–G12) and DrawWindow's shadow `Delay(50)` with its frame-before-title order (KOM-133 r2 SPEC 1). KOM-238 (depends on KOM-232) is now ready. Its follow-up KOM-239 is backlog (R30). For the coordinator's `tracker/gaps.md`: G1 and G9–G12 are closed by this merge.

— tech lead agent

**State after PR-238 (0dca763):** KOM-238 is Done: the remaster credit in the start notice box and README.md (R46), and the intro's banner and letter animation in the original colours (R47, gap G16). No issue depends on it. Its follow-up KOM-240 is backlog (R30). For the coordinator's `tracker/gaps.md`: G16 is closed by this merge.

**State after PR-237 (f095982):** KOM-237 is Done: every key the original reads reaches its any-key reads as `Key::Other` with `ReadKeyExt`'s byte, and both line editors follow Crt's Ctrl arms on one `Input` buffer (`PlayerInput::input_line`; KOM-149's F2 re-type item closed). No issue depends on it. Follow-up KOM-241 and the lens proposal KOM-242 are backlog (R30). For the coordinator's `tracker/gaps.md`: G14 is closed by this merge. Hunt 31 is due.

— tech lead agent

# Issues — M4

Filed 2026-11-30 from DR-4 revision 2 § 4, approved by R49. 14 issues, KOM-243 to KOM-256, in wave order. Stories: `tracker/milestones/M4.md`.
Order (R49 item 3): M3's open tasks (KOM-181 to KOM-186) take priority; an M4 wave-1 task takes a slot only when no M3 task is ready. The owner plays after M4 wave 2 (R49 item 1).

## M4 Wave 1 — the doors, the reports, the pause, the credits, the advert, the visits recording

| ID | task | title | wave | depends on | status |
|---|---|---|---|---|---|
| [KOM-243](KOM-243.md) | MK1 | Market screen and purchases (F2), the car replaced after a loss (G2, G15) | 1 | KOM-237 (the arrow keys) | Done |
| [KOM-244](KOM-244.md) | EX1 | Exchange screen and its gates, the broker and the random closing (F3, G3) | 1 | — | Done |
| [KOM-245](KOM-245.md) | SC1 | The secretary's report (F9): spec rule from the listing, then the screen (G5) | 1 | — | Done |
| [KOM-246](KOM-246.md) | PA1 | Pause (F10) and «0 Пауза» on the hint line (G6) | 1 | — | Done |
| [KOM-247](KOM-247.md) | CR1 | Authors' credits on Shift+A: the copyright box and the rising author box (G7) | 1 | — | Done |
| [KOM-248](KOM-248.md) | AD1 | Quit advert: the two «Rada Ltd.» screens and the second wipe (G8) | 1 | — | Done |
| [KOM-249](KOM-249.md) | ST9 | Stand: uppercase keys, and the one-player visits recording into February 2000 | 1 | — (a stand window, § 6) | Done |

## M4 Wave 2 — the insurance, buying on the exchange, the property screen, the two-player recording

| ID | task | title | wave | depends on | status |
|---|---|---|---|---|---|
| [KOM-250](KOM-250.md) | MK2 | Market: insurance offer and charge after a purchase | 2 | KOM-243 (MK1) | Done |
| [KOM-251](KOM-251.md) | EX2 | Exchange: buying land and oil, with panic | 2 | KOM-244 (EX1) | Done |
| [KOM-252](KOM-252.md) | PR1 | Property screen (F4): rows, D and A sales, the N/Z gates (G4) | 2 | KOM-244 (EX1) | Done |
| [KOM-253](KOM-253.md) | ST10 | Two-player recording ending in quits (R49 item 2) | 2 | KOM-249 (ST9) | Done |

## M4 Wave 3 — selling on the exchange

| ID | task | title | wave | depends on | status |
|---|---|---|---|---|---|
| [KOM-254](KOM-254.md) | EX3 | Property screen: selling land and oil, with panic | 3 | KOM-251 (EX2), KOM-252 (PR1) | Done |

## M4 Wave 4 — the visits golden stages

| ID | task | title | wave | depends on | status |
|---|---|---|---|---|---|
| [KOM-255](KOM-255.md) | GD4 | Golden stages on the visits recording (ST9) | 4 | KOM-249 (ST9), KOM-243 (MK1), KOM-250 (MK2), KOM-244 (EX1), KOM-251 (EX2), KOM-254 (EX3), KOM-252 (PR1), KOM-245 (SC1), KOM-247 (CR1), KOM-248 (AD1), KOM-182 (GD1) | Done |

## M4 Wave 5 — the two-player golden stages

| ID | task | title | wave | depends on | status |
|---|---|---|---|---|---|
| [KOM-256](KOM-256.md) | GD5 | Golden stages on the two-player recording (ST10) | 5 | KOM-253 (ST10), KOM-255 (GD4) | Done |
| [KOM-307](KOM-307.md) | — | Rename the remake to `komersant`, replacing the double-m spelling everywhere (R60) | M4, now (R60) | — | Done |
| [KOM-308](KOM-308.md) | — | CI: run build-process § Checks on GitHub Actions (owner) | M4, after KOM-307 | KOM-307 | Done |
| [KOM-311](KOM-311.md) | — | Remove `original/` from the repository once the port is verified (R62) | backlog (R30) | — | Todo |
| [KOM-315](KOM-315.md) | — | CI: split into jobs, cache and reuse build artifacts, fail fast; make it green on the runner (owner) | M4, now (owner) | KOM-308 | Done |
| [KOM-318](KOM-318.md) | — | Protect main on GitHub; changes through pull requests (parked by the owner) | backlog (R30) | — | Todo |
| [KOM-331](KOM-331.md) | — | Owner play-check fixes: the phone's typed-number display, the exchange's oil line (R66) | M4, now (owner) | — | Done |
| [KOM-334](KOM-334.md) | — | Ukrainian identity: replace what is left of the Russian setting in names and labels (R68) | M4, after KOM-331 (R68) | — | Done |
| [KOM-338](KOM-338.md) | — | Property screen: rows not aligned, dashes on some rows only (owner) | M4, after the weekly reset (owner) | — | Done |
| [KOM-339](KOM-339.md) | — | Rows for the two-player market list cells not yet pinned (KOM-256 Q5) | backlog (R30) | KOM-256 | Todo |
| [KOM-340](KOM-340.md) | — | Exchange and property amount prompts: no way to cancel, 0 is refused (owner) | M4, after the weekly reset, with KOM-335 (owner) | — | Done |
| [KOM-346](KOM-346.md) | — | Yes/no prompts: say that any other key means "no" (R73) | M4, after the weekly reset (owner) | — | Todo |
| [KOM-347](KOM-347.md) | — | Linux without a sound card: ALSA error lines over the game screen (tester; a player sees it) | M4, after the weekly reset | — | Todo |

## M4 critical path (DR-4 § 4)

EX1 → EX2 → EX3 → GD4 → GD5 and EX1 → PR1 → EX3 → GD4 → GD5

KOM-244 → KOM-251 → KOM-254 → KOM-255 → KOM-256 and KOM-244 → KOM-252 → KOM-254 → KOM-255 → KOM-256

**5 agent-days**; 14 agent-days in all. GD4 (KOM-255) also waits for KOM-182 (GD1). ST9 (KOM-249) and ST10 (KOM-253) need a stand window (DR-4 § 5, § 6).

— CTO agent

**State after Hunt 31:** Hunt 31 recorded (area 1 taken, area 2 next; window PR-232, PR-238, PR-237).
- One finding, not visible to a player: F1 the R46 and R47 departures filed under "Not departures", which silences check_faults for an entry appended after it (KOM-258), backlog (R30) until the coordinator places it (R31).
- No new gap. One design question for the owner: R33 recolours the opening picture's 62 shade cells; exempt it as R47 does?
- Pending window: 0 merges.

— tech lead agent

**State after PR-182 (c46f33d):** KOM-182 (GD1) is Done. The golden stages run on ST5 (keys 1-52) and on ST6 up to 31-Dec-2000 (key 1993), screens and memory, none ignored. 13 ST6 `mem` rows are marked as must-still-fail for KOM-257, and a marked row that passes fails its stage.
- Now ready, every dependency Done: KOM-257 (it removes the 13 marks) and KOM-183 (GD2).
- Follow-up KOM-260 and the lens proposal KOM-261, both backlog (R30). KOM-260 item 1: KOM-257.md still says "before GD1 merges" and "leave the golden harness to KOM-182", which the coordinator must correct.
- Pending window: 1 merge, no hunt due.

— tech lead agent

**State after PR-257 (12cae2a):** KOM-257 is Done. The remake now changes each state after its box's key, as the original does, and GD1's 13 must-still-fail marks are gone, so every golden stage passes unmarked (116). No issue was waiting on KOM-257 alone. KOM-260 items 1 and 2 are now overtaken: the coordinator corrected KOM-257's text, and the marks are removed.
- Follow-up KOM-265 and the lens proposal KOM-266, both backlog (R30).
- Pending window: 3 merges (c46f33d, 12cae2a, 6ccc39f), **Hunt 32 due**.

— tech lead agent

**State after PR-259 (6ccc39f):** KOM-259 and KOM-258 are Done. The R46 and R47 departures sit under «## Departures», check_faults ends the faults section at any heading, and the opening picture shows in the original's colours (R50); every cell after it except the R47 banner and letters keeps R33. G18 is the coordinator's to close.
- Now ready, every dependency Done: KOM-262 (it waited on KOM-259, R51).
- Follow-up KOM-267, backlog (R30). No lens proposal for its own issue.
- Pending window: 3 merges, **Hunt 32 due**.

— tech lead agent

**State after PR-262 (1783758):** KOM-262 is Done. The start notice is two rows taller, with a blank row before and after the remaster credit (R51), and «Бюрократ» opens two rows lower (coordinator, KOM-262 Q1). The hint line reads «Tab-Швидкість  Del-Звук  8-Рекорди» (R52, R54). No issue was waiting on KOM-262.
- Follow-up KOM-268, backlog (R30). No lens proposal for its own issue.
- Pending window: 4 merges (c46f33d, 12cae2a, 6ccc39f, 1783758). The Hunt 32 due mark was written under R9; under R55 (a hunt every 5 merges) it is 4 of 5. The coordinator decides whether that mark stands.

— tech lead agent

**State after PR-263 (e3f121c):** KOM-263 is Done. Debug mode: `KOMERSANT_DEBUG=1` or `--debug` writes `komersant-debug-*.log`, and `--replay FILE` replays it headless (R53). KOM-264, which was waiting for it, can start.
- Follow-up KOM-269, backlog (R30). Lens proposal for its own issue: KOM-270 (PR-263 R1 QUAL 8).
- Pending window: 5 merges, so **Hunt 32 is due** (R55).

— tech lead agent

**State after the KOM-264 merge (33e4ad8, tracker only):** KOM-264 is Done: investigated, no fault. Over 400,000 thirty-day runs E25 fires on 0.50 % of eligible days, and two or more in a run is about 0.9 %, as the original's p = 0.005 gives (coordinator conclusion, R31). No code changed, so no lens ran and no hunt-log row is written. No issue was waiting on KOM-264.

— tech lead agent

**State after Hunt 32:** Hunt 32 recorded (area 2 taken, area 3 next; window PR-182, PR-257, PR-259, PR-262, PR-263).
- Three findings, none visible to a player in play: F1 the debug log's `debt`/`deposit` for credit and money lent, against the glossary (KOM-271; README readers see the words); F2 golden and the smoke-seed scan run copies of the main loop, not `komersant::play` (KOM-272); F3 two things named "replay" (KOM-273). All backlog (R30) until the coordinator places them (R31).
- No new gap. No design question for the owner.
- Pending window: 1 merge (PR-181, 4318c2b, merged during the hunt; its row is its tech lead's). The tracker-only KOM-264 merge has no row.

— tech lead agent

**State after PR-181 (4318c2b):** KOM-181 (SF1) is Done. The seed finder `remake/komersant/examples/seedfind.rs` plays each seed through `komersant::play` and prints the `run.in` `seed` and `keys` lines for a target. It was reviewed in two rounds by the quality lens alone (R55). KOM-184 (ST7) and KOM-185 (ST8), which waited only for KOM-181, are now ready.
- Follow-up KOM-274, backlog (R30).
- The lens's proposals for their own issue (R1 QUAL 7, R2 QUAL 15) are recorded on KOM-272, which is the same work. No separate issue was filed.
- Pending window: 1 merge (4318c2b), no hunt due (R55).

— tech lead agent

**State after PR-272 (8bbdfb2):** KOM-272 (Hunt 32 F2) is Done. The golden stages and the smoke-seed scan run `komersant::play` through `play_keeping`. Golden reads `original/` through `ReadOnlyScores`. It was reviewed in two rounds by the quality lens alone (R55). No issue was waiting on KOM-272.
- Follow-up KOM-275, backlog (R30). No lens proposal for its own issue.
- Pending window: 2 merges since Hunt 32 (4318c2b, 8bbdfb2), no hunt due (R55).

— tech lead agent

**State after PR-243 (b4d5840):** KOM-243 (MK1, the market screen and purchases) is Done. F2 and `2` open «Ринок». A lost car can be bought again (G15 closed), and there is no insurance offer until MK2 (G2 partly closed). Reviewed in two rounds by both lenses (R55), with a rebase after PR-272 between them (R39). KOM-250 (MK2), which waited only on KOM-243, is now unblocked.
- Follow-up KOM-276, backlog (R30). Lens proposal for its own issue: KOM-277 (R1 QUAL 10), backlog (R30).
- Pending window: 3 merges since Hunt 32 (4318c2b, 8bbdfb2, b4d5840), no hunt due (R55).

— tech lead agent

**State after PR-183 (0573024):** KOM-183 (GD2) is Done. The golden stages `year_end_into_2_jan_2001` and `_memory` compare every ST6 row
at keys 1994 to 1997: the 2000 score table with the player's row, its rule box, and 1-Jan-2001 and 2-Jan-2001. `ReadOnlyScores` keeps saves in
memory and refuses what `HighScoreFiles::save` refuses, through one shared `check_score_text` (KOM-275 QUAL 10, R28). It was reviewed in two rounds by the quality
lens alone (R55), then rebased onto e796ba7 under R39. No issue was waiting on KOM-183.
- Follow-up KOM-278, backlog (R30). No lens proposal for its own issue.
- § Checks on main at 0573024: every command exits as § Checks states. `cargo test --workspace` gave 1174 passed, 0 failed on 5be18b9,
  whose remake/, tools/, spec/ and re/ trees equal main's.
- Pending window: 4 merges since Hunt 32 (4318c2b, 8bbdfb2, b4d5840, 0573024), no hunt due (R55).

— tech lead agent

**State after PR-185 (6b2e555):** KOM-185 (ST8) is Done. Five targeted stand recordings are under `spec/stand/runs/`: `events-mafia-68703412`, `events-stranger-ea563412`, `events-race-19573412`, `events-slot-fe573412` and `events-roulette-eb563412`; each target fired on its predicted day and dump, and both runs of each are identical. Reviewed in one round by the spec lens alone (R22 item 4, R23, R55). KOM-186 (GD3) still waits for KOM-184 (ST7).
- Follow-up KOM-279, backlog (R30). No lens proposal for its own issue.
- § Checks on main at 6b2e555: every command exits as § Checks states; `cargo test --workspace` gave 1174 passed, 0 failed, 0 ignored.
- Pending window: 5 merges since Hunt 32 (4318c2b, 8bbdfb2, b4d5840, 0573024, 6b2e555), **Hunt 33 due** (R55).

— tech lead agent

**State after PR-184 (72c623e):** KOM-184 (ST7) is Done. Six targeted stand recordings are under `spec/stand/runs/`: `events-relative-d7563412` (E11), `events-bankfail-99563412` (E13), `events-decree-6a573412` (E16), `events-oilshock-ea563412` (E17), `events-parcel-b25a3412` (E31) and `events-phone-7f563412` (E32); each target fired on its predicted day and dump, both runs of each are identical, and all six load through `Run::load`. Reviewed in two rounds by the spec lens alone (R22 item 4, R23, R55; round 1: SPEC 1 and SPEC 3, class (a), and SPEC 2, class (c), fixed; rebased onto b66eecf under R39). **KOM-186 (GD3) is now ready:** KOM-177, KOM-180, KOM-184 and KOM-185 are Done.
- Follow-up KOM-280, backlog (R30). No lens proposal for its own issue.
- § Checks on main at 72c623e: every command exits as § Checks states; `cargo test --workspace` gave 1174 passed, 0 failed, 0 ignored.
- Pending window: 1 merge since the start of Hunt 33 (72c623e), no hunt due (R55).

— tech lead agent

**State after Hunt 33:** Hunt 33 recorded (area 3 taken, area 4 next; window PR-181, PR-272, PR-243, PR-183, PR-185).
- One finding, not visible to a player: F1 the replay rig copied into five test files, the copies already differing (KOM-281).
- The known stand-recordings gap is confirmed and filed as KOM-282 (a loader test over every recording; KOM-186 alone would leave 8 directories and every uncited dump unread). Not visible to a player.
- Both backlog (R30) until the coordinator places them (R31). No new gap. No design question for the owner.
- Pending window: 1 merge (PR-184, 72c623e, merged during the hunt; its row is written).

— tech lead agent

**State after PR-186 (883c629):** KOM-186 (GD3) is Done after two review rounds with both lenses (R55).
- There are 11 golden stages, one per ST7 and ST8 recording. M3 S5 item 3 is met.
- E13 now computes the refund after «Обанкротился банк Ivanov & Co.», as at 05D0:26E6.
- KOM-281 ("after KOM-186") may now be placed (R31).
- The follow-up KOM-284 is backlog (R30).
- § Checks on main at 883c629: all exit 0, and `cargo test --workspace` gave 117 binaries, 1228 passed, 0 failed, 0 ignored.
- Pending window: 3 merges, no hunt due (R55).

— tech lead agent

**State after PR-250 (8ead4e3):** KOM-250 (MK2) is Done after two review rounds with both lenses (R55).
- After a purchase the market offers insurance («Страхове агентство»), stores the answer and the percent, and charges the premium by either flag (F-2). A charge below 0 calls `Bankruptcy`. Gap G2 is closed.
- Rebased onto 02f2060 between the rounds (R39; range-diff all `=`).
- Follow-up KOM-287 and lens proposal KOM-288 are backlog (R30). Round 1 QUAL 2 is noted on KOM-281.
- KOM-255 (GD4) still waits on its other dependencies.
- § Checks: the merged tree's code is the tested head 09acb35 (`git diff --quiet 09acb35 8ead4e3 -- remake tools spec re`). There, `cargo test --workspace` gave 117 binaries, 1240 passed, 0 failed, and every other check exited 0.
- Pending window: 4 merges, no hunt due (R55).

— tech lead agent

**State after PR-281 (af3de4e):** KOM-281 (Hunt 33 F1) is Done after one review round with the quality lens only (R55, test-only code).
- One replay rig in `remake/komersant/tests/support/play.rs` (`play_on`, `play`) replaces the hand-made copies in golden, the seed finder, play_rewind, play_market and debug_log; one `BANNER`, the `original/` score store and an exact ran-out check. The arrows map to C8/D0/CB/CD in `support::run::key` (PR-250 QUAL 2 folded in).
- Follow-up KOM-290 and lens proposal KOM-291 are backlog (R30).
- No issue was waiting on KOM-281.
- § Checks on main at af3de4e: all exit 0, and `cargo test --workspace` gave 117 binaries, 1240 passed, 0 failed.
- Pending window: 1 merge, no hunt due (R55).

— tech lead agent

**State after PR-285 (c3ea5f5):** KOM-285 (R56 item 2) is Done after one review round with the spec lens only (R55, test-only).
- Three pins: E27's money as one sum (lost and won, the deal order included), E17's .5 tie (Round gives 87), and the music carried across two restaurant visits.
- Follow-up KOM-292 is backlog (R30).
- No issue was waiting on KOM-285.
- § Checks on main at c3ea5f5: all exit 0, and `cargo test --workspace` gave 117 binaries, 1243 passed, 0 failed.
- Pending window: 2 merges, no hunt due (R55).

— tech lead agent

**State after PR-244 (a7a643d):** KOM-244 (EX1) is Done; KOM-251 (EX2) and KOM-252 (PR1), whose only dependency it was, can start. Follow-up KOM-293 and lens proposals KOM-294, KOM-295, KOM-296 are backlog (R30). § Checks on main at a7a643d: all exit 0; `cargo test --workspace` 121 suites, 1270 passed, 0 failed. Pending window: 3 merges, no hunt due (R55).

— tech lead agent

**State after PR-245 (e231695):** KOM-245 (SC1) is Done. No issue is unblocked by it alone: KOM-255 (GD4) still waits on other dependencies. Follow-up KOM-297 and lens proposal KOM-298 are backlog (R30). G5 and the KOM-71 heating-oil item are the coordinator's. § Checks on main at e231695: all exit 0; `cargo test --workspace` 124 suites, 1285 passed, 0 failed. Pending window: 4 merges, no hunt due (R55).

— tech lead agent

**State after PR-251 (47cb8b2):** KOM-251 (EX2) is Done. No issue is unblocked by it alone: KOM-254 (EX3) still waits on KOM-252 (PR1), and KOM-255 (GD4) on others. Follow-up KOM-299 is backlog (R30); the `money(x, bool)` proposal joined KOM-298. § Checks on main at 47cb8b2: all exit 0; `cargo test --workspace` 124 suites, 1307 passed, 0 failed. Pending window: 5 merges, Hunt 35 due (R55).

— tech lead agent

**State after Hunt 35:** Hunt 35 recorded (area 5 taken, area 6 next; window PR-281, PR-285, PR-244, PR-245, PR-251).
- Four findings, none visible to a player: F1 the catalogue's screen image written through a symlink (KOM-301); F2 the debug-log replay reads any file the log names (KOM-302); F3 two domain types named `Exchange` (KOM-303); F4 three copies of `NotEnoughMoney` (KOM-304).
- All four backlog (R30) until the coordinator places them (R31). No new gap. No design question for the owner.
- Pending window: 1 merge (PR-246, e14cdaa, merged during the hunt; its row is written).

— tech lead agent

**State after PR-252 (5e108a1):** KOM-252 (PR1) is Done, which unblocks KOM-254 (EX3): both its dependencies, KOM-251 and KOM-252, are now Done. Follow-up KOM-305 and lens proposal KOM-306 are backlog (R30), and QUAL 6 joined KOM-298. § Checks on main at 5e108a1: all exit 0; `cargo test --workspace` 131 suites, 1358 passed, 0 failed. Pending window: 2 merges, no hunt due (R55).

— tech lead agent

**State after PR-307 (6ba6262):** KOM-307 (R60, the rename to `komersant`) is Done; KOM-308, which depended on it, is unblocked. Follow-up KOM-309 is backlog (R30). § Checks on main at 6ba6262 (tree identical to the reviewed head af06d90): all exit 0; `cargo test --workspace` 131 suites, 1358 passed, 0 failed. Pending window: 3 merges, no hunt due (R55).

**State after PR-247 (87a401f):** KOM-247 (CR1) is Done and gap G7 closed; KOM-255 (GD4) still waits on its other dependencies. Follow-up KOM-310 is backlog (R30). § Checks on the merged tree (identical to the checked head 91b501b): all exit 0; `cargo test --workspace` 134 result lines, 1374 passed, 0 failed. Pending window: 4 merges, no hunt due (R55).

**State after PR-308 (6bf448e):** KOM-308 (R61, CI on GitHub Actions) is Done; no issue depended on it. Follow-up KOM-312 and lens proposals KOM-313 and KOM-314 are backlog (R30). § Checks on main at 6bf448e: all exit 0; `cargo test --workspace` 134 result lines, 1374 passed, 0 failed, 0 ignored. The first GitHub run comes when the coordinator pushes main. Hunt 36 due (R55).

**State after PR-254 (f420ea1):** KOM-254 (EX3) is Done, and gaps G3 and G4 are closed. KOM-255 (GD4) still waits on KOM-248 and KOM-249. Follow-up KOM-316 and lens proposal KOM-317 are backlog (R30). KOM-222 SPEC 2 is marked absorbed. § Checks on main at f420ea1: all exit 0; `cargo test --workspace` 134 result lines, 1395 passed, 0 failed. Pending window: 6 merges, Hunt 36 due (R55).

**State after Hunt 36:** Hunt 36 recorded (area 6 taken, area 1 next; window PR-246, PR-252, PR-307, PR-247, PR-308, PR-254).
- Seven findings, one a player sees: F1 earlier builds' score tables are refused after the rename (KOM-319, an owner question). The rest are process or quality: F2 KOM-307's scope rewritten by the implementer (KOM-320); F3 PR-247 under one lens despite a port change (KOM-321); F4 R61's coordinator choices stated as the ruling (KOM-322); F5 nobody reads CI results (KOM-323); F6 PR-254 r2 approved without § Checks on its head (KOM-324); F7 the holding mapping written twice (KOM-325).
- Public-repository scan: no secret or credential committed; the owner's email in commit metadata and a 13th local path (KOM-326, an owner question).
- All backlog (R30) until the coordinator places them (R31). No new gap: the exchange, property and car, secretary, pause and credits are complete for a player.
- Pending window: 0 merges.

— tech lead agent

**State after PR-248 (e9e37fa):** KOM-248 (AD1) is Done and gap G8 is closed. KOM-72 and KOM-59 SPEC 6 are absorbed (KOM-72 Done). KOM-255 (GD4) still waits on KOM-249. Follow-up KOM-327 is backlog (R30). § Checks on main at e9e37fa: all exit 0; `cargo test --workspace` 136 suites, 1407 passed, 0 failed, 0 ignored.

— tech lead agent

**State after PR-315 (4ee0516):** KOM-315 (CI in jobs, owner request) is Done; it absorbed KOM-312 and KOM-313 (both Done). No issue depended on it. Follow-up KOM-328 is backlog (R30). § Checks on main at 4ee0516: all exit 0; `cargo test --workspace` 136 suites, 1407 passed, 0 failed, 0 ignored. The GitHub run on the pushed main is the final proof.

— tech lead agent

**State after PR-249 (255cc1f):** KOM-249 (ST9) is Done: the stand feeds uppercase letters (`A` = 1E41h, feed only) and `spec/stand/runs/visits-78563412/` records the one-player visits run into February 2000. Its last dependency met, KOM-255 (GD4) is unblocked (all its dependencies Done); KOM-253 (ST10) has its dependency met. Follow-up KOM-329 is backlog (R30), its item 1 for GD4. § Checks on main at 255cc1f: all exit 0; `cargo test --workspace` alone, 136 result lines, 1407 passed, 0 failed, 0 ignored. Pending window: 3 merges, no hunt due (R55).

— tech lead agent

**State after PR-253 (865c985):** KOM-253 (ST10) is Done: `spec/stand/runs/visits-two-78563412/` records the two-player game on seed 78563412 that ends in quits. KOM-256 (GD5) still waits for KOM-255 (GD4). Follow-up KOM-330 is backlog (R30); its item 1 is player-visible and goes to GD5. § Checks: main's tree e51d9f6 is the reviewed head's tree (67d3e4c), where every command exits 0, and `cargo test --workspace` alone gave 136 result lines, 1407 passed, 0 failed, 0 ignored. Pending window: 4 merges, no hunt due (R55).

— tech lead agent

**State after PR-255 (bb0f463):** KOM-255 (GD4) is Done: eight golden stages cover every row of `spec/stand/runs/visits-78563412/`, and the credit now reaches money and `credit_total` before the term prompt (0000:245A-24F0, then 0000:24F5). With KOM-253 and KOM-255 Done, KOM-256 (GD5) has all its dependencies met. Follow-up KOM-332 and lens proposal KOM-333 are backlog (R30). § Checks on main at bb0f463: all exit 0; `cargo test --workspace` alone, 136 result lines, 1426 passed, 0 failed, 0 ignored. Pending window: 5 merges, Hunt 37 due (R55).

— tech lead agent

**State after Hunt 37:** Hunt 37 recorded (area 1 taken, area 2 next; window PR-248, PR-315, PR-249, PR-253, PR-255).
- One finding and one new gap, both a player sees: F1 the exchange's and property screen's amount prompts are on the wrong rows (KOM-335); G20 the price chart's heading is not right-aligned (KOM-336, for the coordinator to add to gaps.md).
- G8 (the quit advert) is complete for a player; PR-255's credit order and the window's transcriptions are sound; CI's one red run on main is KOM-315's race.
- Both backlog (R30) until the coordinator places them (R31).
- Pending window: 0 merges.

— tech lead agent

**State after PR-256 (16fa734):** KOM-256 (GD5) is Done: five golden stages cover `spec/stand/runs/visits-two-78563412/`, and the turn box now shows inside `NextPlayer` (0DB6:1577) before the year step at the year end, the quit and the bankruptcy. M4 Wave 5 is complete; KOM-339 is unblocked. Follow-up KOM-341, backlog (R30). Pending window: 2 merges.

— tech lead agent

**State after PR-335 (f75e71c):** KOM-335 and KOM-340 (R69) are Done: the four amount prompts keep the amount on their row, the property hint ends its row, and 0, an empty Enter or Esc cancels an amount prompt back to the key loop. Follow-up KOM-342, backlog (R30). Pending window: 3 merges.

— tech lead agent

**State after PR-334 (76e3e11):** KOM-334 (R68, its corrections and addendum) is Done: the uk catalogue uses «гривня / гривні / гривень», Ukrainian phone surnames, «Банк Франко і Син», the horse «Бандера» and the greeting «Вітаю». Follow-up KOM-343, backlog (R30). Pending window: 4 merges.

**State after PR-336 (0ae48ef):** KOM-336 (G20) is Done: the price chart's heading «Зміна цін на нафту у » / «… землю у » is right-aligned in its 40-column field, then the year and « році.»; G20 closed in tracker/gaps.md, and KOM-140 r1 SPEC 6 closed with it. Follow-up KOM-344, backlog (R30). Pending window: 5 merges, Hunt 38 due.

— tech lead agent

**State after PR-338 (1fe2c81):** KOM-338 (R70) is Done: the property screen draws one 26-column name field with no dash, the amounts right-aligned in a column as wide as the widest amount (at least 6), and the heading «Ціна / Кількість». Follow-up KOM-345, backlog (R30). Pending window: 6 merges, Hunt 38 due.
