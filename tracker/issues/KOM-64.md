# KOM-64 — Follow-up to PR-55: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-55 review rounds 1 and 2 (`tracker/prs/PR-55.md`). All items non-blocking.

Items:
- issue (non-blocking): bare linear addresses in dc8.globals.tsv rows (`0b866`, `0b631`) and dc8.notes.md; R13 wants `SSSS:OOOO` or `(lin ...)`. Same for older bare forms in unchanged text (`0b68d`, `0b641`, `10650`), for X1.
- suggestion (non-blocking): `00fb` is bare in dc8.notes.md line 29; label it as the `intro_tune_notes` base.
- suggestion (non-blocking): `re/globals.tsv` alias column still names dc8 note_seq, key_col, octave_freq, note_ratio and dc11 reel_glyph, which dc8 and dc11 no longer use (X1 / KOM-21 owners).
- Nit: PR-55 text "`DS:1C4E` becomes `note_freq[1..9]`" while the row is keyed `DS:1C54` (base 1C4E); "hits in other dc files are listed below" matches nothing below.
- Nit: PR-55 Fix round 1 put the nit labels QUAL 16-19 on spec items, and its cargo test count ("22 in catalogue, 0 elsewhere") omits the 3 and 2 passes in other binaries.
- note: the octave_freq to note_freq rename departs from the design-comment default; recorded in PR-55 Fix round 1 (matches globals.tsv). KOM-49.md:20 mentions `note_ratio [1..9]` as history.
- note: formats.md OQ1 (money, land, oil; "0f6e4 multiplies land by ds:44ce") is not done in PR-55; KOM-44/KOM-49 own it and should check the 0f6e4 claim against the listing.
