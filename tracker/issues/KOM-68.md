# KOM-68 — Follow-up to PR-56: non-blocking review items and R17 conflicts

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-56 review rounds 1 to 3 (`tracker/prs/PR-56.md`). All items non-blocking.

Items:
- R17 open conflicts left by KOM-56 (X1 owns `re/globals.tsv`):
  - `re/globals.tsv` line 2 (header), and the rows DS:4000 and DS:401E (evidence cells) cite "the glossary debt row", which no longer exists (the glossary has `interest on money lent`, `you owe`, `owed to you`). The facts they state are right; re-cite.
  - `re/decomp/dc12.notes.md` line 117 cites the glossary term "debt" (the glossary still has "remaining debt" and "small debt"); decide whether it needs changing.
- Not the same as KOM-67's dc10 list (dc10.globals.tsv, dc10.notes 134/137/151, dc10.pas): PR-56 only closed dc10.notes OQ1 (line 150). Coordinate with KOM-67 on `dc10.notes.md` 150.
- dc1: `LandPriceDrift` for 0DB6:12F1 in `dc1.pas` 218 and `dc1.notes.md` 68, 87, against `U0DB6.UpdateMarketPrices` in `re/symbols.tsv`. `dc1.notes.md` line 14 says `.pas` and `.globals.tsv` use the same names; they do not (`friend_debt_due`, `friend_debt_active`, `cash_snapshot`, `friend_name` remain in `dc1.globals.tsv`). dc1 OQ7 (hired detective) is answered but still listed. `dc1.globals.tsv` row DS:3FFA cites 0DB6:1C00 and 0DB6:5080 as print sites; the print is at 0DB6:514A (linear 12CAA).
- dc5: `house_value?` still written in `dc5.pas` 268-269 and `dc5.notes.md` 74, 83 (settled in globals.tsv DS:44C8); `house_rooms?` keeps its `?` (pas 186-188, 270; notes 63, 74) and Q8 is answered but still listed; bare linear offsets (R13 wants `(lin XXXXX)`) in `dc5.pas` 310, 318, 319, 342, 348, 349, 363 and `dc5.notes.md` 234.
- dc6: `dc6.notes.md` 103 still calls DS:44D4 `oil_price` and `player_wealth[p]` (globals: `oil_price_bc`).
- `spec/catalogue/part1.tsv`: the detective's lines (rows 9 and 170-175) carry the speaker `helper`; change to the detective.
- Glossary: the note "the ти/Ви choice ... does not arise here" is untrue for the rows «Ви винні» and «Вам винні»; "Ukrainian wording is TR2's" attaches to three terms; new bank Ukrainian cells are capitalised against lowercase neighbours; the casino rows sit after intro/credits (capability list puts casino between races and taxes); red and even cite menu strings 0DB6:3329 and 0DB6:3352 where standalone strings exist (0DB6:343D, 0DB6:3453). Glossary row `remaining debt` (0db6:4742) labels the player's shortfall; check it against the lending/borrowing wording.
- `docs/component-versions.md` Rust row does not name `rust-toolchain.toml`, where the pin now lives.
- Fragile lint (link KOM-65, which may own it): main's `catalogue complete` check (`the_real_catalogue_is_complete_and_part3_is_translated`) failed on an English apostrophe in "player's" in `dc1.notes.md`, so the quote scan treats apostrophes in English prose as quote marks. Make the scan ignore apostrophes inside words. **Done in KOM-73 F1** (`fragments` ignores apostrophes inside words; test in `quoted_text_missing_from_the_catalogue_is_reported_unless_allowed`).
- Nits: trailing `{ addr }` comment columns shifted by the renames in `dc1.pas` 86-98, 107, `dc5.pas` 206-365, `dc6.pas` 413-483; prose inside a code span in `dc6.notes.md` (`player_car` cell); the awk `tolower($6)` also accepts mixed-case sources (R13 wants uppercase; harmless); `dc10.notes.md` OQ2 writes "jae at lin 0FABD" instead of `(lin 0FABD)`; the KOM-56 design comment says "with two exceptions below" with none following; PR-56's description merges "what changed" and "why" and has no issue link (conventions §12).
