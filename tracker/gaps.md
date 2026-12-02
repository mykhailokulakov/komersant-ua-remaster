# Gap register: where the remake shows less than the original

Kept by the coordinator (R31), from the owner's request of 2026-11-30: "please take care of such things, so not only my attention can spot gaps".
A gap is anything a player of the original sees, hears or can do that the remake does not, or does only in part: a stub, a "minimal" draw, a
`shortcut:` with a visible limit, a key that is read and ignored, or text that is not catalogued. Ruled departures (`spec/departures.md`) are
not gaps unless the ruling says "until".

**When it is swept:** at the end of every wave, before every owner play check, and when a hunt or review reports a new one. Sweep commands:
`grep -rn -iE 'minimal|shortcut:|until (KOM|pause)|not built|not modelled|calls nothing' remake --include='*.rs'`, the "Later" lines of the
milestone files, `spec/*.md` areas with no remake module, and the backlog (R30) issues' items that a player would see (G13 sat in KOM-133 for a week). Each gap gets an issue with a planned slot, or a ruling that keeps it.

## Open gaps (sweep of 2026-11-30, after wave 3's game tasks)

| # | gap | the player sees | where | plan |
|---|---|---|---|---|
| G1 | Opening picture drawn "minimal": only its first row, on black, and no ScreenTransition | a black screen with one line instead of the full «CONTRACT HOUSE» picture | `adapter-terminal/src/draw.rs` (`img_0ab6_205b`), `spec/intro-credits.md` rule 2 | **closed** by KOM-232 (d35edde) |
| G2 | Market (F2 / `2`) not built | «2-Ринок» on the key bar does nothing | `spec/market.md`; `main_screen.rs` (R26 item 2); M3.md "Later" | **closed** by KOM-243 (b4d5840, the market screen and purchases) and KOM-250 (PR-250, the insurance offer and its charge after a purchase) |
| G3 | Exchange (F3 / `3`) not built | «3-Біржа» does nothing | `spec/exchange.md`; M3.md "Later" | partly closed by KOM-244 (a7a643d): the exchange opens with prices; buying (Z/N, with the panic) built by KOM-251 (47cb8b2); **closed** by KOM-254 (f420ea1): selling land and oil on the property screen, with the sale panic |
| G4 | Property and car (F4 / `4`) not built | «4-Власність» does nothing | `spec/estate.md`, `spec/car.md`; M3.md "Later" | **closed** by KOM-252 (5e108a1), the screen, D and A, and KOM-254 (f420ea1), the land and oil sales |
| G5 | Secretary's report (F9 / `9`) not built | «9-Секретар» does nothing | `spec/turn-calendar.md` rule 12; M3.md "Later" | **closed** by KOM-245 (e231695): F9 opens the report, every line shown (R57); its six trade totals are written by the exchange's buying (KOM-251, 47cb8b2) and selling (KOM-254, f420ea1) |
| G6 | Pause (F10 / `0`) not built | 0 does nothing; the hint line leaves it out (R44) | M3.md "Later"; R44 | **closed** by KOM-246 (e14cdaa): 0 and F10 open the pause (rule 24), and the hint line reads «Tab-Швидкість Del-Звук 8-Рекорди 0-Пауза» (R49 Q6) |
| G7 | Author credits on `A` not built | Shift+A on the main screen does nothing (the original opens «(c) 1991, Rada Ltd.» and, on Enter, the author box) | `spec/intro-credits.md` rules 13–16; R26 item 2 | **closed** by KOM-247 (87a401f): `A` and `Ф` open «(c) 1991, Rada Ltd.», and Enter there raises the author box, with the remaster credit after the original rows (R59) |
| G8 | The quit advert and its second wipe not built | quitting with Esc → `1` skips the two «Rada Ltd. Предлагает...» / «КРОМЕ ТОГО» screens | `komersant/src/lib.rs` (the main loop; was main.rs before KOM-263), `spec/intro-credits.md` rules 17–18; R26 item 2 | **closed** by KOM-248 (e9e37fa): Esc → `1` at the last quit shows the year results, the wipe, «Rada Ltd. Пропонує...» and «КРІМ ТОГО» with their keys, and the second wipe; screen 2 shows every line (R63) |
| G9 | Intro boxes 4–7 not drawn (only boxes 1–3 with « Rada », « (c) », « 1991 ») | three boxes instead of seven nested ones | `spec/intro-credits.md` rule 3; `draw.rs` intro arms | **closed** by KOM-232 (d35edde) |
| G10 | Intro banner slide-in (15 colour steps of «КОММЕРСАНТЪ») not drawn | the banner appears at once | rule 4 | **closed** by KOM-232 (d35edde) |
| G11 | Intro animation letter colours not as the original | the letters' colour cycle differs | rule 5 | **closed** by KOM-232 (d35edde) |
| G12 | Intro closing boxes (10 shrinking boxes after the key) not drawn | the intro ends abruptly | rule 6 | **closed** by KOM-232 (d35edde) |
| G13 | Delays the remake does not sleep: DrawWindow's shadow Delay(50) (0DB6:07A3), MessageBox's Delay(2) after its click, ScreenTransition's closing Delay(2), intro rule 5's Delay(40) at i = 13 | windows and the intro's closing boxes appear at once instead of drawing out (the closing boxes take ms instead of ~500 ms) | KOM-133 r2 SPEC 1 (backlog since PR-101); found again by PR-232's review | **closed** by KOM-232 (d35edde) |
| G14 | Arrows, Ins, End, PgUp, PgDn and Ctrl/Alt chords do nothing where the original takes any key: message boxes, yes/no questions, the intro, the phone loop | pressing an arrow at a box does nothing; the original closes it | `adapter-terminal/src/keys.rs:14-15, :28-30, :39` (Hunt 30 N1) | **closed** by KOM-237 (f095982) |
| G15 | A car lost in play can never be replaced, so the bank stays shut for the rest of the game | after the car is confiscated or stolen, «Банк» says you have no car, forever | `app/src/bank_visit.rs:80-84`; follows from G4 (Hunt 30 N2) | **closed** by KOM-243 (b4d5840): a lost car can be bought again at the market |
| G16 | R33's readable colours made most of the intro's letter animation invisible (only letters 6, 8, 10, 12 lit) | the «КОМЕРСАНТ» animation barely shows | KOM-239 item 8; R47 | **closed** by KOM-238 (0dca763) |
| G17 | Alt with a non-Latin (Ukrainian) letter gives no key where the original takes any key | at a message box, Alt+а does nothing; the original closes it | KOM-237 shortcut; PR-237 review | backlog (R30): needs the original's keyboard driver behaviour, not seen on the stand |
| G18 | R33 recoloured the opening picture's 62 dark-blue shade cells to light grey | the picture's shading differs from the original | Hunt 31 design question; R50 | **closed** by KOM-259 (6ccc39f) |
| G19 | The renderer drops the blink bit, and the phone's «Ви неправильно» (82h) and the slot machine's «ВИ ПРОГРАЛИ!» (84h) are drawn with bit 7 masked | those two lines show steady where the original blinks them | found by KOM-246's design note (63b134f) | **closed** by KOM-246 (e14cdaa): the renderer shows blink, and the phone's and the slot machine's texts blink as in the original, with the pause label |
| G20 | The price chart's heading «Зміна цін на …» starts at the window's left edge; the original right-aligns its first part in a 40-column field | the yearly price chart's title sits in the wrong place | Hunt 37 (KOM-336), carried since KOM-140 r1 SPEC 6 | **closed** by KOM-336 (0ae48ef): the heading's first part is right-aligned in 40 columns, «З» on column 26 for both commodities |

Not gaps: byte 00h (Ctrl+Space or Ctrl+2) gives no key, a coordinator decision on KOM-237 (59bbe6e) with R48, since a terminal cannot tell the two apart. Also not gaps (limits with no visible effect, recorded for completeness): the score file's directory fsync and the `.bad` race
(`adapter-highscores/src/lib.rs` shortcuts), and the sound queue's bound for 3+ missed takes (KOM-228, `synth.rs`).

Sweep of 2026-12-01, at M3's end (after PR-186, 883c629): the grep, the milestone "Later" lines and the backlog give no new gap; every hit is G2 (MK2, KOM-250 in progress), G8, G17 or a listed not-gap. Hunt 33 and the reviews of PR-184, 185, 186, 282 report none.

Also: `docs/test-strategy.md` no longer allows a "minimal" intro (removed by KOM-232).
