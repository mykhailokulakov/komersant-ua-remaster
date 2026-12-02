# Rulings register

Append-only. Only the owner adds a ruling.

## R1 — 2026-11-22 — How roles run
Roles from `claude-agent-roles` run as subagents of the owner's session, the tracker is local files
under `tracker/`, and "pull requests" are local branches plus `tracker/prs/PR-<n>.md`, as
`docs/rules/build-process.md` describes. The owner accepts that subagents do not carry their roles'
tool restrictions.

## R2 — 2026-11-22 — Standards
Clean Architecture (primary), Clean Code and DDD Distilled are bound as `standards`
(`docs/rules/standards.md`). Milestone 1 builds nothing for target platforms.

## R3 — 2026-11-22 — M1 approved
Milestone M1 (`tracker/milestones/M1.md`), stories S1–S7 with their acceptance criteria, approved as written. The CTO may plan it.

## R4 — 2026-11-22 — Reference stand emulator (answers M1 Q1)
A DOS emulator may be installed through Homebrew for the reference stand. The choice between
DOSBox-X and DOSBox Staging is left to DR-1, on evidence of what the stand needs (scripted input,
screen capture, reading the `Random` seed).

## R5 — 2026-11-22 — Language is chosen on merit; Python is not kept
1. Whether a toolchain is already installed on the owner's machine is **not** a decision driver.
   DR-1 decision B is reopened. The CTO investigates which language/runtime is the most suitable
   for the remake on the merits (standards S1–S6, Values, Windows 11 + macOS, the domain), and
   installing it is acceptable.
2. Python is not a commitment of the project. The existing Python RE tools may be replaced, and
   new tooling (e.g. the `.REC` reader) is not built in Python just because the first tools were.

## R6 — 2026-11-22 — Translation uses the `ukrainian` skill
All Ukrainian text is written with the `ukrainian` skill, as bound in `standards` S6. The original's
ти/Ви choice per speaker and its register per line take precedence over the skill's casual default.

## R7 — 2026-11-22 — Technical limits of 1991 may be remade
Behaviour of the original that exists only because of the technical limits of its time (for example
relying on the real-time clock for game speed or seeding) may be remade differently, provided the
core gameplay does not change. Each such departure is recorded in `spec/departures.md` as `project-rules`
Value 1 describes. Anything that changes the core gameplay still needs its own ruling.

## R8 — 2026-11-22 — Gate 1: DR-1 approved
DR-1 revision 4 (`tracker/decisions/DR-1.md` at commit 71d1572) is approved as is: Rust for the
remake, DOSBox-X for the reference stand, new tools in Rust with Python tools kept until a task gives
them a new job, and the 34-task list of § 9. The CTO files exactly that list as issues.

## R9 — 2026-11-22 — Hunt log and hunt cadence
`tracker/hunts.md` is the hunt log (bound in `binding.md`). The tech lead writes it: after each merge, one
line with the PR, merge commit, files touched and a probe; after each hunt, the result and the rotation.
The hunter only reads it. A hunt runs once per 3 merges.

## R10 — 2026-11-22 — Casino is a capability in S5.1
M1 story S5.1 is amended: "casino" (slot machine and roulette) joins the capability list. Task SP4
(KOM-29: events, mafia, races) covers it alongside races; the glossary follow-up (KOM-37) adds casino
terms. No new task. The CTO adjusts KOM-29's text accordingly.

## R11 — 2026-11-22 — Standing decisions for the decompile and catalogue wave (ratifies owner-session decisions D1–D6)
1. **Stop rule (D1).** The ~2,000-line limit applies only when a task cannot finish: it then stops at the
   nearest procedure or arm edge and reports the uncovered range as a follow-up. No range is cut up front.
2. **Cross-segment names (D2).** Decompile tasks propose names for targets outside their range only in their
   own `re/decomp/dc*.calls.tsv`; they do not edit `re/symbols.tsv`. X1 (KOM-21) reconciles.
3. **Game/library tie-break (D3).** For U0DB6 classification, an unclear case counts as game, marked as a tie-break.
4. **Ad-hoc scripts (D4).** One-off check scripts stay uncommitted (R5.2); their commands and output are quoted in the PR file.
5. **Constants and strings (D5).** Every numeric constant is written exactly (Real48 decoded); strings are quoted
   only where the code uses them; the full string catalogue belongs to TR1.
6. **TR1 scope (D6).** TR1 counts the literals actually in the code (522), not DR-1 F4's 519, and adds its own
   check line to `build-process` § Checks.

**Logged deviation:** the wave-1 implementers (KOM-1 to KOM-6) were briefed to build without first posting a
design note and stopping (implementer role, how_you_work 2–3). From the decompile wave on, the step is followed.

## R12 — 2026-11-22 — R11 item 6 amended: 500 text literals
Hunt 3 (H3-2) showed 22 of the 522 inline "literals" are Pascal set operands passed to `System.SetIn`, not text.
R11 item 6 now reads: TR1 counts the literals the code uses **as text (500)**. The catalogue drops set operands and a test
guards against them (done in KOM-48, before TR2). annotate.py gets the same correction (with KOM-44 H8).

## R13 — 2026-11-22 — One address notation (adopts hunt 1 H6)
`standards` S5 gains a single notation: code `SSSS:OOOO` (uppercase hex, 4+4 digits), data `DS:OOOO`, linear only in parentheses
as `(lin 0F9BA)`. The glossary awk check is widened to accept it. X1 (KOM-21) normalises the merged decompile files; new work uses it.

## R14 — 2026-11-22 — Translation waits for a clean catalogue
TR2, TR3 and TR4 (KOM-22, KOM-23, KOM-31) start only after KOM-48 is merged: `catalogue generate` merges by id and keeps
hand-edited columns, the author credit block is in as verbatim entries, and the set operands are gone (R12).

