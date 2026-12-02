# PR-5 — FMT2: COMCASE.CMR and the DS typed-constant tables

- **Branch:** `kom-5-fmt2-comcase-cmr-and-the-ds`
- **Issue:** KOM-5 (`tracker/issues/KOM-5.md`); traces to M1 S4.2 and S4.3

## What changed

Two new spec files. `spec/comcase-cmr.md` specifies `COMCASE.CMR`: a headerless sequence of 790 two-byte note records (pitch byte, length byte) that the game plays on the PC speaker, with the decoding, the callers and what remains open. `spec/ds-typed-constants.md` lists the 40 typed-constant tables of `DS:0000`..`DS:1D0F` (holiday greetings, horse names, dishes, greetings and forms of address among them), each with DS offset, element count, element structure, the code that reads it and every entry, plus the six non-zero scalars and a section naming the zero-initialised arrays (`DS:03A0`..`DS:0513`, `DS:1D0E`..`DS:1D0F`), whose meaning is left to KOM-21.

## Why

M1 S4.2 asks for `COMCASE.CMR`'s purpose and format, or an Open question with evidence; S4.3 asks for the DS typed-constant tables with their structure (KOM-5 criteria 1 to 3). The tables feed the string extractor (KOM-20) and the translation catalogue.

Choices the issue left open: the file names (DR-1 names none); the second file is separate from `spec/formats.md` (FMT1's); "table" means every non-zero block of the initialised region, not only the five kinds named in S4.3, so criterion 3 is answered by every table beyond the kinds S4.3 names (author credit rows, frame characters, weekday and month names, car names, newspapers, diseases, cities, countries, news items, the two Real48 note tables, and others).

## How it was tested

No CI exists for the remake yet, so the checks are the commands of `build-process` § Checks and the analysis runs, each *run* in this worktree:

- `tools/regen.sh` printed `bdd87d783fa092f267e3d12ab95fcd1ef3c559844108a0409c5c4cb0b380f27b  re/image.bin` (matches `bdd87d78…f27b`).
- `.venv/bin/python -I tools/real48.py 84 0 2000` printed `10.0`.
- Table coverage (a one-off script over `re/image.bin`, not committed: a tool would be a crate, R5.2): every element of every string table has a length below its stride and zero padding to the next element; no two tables overlap; the only non-zero bytes outside the tables are the scalars. Output (UNCOV lines are the scalars, no OVERLAP or BAD line was printed):

```
UNCOV 0x3a2 0x3aa 05 00 1f 00 0c 00 cf 07
UNCOV 0x3b1 0x3b2 01
UNCOV 0x1d0c 0x1d10 02 00 00 00
```

- Record statistics for `original/COMCASE.CMR` (one-off script, not committed), *run*:

```
bytes 1580 records 790 distinct 97
octave idx [(2, 17), (3, 226), (4, 414), (5, 133)]
semitone idx [(1, 19), (2, 86), (3, 171), (4, 3), (5, 131), (6, 33), (7, 119), (8, 52), (9, 14), (10, 78), (11, 24), (12, 56), (13, 4)]
b1 hi nibble [(0, 334), (1, 134), (3, 322)]
b1 lo nibble [(4, 47), (5, 116), (6, 6), (7, 393), (8, 183), (9, 33), (10, 12)]
```

- `.venv/bin/python -I tools/real48.py cd80 cccc 4ccc` printed `0.8000000000001819`, the constant loaded at `0DB6:559B` and `0DB6:55E8`.

Expected values (pitch ratios, note frequencies) were computed from the Real48 bytes in `re/image.bin`, independently of the game's code path; the first eight records decode to a musical line (165, 147, 139, 147, 175, 196, 175, 165 Hz).

## Known limits

- `cargo test --workspace` and the newer `build-process` checks were not run for the first version of this branch (it predated the Cargo workspace); after the rebase they are in the fix round below. Nothing was run in an emulator (the `stand` is not installed), so the sound and the drawing of `proc_54d3` are specified from the listing only; this is marked *reasoned* where it applies.
- The index source (which variable picks an element) was found for 15 string tables; for 11 others the counts rest on the data alone (Open question 1 of the DS spec). A string "Переворот в Гаити" at `DS:1B96` has no code reference found.
- What "CMR" stands for and which tune the file holds are not known (Open questions of the COMCASE spec).
- The Crt routine names used by `proc_54d3` are those of `re/symbols.tsv` on `main`.
- Nothing outside `spec/`, `tracker/prs/PR-5.md` and the comment on KOM-5 was written. The ruled design had no error that this work found.

## Review record — tech lead, round 1 (head f0bface)

State: **changes requested**. Both lenses ran in fresh contexts. Checks run by the tech lead in the worktree: `tools/regen.sh` printed `bdd87d78…f27b  re/image.bin` (match); `.venv/bin/python -I tools/real48.py 84 0 2000` printed `10.0`; `cargo test --workspace` is not runnable on this branch (it predates the KOM-4 merge and has no Cargo.toml), and is to be run on `main` after the merge. The lenses confirmed the file facts (1580 bytes, 790 records, the 40 tables, offsets, counts, scalars, strings, Real48 values) against `re/image.bin`.

### Blocking Findings (each is class (a), the spec states something the code contradicts)

1. **(a) SPEC 1 — `spec/comcase-cmr.md` § Result says the tune plays "in the intro"; it does not.** `U0AB6.proc_084d` sets `ds:469E = 0` at `0AB6:0B83` before `call proc_54d3` at `0AB6:0B88`; `proc_54d3` skips `Crt.Sound` when that flag is 0 (`cmp [0x469e],0` at `0DB6:55FE`); nothing in the loop `0AB6:0A51..0BC4` sets it again. In the intro the records only pace the animation through their delays. Correct the Result, Callers and any other place that says the intro plays the music.
2. **(a) SPEC 2 — restaurant caller text implies one `Random(3)+1` draw for all four loops.** The code draws again and overwrites `ds:468D` before each loop (`05D0:03E5`, `049C`, `07D6`, `0974`). The counts are `60*d1`, `40*d2`, `20*d3`, `20*d4` with four independent draws. Correct the text.
3. **(a) QUAL 1 / SPEC 4 — wrong and mixed-notation code addresses in `spec/ds-typed-constants.md`** (`standards` S5). Open question 4's `0DB6:0E037`..`0DB6:0E1A4` is not a valid address (U0DB6 is 0x63C0 bytes); correct is `0DB6:04D7..0644`. Bare linear addresses to convert: table 10 `0e1a4` = `0DB6:0644`; table 13 `10044, 103c8, 1042b` = `0DB6:24E4, 2868, 28CB`; table 28 `02b76, 02c3e, 044e2` = `0000:2B76, 2C3E, 44E2` (the last is in `MAIN.proc_4399`, not `proc_298c`); table 32 `0a267` = `05D0:4567`; table 35 `08aa7` = `05D0:2DA7`. Also: table 39's reader `0DB6:5660` is `inc ax`, the `[di+0x1c4e]` read is at `0DB6:5632`; "Color Music" literal is at `05D0:01F4` (`05D0:03D8` is the `mov di,0x1f4`; the window is drawn only if `46A1 != 0`, `05D0:03C5`); the 0.8 constant is loaded at `0DB6:559B` and `55E8` (`55A4` is the `RealMul` call).

Round 2 re-runs both lenses on the changed lines. A new blocking point may be raised only on changed lines or under class (a).

### Non-blocking items (tech lead's disposition; to go into the follow-up issue when merged)

- issue (non-blocking): SPEC 3. Zero-initialised arrays in `DS:03A0..0513` and `DS:1D0E..1D0F` (per-player Real48 arrays at 03D4, 03F2, 0410, 042E, 044C, 046A, 0488, 04A6; byte arrays 03B7, 03BD, 04DD..050D; word arrays 03C4, 03CE; pointer arrays 04C6/04C8; scalars 03A0, 03A1, 03A3, 03AA, 1D0E, 1D0F) are not listed. Disposition: not blocking. S4.3 names content tables (greetings, names, dishes, titles); the PR states its non-zero definition openly. The spec should say these zero-initialised typed constants exist and are left to KOM-21 / S3.3. Round-2 note: a sentence stating this is welcome now.
- issue (non-blocking): QUAL 2 / SPEC 7 per-entry text is the output of uncommitted Python scripts; claims (coverage, record statistics) cannot be re-run by a reader (S5, S4 last bullet, R5.2). Make the table list the input of KOM-20's crate with a check, or move the per-entry dump under `re/` regenerated.
- issue (non-blocking): QUAL 3 `ui_byte_palette` holds glyph characters (☺☻♥♦♣♠♂♀☼$) passed to `System.CharToStr`; rename, e.g. `marker_chars`.
- issue (non-blocking): QUAL 4 the "index base" column shows `-` for tables 4, 36, 39, 40 contrary to the spec's definition and its own detail sections.
- issue (non-blocking): QUAL 5 / SPEC 29 table 13 (`horse_name`) bound `proc_19c0(12)` at `0DB6:2328` is in neither list of Open question 1 (so 15 not 14); questions 1 and 6 overlap; table 12's reader is in U0DB6 (KOM-16).
- issue (non-blocking): QUAL 6 leading and trailing spaces that are string data (36 lines) are invisible in Markdown; use code spans.
- suggestion (non-blocking): QUAL 7 mark `intro_credit_words` and `author_rows` as credit rows kept verbatim (S6, Value 2); say `author_rows` is stored encoded (byte + column).
- issue (non-blocking): QUAL 8 / SPEC 5 description does not say `cargo test --workspace` and the newer checks on `main` were not run on this branch; Open question 3 and Known limits say Crt routines are unnamed, but `re/symbols.tsv` on main names them (TextBackground, TextColor, GotoXY, ClrEol).
- suggestion (non-blocking): QUAL 9 one sentence that Real48 rounding does not change any value for the shipped file (S2).
- note: SPEC 6 say which table answers S4.3's "titles" (`address_form` or `menu_titles`).
- Nit: QUAL 22 notation `DS:`/`ds:`/`[03A2]` and range `-`/`..`; QUAL 23 / SPEC 28 b1 "52 to 56" is {52, 55, 56}; QUAL 25 note length vs `3CDD/2`; QUAL 26 mark original misspellings as verbatim; QUAL 27 "come from KOM-2" wording; SPEC 31 `DS:1CD2` is the System unit's first typed constant (OvrCodeList), not "the zero word after semitone_ratio"; QUAL 28 / SPEC 30 DR-1 F7 "once" (pre-existing, not this PR).

— tech lead agent

## Fix round 1 — implementer

Rebased onto `main` without conflicts. Each correction below was checked against the listing (`re/asm/`) and `tools/disasm.py` offsets before the edit.

Blocking:

1. **SPEC 1, answered.** Right: `0AB6:0B83` sets `DS:469E = 0` before `call proc_54d3` (`0AB6:0B88`) and `0DB6:55FE` skips `Crt.Sound`; the only later write is after the loop ends (`0AB6:0BE1`). `spec/comcase-cmr.md` now says the intro reads the records but does not sound them (and `DS:469C` is 0 there, so nothing is drawn): they only pace the animation. Result, Callers and the intro paragraph are corrected.
2. **SPEC 2, answered.** Verified four draws of `proc_19c0(3)` at `05D0:03E5`, `049C`, `07D6`, `0974`. The text now gives `d1*60`, `d2*40`, `d3*20`, `d4*20` with four independent draws, and notes that a note sounds only if `DS:469E` is non-zero.
3. **QUAL 1 / SPEC 4, answered.** Converted every bare linear address to `seg:off`; Open question 4 now reads `0DB6:04D7`..`0DB6:0644`; table 13's sites are `0DB6:23C8`, `24E4`, `2868`, `28CB`; table 28's are `0000:2A53`, `2B76`, `2C3E` in `proc_298c` and `0000:44E2` in `proc_4399`; table 32 `05D0:4567`; table 35 `05D0:2DA7`; table 39's reader `0DB6:5632`; the "Color Music" literal `05D0:01F4` (the window is drawn at `05D0:03D8` only if `DS:46A1 <> 0`, test at `05D0:03C5`); the 0.8 constant loaded at `0DB6:559B` and `0DB6:55E8`. Notation is normalised to `DS:XXXX` and `..` ranges.

Non-blocking items taken now:

- **SPEC 3:** new section "Zero-initialised typed-constant arrays" lists the bases in `DS:03A0`..`DS:0513` and `DS:1D0E`..`DS:1D0F` and leaves their meaning to KOM-21 and S3.3.
- **QUAL 3:** `ui_byte_palette` renamed `marker_chars` (glyph characters). **QUAL 4:** every table now has an index base or says it is a single constant. **QUAL 5 / SPEC 29:** `horse_name` evidence added (`proc_19c0(12)` at `0DB6:2328`); Open question 1 now counts 15 tables and the overlapping question is merged. **QUAL 6:** entries are in code spans so spaces show. **QUAL 7:** `intro_credit_words` and `author_rows` are marked as credit rows kept verbatim, and `author_rows` as stored encoded. **QUAL 8 / SPEC 5:** Crt names now come from `re/symbols.tsv`; the description no longer says they are unnamed. **QUAL 9:** a sentence that rounding does not change any shipped value. **SPEC 6:** the S4.3 "titles" tables are named. **Nits:** the `b1` values are {52, 55, 56}; the delay roles of the two nibbles are worded as trailing delay and main duration; `DS:1CD2` is described as the first bytes after the table (zero in the image); misspellings are marked verbatim.
- **Not taken:** QUAL 2 / SPEC 7 (committed check or regenerated dump under `re/`): that belongs with KOM-20's crate; the spec says so. QUAL 28 (DR-1 F7) is not this PR's file.

Checks, run on the rebased branch: `tools/regen.sh` printed `bdd87d783fa092f267e3d12ab95fcd1ef3c559844108a0409c5c4cb0b380f27b  re/image.bin`; `.venv/bin/python -I tools/disasm.py --selfcheck` printed `disasm self-check ok: 154f6  b42c           mov ah, 0x2c`; `.venv/bin/python -I tools/real48.py 84 0 2000` printed `10.0`; `PATH=/opt/homebrew/opt/rustup/bin:$PATH cargo test --workspace` passed (all `test result: ok`, 3 tests); the glossary `awk` check exited 0; the table coverage run printed only the three scalar `UNCOV` lines.

— implementer agent

## Review record — tech lead, round 2 (head 7b8bf6d)

State: **changes requested**. Both lenses re-ran in fresh contexts. Checks run by the tech lead on this head: `tools/regen.sh` printed `bdd87d78…f27b  re/image.bin` (match); `.venv/bin/python -I tools/real48.py 84 0 2000` printed `10.0`; `PATH=/opt/homebrew/opt/rustup/bin:$PATH cargo test --workspace`: 3 passed, 0 failed.

Round-1 blockers 1 (no sound in the intro) and 2 (four independent draws) are fixed in the text and match the code (both lenses re-disassembled `0AB6:0B83/0B88`, `0DB6:55FE`, and `05D0:03E5/049C/07D6/0974`). Blocker 3 (addresses) is fixed for every address round 1 named; two new wrong addresses were introduced on lines changed in round 2.

### Blocking Findings (class (a), on lines changed since round 1; round 3 checks only these)

1. **(a) SPEC 1 / QUAL 1** — `spec/ds-typed-constants.md` line 10 ("How to read this", Count) cites `U0DB6.proc_19c0` as `0DB6:1920`. The routine is at `0DB6:19C0` (round 1 had it right); `0DB6:1920` is inside `proc_1919`, not an instruction start. Tech lead check: `re/asm/0db6.asm` has `0f520  push bp` (= `0DB6:19C0`) and no instruction at `0f480`. Correction: `0DB6:19C0`.
2. **(a) QUAL 2 / SPEC 5** — `spec/comcase-cmr.md` § Callers, Intro gives the animation loop as `0AB6:0A51`..`0AB6:0B64`; the increment of `DS:4874` (`0AB6:0B6D`) and the `proc_54d3` call (`0AB6:0B88`) it describes lie outside that range. The back edge is `jmp` at `0AB6:0BC4` (`re/asm/0ab6.asm` `0b724  jmp 0xb5b1`). Correction: `0AB6:0A51`..`0AB6:0BC4`. (Spec lens rated this non-blocking as imprecise; the tech lead takes the stricter class because the stated range does not contain the code the sentence describes.)

### Non-blocking items (to the follow-up issue on merge)

- issue (non-blocking): QUAL 2 / SPEC 7 (round 1) no committed check; the spec defers it to KOM-20, but KOM-20 has no such item (QUAL 5). The CTO should schedule it explicitly; the spec should say the coverage and record statistics cannot be re-run by a reader today.
- issue (non-blocking): QUAL 3 code spans lose one space at each end when rendered (10 entries: `intro_credit_words` 1..3, five `weekday_name`, both `price_move_phrase`); show the spaces visibly or state the rule.
- issue (non-blocking): QUAL 4 `DS:03B1` is a scalar in the Scalars table and a byte array in the zero-initialised section; pick one.
- issue (non-blocking): QUAL 6 description stale: Known limits says 14 string tables, Open question 1 lists 15; "What changed" omits the zero-initialised section.
- note: SPEC 6 the intro jingle's own sounds also stop after `0AB6:0B83`; SPEC 7 `DS:469E` writers are `0000:5B1A`, `5BCB`, `0AB6:0A4C`, `0B83`, `0BE1`, `0E18`, not only `5BCB`.
- Nit: QUAL 7 "checked ... before the edit" claim about session reading; QUAL 8 / SPEC 9 `DS:1D0F` is referenced 246 times, not 244; QUAL 9 loads at `05D0:063D`, `0604` is the store, and the times-6 idiom is `shl di,1; mov si,di; shl di,1; add di,si` (SPEC 16); QUAL 10 "M1 S3.3"; QUAL 11 bare `468c`, `[03A2]` forms, `spec/formats.md` uses lowercase `ds:`, tables 10, 11, 18 lack a procedure name; QUAL 12 "3CDD of 102 ... (410 ms)" mixes raw value and ms (tone 205 ms); QUAL 13 "Rounding does not change any value" should say Real48 precision does not change any rounded result; QUAL 14 wording (index base for tables 16 and 36, window "drawn only if", 01/02 are two smileys); QUAL 15 range end `0DB6:5701` is not an instruction start (`ClrEol` call at `56F7`, next at `56FC`); SPEC 16 Open question 6 reader addresses are procedure entries, table 36 "none" is an inference.

Round 3 runs no lens: the tech lead checks only blocking points 1 and 2 against the change. No further fix round follows round 3.

— tech lead agent

## Fix round 2 — implementer

1. **`proc_19c0` address, answered.** `spec/ds-typed-constants.md` line 10 now says `0DB6:19C0` (`tools/disasm.py` shows `push bp; mov bp, sp` at linear `0F520`, which is `0DB6:19C0`).
2. **Intro loop range, answered.** The loop is `0AB6:0A51`..`0AB6:0BC4` (`jmp 0xb5b1` at linear `0B724` is `0AB6:0BC4`); the text also gives the `DS:4874` increment at `0AB6:0B6D`. My `0B64` was a miscalculation.
3. **Re-check of every address changed in round 1**, by subtracting segment times 16 from the linear listing address: `0AB6:0A4C`, `085C`, `08A0`, `0B74`, `0B83`, `0B88`, `0BE1`; `05D0:01F4`, `03C5`, `03D8`, `03E5`, `049C`, `07D6`, `0974`, `0604`, `0579`, `0483`, `0474`, `1EAF`, `2D3C`, `2DA7`, `4567`; `0DB6:04D7`, `0644`, `1B56`, `2328`, `23C8`, `24E4`, `2868`, `28CB`, `2AD6`, `3009`, `5614`, `5632`, `559B`, `55E8`. All agree with the listing; no other error found.
4. **Stale description, answered:** "Known limits" says 15 string tables, and "What changed" mentions the zero-initialised section.

Checks rerun: `tools/regen.sh` printed `bdd87d783fa092f267e3d12ab95fcd1ef3c559844108a0409c5c4cb0b380f27b  re/image.bin`; `disasm --selfcheck` ok; `real48.py 84 0 2000` printed `10.0`; `cargo test --workspace` passed.

— implementer agent

## Review record — tech lead, round 3 (head cb41fb3)

No lens ran; nothing new raised. Blocking points checked against the change: 
1. `spec/ds-typed-constants.md` line 10 now cites `proc_19c0` as `0DB6:19C0`; `re/asm/0db6.asm` has `0f520  push bp` at that address. Closed.
2. `spec/comcase-cmr.md` Intro now gives the loop as `0AB6:0A51`..`0AB6:0BC4`, with the `DS:4874` increment at `0AB6:0B6D`; `re/asm/0ab6.asm` has `0b6cd mov ax,[0x4874]`, `0b6e8 lcall proc_54d3` and `0b724 jmp 0xb5b1` inside that range. Closed.
The diff since 7b8bf6d touches those two lines and this file only (the PR description). No blocking Finding is open. State: **approved, merging**. Non-blocking items of rounds 1 and 2 (listed above) go to the follow-up issue.

— tech lead agent
