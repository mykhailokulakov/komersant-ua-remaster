# Engineering standards

Read section by section. The book rule files below are bound **verbatim** as standards. Where they
disagree, the primary wins.

Books dir: `<skills>/agent-rules-books/books/`

| role in this project | book | file |
|---|---|---|
| **primary**: layers, boundaries, dependency rule | Clean Architecture, R. C. Martin | `clean-architecture/clean-architecture.mini.md` |
| everyday code: names, functions, tests | Clean Code, R. C. Martin | `clean-code/clean-code.mini.md` |
| domain language, bounded contexts | DDD Distilled, V. Vernon | `domain-driven-design-distilled/domain-driven-design-distilled.nano.md` |

A Philosophy of Software Design is **not** bound. The books' own compatibility matrix marks it as
overlapping Clean Code, and the owner named Clean Code.

## S1 · Layers (Clean Architecture)

Dependencies point inward only:

1. **Domain** (entities, value objects, game rules): players, money, land, goods, market, bank,
   stock exchange, events, calendar. Pure. No I/O, no text, no randomness source, no clock.
2. **Use cases** (application actions: start game, take a turn, buy goods, take a loan, …).
   They orchestrate the domain and own the **ports** they need: `RandomSource`, `Presenter`/UI
   output, `PlayerInput`, `HighScoreRepository`, `Messages` (localized text lookup).
3. **Adapters**: terminal UI, the Ukrainian (and Russian) message catalogues, file storage for high
   scores, the original-compatible random generator, and the CP866 `.REC` reader.
4. **Composition root** (`main`): the only place where concrete adapters are built and wired.

Domain and use cases emit **message ids with parameters**, never sentences. The text lives in the
catalogue for each language.

## S2 · Faithfulness

- Every domain rule carries a trace comment `// orig: <seg:off>` to the routine it reproduces.
- Numeric behaviour uses the original's semantics where they matter (Real48 rounding, `Random`
  sequence) and the spec says which ones matter. Each such case has a test with the expected value
  derived from the original.
- The original's random generator is reproduced behind `RandomSource`, so a seeded game can be
  replayed against a DOSBox recording.

## S3 · Code (Clean Code)

Small functions at one level of abstraction. Intention-revealing names in the glossary's terms. No flag
arguments. Command/query separation. Comments only for rationale and `orig:` traces.

## S4 · Tests

- Domain and use cases are tested without a terminal, files or real randomness, using fakes for
  the ports.
- **Golden scenarios**: recorded sessions of the original (inputs plus seed plus expected outputs)
  replayed against the use cases.
- Each acceptance criterion has at least one test that can fail.
- Reverse-engineering tools have self-checks (asserts or tests) for every decoder.
- Every test fake or stub rejects any input it is given, and any value it is scripted to return, that the
  real component cannot accept or produce (wrong range, wrong method, impossible value, extra or unused
  entries). Each such check has a test showing it rejecting, and reviewers check every new or changed
  fake against it (R28).

## S5 · Reverse-engineering artefacts

- `re/` holds derived, reproducible output (`tools/regen.sh`). Hand-written analysis lives in
  `re/decomp/` and `spec/`, never in generated files.
- Every spec statement cites `seg:off`. Uncertain statements are in an **Open questions** list.
- **Address notation (R13):** code `SSSS:OOOO` (uppercase hex, 4+4 digits, e.g. `0DB6:1E5A`); data `DS:OOOO` (e.g. `DS:469E`);
  a linear image offset only in parentheses with a marker, e.g. `(lin 0F9BA)`. No other form.
- **Cross-check (R17):** a PR that states a fact about an address, routine, table or term greps it across the merged
  files (`re/globals.tsv`, `re/symbols.tsv`, `re/decomp/`, `spec/`, glossary, catalogue) and settles each disagreement
  against the listing, or lists it in the PR as an open conflict. Lenses check that this was done.

## S6 · Translation

- Catalogue entries are keyed by stable ids and carry: id, source address, Russian text, Ukrainian
  text, and context/notes. One term per concept, from the glossary.
- Proper names and cultural jokes are translated for meaning and tone, not word for word. Each
  adaptation is noted.
- Copyright and credit lines are never altered, with one owner exception: the city name in the Ukrainian credits reads «КИЇВ» / «Kyiv» (R32). The translation credit is added beside them.
- **Natural Ukrainian (R6).** Translators load and follow the `ukrainian` skill
  (`<skills>/synced/cb815cb0-f4cb-4660-b20e-d3770e82fa0b_011eb12d-a2c1-454a-82f1-d838cf113c31/ukrainian/SKILL.md`):
  native phrasing, particles and warmth (ну, ж, таки, ось), no Russian calques or surzhyk, and its
  "native test" applied to each string. Where it conflicts with faithfulness, the original decides:
  - **ти/Ви follows the speaker in the original.** Institutions (bank, broker, secretary, doctor, tax
    office, insurer) address the player as **Ви**; mafia, friends and street characters use **ти**
    wherever the Russian has «ты».
  - **Register follows the original line.** Casual shortcuts (шо, сьодні) and strong slang go only where
    the Russian line is itself slangy or joking. Neutral system text (menus, prompts, errors) stays plain
    and short, without filler.
  - Screen width still applies: a line must fit the original's on-screen box, unless the architecture
    gives that screen more room.

## Anti-patterns

- Domain code that formats text, reads keys, touches files or calls a global random function.
- A `utils`/`common`/`helpers` dumping ground.
- God object `Game` holding every rule. Split by capability (bank, market, exchange, estate,
  events).
- Porting the Pascal line by line into the new language (globals, goto-style flow). The spec is
  the source, not the listing.
- Silently "fixing" an original rule.
- Russian or Ukrainian string literals outside the message catalogues.
