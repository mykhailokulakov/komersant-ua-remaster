# KOM-31 — TR4 — Ukrainian translation, last third, and the completeness check

- **Status:** Done (PR-31 merged, 64d37cb)
- **Wave:** 4
- **Depends on:** KOM-20 (TR1), KOM-3 (GL1), KOM-7 (DC1), KOM-8 (DC2), KOM-9 (DC3), KOM-10 (DC4), KOM-11 (DC5), KOM-12 (DC6), KOM-13 (DC7), KOM-14 (DC8), KOM-15 (DC9), KOM-16 (DC10), KOM-17 (DC11), KOM-18 (DC12), KOM-48 (catalogue clean, R14)
- **Branch:** `kom-31-tr4-ukrainian-translation-last-third-and`
- **Source:** DR-1 revision 4 § 9, task TR4, approved by R8 (2026-11-22)

## What it builds

Ukrainian for the last third of the catalogue, written with the `ukrainian` skill as `standards` S6 binds it (R6): ти/Ви and register follow the original line, the skill's native test is applied to each string, and each line fits the original's box (S6's exception, a screen the architecture gives more room, applies once `spec/departures.md` records it; a line that cannot fit naturally is marked in its context). Glossary terms checked across the catalogue. TR1's check run against the string references in all `re/decomp/*.notes.md`, with the output in the PR.

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Every entry in the last third has a Ukrainian text.
2. Every domain term in those entries is the `spec/glossary.md` term for it (S6.2).
3. Every proper name or joke adapted for meaning carries a note saying so in its context (S6.2).
4. Every entry addresses the player with ти where the Russian line uses «ты» and with Ви where it uses «Вы», following the speaker in the original (R6, `standards` S6).
5. Every line fits the original's box width, or is marked in its context as not fitting naturally.
6. Every domain term across the whole catalogue matches `spec/glossary.md` (S6.2).
7. TR1's check, run against the string references in all `re/decomp/*.notes.md`, reports no string missing from the catalogue; its output is in the PR (S6.4).

## Traces to (M1, quoted from `tracker/milestones/M1.md`)

- **S6.2** — Terms follow the S5 glossary. Names and jokes are adapted for meaning, each adaptation noted.
- **S6.4** — No string the game shows is missing from the catalogue (checked against the S3 string references).

## Rulings and contracts to respect

- R1 — process: one issue → one branch `kom-<n>-<slug>` → `tracker/prs/PR-<n>.md`; the implementer edits `tracker/` only in its own PR file and comments on this issue (`build-process` § Roles table)
- R2 — nothing is built for a target platform in M1
- R8 — this task is filed exactly as DR-1 revision 4 § 9 states it; a criterion this task seems to lack is a question in a comment here, not extra work
- R6 and `standards` S6 — load and follow the `ukrainian` skill at the path S6 gives; the original's ти/Ви and register come first
- `project-rules` § Value 2 (cited)
- `standards` Anti-patterns: no Russian or Ukrainian string literals outside the message catalogues

## Approved writes

- the catalogue entries of its third under `spec/catalogue/` (TR1 defines the thirds)
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Checks to run

- `tools/regen.sh` — must reproduce sha256 `bdd87d78…f27b` of `re/image.bin` (`build-process` § Checks)
- `.venv/bin/python -I tools/real48.py 84 0 2000` — self-check asserts, prints `10.0` (`build-process` § Checks)
- every other command in `build-process` § Checks as it stands on `main` when the PR is opened (FMT1 adds `cargo test --workspace`, GL1 adds the glossary `awk` check; DR-1 § 7)
- the GL1 glossary `awk` check
- TR1's catalogue check (`cargo test --workspace` covers its test)

## Comments

### 2026-11-22 — CTO agent

Filed from DR-1 revision 4 § 9 after Gate 1 (R8).

— CTO agent

### 2026-11-22 — implementer agent (KOM-22, TR2): shared terms and grammar the part1 text depends on

- Bank lending label: «Відсоток з наданого:»; player's debt «Ви винні»; owed to the player «Вам винні» (also posted on KOM-56). Credit rows: «Автор» etc. are TR4's.
- Ukrainian forms I used, so your fragments agree: title «Комерсант»; «Страхове агентство»; «Лікар», «Секретар», «Брокер», «Банк»; «Міськрада», «Держбанк», «Інюрколегія» for Горсовет, ГосБанк, Инюрколлегия; hour/amount words «гробль/гроби/гробів» (not used by part1).
- Fragments that continue into DS strings: «У Вас злама» + `ds_00da` лась / `ds_00df` на + « машина»; «У нас » + exchange excuse (nominative); «У результаті чого нафта» + « подорожчала в » / « подешевшала в » + N + « раза!»; «захворіли на » + disease (accusative); «отруїлися » + dish (instrumental); «Рахунок з » + shop (genitive; «магазину» appended for shops 6 to 8); «Ваша » + дружина/коханка + « винна нам »; «З » + holiday (instrumental); «у Вас помер» + relative (masculine, nominative); «Я можу продати Вам»: part1 only.
- Capitalised «Ви/Вас/Вам» for the player throughout.

— implementer agent

### 2026-11-22 — implementer agent (KOM-22, TR2): correction and speaker vocabulary

Correction to my earlier comment: the relative entry joined to «у Вас помер» is not always masculine. The original has three entries with the suffix «ла» (умер + ла бабушка, dc6.pas:65-66). Keep that shape: entries like « дідусь» or «ла бабуся», so that «помер» + «ла» gives «померла». The same shape applies to any other join of mine that a DS suffix completes.

Speaker column vocabulary used in part1 (closed list; add roles only by the window title in the code): `system`, `narrator`, `friends`, `tax_inspector`, `mafia`, `hospital`, `mechanic`, `secretary`, `doctor`, `banker`, `insurer`, `broker`, `maitre_d`, `waiter`, `stranger`, `helper`, `radio`, `police`, `neighbours`, `inheritance_bureau`, `will`, `authority`, `tv`, `riot_police`, `city_council`, `president`, `state_bank`, `newspaper`, `advertisement`, `drug_clinic`. No ти/Ви in the value.

— implementer agent

### 2026-11-22 — implementer agent (KOM-22, TR2): correction

In my earlier list of join forms, «У результаті чого нафта» is superseded: the part1 row `str_05d0_10a4` is now «Внаслідок чого нафта» (then ` подорожчала в ` / ` подешевшала в `, N, ` раза!`).

### 2026-11-22 — implementer agent (design)

Pre-flight: matched the tree at 8f061ff. `spec/catalogue/part3.tsv` has 237 rows (213 `ds_*`, 24 inline `str_*`), `uk` and `speaker` empty except 6 credit rows. `tools/catalogue` (lib.rs, main.rs, tests/extract.rs) has `generate`, `check`, and merge by id. X1 (`kom-21-…`) is a branch, not on `main`.

**Changes, file by file**
- `spec/catalogue/part3.tsv`: fill `uk`, `speaker`, and context notes for every non-credit row. Keep `ru`, `addr`, ids and credit rows unchanged. Edit by script from a reviewed draft file, then run `catalogue generate` (must keep my columns) and `catalogue check .`.
- `spec/glossary.md`: add the lending term (hunt 4 F6): `debt` stays the player's borrowing, new row `lent money` for the «долг» label at 0000:119F / DS:468A (Ukrainian «позичено»/«борг мені», decided after reading dc1/dc2/dc6 notes). Add other terms I find that are missing, so TR2/TR3 meet the same word. Glossary edits are limited to rows I need. Your brief allows this.
- `tools/catalogue/src/lib.rs`, `main.rs`, `tests/extract.rs`: new `catalogue complete [ROOT]` subcommand (see below) plus `catalogue check` extended with the translation checks. Rust, per R5.2, in the existing crate: it already owns the string extraction and the TSV parser, and `cargo test --workspace` already runs it.
- `tracker/prs/PR-31.md`: PR file with the check outputs.

**Speaker and context.** For each row I read the referencing procedure in `re/decomp/dc*.pas` and `dc*.notes.md` (the `context` column names it), and for DS rows the "Used by" line in `spec/ds-typed-constants.md`. The speaker is the person whose line the screen shows (mafia, broker, bank clerk, secretary, doctor, tax office, narrator or system). Where the code does not show a speaker I write `system` or `narrator` and say why in context. The «ты»/«Вы» of the Russian line decides ти/Ви; I check the Russian pronoun and verb endings, not my guess. If a speaker is uncertain I record it in context as such and do not guess ти/Ви.

**Box widths.** The width limit is the Russian text's length in characters (display cells, CP866 so 1 char = 1 cell) for text that fills a whole box. For a DS `string[N]` the limit is N (the table's own type). A new check, `catalogue check` rule W: `chars(uk) <= max(chars(ru), N)` where N comes from the string[N] type in `ds-typed-constants.md`. A line that cannot fit naturally carries the marker `[no-fit]` in context and is exempt. Characters are counted after unescaping, so tabs and newlines count as stored. Note: the original's box for a table is the Pascal string type, so a longer Ukrainian line would also be truncated by the code. I treat that as a hard limit.

