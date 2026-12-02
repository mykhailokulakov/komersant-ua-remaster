# KOM-44 — Hunt 1 fixes

- **Status:** Done
- **Owner:** implementer (scheduled by the CTO)
- **Source:** hunt 1 (full-depth area: RE tooling), `tracker/hunts.md`. Findings are non-blocking.

Items:
- H1: annotate.py prefixes the unit onto names symbols.tsv already prefixes: `U13F2.U13F2.Intr/GetDate/GetTime` in `re/procs.tsv` lines 91-93 and `re/asm/13f2.asm` headers (lines 12, 83, 112). Fix: prefix only when the symbol has no prefix. Latent sibling: `far_name` falls back to `CRT`/`SYSTEM` (segments.tsv) but symbols.tsv spells them `Crt.`/`System.`. Station gap: a change to `re/symbols.tsv` is not checked against the derived files.
- H2: .REC field names differ. The game's header at 0DB6:40CB reads ИМЯ ГРОБЛИ ЗЕМЛЯ НЕФТЬ ВРЕМЯ ДАТА ИТОГО (Real48 at +0x0B/+0x11/+0x17 = ГРОБЛИ/ЗЕМЛЯ/НЕФТЬ; LongInt +0x1D = ВРЕМЯ; word +0x21 = ИТОГО). `spec/formats.md` uses "value A/B/C", "Time", "Score"; `tools/rec` uses `reals`, `long_value`, `score`; the glossary uses grobl/land/oil, time, total. Rename to the glossary terms (or change the glossary) so there is one term; narrow formats.md Open question 1 to units and semantics; extend KOM-35 QUAL 2.
- H3: DS:04C6 is "player elapsed time LongInt" in `spec/formats.md` line 21 and "pointer or Longint, unknown" in `spec/ds-typed-constants.md` line 664 (listing 0f6b6 `cmp [di+0x4c6],0x172`, 0DB6:1B56; 0fbd3/0fbdc copy it into .REC Time). Fix ds-typed-constants.md to name it and cite formats.md, in one address form.
- H4: Reset(F, n) is "untyped" in formats.md, "typed" in comcase-cmr.md; `re/decomp/rtl.md` 1462:1a2a gives the untyped signature. Describe the mechanism once in rtl.md ("opened with record size n"); the specs cite it and drop typed/untyped, or carry it as an Open question. Hand to KOM-35's owner before SPEC 5. TP5 codegen is not read at its source (reasoned).
- H5: Метрдотель is "head waiter" in `spec/comcase-cmr.md` but "maitre d'" in the glossary (05d0:01c8; listing 060b3/060b8). Use the glossary term.
- H6 (address-notation standard): awaits owner ruling on the proposed standards S5 amendment.
- H7: `docs/rules/build-process.md` § Checks says "these two commands and the glossary check below" above a block of four commands. Drop the count.
- H8: annotate.py string-literal decoding has no failing check; swapping cp866 for cp1251 leaves sha256 and procedure counts unchanged, so regen.sh exits 0 with mojibake. Fix: in `tools/regen.sh`, assert `re/asm/0db6.asm` contains `11b2c  str_3fcc: db "    ИМЯ` exactly once. Add it to KOM-36 QUAL 3.

Note (R10): the glossary awk's capability list is a second copy of M1 S5.1 and lacks "casino"; adding a casino row makes it exit 1. KOM-37's implementer must update the awk list.

## Comments

### 2026-11-22 — implementer agent (design)

Pre-flight: matched the tree at 861755d, with the corrections below. I ran `tools/regen.sh` (ok) and `cargo run -q -p catalogue -- check .` (ok, 711 entries) as the baseline. Nothing is written yet.

