# KOM-49 — Hunt 2 fixes: cross-file contradictions

- **Status:** Done
- **Owner:** implementer (scheduled by the CTO)
- **Source:** hunt 2 (full-depth area: re/ hand-kept inputs), `tracker/hunts.md`. Findings are non-blocking; every window PR is merged. H2-5 and H2-8 are not here: they go to X1 (KOM-21) as named inputs.

Each item is a contradiction of fact between merged files, settled against the listing.

Items:
- H2-1: ds:3ffa direction (dc12 vs dc7). dc12 has `player_debt?`, notes Mechanics 4 "Creditor debt" and dc12.pas:160 `debt[p] := ...`; dc7 has `owed_to_player` ('Вам должны'). Listing: MAIN 0000:1751 prints "Вы должны" (you owe) with [di+0x4018..]; 0000:1779 prints "Вам должны" (you are owed) with [di+0x3ffa..]. So 3ffa is the player's receivable and 4018 is the player's debt. Fix dc12's globals row, .pas and notes, and close its OQ1 citing 0000:1751/1779.
- H2-2: ds:4694 is the starting player count, not "players left" (dc12 vs dc9). One store only, at 0ab6 0c9a5 (0AB6:1E45). 12f6f `cmp [0x4694],1` therefore means "single-player game". dc12's globals row and Mechanics 5 ("last remaining player ends the game") are wrong: in a 3-player game a bankruptcy would end the game early. Fix: describe the 12f6f branch as "single-player game" and leave "last survivor" to 148b.
- H2-3: ds:44d4 is array[0..5] of Real48 (dc3, dc12, dc7). [0] is the oil price (unindexed reads at dc3 03cc6 and dc12 12643); [1..5] is the per-player "BC" (MAIN 01929 pushes "BC:", then [di+0x44d4..] with di = 6*[4695]). dc3 and dc12 type it as scalar oil_price; dc7 types it as array[player] with no element 0. Fix all three to one row; close dc3 Q1 citing 0000:194F.
- H2-4: play-time unit (dc12, dc9, dc7 vs `spec/formats.md`). The .REC row 0x1D says 0DB6:1A80 formats hours/minutes. Listing: divides by 60 twice, takes mod 60 at 0f640 and 0f668, joins with ":" (str_1a7e), so the format is H:MM:SS; proc_19e6 0f57d multiplies hours by 3600 and 0f58c minutes by 60, so the unit is seconds. Fix formats.md and close its OQ2, citing 0f5e0..0f689 and 0f57d. (Area 3, spec/.)
- H2-6: ds:46a2 and ds:47ea are string[79] in dc3, string[80] elsewhere (dc4, dc11 agree on 80). Listing: 039c5 and 03706 load `mov ax,0x50`, so max length is 80. Fix both rows in dc3.globals.tsv.
- H2-7: dc7 calls the land history "per-day"; it is per month. At 01062, di = [0x3a6] (month), times 6, then [di+0x459c]. Fix the dc7 ds:44ce row: "this month's cell of the monthly history (ds:03a6 index)".
- H2-9: `re/DECOMPILING.md` and `re/segments.tsv` are stale. DECOMPILING.md says symbols.tsv holds "RTL/game routines and DS variables", but it holds only Crt/System/U13F2, and R11 D2 forbids decompile tasks to add any. Neither file sets an address form (the array-key rule goes to X1 with H2-5). In segments.tsv the 0db6 role omits the racetrack 225B, casino 34CC, music 5488/54d3, credits 57ae, broker refusal 15e3 and clock 19e6; the 13f2 role is "TBD" but it is TP5 Dos (Intr/GetDate/GetTime). Fix: reword the Inputs row (game names live in dc*.calls.tsv until X1) and update both segment roles.

Not here: H2-5 (array-key collisions) and H2-8 (0b1e and 0662 contracts) go to KOM-21 (X1); the missing array-key rule in DECOMPILING.md is filed there too.

Notes from the hunter, not items: dc8 names ds:4554/459c good_qty?/good_price? but they are the oil/land histories; dc8 calls ds:469c "unknown" but comcase-cmr settles it; dc8 types note_ratio as [1..9] where the spec has 12. (Area 3 notes, see hunts.md.)

## Comments

### 2026-11-22 — Tech lead

Filed from hunt 2's report. — tech lead

### 2026-11-22 — implementer agent (design)

Pre-flight against main (861755d): X1 (KOM-21) settled all seven items in `re/globals.tsv` and `re/symbols.tsv` already (3FFA/4018, 4694, 44D4, 46A2/47EA, 44CE rows). What is still wrong is the per-file `dc*.globals.tsv`, `.pas` and `.notes.md` prose, plus formats.md, segments.tsv and DECOMPILING.md. Per item:

