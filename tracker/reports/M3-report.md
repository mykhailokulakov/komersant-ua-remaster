# M3 report — for the owner's M3 gate decision

**Date:** 2026-12-01. **State of main:** 3bda391 (the gap sweep at M3's end). The last M3 task, KOM-186 (GD3), merged at
883c629. Every M3 task is Done: the 25 tasks of DR-3 (KOM-162 to KOM-186), KOM-158, KOM-143 (sound) and KOM-160 (the S3.1 test
gaps), and every other issue the index files under M3 waves 1 to 6 (the owner's play-check fixes, the owner's requests and the
hunt fixes placed in M3). The owner's play check after wave 2 is recorded (R40 to R43). One M4 task, KOM-243 (MK1), also merged
during M3 under R49 item 3, and KOM-250 (MK2) is in progress on its branch.

**Checks run on main today (3bda391), one at a time, in the foreground:** `tools/regen.sh` reproduces sha256
`bdd87d78…f27b`; the annotate, disasm and real48 self-checks pass (real48 prints `10.0`), and `str_val_emu.py --check` prints
`ok: 2298 lines identical`; `cargo test --workspace` passes 1228 tests in 117 suites, 0 failed, 0 ignored (`early_kill` passed on
the first run, so no KOM-224 rerun was needed; the host's 1-minute load was 5.3 at the start and 12.8 at the end);
`tools/check_arch.sh` 1 to 6 pass (3 prints `app v0.1.0` and `domain v0.1.0`, 5 prints `0`, 4 and 6 print nothing);
`catalogue check` and `catalogue complete` pass with 714 entries (24 glossary warnings, which are warnings by design; the M2 report
saw the same 24); the glossary awk, `check_globals`, `check_faults` and `check_r13` pass with their self-checks. The tree was
clean after the run.

**Summary.** M3 is done by R38's definition. Of the 19 M3 criteria, 17 are met and 2 are partly met. None is unmet. The two
partly met criteria are test gaps, not missing behaviour: S1.3 (one Real48 grouping in E27 is not separated by a test) and S3.2
(no test or recording shows the music position carrying from one restaurant visit to the next). Every golden stage passes, none
is ignored, and no stage carries a known failure.

## 1 M3 criteria against main

"Run today" means the test passed in today's `cargo test --workspace` on 3bda391.

| | criterion | verdict | evidence |
|---|---|---|---|
| Done when | 25 DR-3 tasks and KOM-158 Done; every S5 and S6 golden stage passes, none ignored; owner's play recorded | met | INDEX § M3 tasks, all Done; `grep -rn '#\[ignore'` over `remake` and `tools` finds none; golden stages run today; play check R40 to R43 |
| S1.1 | E4 to E34 run every day after day 1, outside hospital, in listing order | met | `CHAIN` in `remake/app/src/daily_events.rs` lists the 35 checks in listing order (E8 as M2 to M6, E33 as M8 to M10, E34 last); `no_daily_events_on_day_1_or_in_hospital` (`app/tests/main_screen.rs`); the GD1 year stages replay 1993 keys of the original across every event day, run today. One gap: no unit test pins E18 before E19 (KOM-197 r1 QUAL 1). A swap would change the draw stream the year stage checks (reasoned, not run) |
| S1.2 | every check has a unit test with the strict `Rolls` fake: no-fire draw, fire draws in order, no later draw after an end | met | 56 tests in `domain/tests/events.rs`, 74 in `app/tests/daily_events.rs`, plus `phone.rs` and `restaurant.rs`; each of E4 to E34 is cited by at least 6 test lines (grep today); `an_arm_that_ends_the_chain_leaves_no_later_draw`; reviewed against S1.2 in PR-162, PR-166 to PR-171 and PR-176 |
| S1.3 | each multi-operation Real48 formula of an arm has a test that separates the groupings | **partly met** | the arm PRs pin groupings with `rtl_emu.py` bytes (KOM-160 practice). Not separated: E27's money, `money − (U·part + k)` against `(money − U·part) − k` (KOM-197 r1 SPEC 4, open). Related, not a grouping: E17's `Round` at a .5 tie is untested (KOM-196 r1 SPEC 3) |
| S1.4 | faults F1 to F6 of `events.md` each have a test of the original's behaviour | met | F1 (the return ticket charged twice), F2 (non-digit keys dial), F3 (`house_trouble_runs_only_with_no_oil`), F4 (one insurance byte for two players), F5, F6 (`Random(0)`): each cited in `domain/tests/events.rs`, `app/tests/daily_events.rs` or the phone tests; PR-162, PR-168, PR-169, PR-170 |
| S1.5 | every box shows the Ukrainian catalogue text of its id | met | `every_catalogue_id_literal_in_remake_is_a_row` (`komersant/tests/catalogue_ids.rs`), run today; the golden view rows match each box by its catalogue id; `catalogue check` passes |
| S2.1 | M1 to M10 run at their places (E8, E33), each with a unit test as in S1.2 | met | `remake/domain/src/mafia.rs`; 18 tests in `domain/tests/mafia.rs`; M1 in `domain/tests/start.rs`; `a_repeated_report_ends_the_chain_with_no_box`, `a_refused_ransom_sets_both_flags_and_ends_the_chain`, `a_paid_ransom_takes_the_cash_and_ends_the_chain`; golden `mafia` and `mafia_memory` (ransom refused to freedom); PR-176 (9b3bd9d) |
| S2.2 | a month end with the mafia's share or a hired detective charges and shows them from state | met | `income_tax_and_mafia_share_come_from_profit`, `detective_fee_is_charged_only_when_hired_and_due` (`domain/tests/taxes.rs`); `a_month_end_with_a_hired_detective_shows_the_fee_box` (`app/tests/month_end.rs`); PR-176 |
| S3.1 | the four callers open the visit; R2 to R7 run with their draws in order | met | `app/tests/restaurant.rs` (RS2 cases), `the_strangers_draw_is_always_made`, `the_stranger_sells_stolen_oil_in_the_listings_order`; golden `week_birthday_visit`, `oilshock`, `stranger`; PR-171 (afbda0a) |
| S3.2 | the music draws from the `COMCASE.CMR` record, and the position carries from one visit to the next | **partly met** | the draws: `a_note_makes_four_draws_a_pass_in_the_listings_order`, `the_position_and_the_phase_carry_from_note_to_note` (PR-163, ae01c0e), and the golden week stage, where the position carries from the intro into the birthday visit. Not shown: the carry from one visit to the next. No test plays two visits on one game, and each of the 13 event recordings has at most one visit |
| S3.3 | stolen oil from the stranger leads to the police and the court | met | `only_the_digit_one_asks_for_the_court`, `the_court_costs_are_paid_after_their_box` (`app/tests/daily_events.rs`); golden `stranger` and `stranger_memory` (purchase to verdict); PR-168, PR-185 |
| S4.1 | racetrack RC1 to RC8 and casino C1 to C13, faults reproduced | met | `domain/tests/races.rs`, `app/tests/racetrack.rs` (F1 to F3 cited, RC7 by `play_time_origin`); `domain/tests/casino.rs`, `app/tests/casino.rs` (CF1 to CF3 cited); golden `race`, `slot`, `roulette`; PR-172, PR-173, PR-177, PR-178, PR-180 |
| S4.2 | a refused bet is read again from where its entry started (KOM-158) | met | `the_bet_is_read_again_until_it_is_below_the_cash` (racetrack), `a_refused_line_beeps_and_is_read_again`, `a_refused_number_beeps_and_is_read_again` (casino); PR-158 (d289c30) |
| S4.3 | digit keys work where the original reads F1 to F3 (R36) | met | `f1_opens_the_slot_machine_and_a_zero_bet_leaves_it`, `f2_and_2_open_the_roulette_and_esc_leaves_it`, `a_closing_f2_or_2_after_a_slot_result_opens_the_roulette` (`app/tests/casino.rs`); the owner played the casino (R43) |
| S5.1 | first-week recording with a first-week birthday; year recording on `78563412` into 2001; two runs of each alone identical | met | `events-week-2c573412` (birthday 3-Jan; PR-174: `diff -r` of both runs' dumps empty) and `events-year-78563412` (to 2-Jan-2001; PR-179: 15,984 dump files identical). PR-174's run 2 ran at load 9.05, above "quiet", and was still identical |
| S5.2 | golden passes every row of both recordings to 31-Dec-2000 in the named stages, and every M2 stage; none ignored | met | `week_birthday_visit`, `year_first_event_day`, `year_first_charged_month_end`, `year_to_1_jul_2000`, `year_to_31_dec_2000`, each with its `_memory` stage, no known failure and no skipped cell; M2's `bank_seed_*` and `checklist_s01`, `_s02`, `_s03`, `_s10`; all run today; PR-182 (c46f33d) |
| S5.3 | each targeted recording of ST7 and ST8 has a stage that passes | met | 11 recordings, 11 view stages and 11 memory stages (`relative`, `bankfail`, `decree`, `oilshock`, `parcel`, `phone`, `mafia`, `stranger`, `race`, `slot`, `roulette`), run today; PR-184, PR-185, PR-186 (883c629). Four memory stages skip `DS:448C`, a scratch cell the remake keeps in a local (`NO_CELL`) |
| S6.1 | year end, quit and one-player bankruptcy insert and show the score; F8 shows the table | met | `the_row_goes_into_the_table_in_memory`, `f8_shows_last_years_table`, `game_end_shows_each_years_table_as_loaded`, `the_last_player_in_quitting_ends_the_game`; PR-165, PR-175 |
| S6.2 | the remake writes its own UTF-8 score file and reads it back equal, Ukrainian names included | met | `a_table_written_and_read_back_is_equal` (`adapter-highscores/tests/write.rs`); PR-175 (f0e83bd) |
| S6.3 | the golden stage across the year end into 2-Jan-2001 passes | met | `year_end_into_2_jan_2001` and `_memory`, run today; PR-183 (0573024) |

## 2 What the player can do today

On this Mac, in Terminal, in Ukrainian: everything of M2, and now the days bring events. Fires, accidents, illnesses, taxes, the
lottery, the phone call with its keypad, the parcel and the rest of E4 to E34 happen with the original's chances. The mafia
demands its share, a detective can be hired, and a ransom paid or refused. Birthdays, jubilees, weddings and invitations lead to
the restaurant, with its music, its stranger and its bill. The racetrack and the casino open on their days, with bets, races,
the slot machine and the roulette. The year ends with the score table, kept in the remake's own file, and 8 shows it. The
original's sounds play, and Del or ⌫ turns them off. The main screen's hint line reads «Tab-Швидкість  Del-Звук  8-Рекорди».
Since KOM-243 (an M4 task), 2 opens «Ринок» and a lost car can be bought again. A debug log of a game can be switched on (R53).

Still missing: «Біржа» (3), the property screen (4), the secretary (9), pause (0), the authors' box on Shift+A, and the quit
advert. These are M4 (section 3.2).

## 3 Open items after M3

### 3.1 Backlog (R30): 146 open issues

45 from M1, 37 from M2 and 64 from M3 (the M2 report counted 84). Each is one line, with its title from the index. Only two hold
something a player would notice; they are marked. Limits: the marks rest on each M3 issue's title and source line, and on the
items of the twelve whose titles could touch the screen or the sound. The M1 and M2 items were not re-read; the M2 report found
none of them visible.

**From M3 (64):**

- KOM-161 — PR-160 follow-up: non-blocking review items (third groupings of the land bill and lent share, DetectiveFee routing, box tests at the use case, test headers, nits).
- KOM-159 — PR-143 follow-up: non-blocking review items (DeviceChanged ignored, reopen health test, full-queue NoSound, departures wording, Events sites, nits; Hunt 22 F1: the music read opens before it checks the type). **Player may hear:** when the sound queue is full, a dropped stop can leave a tone on until the next sound (r2 QUAL 3).
- KOM-188 — PR-162 follow-up: non-blocking review items (Real48 `abs` copies, the chain and bankruptcy, DS:2CBA in two fields (Hunt 23: a third reader, two restores of different reach), `Ports` home, insurance flags' home, two R17 corrections, nits).
- KOM-189 — PR-163 follow-up: non-blocking review items (the intro-draw R17 conflict, departures wording, the jingle's R18 label, the flag argument, the untested rewind, `random(0)` check, nits).
- KOM-190 — PR-164 follow-up: non-blocking review items (the `feed` flag, the unnamed non-Crt stop, the rtl.md R17 correction, nits; Hunt 23 F1: no bound on a feed script's key count).
- KOM-191 — PR-165 follow-up: non-blocking review items (the missing-file `own` test, `own` at the 5773 load, Window at the year end, ZeroPad2's Word, the fakes' dates, spec rule 19, nits).
- KOM-192 — Leftovers moved out of KOM-131 and KOM-135 (the FakeClock half of F4, the stand peer-check test).
- KOM-193 — PR-171 follow-up: non-blocking review items (the smoke seed's guard and parse (Hunt 24: its January claim unproven on the longer chain), module cycle, chance rules in app (= KOM-194 QUAL 4), nits).
- KOM-194 — PR-166 follow-up: non-blocking review items (second-player test, inheritance name, stale comments, nits).
- KOM-195 — PR-176 follow-up: non-blocking review items (test helper copies, comments, nits).
- KOM-196 — PR-167 follow-up: non-blocking review items (E17's rounding tie, stale comments, a flag argument, nits).
- KOM-197 — PR-168 follow-up: non-blocking review items (E27's proof sentence, DR-3's stale OQ3 lines, E3's yes set, untested E18/E19 order, nits).
- KOM-198 — PR-169 follow-up: non-blocking review items (stale PR text, a wrong MessageBox address, the overflow boundary, stale test comments, nits).
- KOM-199 — Hunt 25 fixes (annotate.py sizes set literals as strings; a string note on a Real48 operand).
- KOM-200 — PR-170 follow-up: non-blocking review items (an arrow key does not end the wrong-number loop, untested fake rejections, the doctors' draw order, nits). (Its arrow-key item, which a player would notice, was overtaken by KOM-237; the rest is tests and code.)
- KOM-201 — PR-172 follow-up: non-blocking review items (untested `View::ids()` arms of the racetrack views, the `Rows` stub's param check, small cleanups, wording).
- KOM-202 — PR-175 follow-up: non-blocking review items (the quit's wipe test, the reader's line number, the bankruptcy text order, the ScreenWipe name, stale comments, small cleanups).
- KOM-203 — PR-173 follow-up: non-blocking review items (C13's jump source in PR-173, the app's module cycle, the casino shortcut on KOM-178/180, the terminal stub's params, the menu read).
- KOM-204 — PR-174 follow-up: non-blocking review items (the catalogue-id row count, the seed search's first hit, the reader claim, the fault-1 range, two Nits).
- KOM-206 — PR-205 follow-up: non-blocking review items (stale doc comments on `save` and `set_aside`, the unwritable set-aside fallback, the unit test's leftover folder, the architecture row, nits).
- KOM-213 — PR-208 follow-up: non-blocking review items (the every-field placeholder test, two vacuous "unlit" halves, fault 2's departure link, KOM-191's moot items, nits).
- KOM-214 — PR-207 follow-up: non-blocking review items (the detective box's blank after the money word, stale PR text, the Messages fakes' contract, box_text's placement, nits). **Player sees:** a doubled blank after the money word in the detective's offer box (r2 SPEC 1).
- KOM-215 — PR-209 follow-up: non-blocking review items (PhoneTyped's ids() untested, the unchecked place, the recomputed layout, the space key, nits).
- KOM-216 — PR-210 follow-up: non-blocking review items (save_main untested, the window-and-colours test, the unpinned cut, standards S6 for rmk_ rows, nits).
- KOM-217 — PR-212 follow-up: non-blocking review items (push_row's condition unpinned, the notice's centring and tail colour, names folded at a join, rule 8's link, nits).
- KOM-219 — Hunt 27 F1: one window routine, two names (`DrawWindow` / `DrawWindowBox`).
- KOM-220 — Hunt 27 F2: the phone departures contradict each other on the keypad column.
- KOM-221 — Hunt 27 F3: the glossary does not know the hint line's three words (R44).
- KOM-222 — PR-218 follow-up: non-blocking review items (str_0000_5a28 is box text kept by R32, 431c's second call site, assert_box_text's comment, an unused import, a nit).
- KOM-223 — PR-187 follow-up: non-blocking review items and KOM-187's open items (the shared read loop, the `LineAgain` port doc, an assertion that cannot fail, two issue-text slips, symbols.tsv reader-loop ranges).
- KOM-224 — Flaky test: `early_kill`'s SIGKILL sweep can miss its 5 s wall-clock deadline under load (found in the PR-178 review).
- KOM-225 — PR-178 follow-up: non-blocking review items (departures CF3 wording, the shared readers and LINE_MAX, the duplicated spin step delay, wrap and wording nits).
- KOM-226 — PR-180 follow-up: non-blocking review items (departures R36 box key, dc11 ReadInt name, two test gaps, wording nits).
- KOM-227 — PR-177 follow-up: non-blocking review items (one WaitSeconds helper, Gambler doc, dc11 addresses, test and wording nits).
- KOM-229 — Hunt 29 F2: a fourth hand-written `WaitSeconds` (the roulette), missing from KOM-227 item 1.
- KOM-231 — PR-228 follow-up: non-blocking review items (KOM-159's stale full-queue item, architecture.md's "own sample", nits).
- KOM-233 — Hunt 30 F1: coordinator decisions in the owner's rulings register, and R31 decisions called "rulings" (owner question).
- KOM-234 — Hunt 30 F2: two coordinator records on KOM-228 committed by the implementer under the coordinator's identity (R20).
- KOM-235 — Hunt 30 F3: PR-228's round-2 quality-lens report is in no tracker file; round 3 relied on a relay.
- KOM-236 — Hunt 30 F4: the gap register and gap-sweep duty bound by no key and no ruling; § Gaps calls a gap an unclassed "finding".
- KOM-239 — PR-232 follow-up: non-blocking review items (signal race, after_key test, display debt in Screen, nits).
- KOM-240 — PR-238 follow-up: non-blocking review items (credit order untested, R47 test below render, README scope, nits).
- KOM-241 — PR-237 follow-up: non-blocking review items (FakeInput's scripted line bypasses Input's buffer).
- KOM-242 — The `Key::Other` byte set is written three times; tie the copies together (PR-237 r2 QUAL 5).
- KOM-260 — PR-182 follow-up: non-blocking review items (KOM-257's text, test-strategy § 2.5, out-of-range marks, nits).
- KOM-261 — golden.rs's header says stages are ignored; none is (PR-182 QUAL 4).
- KOM-265 — PR-257 follow-up: non-blocking review items (draws before the box, test helpers, domain-test overclaim, nits).
- KOM-266 — The message box lives in the bankruptcy use case; give it its own module (PR-257 r2 QUAL 4).
- KOM-267 — PR-259 follow-up: non-blocking review notes (design-note record, rulings with no State line).
- KOM-268 — PR-262 follow-up: non-blocking review items (four-key hint line in M4 and DR-4, stale test doc, nits).
- KOM-269 — PR-263 follow-up: non-blocking review items (debug log: balances, game ends, intro draws, the music-hash sentinel, fake and test gaps, nits).
- KOM-270 — Move the replay's null ports out of the composition-root library (PR-263 R1 QUAL 8, lens proposal).
- KOM-271 — Hunt 32 F1: the debug log names the bank's accounts `debt` and `deposit`, against the glossary.
- KOM-273 — Hunt 32 F3: two different things are both called "replay" (`ReplayInput`, `ReplayClock`, `replay`).
- KOM-274 — PR-181 follow-up: non-blocking review items (seed finder: override guards, a test's start offset, a checklist column, nits).
- KOM-275 — PR-272 follow-up: non-blocking review items (golden's read-only scores, the month-end probe, DR-2 wording, nits).
- KOM-276 — PR-243 follow-up: non-blocking review items (the second compare regrouping, stand wording, a sixth arrow-byte text, nits).
- KOM-277 — One `TEXT_MAX` for the `str_real` callers (PR-243 R1 QUAL 10, lens proposal).
- KOM-278 — PR-183 follow-up: non-blocking review items (an unapproved test file, KOM-270 wording, the title year, evidence notes).
- KOM-279 — PR-185 follow-up: non-blocking review items (a missing detective row, run 2's exit status, two spec open questions, nits).
- KOM-280 — PR-184 follow-up: non-blocking review items (host load above "quiet", PR wording nits).
- KOM-281 — Hunt 33 F1: the rig that replays a script through `komersant::play` is written out by hand in five test files, and the copies differ.
- KOM-283 — PR-282 follow-up: non-blocking review items (two feed-rule inputs and the walk's breadth without a plant, output parameters, nits).
- KOM-284 — PR-186 follow-up: non-blocking review items (the ransom's digits, the own-key guards without a committed test, the E13 split's API, stale texts, nits).

**From M1 and M2 (82):**

- KOM-36 — Follow-up to PR-1: non-blocking review items.
- KOM-37 — Follow-up to PR-3: non-blocking review items.
- KOM-38 — Follow-up to PR-2: non-blocking review items.
- KOM-39 — Follow-up to PR-5: non-blocking review items.
- KOM-40 — Follow-up to PR-9: non-blocking review items.
- KOM-41 — Follow-up to PR-15: non-blocking review items.
- KOM-42 — Follow-up to PR-18: non-blocking review items.
- KOM-43 — Follow-up to PR-13: non-blocking review items.
- KOM-45 — Follow-up to PR-14: non-blocking review items.
- KOM-46 — Follow-up to PR-17: non-blocking review items.
- KOM-47 — Follow-up to PR-10: non-blocking review items.
- KOM-50 — Follow-up to PR-7: non-blocking review items.
- KOM-51 — Follow-up to PR-8: non-blocking review items.
- KOM-52 — Follow-up to PR-11: non-blocking review items.
- KOM-53 — Follow-up to PR-16: non-blocking review items.
- KOM-54 — Follow-up to PR-12: non-blocking review items.
- KOM-57 — Follow-up to PR-48: non-blocking review items.
- KOM-59 — Follow-up to PR-23: non-blocking review items.
- KOM-60 — Follow-up to PR-22: non-blocking review items.
- KOM-61 — Follow-up to PR-21: non-blocking review items.
- KOM-62 — Follow-up to PR-6: non-blocking review items.
- KOM-63 — Hunt 5 fixes (security).
- KOM-64 — Follow-up to PR-55: non-blocking review items.
- KOM-65 — Follow-up to PR-31: non-blocking review items.
- KOM-66 — Follow-up to PR-49: non-blocking review items.
- KOM-74 — Follow-up to PR-19: non-blocking review items.
- KOM-67 — Follow-up to PR-44: non-blocking review items and R17 conflicts.
- KOM-68 — Follow-up to PR-56: non-blocking review items and R17 conflicts.
- KOM-69 — Hunt 6 fixes (process documents).
- KOM-70 — Follow-up to PR-29: non-blocking review items.
- KOM-71 — Follow-up to PR-26: glossary terms and non-blocking review items.
- KOM-72 — Catalogue: toolkit advert notes say "likely not shown" (found in PR-30).
- KOM-76 — Follow-up to PR-27: non-blocking review items.
- KOM-77 — Follow-up to PR-73: non-blocking review items.
- KOM-78 — Follow-up to PR-28: non-blocking review items.
- KOM-79 — Follow-up to PR-25: non-blocking review items.
- KOM-81 — Follow-up to PR-32: non-blocking review items.
- KOM-82 — Follow-up to PR-80: non-blocking review items.
- KOM-83 — Follow-up to PR-33: non-blocking review items.
- KOM-85 — Follow-up to PR-34: non-blocking review items.
- KOM-86 — Follow-up to PR-84: non-blocking review items.
- KOM-87 — Follow-up to PR-69: non-blocking review items.
- KOM-88 — Follow-up to PR-71: cash, loan, deposit leftovers and wording nits.
- KOM-89 — Hunt 10 fixes (stand guard, checks, record).
- KOM-90 — Hunt 11 fixes (security: stand peer, terminal filter, .REC read contract).
- KOM-111 — PR-58 follow-up: non-blocking review items.
- KOM-112 — PR-92 follow-up: non-blocking review items.
- KOM-113 — PR-94 follow-up: non-blocking review items.
- KOM-114 — PR-93 follow-up: non-blocking review items.
- KOM-115 — Hunt 12 fixes (architecture checks, fakes, filter, process documents).
- KOM-116 — PR-100 follow-up: non-blocking review items.
- KOM-117 — PR-96 follow-up: non-blocking review items.
- KOM-118 — Hunt 13 fixes (Real48 vectors, catalogue escapes, fakes, message scan).
- KOM-119 — PR-91 follow-up: non-blocking review items.
- KOM-120 — PR-102 follow-up: non-blocking review items.
- KOM-121 — PR-97 follow-up: non-blocking review items.
- KOM-122 — Hunt 14 fixes (stand overrides, MCP stub, test lock, vector counts, market size, Crt listing).
- KOM-124 — PR-103 follow-up: non-blocking review items.
- KOM-125 — PR-95 follow-up: non-blocking review items.
- KOM-126 — PR-105 follow-up: non-blocking review items.
- KOM-127 — Hunt 15 fixes (Real48 grouping tests, current player after setup, ST3 BC golden test, tax-rate width).
- KOM-128 — PR-104 follow-up: non-blocking review items.
- KOM-129 — PR-98 follow-up: non-blocking review items.
- KOM-130 — PR-106 follow-up: non-blocking review items.
- KOM-132 — PR-123 follow-up: non-blocking review items (stand, MCP stub; debugbox key loss, s03 channel fault).
- KOM-133 — PR-101 follow-up: non-blocking review items (UC1 delays, unpinned views, replay control-code check, KOM-75 leftovers).
- KOM-134 — PR-99 follow-up: non-blocking review items (HS1: UC7 caller half, Unreadable in the spec, Open question 1, deferred write and display items, libc row).
- KOM-136 — PR-107 follow-up: non-blocking review items (UC7: bill and halt tests, untrue docs, helper copies, calendar-bank cycle, rule 30 wording).
- KOM-137 — PR-109 follow-up: non-blocking review items (UC9: latest-panel pin, id-only quit row, test-strategy § 2.5, next_player_box placement, quit nits).
- KOM-138 — PR-108 follow-up: non-blocking review items (UC8: catalogue scan gaps, `Loan` name, HolidayGreeting second caller, shared `current`/`TEXT_MAX`, golden harness notes, nits).
- KOM-139 — Hunt 18 fixes (golden panel rows on their own line and not under a box, design note before answers, R31, R30 in the schedule).
- KOM-140 — PR-110a follow-up: non-blocking review items (typed views: catalogue scans, presenter field ranges, `message_box` home, doc drift, chart heading, nits).
- KOM-141 — PR-110b follow-up: non-blocking review items (smoke harness and Home check margin, stubs under R28, Ctrl-C in flush, signal and render race, text-view tables, MAIN loop as a use case, component-versions and architecture § 6).
- KOM-145 — PR-135 follow-up: non-blocking review items (name-rule boundary probes, Coptic in the Greek block, R32 against standards S6, the KYIV_IDS record, test gaps, nits).
- KOM-146 — PR-144 follow-up: non-blocking review items (a wrong width note, a stale glossary credit, the panel width table, two spellings of the plural of "barrel", owner questions, nits).
- KOM-147 — PR-142 follow-up: non-blocking review items (palette oracle as literal outcome tables, the 23h slip and other visible-change list details, test and code nits, DrawWindow naming).
- KOM-149 — Hunt 19 fixes (Crt line editor listed and its Ctrl-D/Ctrl-F arms settled, smoke games die with the harness, old score names with «№» or box characters).
- KOM-150 — PR-148 follow-up: non-blocking review items (Crt addresses, the sale act's car row, Val's hex digits, scroll and editor tests, nits).
- KOM-153 — Hunt 20 fixes (21 procedures missing from symbols.tsv and their double names, `[no-fit]` notes that switch the width check off, wrong act windows, one message box limit).
- KOM-154 — PR-151 follow-up: non-blocking review items (key bar «Tab» and «⌫», remake-only catalogue text, fmt and long lines, roulette notes and column wording, guard and doc nits; Hunt 21 F3: casino.md sentences about remake code).
- KOM-155 — PR-152 follow-up: non-blocking review items (Beep-before-re-entry pin, stale PR summary, `Canvas.entry` as an Option, scroll wording, address labels, nits).
- KOM-157 — PR-156 follow-up: non-blocking review items (BC lower bound, stale `stats` doc, `LABEL_WIDTHS` in open issues, departures citation, nits).

**Placed, not backlog:** KOM-281 (Hunt 33 F1, the replay rig copied by hand into five test files) is placed "after KOM-186,
before M4 wave 1 code" (R31). It is now free to start. A player sees nothing of it.

### 3.2 Open gaps (`tracker/gaps.md`) and where M4 plans them

The sweep at M3's end (3bda391) found no new gap. G1, G9 to G16 and G18 were closed during M3. Seven remain open:

| gap | the player sees | M4 plan (DR-4 § 4, R49) |
|---|---|---|
| G2 | the market works; no insurance offer after a purchase | KOM-250 (MK2), wave 2, in progress |
| G3 | «Біржа» (3) does nothing | KOM-244 (EX1), wave 1; buying in KOM-251 (EX2), wave 2 |
| G4 | the property screen (4) does nothing | KOM-252 (PR1), wave 2; selling land and oil in KOM-254 (EX3), wave 3 |
| G5 | the secretary (9) does nothing | KOM-245 (SC1), wave 1 |
| G6 | pause (0) does nothing; the hint line leaves it out | KOM-246 (PA1), wave 1; the hint line gains the pause key (R49 item 6, R52) |
| G7 | Shift+A on the main screen does nothing | KOM-247 (CR1), wave 1 |
| G8 | quitting skips the two advert screens | KOM-248 (AD1), wave 1 |
| G17 | Alt with a Ukrainian letter does not close a box | not in M4. Backlog (R30): it needs the original's keyboard behaviour, which the stand has not shown |

The visits are golden-checked in M4 by KOM-249 and KOM-253 (recordings) and KOM-255 and KOM-256 (stages).

## 4 Plan against what happened

- **Planned:** 25 tasks plus KOM-158, 26 agent-days, about 10 to 14 calendar days with the key feed (DR-3 § 4).
- **Actual:** M3 ran from the KOM-143 merge on 2026-11-24 to the KOM-186 merge on 2026-12-01, about 7 days. There were 50
  merges and 676 commits from the M2 gate (PR-156) to 883c629, and hunts 22 to 33. The 50 merges carry the 28 planned tasks
  (the 25, KOM-158, KOM-143, KOM-160), 22 other issues, and one M4 task (KOM-243). The 22: 12 from the owner (the play check
  after wave 2, R40 to R43; the opening picture, the credit, the start notice and hint line, the debug mode, the double
  invitation), 8 hunt fixes, and 2 fixes found by a review and a golden stage (KOM-187, KOM-257).
- **The key feed worked** (R38 item 4). The year recording took 34 minutes a run instead of the fallback's hours.
- **Failed checks:** none on main today.
- **Lessons:** (1) The golden stages found what unit tests missed: GD1 showed that state changed before its box (KOM-257), and
  GD3 that E13 computed its refund too early (PR-186). (2) The owner's play again found what the reviews did not: seven fixes
  before wave 3. (3) The backlog keeps growing, from 84 to 146 open issues, almost all review follow-ups.

## 5 Risks

- **Backlog size.** 146 open issues. R30 keeps them out of the way, but nobody works them, and M4 will add more.
- **Host load.** Most checks and several recordings ran above `build-process`'s "quiet host" (KOM-224, KOM-280). The runs were
  still identical, but a slow host can make the `early_kill` test fail by time alone.
- **One visit per recording.** No recording has two restaurant visits, so the music position across visits is checked only by
  reading the code (S3.2).
- **Hand-copied replay rigs.** Five test files carry their own copy of the replay rig, and the copies already differ (KOM-281).
  M4's golden stages (KOM-255, KOM-256) will add to them unless KOM-281 goes first.

## 6 Decisions for the owner at the M3 gate

R49 item 3 already says "M3 first, M4 fills gaps", and M4 has started (KOM-243 merged, KOM-250 in progress). You play after M4
wave 2 (R49 item 1). The questions below do not stop M4.

**1. Do you accept M3 as done now?**
- **Why it blocks:** M3 stays open until you rule, and the gate decides where the two partly met criteria go.
- **Options:** (a) Accept now; the two test gaps (questions 2 and 3) go into one small task before M4's golden stages. Cost:
  about half an agent-day in M4. (b) Accept only after that task merges. Cost: the gate waits about a day; M4 work goes on.
  (c) Accept now and leave both gaps in the backlog (R30). Cost: none now; the gaps stay open.
- **Recommendation:** (a). Both gaps are tests of behaviour that the golden stages already pass, and neither changes what a
  player sees.

**2. S1.3 is partly met: E27's money grouping is not separated by a test (KOM-197 r1 SPEC 4). How should it count?**
- **Why it blocks:** S1.3 asks for every multi-operation formula of an arm to be pinned, and one is not.
- **Options:** (a) Add the test in the small task of question 1, with E17's .5 tie (KOM-196) beside it. Cost: one or two tests.
  (b) Count S1.3 as partly met and leave KOM-197 in the backlog. Cost: none now. (c) Count S1.3 as met, since the stranger
  stage replays E27's costs from the original. Cost: none; the grouping stays unpinned.
- **Recommendation:** (a). M4's exchange adds much more of the same Real48 money arithmetic (EX2, EX3), and the M2 lesson was
  that unpinned groupings are found only late, by hunts.

**3. S3.2 is partly met: nothing shows the music position carrying from one restaurant visit to the next. How should it count?**
- **Why it blocks:** S3.2 names that carry, and no test or recording shows it.
- **Options:** (a) Add one app test in the small task of question 1: two visits on one game, the second starting where the
  first stopped. Cost: one test. (b) Accept it as reasoned: the position lives in the game state and nothing resets it. Cost:
  none; it stays unproven. (c) Wait for an M4 recording with two visits. Cost: the M4 scripts would have to add one.
- **Recommendation:** (a). It is the cheapest proof.

**4. Two backlog items are noticeable in play. Should they be fixed before your play after M4 wave 2?**
- **Why it blocks:** R30 and R37 put items a player could notice ahead of the backlog, and your next play is after M4 wave 2.
- **Options:** (a) Fix both: the doubled blank after the money word in the detective's offer box (KOM-214 r2 SPEC 1), and a
  tone that can stay on when a full sound queue drops a stop (KOM-159 r2 QUAL 3). Cost: two small tasks. (b) Fix only the
  detective's box, which every detective's offer shows. Cost: one small task. (c) Leave both in the backlog. Cost: you may
  see or hear them.
- **Recommendation:** (a). Both are small, and R30 says fix what a player could notice.

— tech lead agent
