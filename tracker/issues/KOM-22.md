# KOM-22 — TR2 — Ukrainian translation, first third, and the credits block

- **Status:** Done (PR-22, merged 5736961)
- **Wave:** 3
- **Depends on:** KOM-20 (TR1, Done), KOM-3 (GL1), KOM-48
- **Branch:** `kom-22-tr2-ukrainian-translation-first-third-and`
- **Source:** DR-1 revision 4 § 9, task TR2, approved by R8 (2026-11-22)

## What it builds

Ukrainian for the first third of the catalogue, written with the `ukrainian` skill as `standards` S6 binds it (R6): ти/Ви and register follow the original line, the skill's native test is applied to each string, and each line fits the original's box (S6's exception, a screen the architecture gives more room, applies once `spec/departures.md` records it; a line that cannot fit naturally is marked in its context). Credits block kept unchanged, translation credit added beside it, adaptations noted.

### Test cases (DR-1's text sharpened; no criterion added or dropped)

1. Every entry in the first third has a Ukrainian text.
2. Every domain term in those entries is the `spec/glossary.md` term for it (S6.2).
3. Every proper name or joke adapted for meaning carries a note saying so in its context (S6.2).
4. Every entry addresses the player with ти where the Russian line uses «ты» and with Ви where it uses «Вы», following the speaker in the original (R6, `standards` S6).
5. Every line fits the original's box width, or is marked in its context as not fitting naturally.
6. "(c) 1991, Rada Ltd.", "Commersant V1.0" and the Kyiv contact line are byte-for-byte the original's text in the catalogue, and a translation credit entry sits beside them (S6.3).

## Traces to (M1, quoted from `tracker/milestones/M1.md`)

- **S6.2** — Terms follow the S5 glossary. Names and jokes are adapted for meaning, each adaptation noted.
- **S6.3** — "(c) 1991, Rada Ltd.", "Commersant V1.0" and the Kyiv contact line are kept unchanged, and a translation credit is added beside them.

## Rulings and contracts to respect

- R1 — process: one issue → one branch `kom-<n>-<slug>` → `tracker/prs/PR-<n>.md`; the implementer edits `tracker/` only in its own PR file and comments on this issue (`build-process` § Roles table)
- R2 — nothing is built for a target platform in M1
- R8 — this task is filed exactly as DR-1 revision 4 § 9 states it; a criterion this task seems to lack is a question in a comment here, not extra work
- R6 and `standards` S6 — load and follow the `ukrainian` skill at the path S6 gives; the original's ти/Ви and register come first
- `project-rules` § Value 2 (cited)
- `standards` Anti-patterns: no Russian or Ukrainian string literals outside the message catalogues
- `project-rules` § Value 2 (credit kept)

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

**Pre-flight: matches the tree, with three mismatches (Q1-Q3).** part1.tsv has 237 rows, all with empty `uk` and `speaker`; the only verbatim `uk` rows are `ds_*` credit rows, all in part3 (`spec/catalogue/part3.tsv`).

**What I change.** Only `spec/catalogue/part1.tsv` (the `uk`, `context`, `speaker` columns) and `tracker/prs/PR-22.md`. No other file. Every edit goes through a script that rewrites those columns by id and is followed by `catalogue generate` (merge by id, `tools/catalogue/src/lib.rs:634`), so `id`, `addr` and `ru` are never touched. Scripts stay uncommitted (R11 D4); commands and output go in the PR file.

**Speaker and context.** I read each procedure's `re/decomp/dc*.pas` and `.notes.md` (MAIN 0000:0000-5ABA are dc1-dc4; U05D0 are dc5-dc7) and the `re/asm` listing around each string. The speaker is the on-screen window title or caller: Банк, Брокер, Секретарь, Доктор, Метрдотель, Друзья, Полиция, Мафия, Налоговая and so on, or "system" for menus, prompts and errors. I write it to `speaker`. ти or Ви comes from the Russian («ты»/«вы»/«Вам»), and only then from the speaker (R6, S6). Money direction: DS:468A and 0000:119F «долг» is money the player lends. DS:3FFA is money owed to the player (Вам должны), and DS:4018 is the player's debt (Вы должны). Both are in `re/globals.tsv` on branch kom-21 (rows 3FFA and 401E, hunt 4 F6). Fragments such as « раза до » and « денька.» are joined with their neighbours in the listing so that grammar, case and number agree.

**Box width.** Width = the box from the `DrawWindow(x1, y1, x2, y2)` or `Window` call in the same procedure, or the 80-column row for bare `GotoXY`/`Write` text. The limit for a line is the inner width (x2 - x1 - 1), minus the column where the text starts when the listing shows it. A script (uncommitted) reads those calls, then compares `len(uk)` with `len(ru)` and with the box. A line over the box gets "(does not fit naturally: N>M)" in its context, but only after I have tried to shorten it. Fixed-width table strings (columns, `-комнатный        `) keep the original padding length.

**Glossary.** A script (uncommitted) matches each glossary Russian cell as a substring of the `ru` column of the rows I translate, and checks that the glossary Ukrainian cell, in an inflected form, appears in `uk`. Misses are reviewed by hand. The GL1 `awk` check is also run. «долг» in the bank is translated as lent money, not as debt, per F6. «гробль» stays, as the glossary says. Terms for TR3 and TR4 that are not in the glossary go in a comment on KOM-23 and KOM-31 for a joint decision (I edit only part1.tsv), and I add a PR-file section "terms to add" for KOM-56, since I do not edit the glossary.

**Native-test review.** Each string goes through four checks after drafting. 1) Would a native screenshot it as AI? 2) Particles such as ну/ж/таки/ось only where the Russian is chatty. 3) No calque and no surzhyk. 4) Right ти/Ви and register. System text stays short and plain. A second pass reads the whole file aloud, grouped by speaker, to catch inconsistent terms and ти/Ви flips inside one screen. Mafia and street slang is kept only where the Russian is slangy.