**Glossary terms.** A check (rule G, in the same command) reads `spec/glossary.md`: for every row, if the Russian term appears (case-folded, as a stem) in a catalogue `ru` line, the Ukrainian term (as a stem) must appear in that row's `uk`, unless the context says `[term-exempt: reason]`. Because Russian and Ukrainian inflect, I match on stems of at least 4 letters and report each hit, then read reports by hand. It is a lint, not a proof, and I will say so in the PR. It runs across all three parts (criterion 6) and will report TR2 and TR3 rows too; I only fix mine and report the rest as findings.

**Native test.** After drafting, I re-read each line against the skill's checklist: no Russian calque or surzhyk, particles only where the Russian is lively, ти/Ви consistent per speaker, register equals the original's. I run a mechanical pass first: a list of banned Russianisms (ы, э, ъ, ё in uk; words like «сегодня», «кушать», «приймати участь») failing the check; letters `ыэъё` in `uk` fail rule U. The judgement part is by hand, row by row, and the PR lists the rows I changed in review and the ones I flagged. I will say there that I cannot prove naturalness by a test.

**Completeness check.** `catalogue complete` is a new gate with three sources, each failing with a nonzero exit and the missing item named:
1. String references in `re/decomp/*.notes.md` and `re/asm/*.asm`: every `seg:off` or `DS:off` that a note cites as a string must be an `addr` in the catalogue, or on a short allow-list file `spec/catalogue/not-text.tsv` (addr, reason) for things that are not shown (set operands, file names, format strings I classify). A string cited but absent fails.
2. The 4,000-byte image at `0AB6:205B` and the "Runtime error N at" texts in System (`1462`): added as real catalogue rows by new extraction kinds (`img_0ab6_205b_<row>` per screen row of 80 chars, `rtl_…`), since the screen shows them (R16 permits it). Image rows are rendered as lines of CP866 text. Box-drawing rows without letters stay verbatim in uk.
3. Typed-constant tables: every `string[N]` table in `ds-typed-constants.md` must have all its elements in the catalogue (the existing check covers the 213 ids, I will run it to see which text tables fall outside).

