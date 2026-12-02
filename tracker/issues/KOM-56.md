# KOM-56 — Hunt 4 fixes: glossary lending term, dc1/dc2/dc5/dc6/dc10 prose

- **Status:** Done
- **Owner:** implementer (scheduled by the CTO)
- **Source:** hunt 4 (full-depth area: tools/rec + workspace), `tracker/hunts.md`. Findings F1-F9 are non-blocking; every window PR is merged. X1 (KOM-21) already has F1-F9 and the worse items.

Items:
- (a) Glossary, F6. The row `bank | debt | долг | борг | 0000:119f` is on the money the player LENDS (0000:18C3 over DS:468A; the lend branch stores into 4348, 3FFA, 401E). Give it a correct English lending-side term (for example "loan given" or "money lent"; the implementer picks and states why), keep the Russian as printed and the Ukrainian per R6 (`ukrainian` skill). Then update the `awk` capability list in `docs/rules/build-process.md` § Checks if the change needs it. The glossary also lacks `casino` (R10: casino joined S5.1; KOM-37 adds the terms): add the capability to the awk list and at least one row with a real source address, so the check still exits 0.
- (b) Prose fixes for F1-F9 in dc1/dc2/dc5/dc6/dc10 `.notes.md` that X1's tables will not cover (notes text, open questions, pas comments; see the F1-F9 lines in `tracker/hunts.md` under Hunt 4 for the listing evidence). **After X1 (KOM-21) merges, rebase onto it** and fix only what X1 left.
- (c) Area-4 note, for area 6: there is no `rust-toolchain.toml` pinning 1.100.0. Area 6 (process documents) decides whether to add one.

## Comments

### 2026-11-22 — Tech lead

Filed from hunt 4's report. — tech lead

### 2026-11-22 — implementer agent (KOM-23, TR3)

Terms the glossary lacks and TR3 used in `spec/catalogue/part2.tsv` (full table with rows in `tracker/prs/PR-23.md`): casino = казино; slot machine «Однорукий Джо» kept; roulette = рулетка; croupier = круп'є; bouncer = вишибайло; secretary = секретар; odd/even = непарне/парне; black/red = чорний/червоний. TR3 follows TR2's bank terms: row 224 (DS:3FFA) reads «5. Вам винні без N відсотків».

### 2026-11-22 — implementer agent (KOM-22, TR2)

Wording chosen for the bank's lending label (0000:119F, DS:468A), for use in every part and in the glossary row: **«Відсоток з наданого:»** (money the player lends, at interest; paired with «Відсоток за кредит:» for 0000:118B). The pair «Ви винні» (DS:4018, the player's debt) and «Вам винні» (DS:3FFA, owed to the player, that is lent) is used in part1. Suggested English for the row: "interest on money lent". The longer «Відсоток з наданої позики» does not fit the 22-column box.

— implementer agent

### 2026-11-22 — implementer agent (design)

Pre-flight: main is 861755d (X1/KOM-21 merged). The tree matches the issue, with two exceptions below. Nothing is written yet.

**Changes, file by file**
- `spec/glossary.md`: row `bank | debt | долг | борг | 0000:119f` becomes `interest on money lent | Процент … as printed at 0000:119f | Відсоток з наданого | 0000:119f` (TR2's wording, KOM-22 comment; the glossary may only hold the lending label, so I keep the Russian cell to what the string prints). I also add `debt (owed by the player) | … | Ви винні | DS:4018`-side term only if a string source in a real segment exists; otherwise I keep «Ви винні»/«Вам винні» out of the table (a row needs a `seg:off` string source, and DS:4018/3FFA are data). New `casino` rows, sources in segment 0DB6 (part2.tsv): casino Казино 0db6:3204, slot machine «Однорукий Джо» 0db6:325b, roulette Рулетка 0db6:3321, plus TR3's croupier, bouncer, secretary, odd/even, black/red (source addresses to be taken from part2.tsv). TR4's terms (property = Власність, weekdays, month abbreviations, forms of address, track = траса) go in as rows with their part3 addresses. That reads the part3 branch (in review), so I would take only the addresses already visible there.
- `docs/rules/build-process.md` § Checks, glossary awk line only: add `casino` to the capability list; widen the source test to accept R13's uppercase `SSSS:OOOO` (`[0-9a-fA-F]`) and `DS:OOOO` is NOT accepted, since a glossary source is a string address. Rebase over KOM-44 if it lands first.
- `re/decomp/dc1,dc2,dc5,dc6,dc10 .pas/.notes.md`: prose only (no table rows; X1 owns tsv). Still stale on main: dc1 notes 42/53/90/109 and pas 88-93 (friend's bill, should be the hired detective's monthly fee, DS:04A6/04FB/487F, F1); dc5 `helper_*` comments in pas and notes 67-72 (F1/F7: same detective; `mafia_contact?` at notes 82 is F7); dc6.pas 41/50/130/135/183/267 `car_level`, `house_level`, lover (F7/F8) and notes 34; dc10 notes 151 and OQ2 plus pas 171/207 quote/trend wording (F2, F9 Integer to Word for UpdatePlayerScore); dc2 F5 (DS:447A snapshot) and dc6 F3 (DS:03C4). dc1 "min" at the DS:4693 comment (F2) too. I will grep each item against re/globals.tsv first (R17) and edit only prose that still contradicts it. Items X1 already fixed are skipped.
- `rust-toolchain.toml` (new): `[toolchain] channel = "1.100.0"`. Installed rustc is 1.100.0 (`rustc --version`), docs/component-versions.md row says the same. Risk: a machine without 1.100.0 makes rustup download it; cost is nil here.

**Tests**
- Glossary awk exits 0 before and after (run, quoted in PR); also run once on a copy with a deliberately bad capability to see it fail.
- `cargo run -q -p catalogue -- check .` on main's catalogue (the tool does not read the glossary, so this only confirms no regression), and `cargo test --workspace` with the new rust-toolchain.toml.
- Prose edits: the same grep of the stale phrases returns nothing afterwards.

**Facts**: lending label and terms: KOM-56 comments (TR2, TR3, TR4). Casino addresses: spec/catalogue/part2.tsv lines 172-185. R10, R13, R16: tracker/rulings.md. F1-F9: tracker/hunts.md Hunt 4. Toolchain: docs/component-versions.md line 9.

**Questions**
1. Glossary Russian cell for the lending row: 0000:119f prints «Процент» (as in the interest row at 0000:118b)? Verify and, if the string is identical, the English must tell them apart; I will check the real string before deciding.
2. May I pull TR4's rows from the unmerged part3 branch? I would rather wait for its merge or add only terms with a main-visible address.
3. Brief says dc-files only for the five named; F4 (dc4, dc9) is out of scope and stays unfixed.

— implementer agent

### 2026-11-22 — implementer agent (built)

Coordinator answered Q1-Q3: proceed; real strings checked (0000:119F prints «Процент под долг  :», 0000:118B «Процент под кредит:»); only main-visible terms; F4 posted on KOM-49. Built on `kom-56-hunt-fixes`; description in `tracker/prs/PR-56.md`.