**Changes, file by file**
- `tools/annotate.py` (H1): one `proc_name(seg, linear)` returns the `symbols.tsv` name as is (the X1 names already carry `MAIN.`/`U05D0.`/`Crt.`/`System.`/`U13F2.`) or `<unit>.proc_XXXX`; `sym_name`, the `procs.tsv` rows, the listing headers and near calls use it. The unit prefix for the fallback comes from the prefix of the segment's symbols, so `far_name` yields `Crt.`/`System.` and not `CRT.`/`SYSTEM.`. The two `split` rows use `proc_name` of `ARM_PROC`, so the hard-coded `U05D0.proc_19ce` goes (it is `U05D0.DailyEvents` now, KOM-61).
- `tools/annotate.py` (R12/R16): a literal is dropped from `str_` when any of its `mov di,ofs / push cs / push di` sites is a `System.Set*` operand, with the same test as `tools/catalogue/src/lib.rs` `operand_is_set` (call at site+5, or after `mov ax,imm / push ax`; offsets `SET_ROUTINE_OFFSETS`). Its bytes print as `db` hex under a `set_XXXX:` label, and the `mov di` note says `set_XXXX` and not the decoded text.
- `tools/regen.sh` (H1 station gap, H8): fail if a `procs.tsv` name has two dots (doubled prefix); fail unless `re/asm/0db6.asm` holds `11b2c  str_3fcc: db "    ИМЯ` exactly once (`grep -aFc`). A third check pins the set rule: no `str_` label in any listing for a literal that the catalogue drops. That is the only way to keep annotate.py and the catalogue in step. How to do it without a second implementation is Q1.
- `tools/disasm.py`: no change planned (nothing in H1-H8 reaches it).
- `tools/rec/src/lib.rs` + its test (H2): fields become `grobl`, `land`, `oil` (`[u8;6]` raw Real48), `time` (u32), `total` (u16), in file order, `name`, `date` unchanged. The test asserts the new names.
- `spec/formats.md` (H2/H3/H4 only): field column uses name, grobl, land, oil, time, total, date plus the game's header word in Russian; "value A/B/C", "Time", "Score" go. Open question 1 narrows to units and semantics (the two Real48 weights; time unit left to KOM-49). The "untyped ... opened with record size" sentence points to `re/decomp/rtl.md`. I touch the row-0x1D cell only for its name, to keep clear of KOM-49's unit edit.
- `re/decomp/rtl.md` (H4): one paragraph under System: `Reset/Rewrite(F, n)` open the file with record size n (`System.FileReset` 1462:1A2A, `FileRewrite`), and `Read/Write(F, rec)` move n bytes (`FileRead` 1462:1ADF, CX = n). Listing-read, not TP5 source (reasoned, as the issue says).
- `spec/comcase-cmr.md` (H4, H5): "typed file" and "typed Read" become "opened with record size 2" citing rtl.md; "head waiter" becomes "maitre d'" (glossary, 05D0:01C8).
- `spec/ds-typed-constants.md` line 664 (H3): the "pointer or Longint" row says: four-byte array of player play time in seconds, `DS:04C6 + 4*player` (globals key `DS:04CA`, `play_seconds`), cites `spec/formats.md` and `re/globals.tsv`.
- `docs/rules/build-process.md` (H7): "Until the remake has code, the checks are these commands and the glossary check below"; I add no new command line.

**Tests**
- Each new check is run red first: H1 on the current tree (regen exits 1 on the doubled prefix, before the fix); H8 by swapping `cp866` to `cp1251` in `pascal_string` (regen must exit 1 on the missing line); the set rule by reverting it. Then `tools/regen.sh`, `catalogue check`, `cargo test --workspace`, the build-process Checks block, and the glossary awk.
- Expected `str_` count change is computed from the catalogue's own set-operand list (498 text literals, R16), not from annotate.py.

**Facts, with sources**
- 13F2 rows are `U13F2.U13F2.Intr/GetDate/GetTime` at `re/procs.tsv` 91-93 and `re/asm/13f2.asm` 12, 83, 112; the doubled `U05D0.U05D0` shows in 3 procs rows (`/usr/bin/grep -a -c`); `symbols.tsv` keys are all prefixed; `segments.tsv` names are `CRT`/`SYSTEM`.
- `annotate.py` line 169 hard-codes the split name; `is_procedure_token` accepts only `.proc_XXXX` (`tools/catalogue/src/lib.rs` 248).
- `re/asm/0db6.asm` has the header literal at `11b2c  str_3fcc` (one hit); the game's header proc is `0DB6:40CB` (issue text; the literal is `0DB6:3FCC`, glossary 0db6:3fcc).
- `re/globals.tsv` 42: `DS:04CA play_seconds array[1..5] of LongInt`, base 04C6, unit seconds (KOM-49 H2-4).
- `rtl.md` 99: `1462:1A2A Reset(var f: file; recsize: Word)`.

**Questions**
1. The third regen check: a `str_` label for a set literal can only be detected with a second implementation of the Set test. I propose a cheaper one: regen runs `catalogue check` is not allowed (cargo is not in regen's toolchain), so instead annotate.py has an `assert` in `main` that no `set_` literal also gets a `str_` line and a `.venv/bin/python -I tools/annotate.py --selfcheck` test on `05D0:0CF7` (the catalogue's own example) added to § Checks. OK, or drop the third check?
2. "Extend KOM-35 QUAL 2" and "add to KOM-36 QUAL 3" are edits to other issue files, outside the scope list I was given. KOM-35 line 15 already names `long_value`, `reals`; KOM-36 has no item numbered QUAL 3. Shall I append a line to each, or will the owner session?
3. The KOM-61 note says `spec/catalogue` `context` columns hold old `proc_XXXX` names. That is KOM-48's, so I leave it. `procs.tsv` names for the split rows will change to `U05D0.DailyEvents`; the catalogue ignores split rows, so no change there.
4. formats.md still uses lowercase `seg:off` and `0f668` forms outside my rows (R13). I write the rows I touch in `SSSS:OOOO` and `(lin XXXXX)`; the rest is KOM-61/X1's.

— implementer agent
