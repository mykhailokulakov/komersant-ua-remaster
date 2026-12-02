# KOM-66 — Follow-up to PR-49: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-49 review rounds 1 and 2 (`tracker/prs/PR-49.md`). All items non-blocking.

Items:
- class (c) leftovers: `PR-49.md` line 11 still says "H:MM:SS" (the change writes HH:MM:SS); its "What changed" omits `re/decomp/dc4.calls.tsv` and still says the files "now agree with the merged re/globals.tsv" for every row.
- dc7.globals.tsv row DS:44D4 ("Meaning of BC unresolved (Open question 4)") and dc7.notes.md OQ4 still call BC open; dc3 and dc4 now give BC = Sqr(Ln(net worth)/3) (0DB6:1CBD). Close OQ4 the same way.
- Owner for the open conflicts the PR listed but no issue holds: dc1.globals.tsv:20-21 and dc1.notes.md:107 (3FFA/4018 direction; dc1.notes.md:107 is prose and may fall under KOM-56 item (b)); dc5 `oil_base_price?`, `player_rank?[p]` (44DA); dc6 `deposit[p]?`, `player_wealth[p]?`; dc8 `pr_3ffa?`, `pr_4018?`, `per_player_real?`, `per_player_real_1?`; dc10 `player_value_d?`, `player_value_e?`, `market_trend_b?`, `car_name_text String[79]` (listing: maxlen 0x50).
- X1 (KOM-21) owners: `re/globals.tsv` source and evidence columns cite dc names that no longer exist (dc12 player_debt?, player_debt_schedule?, oil_price; dc3 oil_price, num_text; dc4 per_player_v?, string_47ea?; dc7 player_bc); dc4 `scratch_string` and `play_start_time_base` and dc7 `owed_to_player` differ from globals.tsv names; H2-5 array bases DS:4554, DS:455A stay open.
- suggestion: dc12.notes.md:40 and the DS:4042 evidence cell name `debt_total` as DS:3FFA; the key is DS:4000 (base 3FFA). dc7 row 44CE writes `DS:459C + 6*month`; globals.tsv keys the history as `land_price_history` DS:45A2.
- Nits: formats.md row 0x1D mixes `(lin ...)` with bare `0fbd3`..`0fbe0` in the offset column; "HH" pads one-digit values only; "BC" text omits BC = 1.0 when S < 1.0; the DECOMPILING.md Inputs row cites R11 item 2 for globals.tsv (R11 names only symbols.tsv); segments.tsv 13f2 role omits uncalled MsDos/SetDate/SetTime; design answers (dc4 in scope, dc10 out, `debt_balance` name) are not recorded as a KOM-49 comment; `PR-49.md` carries a Branch line and image hash (§12).
