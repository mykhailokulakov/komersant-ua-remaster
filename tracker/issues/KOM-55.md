# KOM-55 — Hunt 3 fixes: dc8 stride, typed-constant ranges, spec intro jingle and table 10

- **Status:** Done
- **Owner:** implementer (scheduled by the CTO)
- **Source:** hunt 3 (full-depth area: spec/), `tracker/hunts.md`. Findings are non-blocking; every window PR is merged. H3-1 goes to X1 (KOM-21) and H3-2 to KOM-48 (R12); they are not here.

Items:
- H3-3: dc8 reads the frame table at stride 3; it is 6. dc8.globals ds:0178 and OQ8 say "3-byte records". The listing at 0e028-0e037 computes x6 (shl/mov/shl/add). Fix dc8 to stride 6. The spec side: spec table 10 lists only U0DB6 readers and OQ4 calls set 0 "unknown". dc8 shows U0AB6.proc_0c5c reading elements 0..5 (0AB6:0CC2, 0AB6:0D06) as F-key bar columns 1, 9, 18, 27, 40, 54. Add that reader to spec table 10 and answer OQ4.
- H3-4: typed-constant element ranges restated wrongly. dc8 has ds:1c84 note_ratio[1..9] (the spec has 12; comcase uses semitones 1..12 with 13 as a rest) and ds:1c4e octave_freq[0..8], missing element 9 (8372 Hz). dc11 has ds:0349 reel_glyph[0..11]: element 0 is horse_mishap padding and element 11 is the first byte of author_rows; the spec has table 15 as [1..10] and dc11.pas uses 1..10. Fix: quote the spec's ranges. (X1, KOM-21, gets the same input.)
- H3-5: the spec says the intro sounds a 12-note jingle; at most notes 1..4 sound. spec/comcase-cmr.md Intro and ds-typed-constants table 6 say "the intro jingle". The 12-step use at 0AB6:0972 (0b4d2) is gated on ds:469e, and MAIN zeroes it at 05b1a before proc_084d. The audible use at 0AB6:0AD1 (0b631) runs only while 468c<8 and indexes 468c-3, so only elements 1..4 sound. Fix both spec sentences.
- Open questions now answered by window evidence (close them in the spec, citing the evidence): ds-typed-constants OQ3 (both readers use Random(2), per dc4); OQ6 (reel glyphs 1..10, per dc11); OQ4 (see H3-3); formats.md OQ1 (the three Real48 values are money, land and oil; 0f6e4 multiplies land by ds:44ce, the land price).

## Comments

### 2026-11-22 — Tech lead

Filed from hunt 3's report. — tech lead

### 2026-11-22 — implementer agent (design)

Pre-flight: tree = main 861755d. X1 (KOM-21) already settled re/globals.tsv rows DS:0178, 034A, 1C54, 1C8A (cite H3-3/H3-4). Still wrong: the dc8/dc11 files and the spec text below.

Changes, file by file:
- re/decomp/dc8.globals.tsv: DS:0178 row says "3-byte records", extent "inferred"; set stride 6, `array[0..2] of byte x 6`, reader 0DB6:04D7 with di=DS:48E8*6. DS:1C4E octave_freq `[0..8]` becomes `note_freq[1..9]` at DS:1C54 (element 9 = 8372.02 Hz); DS:1C8A note_ratio `[1..9]` becomes `[1..12]`; the DS:1C60 and DS:1C96 rows keep their addresses, element indices restated ([3] and [3]).
- re/decomp/dc8.pas (lines 150-151, 170, 173, 208) and dc8.notes.md (lines 30, 36, 67, 77, OQ8): same ranges; stride 3 becomes 6 and OQ8 closed (listing 0e028-0e037 computes x6; one table, three 6-byte styles).
- re/decomp/dc11.globals.tsv DS:0349 row, dc11.notes.md (Q1 line 13) and dc11.pas lines 183, 297, 304: `reel_glyph[0..11]` at 0349 becomes `marker_chars[1..10]` at DS:034A (spec table 15), glyph of reel value v is DS:0349+v unchanged. Name only changes if the .tsv already uses the X1 name; I will match re/globals.tsv.
- spec/ds-typed-constants.md: table 6 Used-by: drop "the intro jingle"; say 0AB6:0972 is gated on DS:469E (zeroed at 0000:5B1A) and the audible use at 0AB6:0AD1 indexes 468C-3 while 468C<8, so elements 1..4 sound. Table 10 Used-by: add U0AB6.proc_0c5c 0AB6:0CC2, 0AB6:0D06 reading [0] as F-key bar columns 1,9,18,27,40,54. OQ4 closed with that evidence. OQ3 closed (shade_chars: both readers Random(2), dc4.pas 247, 257). OQ6 closed (reel glyphs 1..10, readers 0DB6:2AD6/3009/3024/3044 per dc11). Tables 15, 39, 40 ranges are already as the spec says; I will only add the dc8 reader to 39/40 Used-by if absent (it is present). No change to DS:04C6 (KOM-44).
- spec/comcase-cmr.md Intro (line 33) only: "its own jingle ... 12 notes" becomes: DS:00FC holds 12 notes but the audible use sounds at most elements 1..4.

Tests: no code. Check with /usr/bin/grep -a that no "3-byte", "[1..9]" for note_ratio, or "[0..11]" for reel_glyph remains in dc8/dc11; run the repo's existing doc checks listed in docs/rules/build-process.md (glossary awk, catalogue check) and confirm they pass.

Facts and sources: re/globals.tsv rows 12, 17, 74, 75 (X1); dc8.notes.md lines 36-40 (gate 469E, 468C-3); dc4.pas 247/257 (Random(2)); spec table 10/15/39/40 text above.

Questions:
1. formats.md OQ1 (money/land/oil) is in spec/formats.md, outside my file scope. Do I edit it (dc11.globals.tsv rows 3-5 and 0f6e4 supports it; dc11 shows land at 0DB6:2023 but I did not find "0f6e4 multiplies by ds:44ce" in dc11, so it needs dc3/dc7 or the listing)? Default: leave it and report.
2. Same for the dc8 ds:1C4E row: the global is now named note_freq in globals.tsv (dc8 called it octave_freq); rename in dc8 or keep the local name with the new range? Default: keep octave_freq, change range only.