**Tests.** `catalogue generate` and `catalogue check .` (PATH with rustup) after `tools/regen.sh`; `cargo test --workspace`; the GL1 `awk` check; a script asserting that every row has a `uk` and every row of the 5 criteria is met (width, ти/Ви by regex over `ru` and `uk`, adaptation notes). Mutation check: a deliberately over-width line and a wrong «Вы» to «ти» pair must be reported by my script before it counts.

**Facts.** The credit rows and the label «Автор» are in part3: `ds_0354` is "credit screen label, translated". The inline credit strings in part1 are `str_0000_5a14` "(c) 1991, Rada Ltd." and `str_0000_5a28` " *** Commersant V1.0  ***   Kiev, tel. 443-01-54 " (one string). Their `uk` will be set equal to `ru`, byte for byte (Value 2).

**Questions.**
- Q1. The "Kyiv contact line" (criterion 6) is `str_0000_5a28`, in part1, but the DS credit block (`ds_0108`, `ds_037a`, `ds_038d`, the label `ds_0354`) and `str_0db6_6014` are in part3, which is KOM-31's. I will do only the part1 credit rows and leave the rest to TR4. Confirm.
- Q2. "A translation credit entry sits beside them" needs a new row. `merge` would drop a hand-added id as "removed". I propose a row with a made-up id such as `tr_credit` only if the owner or KOM-57 gives the catalogue a place for it. Otherwise I put the credit text in the PR file. Which one?
- Q3. «Commersant V1.0 ... Kiev» and the glossary's "Kyiv": the original spells Kiev and the line stays verbatim. Noted only.
- Q4. Glossary rows `debt` (0000:119F) and `bill`/`account` are both «рахунок»; for the bank's «долг» label I use «Борг, що Ви надали» wording per F6 (money lent), until KOM-56 fixes the row. Confirm the wording or give a preferred one.

Stopping here until the owner session says to proceed.

— implementer agent

### 2026-11-22 — implementer agent (owner-session answers, recorded)

Answers relayed by the coordinator before the build, recorded here per review QUAL 4:
- Q1: in part1 translate only part1. `str_0000_5a14` and `str_0000_5a28` stay verbatim (uk = ru); the rest of the credit block, including «Автор», is TR4's (part3).
- Q2: no translation-credit row; the catalogue holds the original's strings only and merge-by-id would drop one. The credit wording goes in PR-22.md under "For the remake's own messages" (R16, no ruling needed).
- Q4: the meaning is fixed (money the player lends, at interest); the wording is the translator's, one choice in every part, posted on KOM-56. Chosen: «Відсоток з наданого:».

— implementer agent