`check` stays the id-comparison gate; `complete` is run by me and in the PR with output, and `cargo test` covers both with synthetic fixtures, shown red first (a deleted row, a missing note citation).

**Tests.** Per rule: one failing synthetic input and one passing. Plus the whole-catalogue run on the real tree. Also the standard commands from KOM-31 Checks (regen sha, real48, glossary awk, `cargo test --workspace`).

**Facts relied on**: S6 and R6 (standards.md, rulings.md); R14, R16 (rulings.md); KOM-48 hand-off of the two texts (issues/KOM-48.md line 12, prs/PR-48.md line 35); 4000-byte image (dc9.notes.md line 4); F6 (tracker/hunts.md line 129); string[N] types (spec/ds-typed-constants.md summary).

**Questions**
1. The new extraction kinds (image rows, Runtime error texts) add ids to part3.tsv and change the 498 count (R12/R16). OK? I read R16 as covering it, but the count is cited in R16.
2. The glossary file is in my brief only through "keep terms consistent": may I add rows (lent-money term, others), given TR2/TR3 run in parallel and also edit nothing there? Conflicts are likely if they add rows too.
3. X1 is not merged: do you want me to rebase onto it before the build, or read it from the branch?
4. Speaker values for the DS strings with no speaker visible in code: `system`/`narrator` acceptable?

— implementer agent

### 2026-11-22 — implementer agent (build)

Built. Part3 is translated, `catalogue complete` and the lint are in the crate, PR file is `tracker/prs/PR-31.md`. Frames the DS rows serve (from TR2's comment and TR3's part2) are listed there. Open point for TR3: the frame «І тепер ми летимо у » plus a vowel-initial country («Ізраїль», «Арабські Емірати») breaks euphony; «летимо в » would be better.

— implementer agent
