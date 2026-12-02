# KOM-23 — TR3 — Ukrainian translation, second third

- **Status:** Done (PR-23 merged)
- **Wave:** 3
- **Depends on:** KOM-20 (TR1, Done), KOM-3 (GL1), KOM-48
- **Branch:** `kom-23-tr3-ukrainian-translation-second-third`
- **Source:** DR-1 revision 4 § 9, task TR3, approved by R8 (2026-11-22)

## What it builds

Ukrainian for the second third of the catalogue, written with the `ukrainian` skill as `standards` S6 binds it (R6): ти/Ви and register follow the original line, the skill's native test is applied to each string, and each line fits the original's box (S6's exception, a screen the architecture gives more room, applies once `spec/departures.md` records it; a line that cannot fit naturally is marked in its context).

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Every entry in the second third has a Ukrainian text.
2. Every domain term in those entries is the `spec/glossary.md` term for it (S6.2).
3. Every proper name or joke adapted for meaning carries a note saying so in its context (S6.2).
4. Every entry addresses the player with ти where the Russian line uses «ты» and with Ви where it uses «Вы», following the speaker in the original (R6, `standards` S6).
5. Every line fits the original's box width, or is marked in its context as not fitting naturally.

## Traces to (M1, quoted from `tracker/milestones/M1.md`)

- **S6.2** — Terms follow the S5 glossary. Names and jokes are adapted for meaning, each adaptation noted.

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

### 2026-11-22 — implementer agent (design)

**Pre-flight:** matches the tree. `tools/regen.sh` reproduces `bdd87d78…f27b`; `catalogue check .` prints `catalogue ok: 711 entries`. `spec/catalogue/part2.tsv` has 237 rows (header excluded): 30 procedures, 68 of them in `U05D0.proc_19ce`; the `uk` and `speaker` columns are all empty (TR1 did not fill the speaker, so I do), and the credit row at the end is verbatim.

**Changes (one file):** `spec/catalogue/part2.tsv`, `uk` and `speaker` filled, `context` extended with notes (adaptations, "does not fit naturally"). Nothing else is edited; `ru`, `addr`, `id` and the credit rows are untouched. No glossary edit; a missing recurring term goes to a comment here.

**How I establish speaker and context:** per procedure, read `re/decomp/dc*.pas` and `dc*.notes.md` (found by `/usr/bin/grep -a` on the string's address), and the `re/asm` listing after `tools/regen.sh`. The Msg/title argument and the surrounding calls say who talks (a title string like «Мафія», «Дедушка», «Почтальон» is the speaker of the following lines), whether the line is a title, a prompt, or a fragment joined to a number («Сгорело » + N + « баррл. нефти»). Fragments are translated so the joined sentence is correct Ukrainian (case after the number: 1/2–4/5+, noted in context). The speaker column holds the institution or character; ти/Ви follows it and the Russian «ты»/«Вы». Where the speaker cannot be settled from the code, I write the best reading in context marked `?` and raise it here.

**Box widths:** the original box is read from the code (window/frame coordinates and `GotoXY`/`Write` positions in the same `dc*.pas` or listing). I record per line the available width, then a script (uncommitted, command and output quoted in the PR file, R11 D4) computes `len(uk)` in characters against the width, or against `len(ru)` when no box is found (the Russian text is then the limit). Lines over the limit are shortened, else marked in context as not fitting naturally. A line that has no box (e.g. scrolling messages) is noted as such.

**Glossary check:** a script extracts every Russian cell of `spec/glossary.md` that is a substring of a part2 `ru`, and asserts the glossary's Ukrainian term (allowing case/number inflection, stem match) appears in that row's `uk`; mismatches are reviewed by hand. Reverse direction: I read the rows for domain words that have no glossary row and list them here instead of inventing terms. Plus `catalogue generate`, `catalogue check .`, `cargo test --workspace`, and the glossary `awk` check.

**Native test:** two passes. Writing pass with the skill (read in full, S6 path) in mind; then a review pass over every row alone, asking the skill's question: would a Ukrainian screenshot it as AI-generated? Checks: no Russian calques or surzhyk (e.g. «приймати участь», «слідуючий», «відповідно до»), particles only where the Russian is chatty, plain short system text, ти/Ви consistency per speaker, Ukrainian quotes/punctuation. Mafia and street speakers are slangy only where the Russian is. Self-review is recorded in the PR file as a table of rows changed in the second pass.

**Facts and sources:**
- Bank «долг» (0000:119F, DS:468A) is money the PLAYER LENDS (hunt 4 F6). In `kom-21-x1-merged-globals-table-and-final:re/globals.tsv`: DS:3FFA `debt_total` is owed TO the player (listing 0000:1779 prints «Вам должны»); DS:4018/401E `credit_total` is owed BY the player (0000:1751 prints «Вы должны»). The glossary rows `credit`/`debt` are used as-is; the wording makes the direction explicit: «Вам винні» for the 3FFA line, «Ви винні» for 4018. That branch is not merged to `main`; I read it with `git show`, I do not copy it.
- S6, R6, R14 (`docs/rules/standards.md`, `tracker/rulings.md`); S5 R13 address notation in any context note (`SSSS:OOOO`, `DS:OOOO`).
- Catalogue merges by id and keeps hand-edited columns (KOM-48, `tools/catalogue/src/lib.rs`), so TR2/TR4 parallel work in other parts does not conflict.

**Questions:** (1) The speaker column is empty everywhere, so TR1 did not meet DR-1 §9 TR1 ("records the speaker"); I fill part2's, and TR2/TR4 must do the same for theirs. (2) Real box widths exist only where the code draws them; I assume the Russian line length as the limit elsewhere. Say if you want a different rule. (3) Glossary terms for casino and a few events are still missing (KOM-37); I'll list the rows concerned rather than coin terms.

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

— implementer agent