## R15 — 2026-11-22 — High-score files: read old, write new
The remake reads the original `COMERSnn.REC` files (so old scores still show) and writes its own UTF-8 high-score format,
because CP866 cannot store І, і, Ґ and the 10-byte name field truncates. Recorded in `spec/departures.md` as an R7 departure.

## R16 — 2026-11-22 — Improvements that keep core gameplay need no ruling
Extends R7. Any improvement — better data structures, tooling, representation, cleanup of what the original did only
incidentally — may be made without asking the owner, provided core gameplay does not change. A change that could alter
core gameplay still needs a ruling. Applied first to the catalogue: every `System.Set*` operand (SetIn, SetLoad, …) is
dropped, so the text-literal count becomes 498 (supersedes the number in R12; R12's principle stands).

## R17 — 2026-11-22 — Cross-check against merged files (adopts the hunts' station gap)
Owner answer "1: agree" to the proposed standards amendment. Every PR that states a fact about an address, routine, table
or term greps that item across the already-merged files (`re/globals.tsv`, `re/symbols.tsv`, `re/decomp/`, `spec/`, the
glossary and the catalogue) and either settles each disagreement against the listing or lists it in the PR as an open
conflict. Review lenses check that this was done. Recorded in `standards` S5.

## R18 — 2026-11-22 — Faults of the original are reviewed after the game migration
Owner answer "2: lets review them after game migration". The faults of the original found so far (listed in
`spec/departures.md` "Not departures" and the decompile notes) stay reproduced as-is in the remake. The owner reviews them
one by one after the migration (the remake runs); no ruling on individual faults is needed before then.

## R19 — 2026-11-22 — The stand uses a virtual clock (VCLOCK)
Owner answer "Build fake clock" during KOM-6 (recorded late; hunt 6 F1). The reference stand runs `tools/vclock`
VCLOCK.COM in DOSBox-X: it hooks INT 21h 2Ah/2Ch (date, time) and INT 16h 00h (key read) and advances the clock a fixed
step per key read, so the original's clock-seeded random draws repeat from run to run. It changes only how the stand
feeds the original, not the game.

## R20 — 2026-11-22 — One commit identity per role
Owner answer "One identity per role" (hunt 6 F4). Every commit made by an agent uses its role's identity,
`<role> agent <role>@commers.local` (for example `tech-lead agent <tech-lead@commers.local>`), set with both
`user.name` and `user.email`. The owner's name and email appear only on commits the owner makes. Past history is not
rewritten.

## R21 — 2026-11-22 — The coordinator role
Owner answer "Define it" (hunt 6 F1). The coordinator is the owner's own chat session. It relays the owner's answers,
starts and routes the roles' work, and records rulings only from explicit owner answers. It decides no ruling itself.
Defined in `binding.md`.

## R22 — 2026-11-23 — Gate 2: M1 accepted, M2 starts
Owner answers to the Gate 2 questions in `tracker/reports/M1-report.md` (e9fef7f):
1. "Approve": the M2 scope is the walking skeleton of `docs/test-strategy.md` § 5 as written (intro key reads, one player with
   name entry, main screen and day tick, the first month and year end, daily charges, bankruptcy, the bank, reading old high
   scores, Esc to quit). Events and the other visits come later in M2.
2. "Yes, first": the four pre-M2 fixes are done before M2 code starts, as one short wave: KOM-84 (game start and the
   hunt 9 fixes), KOM-69 F6 (`debt_*` → `lent_*`), KOM-71 (missing glossary terms) and the spec part of KOM-81.
3. "Keep R18": faults of the original stay reproduced and are reviewed after migration, the soft locks included.
4. Approved for M2: modelling the daily events' draws is the first task after the skeleton; the remake keeps the music
   file's record and read position as game state; docs-only follow-ups get one review round with one lens, while code keeps
   the full two-lens rounds and hunts.
   Not chosen: putting the translation credit into the remake's own messages. S6.3 stays partly met, and the item stays open.

## R23 — 2026-11-23 — Every review lens is a separate reviewer
Owner answer "require a separate reviewer from now on" (after PR-81, where the tech lead ran the spec checks itself). Each
lens a review calls for runs as its own reviewer agent, separate from the tech lead and the implementer. That holds for
docs-only reviews with one lens (R22) too. The tech lead may add checks of their own, but those never replace a lens.

## R24 — 2026-11-23 — No target platform yet: build only for this machine
Owner answer: "we are not defined target platform, so you can proceed without final builds for now and without
compilation targets except this machine". Until the owner names target platforms, the remake compiles and runs only on
the development machine (macOS). Nothing is cross-compiled, packaged or released, and there is no Windows 11 trial. The
key mapping is tried on this machine only. This answers DR-2 owner question Q2, and it continues R2.

## R25 — 2026-11-23 — One check-only compile target (amends R24)
Owner answer "Allow as a check". The game-rules crates (`domain`, `app`) may be compiled for `x86_64-unknown-none` only
as an architecture check, to prove they have no OS dependency (docs/architecture.md § 9, check 2). Nothing is built to
run there or shipped. In every other respect R24 stands: only this machine is a build target.

## R26 — 2026-11-23 — DR-2 approved: the M2 plan
Owner answers to DR-2 revision 2 (c2bc258), which an independent architect reviewed (R23):
1. "Approve": the 21 tasks of DR-2 § 4 and the M2 stories in `tracker/milestones/M2.md` stand as written. The CTO files
   them as issues, with SK1 as KOM-58.
2. "Skip for now": the skeleton ends right after the quit or bankruptcy box. At a later year end it still runs
   `ComputeScore` inside turn-calendar 16.2, because that call rewrites `oil_price_bc[p]`, which feeds the next year's
   interest rates; dropping it would change gameplay (review round 3, B8). It skips only the table insert, the display
   and the `.rec` write. F8 and the other main-screen keys whose tasks come later are read and ignored, with no draw and
   no game time. The high-score task adds all of these later. UC7 carries a unit test for the kept `ComputeScore` call.

## R27 — 2026-11-23 — Ukrainian money word and the New Year greeting
Owner answers on KOM-100 (MS1):
1. "Fix in Ukrainian": the Ukrainian money word follows Ukrainian number agreement, so 11–14 take «Гроблів». The original's teen fault (bank F-5, R18) stays in the spec as the original's behaviour, but the Ukrainian text does not reproduce it. This is a text-only departure (`spec/departures.md`) and does not change gameplay.
2. «З Новим роком!»: catalogue row ds_0002 uses the lowercase «роком», as standard Ukrainian casing has it. The other holiday rows and «50- і 100-гроблеві купюри» stay as they are.

## R28 — 2026-11-23 — Fakes must reject what the real component never produces
Owner answer "Adopt" (Hunt 13 F4: the third hunt running that found fakes which check too little). Every test fake or
stub must reject any input it is given, and any value it is scripted to return, that the real component cannot accept or
produce: wrong range, wrong method, impossible value, extra or unused entries. Each such check has a test showing it
rejecting. Reviewers check every new or changed fake against this rule. Recorded in `standards`.

## R29 — 2026-11-23 — Player-name letters and the score-file encoding
Owner answer "Full Ukrainian, UTF-8 file" (Hunt 17 F2: the name editor and the score-file rules disagreed, and CP866 has no І/і/Ґ/ґ). Player names may hold any printable letter, the full Ukrainian alphabet included. The name editor drops control, bidi and invisible characters as they are typed. The remake writes its own score files in UTF-8, the planned UTF-8 half of KOM-90 F4, and still reads the original's CP866 files. One shared rule of allowed name characters serves the editor, the reader and the writer, so a name the editor stores is never refused when the table is read back. This is a departure from the original file format (`spec/departures.md`).

## R30 — 2026-11-23 — What counts as "M2 done"
Owner answer "Fix play-visible ones" (asked because M2 showed 38 open issues, of which only 3 were planned M2 tasks). M2 is done when the 21 DR-2 tasks are Done (the last is TU1, KOM-110, which already carries the view-model name order and the panel rendering) and one short hardening wave has fixed the follow-ups a player could notice: KOM-131 F2 (MessageBox key flush and click) and KOM-135 (one name-character rule with Ukrainian letters, R29, and the COMERSnn.REC file name). Every other follow-up and hunt-fix issue moves to the backlog, to be worked between M3 tasks.

## R31 — 2026-11-23 — The coordinator decides technical questions, in writing
Owner answer "Coordinator decides, in writing" (Hunt 18 F3: R21 said the coordinator decides nothing, while in practice it settled design-note and review-round questions). This amends R21. The coordinator decides technical questions within approved scope: approved writes, the severity of a review finding, what a fix round holds, and splitting a task. Each decision is recorded on the issue with its reason, in the same turn, and the tech lead's reviewers may challenge any of them in review. Anything that changes game behaviour, milestone scope, process or a standard still goes to the owner as a question and becomes a ruling only from the owner's explicit answer.

## R32 — 2026-11-24 — Kyiv in the credits
Owner instruction "КИЕВ - Київ" and answer "Yes, Kiev → Kyiv". In the uk text of the credit lines, the city is written the Ukrainian way: «КИЕВ» becomes «КИЇВ» (uppercase, as the original sets it) in ds_038d «КИЇВ   1991» and str_0ab6_1b1c «Rada Ltd.  КИЇВ», and «Kiev» becomes «Kyiv» in str_0000_5a28. The widths are unchanged. Everything else in the credits, the copyright notices included, stays word for word. The ru column keeps the original.

## R33 — 2026-11-24 — Readable colours by default
Owner answer "Readable by default" (the owner ran the game; black text on blue, as the original set it at attribute 10h, measures 1.64:1, below WCAG 1.4.3's 4.5:1). Wherever the original's foreground and background give text contrast below 4.5:1, the remake draws the text in light grey, or in the nearest palette colour that reaches 4.5:1. Only colours change; positions, text and every other attribute stay as the original sets them. This is a departure (`spec/departures.md`). A «classic colours» setting that restores the exact original colours may come later. Part of M2 (it is visible in play, as in R30).

## R34 — 2026-11-24 — Real sound after M2
Owner answer "Add sound after M2". The terminal bell stays for M2. Straight after M2, a sound task plays the original's PC-speaker tones and tunes (the intro music, the 1999 tune, the year-end tones, the restaurant music from COMCASE.CMR) through the Mac's audio, with a small audio library, under the existing Sound departure ("an own-window adapter may add tones later" now reads "a sound adapter").

## R35 — 2026-11-24 — Mac key labels and easy aliases (superseded by R36)
Owner answer "Mac labels + easy aliases" (the owner, on a MacBook M4, has no Home key and needs fn for F1–F10). On macOS the key bar shows Mac labels for the original's keys (for example «fn F1» and «fn ←»). Keys every Mac keyboard has also work: Tab acts as Home (the speed toggle) and ⌫ Delete acts as Del (sound off at the intro). The original keys keep working everywhere. Both are departures (`spec/departures.md`). Part of M2 (it is visible in play, as in R30).

## R36 — 2026-11-24 — Digit keys for commands (supersedes R35)
The owner rejected R35: "I dont want and would not change system settings for the game, and no player will do it. This is a signal that something should be fixed. So please fix the key bindings, use only accesible, available and usefull keys, which will be easy to use." Owner answer "Digits 1–9, 0". On a Mac, F1–F10 control brightness and volume unless fn is held, and there is no Home or Del key.
- **Digits:** wherever the original reads F1–F10 as a command, digit N also works as FN, and 0 works as F10. This applies on every platform and in both layouts (digits are the same in the Ukrainian and English layouts).
- **Tab and ⌫:** Tab acts as Home (the speed toggle). ⌫ (Backspace) acts as Del (sound off) where the original reads Del as a command. Inside line editors ⌫ stays Backspace.
- **Labels:** every on-screen key label shows the digit, not the F-key. Examples are «1 Банк» on the main key bar and «1 - Однорукий Джо» in «Казино». The key bar may add «Tab» (speed), «⌫» (sound) and «Esc» (exit) where they fit.
- **Original keys:** F1–F10, Home and Del keep working. No platform detection, and no Mac/PC label split.
- **Conflicts:** if a screen that reads F-keys also accepts digits as answers, the digit keeps its original meaning there, and the case is reported to the owner.
- **Scope:** these are departures (`spec/departures.md`), part of M2 (visible in play, as in R30).
- **Roulette (owner answer 2026-11-24, "Keep digits, clearer help"):** the roulette keeps digits for both steps, bet kind 1/2/3 and then answer 1/0. The help lines are reworded so the two steps read differently, for example «1 - Колір (далі: 1 Чорний / 0 Червоний)».

## R37 — 2026-11-24 — M2 gate: accepted; sound, then events
Owner answers on the M2 report (`tracker/reports/M2-report.md`, 82d6c74):
- **"Accept now":** M2 is closed under R30. S3.1 is partly met: the Real48 grouping test gaps KOM-127 F1, KOM-131 F1 and KOM-136 stay open. If Hunt 21 finds something a player would notice, it is fixed first in M3.
- **"Met as R36":** S4.2 counts as met in R36's form, on the owner's key check (KOM-110, 3249848). The ⌫-at-intro check comes with sound (KOM-143).
- **"Sound, then events":** after M2 the order is KOM-143 (sound, R34), then the three S3.1 test gaps, then daily events. This settles the order that R22 item 4 and R34 left open.

## R38 — 2026-11-24 — DR-3 approved: the M3 plan
Owner answers to DR-3 revision 2 (69e2057). An independent architect reviewed it (R23): revision 1 at 6cbbe6f, and the revision 2 check at 2257936, which found no blocker.
1. **Q1, "Approve as written":** the six M3 stories in `tracker/milestones/M3.md` and the 25 tasks of DR-3 stand as written. The CTO files them from KOM-162 on, and folds in the architect's revision 2 notes R2-N1 to R2-N4.
2. **Q2, "Yes, all three":** M3 goes through the first year end (HS2, HS3, GD2).
3. **Q3, "Yes, ~11 runs":** targeted recordings of the rare arms (SF1, ST7, ST8, GD3).
4. **Q5, "Yes, key feed":** VCLOCK may feed the scripted keys to the original when it reads them, answering KeyPressed "ready" except in the message-box flush (0DB6:0940). This extends R19. The hold directive is the fallback.
5. **Q4 (play after wave 2):** owner answer (2026-11-24) "Yes, after wave 2". The owner plays the build after wave 2 merges, and the findings become fixes before wave 3. The owner also chose the pace "Two tasks at a time" to save the 7-day usage limit.

## R39 — 2026-11-25 — Wave order, rebases after approval, rebase citations
Owner answers to Hunt 24's process findings:
1. **"Allow early wave 3":** a wave-3 task whose dependencies are met may start before wave 2 ends. Only the fixes from the owner's play check take priority. The mafia merge (PR-176) stands.
2. **"Implementer rebases, lead checks":** after approval, a needed rebase is done by the implementer, not the tech lead. The tech lead checks only what the rebase changed (a `git range-diff` against the approved head) and reruns every check before merging.
3. **"Yes, add the step":** after every rebase, the old→new commit pair of each rewritten commit that a coordinator answer cites is recorded on the issue. The nine issues Hunt 24 F1 named are back-filled.

Note on R38 item 5: on 2026-11-24 the coordinator rewrote that item in place to record the owner's Q4 answer (commit 5e1a904), although this file is append-only (Hunt 24 F2c). The original text read "not yet asked; it is to be asked before wave 2 ends." The answer itself, "Yes, after wave 2" with the pace "Two tasks at a time", stands. Future answers are appended.


## R40 — 2026-11-30 — Owner's play check after wave 2: two fixes before wave 3
The owner played the wave-2 build (R38 item 5) and found "no issues, except minor ones", with screenshots:
1. **Padded numbers in boxes:** "there are spare spaces in dialogue boxes - please remove them" (for example «З Вас за рахунком -     170 Гроблів», «Ви винні   4160 Гроблів», «Ваша дружина винна нам      6 Гроблів»). In message-box text, a number prints without the original's width padding, with one space (or the text's own separator) before it. Tables and panels keep their widths, because alignment matters there. This is a departure (`spec/departures.md`). Task KOM-207.
2. **Placeholder score rows:** "scoreboard filled with placeholders, I think it should be empty if no records, or some pre-generated ones". The coordinator picked "empty": the table shows only rows with real entries, and an empty table shows its frame and header with no rows. This invents no data. The file and the insert logic are unchanged. This is a departure. Task KOM-208.
Not a finding: the phone window's «Ё» background is the original's own fill (F0h, «Ё» in CP866, 05D0:4237).
Both tasks run before wave 3 (R39 item 1), two at a time.

## R41 — 2026-11-30 — Phone window: shade fill and the typed digits shown
The owner asked during the play check: "regarding the phone - background filled with symbols - is this ok? and I don't see what i'm dialing". This supersedes R40's note that the phone fill is not a finding. Owner answers:
1. **"Replace with ░":** the «Телефон» window is filled with «░» (light shade) instead of F0h «Ё» (05D0:4237).
2. **"Show typed digits":** as the player presses keys, the typed digits appear under the caller's number, one by one, in the same ddd-dd-dd form. The key flash and beep stay as they are. A non-digit key still counts as correct (fault F2) and shows as the expected digit's place filled with the key pressed only if it is printable; otherwise the design note proposes the form.
Both are departures (`spec/departures.md`). Task KOM-209, before wave 3.

## R42 — 2026-11-30 — A hint line for the hidden keys
The owner asked during the play check: "in the original, how player is supposed to get know about keys? like tab? it's not visible anywhere". The original names none of these keys on screen: its executable has no text for Home (speed), Del (sound) or F10 (pause). R36 allowed key-bar hints but none were added. Owner answer "Hint line on main screen": the main screen shows one short line naming the hidden keys, for example «Tab Швидкість  ⌫ Звук  0 Пауза  Esc Вихід». It is always visible on the main screen and must fit without covering anything the original draws there. This is a departure (`spec/departures.md`). Task KOM-210, before wave 3.
- **Addendum (owner, 2026-11-30, "check to not duplicate, like esc is already there"):** the hint line names only keys the main key bar does not show. The bar already shows 1, 2, 3, 4, 9 and Esc (catalogue `ds_011e`..`ds_0132`), so the line names Tab (speed), ⌫ (sound), 8 (scores) and 0 (pause), for example «Tab Швидкість  ⌫ Звук  8 Рекорди  0 Пауза». The example in R42 above, with «Esc Вихід», is replaced by this one.

## R43 — 2026-11-30 — Play check: the racetrack field and the notice box
The owner tested the racetrack and the casino ("All seems fine") and reported two things, with screenshots:
1. **Racetrack field:** "its hard to separate horse name from "bet"". The original writes the name right-aligned in 14 columns, straight before « ставка  1:» (0DB6:2394-2409), so «Пеггі ставка 1:1.7» reads as one phrase. The coordinator picked the form: the name is left-aligned and followed by a dot leader to a fixed column, then the odds, for example «1. Пеггі.......... ставка 1:1.7», as the phone line already does with its dots. Task KOM-211.
2. **Notice box at the start:** "at the beginning, there are weird line breakage, we can keep less lines". The box «КОМЕРСАНТ - є некомерційною програмою, / вільною для поширення.» breaks one sentence over two lines with an odd indent. The sentence goes on one line, reworded if needed to fit the box's 59 columns (Window 11, 3, 69, 10), for example «КОМЕРСАНТ - некомерційна програма, вільна для поширення.». The other lines move up, and the box keeps its size and frame. Task KOM-212.
Both are departures (`spec/departures.md`), before wave 3.
- **Addendum 2 (coordinator, R31, 2026-11-30, on KOM-210's design note c920765):** pause is not built yet (M3.md: "Later"), and 0 does nothing in the remake today, so the hint line names only the keys that work: «Tab Швидкість  ⌫ Звук  8 Рекорди». When pause is built, its key joins the line. The line's text lives in a new remake-only catalogue file, `spec/catalogue/remake.tsv` (`rmk_*` ids), which closes KOM-154 item 1.

## R44 — 2026-11-30 — Hint line: three keys until pause is built
Owner answer to KOM-210 Q3 (the implementer's design note 3cedd6e, which noted that R42's addendum names 0 although the remake does not build pause in M3): "3 keys now". The main screen's hint line reads «Tab Швидкість  ⌫ Звук  8 Рекорди». «0 Пауза» joins the line when pause is built (M3.md: "Later"). This amends R42's addendum (four keys) and confirms R42 addendum 2, which the coordinator had written before asking.

Note (coordinator, 2026-11-30, KOM-216): "R42 addendum 2" above sits after R43 in this file because it was appended after R43 was written. It belongs to R42, and R44 confirms it. It stays where it is (append-only).

## R45 — 2026-11-30 — The register holds only the owner's answers; gaps are found without the owner
1. **KOM-233, owner answer "No, owner only":** the coordinator writes nothing into this file except the owner's explicit answers. Coordinator decisions (R31) go only on the issue. A ruling that leaves a choice open says "form decided by the coordinator on KOM-n (R31)". The coordinator texts already here are marked, not removed (append-only): R40 item 2 ("The coordinator picked "empty""), R43 item 1 (the dot-leader form), R43 item 2 (the example wording), R42 addendum 2 and the note after R44 are coordinator decisions under R31, not rulings. R44 confirmed R42 addendum 2's content as the owner's answer.
2. **Gaps (owner, 2026-11-30):** "please take care of such things, so not only my attention can spot gaps". The coordinator keeps `tracker/gaps.md`: every place the remake shows, plays or allows less than the original, each with a plan. It is swept at every wave end, before every owner play check, and in every hunt and review (KOM-236).

## R46 — 2026-11-30 — Credit for the remaster and the translation
The owner: "please don't forget to add my credentials for remastering and translation. you can write that it's done by Mykhailo Kulakov in 2026 and put link on my github, this will be there https://github.com/mykhailokulakov". Owner answers: "Start notice + README" and "Ukrainian".
1. The start notice box gets the credit in Ukrainian, for example «Ремастер і переклад: Михайло Кулаков, 2026» and «github.com/mykhailokulakov». The original's copyrights (Rada Ltd., 1991, R32) stay unchanged and come first. The exact layout inside the box's 59 columns: form decided by the coordinator on KOM-238 (R31).
2. A README.md at the repository root credits the remaster and the translation to Mykhailo Kulakov, 2026, with the link https://github.com/mykhailokulakov, beside the original's credit (Rada Ltd., Kiev, 1991).

## R47 — 2026-11-30 — The intro's colour animation keeps the original colours
Owner answer "Original colours there" (KOM-239 item 8: R33 turned most of the intro's banner and letter colours blue or black on box 7's grey, so only letters 6, 8, 10 and 12 visibly lit in a cycle). The intro's banner slide-in and letter animation (`spec/intro-credits.md` rules 4–5) are exempt from R33 and use the original's colours. R33 stays everywhere else.

## R48 — 2026-11-30 — The original's key-swallow fault is not reproduced
Owner answer "Don't reproduce" (PR-237 review SPEC 4, which asked for an owner answer under R18): the five chords with scan codes 80h–84h (Alt+9, Alt+0, Alt+-, Alt+=, Ctrl+PgUp) do nothing in the remake. The original's fault (that press does nothing and the next key is read as its code + 80h, `turn-calendar.md` fault 6) is recorded as a departure. This is an exception to R18 for this fault only.

## R49 — 2026-11-30 — DR-4 approved: the M4 plan
Owner answers to DR-4 revision 2 (22b756e). It was reviewed by an independent architect (R23): revision 1 at 0f27952, and the revision 2 check at a61b381, which found no blocker.
1. **Q1, "Approve as written":** the 14 M4 tasks of DR-4 and the stories in `tracker/milestones/M4.md` stand. The CTO files them, folding in the architect's R2-N1 (ST9's February due-day cell is DS:440C) and R2-N2. The owner plays after M4 wave 2.
2. **Q2, "(a)":** two players in golden tests means a short two-player game that ends in quits.
3. **Q3, "M3 first, M4 fills gaps":** M3's open tasks (KOM-181 to KOM-186) take priority. An M4 wave-1 task takes a slot only when no M3 task is ready.
4. **Q4, "Yes, both work":** on a Ukrainian layout, Я/Т/В/Ф also act as Z/N/D/A where the original reads those letters. The on-screen labels stay as the original's. This is a departure.
5. **Q5, "Readable there too":** R33 applies to the Shift+A author box and both quit-advert screens.
6. **Q6, "Yes, single spaces if needed":** when pause is built, the hint line gains «0 Пауза», with single spaces between items only if the double-spaced line does not fit its 41 columns. This amends R44.

## R50 — 2026-11-30 — The opening picture keeps the original colours
Owner answer "Yes, original colours" (Hunt 31's design question: R33 drew the opening «CONTRACT HOUSE» picture's 62 dark-blue shade cells in light grey). The opening picture (`spec/intro-credits.md` rule 2) is exempt from R33 and shows exactly as the original, like the intro animation (R47). R33 stays everywhere else.

## R51 — 2026-11-30 — More room around the credit in the start notice
The owner, with a screenshot of the start notice: "how about to add a blank line right after github link? (exttend the black plate one line down) also I would add a blank line before Ремастер і переклад". The notice box grows by two rows: one blank row between the original's last line («(044) 443-01-54  Rada Ltd.  КИЇВ») and «Ремастер і переклад: …», and one blank row after «github.com/mykhailokulakov». Its bottom edge and lower corner marks move down accordingly. The original's lines and their places at the top of the box stay as they are. This is a departure (amends R46's layout).

## R52 — 2026-11-30 — The hint line uses the key bar's dash
The owner, with a screenshot of the hint line «Tab Швидкість  ⌫ Звук  8 Рекорди»: "here we lack of "-" like its in the bare below, e.g. 4-Власність". The hint line joins each key and its word with a dash, as the key bar does: «Tab-Швидкість  ⌫-Звук  8-Рекорди». When pause joins it (R44, R49 Q6), it reads «0-Пауза» in the same form. This amends R44's wording.

## R53 — 2026-11-30 — A debug mode that logs the game
The owner, after an E25 report that could not be replayed: "you would better add debug mode, which we can use for game testing. Which will log gameplay". The remake gets a debug mode, off by default, that writes a log of the game for testing. Its form (switch, file, contents, and whether a log can be replayed): decided by the coordinator on KOM-263 (R31). It changes nothing a player sees when it is off.

## R54 — 2026-12-01 — The hint line names the sound key «Del»
The owner asked whether «⌫-Звук» should read «Del-Звук», and whether the key's name should replace the ⌫ sign. The answer was "yes" to «Del-Звук». On a Mac the ⌫ key is labelled "delete", and on a PC Del is the original's sound key; both toggle the sound (R36). The hint line reads «Tab-Швидкість  Del-Звук  8-Рекорди». This amends R52's example.

## R55 — 2026-12-01 — Cheaper reviews and hunts to fit the weekly budget
Owner answer "yes, lets try" to the coordinator's two budget options, so that more of M4 fits within the week's usage limit:
1. **One lens on small, low-risk PRs.** A PR gets one lens instead of two when it changes no domain or app game logic: wording or catalogue text, layout, docs, tracker or tool-only changes, and fixes under about 150 changed lines of code outside the domain. The tech lead picks the lens that fits and names it. Any PR that touches game rules, Real48 math, random draws, ports or the stand keeps both lenses. Which lens applies to a given PR, and when a PR counts as small: decided by the coordinator on its issue (R31).
2. **A hunt every 5 merges** instead of every 3.
This is a trial. The owner can reverse it at any time.

## R56 — 2026-12-01 — M3 gate: accepted
Owner answers on the M3 report (`tracker/reports/M3-report.md`, 01367b4):
1. **"accept":** M3 is done.
2. **"agree":** the two partly met criteria (S1.3, E27's money grouping, KOM-197 r1 SPEC 4; S3.2, the music position carried from one restaurant visit to the next) get their tests in one small task before M4's golden stages, with E17's .5 tie (KOM-196) beside them.
3. **"yes, agree":** the two backlog items a player can notice, the doubled blank in the detective's offer box (KOM-214 r2 SPEC 1) and a tone that can stay on when a full sound queue drops a stop (KOM-159 r2 QUAL 3), are fixed before the owner's play after M4 wave 2.

## R57 — 2026-12-01 — The secretary's report shows every line
The coordinator asked whether the remake should keep the original's fault in the secretary's report (F9): the report has 7 to 11 lines in a window of 9 rows, so its first lines scroll out of sight (proposed as fault 7 under R18). Owner answer: "its an issue, not a feature, so fix it". The remake shows every line of the report. This is a departure from the original, recorded in `spec/departures.md`; it does not change R18 for other faults. How it is shown (a taller window, or another layout that keeps every line readable): decided by the coordinator on KOM-245 (R31).

## R58 — 2026-12-01 — The pause decoration keeps the original's colours
The coordinator explained that R33's readable colours recolour 83 of the pause decoration's 128 random attributes (for example dark blue shade on blue becomes grey on blue), while the decoration carries no text, and suggested the original colours as R50 did for the opening picture. Owner answer: "ok, use original". The pause screen's shade decoration (F10 / `0`, KOM-246) is drawn in the original's attributes, exempt from R33. The «П А У З А» label keeps its own attribute (8Fh). R33 still applies everywhere else.

## R59 — 2026-12-01 — The owner's credit in the author box too
The coordinator explained that the author box (Shift+A, then Enter; KOM-247) holds the original authors' credit in four 19-column rows, and offered two extra rows, a second box, or no change. Owner answer: "same as before - extra lines, just like on the splash screen". The author box gets extra rows after the original's four, laid out as in the start notice (R46, R51): a blank row, «Ремастер і переклад: Михайло Кулаков, 2026», «github.com/mykhailokulakov», and a blank row. The original's four rows stay as they are and come first. The box widens as far as these lines need. Its exact width, position and the rise: decided by the coordinator on KOM-247 (R31). This is a departure.

## R60 — 2026-12-01 — The remake's name uses the Ukrainian transliteration
The owner asked for the Ukrainian transliteration `komersant` in place of the double-m spelling. Every live name of the remake changes from the double-m spelling to `komersant`: the crate and binary (`remake/komersant`, `cargo run -p komersant`), the debug log's file name, the README, the docs and specs that name the program, and the tools that call it. The original's files under `original/` keep their names. The tracker's history (closed issues, PR files, hunts, reports) is not rewritten. Scope and order: decided by the coordinator (R31).
The owner added: "only if its present somewhere". The change is made only where the double-m spelling already appears; no new place gets a name.
The owner then widened it: don't use the double-m spelling at all, use komersant, "its ua version of the word". The double-m spelling is not used anywhere in the project: the tracker's history (issues, PR files, hunts, reports, milestones, and this file's earlier text) is renamed too. Only `original/` keeps its files, and none of them contains the name. Where the Latin name is needed, it is `komersant` / `Komersant`.

## R61 — 2026-12-01 — CI runs on every push to main
The coordinator explained that the GitHub repository is private, so CI minutes are billed: a full macOS check run takes about 12 minutes and costs about $0.90, and the project merges 10–15 times a day. Options were nightly plus manual, every push to main, a Linux runner, or manual only. Owner answer: "Every push to main". The workflow (KOM-308) runs build-process § Checks on a macOS runner on every push to `main` (tracker-only pushes skipped) and on pull requests.

## R62 — 2026-12-01 — The original's files leave the public repository after the port is verified
The owner made the GitHub repository public and said: "original game files will be removed once we finish game and verify that its ported ok". `original/` stays until the remake is finished and verified against it; then it is removed from the repository. Everything that reads `original/` (tools/regen.sh and the listing it reproduces, the golden stages, the score readers, the catalogue checks, the stand, CI) must by then work without it or be retired; that plan is filed as KOM-311.
Correction (coordinator, 2026-12-01, Hunt 36 KOM-322): the owner's answer covers only "Every push to main". Skipping tracker-only pushes, running on pull requests, and the macOS runner are coordinator choices on KOM-308 (R31), not part of the owner's ruling.

## R63 — 2026-12-01 — The quit advert shows every line; no remaster credit there
Owner answers on KOM-248 (the quit advert, Esc → 1):
1. "Fix it, show all lines": screen 2 of the advert has 8 lines in an 8-row window, so its first line «ПРОГРАМИ:» scrolls off in the original. The remake shows every line, as R57 did for the secretary's report: a departure, not a reproduced fault.
2. "No": the owner's remaster credit (R46, R59) does not appear on the advert screens; it stays in the start notice and the author box.

## R64 — 2026-12-01 — Old score tables: the break is accepted
Hunt 36 KOM-319: after the rename (R60) the score file's first line is `KOMERSANT SCORES 1`, so a table written by an earlier build reads as empty and is set aside as `.bad` at the next save; the original's `.REC` files are untouched. Owner answer: "accept break". The reader does not accept the old first line.

## R65 — 2026-12-01 — The owner's email stays in the public history
Hunt 36 KOM-326: about 100 commits on the public `main` carry the owner's personal email as author or committer. The coordinator offered GitHub's private noreply address for future commits, or rewriting the history. Owner answer: "leave personal email". Nothing is changed or rewritten; agents keep their own `…@commers.local` identities (R20).

## R66 — 2026-12-01 — The phone's typed number in a display row; the exchange's oil line without the comma
The owner, with screenshots after the M4 wave-2 play check:
1. On the phone screen the typed number (R41) "doesnt look nice" right under the dialled entry. Owner chose option A of the design check: a display row inside the keypad box, black background, the typed digits in yellow and the positions not yet typed as dim «·», filling left to right. The keypad box widens as far as the 9-cell number needs.
2. On the exchange screen "no comma after 331, spare spaces": the oil line's text «,  за барель» (copied from the original's «,  за баррель», 0000:323E) becomes « за барель», so it reads like the land line.
Both are departures.

## R67 — 2026-12-01 — A short note when speed or sound is toggled
The owner: "when clicking Tab-Швидкість or Del-Звук, there is no visual indicator of what value you switched into. I know it's not in the game, but can we fix it?" Options offered: the values in the hint line, a highlight in the hint line, or a short message on toggle. Owner answer: "Short message on toggle". Pressing the speed key or the sound key shows a one-line note for about 2 seconds, for example «Звук вимкнено»; nothing else shows the state. It is a departure. Its exact text (catalogue rows), place and timing, and that it costs no game time as the toggles themselves don't: decided by the coordinator on KOM-331 (R31).
R66 addendum (owner, 2026-12-01, on the mock-up): an empty row inside the keypad box between the display row and the keys ("add a line under the number we entering"); the phone window is two rows taller than before. A shaded row above the keypad was tried and reverted by the owner. Owner: "good".
R66 addendum 2 (owner, 2026-12-01): "place the dialpad in the middle of the windows": the keypad box is centred horizontally in the phone window (one more shade cell on the right when the spare width is odd).

## R68 — 2026-12-01 — Ukrainian names in place of the Russian setting (KOM-334)
Owner answers on KOM-334's candidates:
1. The currency «Гробль» becomes «гривня» (forms гривня / гривні / гривень; «…50- і 100-гривневі купюри»).
2. The phone directory: "lets use ukrainian alternatives". The coordinator's list: Сидоренко, Петренко, Іщенко kept; Сидоров → Сидорук, Іванопуло → Іваненко, Надірадзе → Наливайко, Флейшман → Фесенко, Акопян → Ковальчук, Сидарян → Сидорчук, Сидарідзе → Сидоренчук, Саркісян → Савчук, Козлов → Козак, Тарасов → Тарасюк, Лук'янов → Лук'яненко, Сухов → Сушко, Стародубцев → Стародуб, Новодубцев → Новодуб, Столипін → Сковорода, Сухарев → Сухаренко, Здоров → Здоровенко.
3. «Банк Petrov & Co.» → «Банк Petrenko & Co.».
4. The panel date: already Ukrainian (Січ, Понеділок, …); no change.
5. Racehorses: «Штірліц» → «Бандера» (owner's own choice); the other eleven stay.
6. «Перебудова» (a racehorse) stays.
The coordinator presented the lists in items 2 and 3; the owner changed only item 5's name, which the coordinator records as approval of the rest. All are departures (catalogue changes).
R68 correction (owner, 2026-12-01): item 3 is the second bank, «Банк Petrov & Co.» (str_05d0_1290, the title of the lottery-win box, events.md E-lottery), not the player's bank (which is «Банк Шевченко і Партнери», KOM-144). Owner: «Банк Франко і Син».
R66 addendum 3 (owner, 2026-12-01): the two-rows-taller phone window reached the main frame (row 24) and put its shadow on the key bar; owner chose "Move the window up 1 row": the window is drawn one row higher (rows 13–23), inside the main frame, its shadow on row 24, the key bar untouched.

## R69 — 2026-12-02 — Amount prompts can be cancelled
The owner reported twice (the exchange after N, the property screen after a sale key): "I cant cancel it, cant set 0". The original reads the amount with ReadRealInRange(1.0, …) and repeats until it gets 1 or more (KOM-340), so the remake reproduced a fault of the original. The coordinator proposed: 0, an empty Enter or Esc cancels and returns to the screen's key loop, with nothing bought, sold or charged. Owner: "lets fix 335 and 340". A departure.
R68 correction 2 (coordinator, 2026-12-02, from KOM-334): ds_1060 «Здоров» is not a surname but one of the detective box's six greetings (DS:1054…); it stays «Здоров» (a Ukrainian greeting too). The coordinator listed it by mistake.
R68 addendum (owner, 2026-12-02): the greeting ds_1060 «Здоров» becomes «Вітаю».

## R70 — 2026-12-02 — The property screen's rows in one layout
The owner reported the property screen «Ваша Власність» (F4): "prices are not aligned, some has dash, some not". The original draws it the same (visits screens/44: dash on land and oil only, numbers ending on different columns, quantities under «Цена»). The coordinator showed a mock-up: all four rows in one name column with no dash, numbers right-aligned in one column ending together, units after them, heading «Вартість / кількість». Owner answer: the mock-up, with the heading «Ціна / Кількість». A departure (KOM-338).

## R71 — 2026-12-02 — No absolute paths or personal details in the repository
The owner, on a local path in binding.md: "absolute path or any personal details like this is forbidden". The repository (public since R62) holds no absolute paths and no personal details (user names, home folders, e-mail addresses, machine names). Paths are written relative to the repository or with placeholders (`<root>`, `<roles>`, `<scratch>`, `<skills>`, `~`, defined in binding.md). The owner's chosen public credit (R46, R59) is not a personal detail in this sense. Existing tracked files were cleaned on 2026-12-02; the git history is not rewritten (R65).

## R72 — 2026-12-02 — The public history becomes one beta-release commit
The owner asked to clean the public history of security risks and personal details. Options offered: rewrite with citation fixes, rewrite leaving citations stale, squash to one commit, or no rewrite. Owner answer: "squash and say it as beta-release"; e-mail: "Keep the Gmail". The public `main` was replaced by one commit, «Komersant: beta release», tagged `v1.0.0-beta.1`, and force-pushed. The 1801-commit development history is kept privately (a local bundle and the local branch `history-before-beta`); commit IDs cited in tracker/ refer to it.

## R73 — 2026-12-02 — Yes/no prompts say what "no" is
The owner: "in some messages like restaraunt we saying that 1-yes, but not saying how to skip. worth fixing?" In the original any key but 1 (and Y) answers no, but the prompt shows only «[1 - так]». The coordinator proposed «[1 - так, інше - ні]» as the shortest clear wording. Owner: "agree". The three uk strings (the shared tail str_0000_293e and the full questions str_0000_431c and str_05d0_12b8) change to that form; behaviour is unchanged. A departure (KOM-346).
