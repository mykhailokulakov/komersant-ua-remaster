# Project rules

## What this project is

A faithful remake of **"Коммерсантъ" (Commersant V1.0)**, © 1991 Rada Ltd., Kyiv: a Turbo Pascal 5
text-mode business game for up to 5 players. The remake runs natively on modern platforms and its
UI is in **Ukrainian**. The original is in `original/` and is never modified.

## Values

These decide the calls that no rule covers. Roles cite this section and do not restate it.

1. **Faithful to the original.** Rules, numbers, probabilities and the order of events match the
   original. Every game rule in the remake traces to an address in the original
   (`seg:off`) or to an observed run of it. A deliberate difference is an owner ruling, never a
   silent improvement. **R7 allows one class of difference in advance:** behaviour that exists only
   because of 1991 technical limits (e.g. game speed tied to the real clock, seeding from the clock,
   CP866, fixed 80x25 boxes, Real48 quirks that do not change outcomes) may be remade, **if the core
   gameplay does not change**. Each such difference is listed in `spec/departures.md` with the
   original's behaviour (`seg:off`), the remake's behaviour, and why the core gameplay is unchanged.
2. **Credit is kept.** "(c) 1991, Rada Ltd." and the original authors' credits stay visible in the
   remake, and the translation is credited separately. The original says it is non-commercial and
   free to copy, so the remake stays non-commercial.
3. **Business policy is independent of details.** Game rules (the domain) know nothing about
   the terminal, files, the clock, randomness sources or the UI language. They depend inward only
   (Clean Architecture, bound in `standards`).
4. **Readable over clever.** Code is written for local reasoning, with one term per concept
   (Clean Code). The domain uses the glossary's terms in code, spec and tracker alike.
5. **Evidence over belief.** A claim about the original is backed by a listing address or a
   recorded run in the `stand`. "Probably" is written as an Open question, never as a rule.
6. **Smallest working core first.** Each stage runs and is checked before the next one is
   planned. Nothing is built for target platforms until the owner opens that milestone.

## Scope of Milestone 1

Reverse engineering, the behaviour specification, the Ukrainian translation catalogue, and the
architecture of the remake. **No final build for any target platform** (owner request, 2026-11-22).