- **H2-1 (dc12, dc7):** `dc12.globals.tsv` rows 3FFA (`player_debt?`) and 401E (`player_debt_schedule?`) become `owed_to_player` / `owed_by_schedule`-style names matching globals.tsv rows 3FFA and 401E (receivable of the player; schedule = `debt_balance`). `dc12.pas` lines 80, 158-166: `debt[p]`/`debt_schedule` renamed `owed_to_player[p]`/`debt_balance[k,p]`, comment "creditor debt" becomes "money owed to the player, recovered at a 30..59 percent haircut". `dc12.notes.md` Mechanics 4 and the constants row (line 95) reworded; OQ1 closed citing MAIN 0000:1751 (`Вы должны`, [di+4018]) and 0000:1779 (`Вам должны`, [di+3FFA]). dc7 is already right; no edit.
- **H2-2 (dc12):** `dc12.globals.tsv` row 4694 and Mechanics 5 reworded: the `12F6F` branch is "single-player game" (`cmp [4694],1`); "last survivor" is left to 148b. `dc12.pas:185-186` comment `{ last player: game over }` becomes `{ single-player game: game over }`. dc9 and dc4 rows are correct (starting count, one store 0AB6:1E45 = linear 0C9A5); no edit.
- **H2-3 (dc3, dc12, dc7; dc4 too):** one row in each: `DS:44D4` `array[0..5] of Real48`, [0] oil price (unindexed 0000:3CC6, 12643), [1..5] BC per player (0000:1929 pushes `BC:`, 0000:194F pushes [di+44D4], di = 6*[4695]). dc3 globals row and Q1 text (notes) point at the array and close Q1 citing 0000:194F; dc3.pas:147 comment updated. dc12 oil_price row becomes `oil_price_bc[0]`. dc7 `player_bc` becomes `array[0..5]` with element 0 the oil price; dc7 pas line 33 and notes Q4/line 37 touched. dc4 uses the same array (globals rows 36-37, pas:81, notes lines 26, 122): in my scope (dc4), so merged to one row and OQ2 closed. Names follow globals.tsv `oil_price_bc`.
- **H2-4:** `spec/formats.md` row 0x1D reworded: unit seconds, formatted H:MM:SS (`0DB6:1A80`, divides by 60 twice, mod 60 at 0f640 and 0f668, joined with ":"; `proc_19e6` multiplies hours by 3600 at 0f57d, minutes by 60 at 0f58c). OQ2 ("seconds or other unit") closed with citations 0f5e0..0f689 and 0f57d. Only those two places in formats.md (KOM-44 edits the rest). dc12/dc9/dc7/dc11 already say seconds.
- **H2-6:** `dc3.globals.tsv` rows 46A2 and 47EA `string[79]` becomes `string[80]` (`mov ax,0x50` at 039c5 and 03706); `dc3.pas:156` `String[79]` becomes `String[80]`. dc4/dc11 already 80; dc10 `car_name_text String[79]` is KOM-55/56 scope? (dc10 is KOM-56's), so I only list it here.
- **H2-7:** `dc7.globals.tsv` row 44CE: "copies it into this month's cell of the monthly history (ds:03a6 index, ds:459c + 6*month)"; check dc7.pas/notes for "per-day" (none found by grep).
- **H2-9:** `re/segments.tsv`: 0db6 role adds racetrack 225B, casino 34CC, music 5488/54D3, credits 57AE, broker refusal 15E3, clock 19E6; 13f2 role "TBD" becomes "Turbo Pascal 5 Dos unit (Intr, GetDate, GetTime)". `re/DECOMPILING.md` Inputs row for symbols.tsv: Crt/System/U13F2 RTL names plus the settled game routines merged by X1 from `dc*.calls.tsv`; DS variables are in `re/globals.tsv`; decompile tasks do not edit either (R11 D2). Note: symbols.tsv now holds game routine rows (X1), so the brief's "only Crt/System/U13F2" is itself stale; I follow the tree. No address-form rule added (X1's).

**Tests:** docs-only. I check each fix by `/usr/bin/grep -a` of the old wording across `re/decomp/dc{3,4,7,9,12}.*` (zero hits left), a diff against globals.tsv for the same addresses, and the cited addresses against `re/asm` after `tools/regen.sh`; plus any repo check script that lints tsv columns.

**Facts and sources:** 0000:1751/1779 and 4018/3FFA operands (issue H2-1; re/asm/0000.asm 00b5b, 00b7c); `cmp [4694],1` at 12f6f, single store 0c9a5 (re/asm/0ab6.asm:2767, 0db6.asm:7881); BC print re/asm/0000.asm:2323-2339 (01929, 0194f); formats citations re/asm/0db6.asm 2607, 2613, 2684, 2700, 2714; re/globals.tsv rows 93, 94, 96, 116, 117, 140, 154, 157.

**Questions:** (1) dc4 H2-3: confirm it is in my scope (dc4 is in my file list but not named in the H2-3 text). (2) dc10 row 46A2 `String[79]` and dc8/dc10/dc11 rows belong to KOM-55/56; I leave them. (3) Rename of `debt_schedule` in dc12: ok to use globals.tsv's `debt_balance`, or keep the dc12 local name and only fix the comment?

### 2026-11-22 — implementer agent (KOM-56)

F4 items for this issue (dc4 and dc9 are outside KOM-56's scope): DS:4552 (`play_time_origin`) is reset at every player's year end (0000:0A83, MonthEnd's month=13 branch), not once at game start as dc4 and dc9 say; this affects Time and so Score. Source: `tracker/hunts.md` Hunt 4, F4.

— implementer agent
