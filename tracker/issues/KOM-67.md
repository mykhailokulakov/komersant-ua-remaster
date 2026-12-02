# KOM-67 — Follow-up to PR-44: non-blocking review items and R17 conflicts

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-44 review rounds 1 to 3 (`tracker/prs/PR-44.md`). All items non-blocking.

Items:
- R17 open conflicts (merged rows still using the old .REC field names "value A/B/C", Time, Score, calling the file untyped, or naming a set `str_`; several cite `spec/formats.md` for names it no longer holds). Rename to grobl, land, oil, time, total, or cite the new names. Owners: dc10 task for dc10, X1 (KOM-21) for `re/globals.tsv`:
  - `re/decomp/dc10.globals.tsv` 6, 9, 19, 22, 23, 29, 30, 31, 42; `dc10.notes.md` 134, 137, 150, 151; `dc10.pas` 11, 292, 293, 294, 298, 335, 340; `dc10.calls.tsv` 36
  - `re/decomp/dc11.pas` 45, 58, 73; `dc11.globals.tsv` 6 (key `DS:04C6`; globals.tsv has `DS:04CA`), 8; `dc11.notes.md` 33
  - `re/decomp/dc12.pas` 39, 43 (case-only `.Time`, `.Score`)
  - `re/globals.tsv` 118-120 (evidence cells "value A" and the like)
  - `re/decomp/dc4.globals.tsv` 7 ("str_50eb set"; the listing says `set_50eb`)
- `tools/annotate.py` prints a `set_` literal sized from its first byte as a Pascal length; a set is 32 bytes (dc5.pas 56, dc5.notes.md 109, dc2.notes.md 89), so the rest prints as zeros and bogus instructions (disassembly resyncs at set + 32). Size from the call. Pre-existing, the catalogue uses the same span rule (SPEC 2, QUAL 3).
- Nit: `mov di` notes at `re/asm/0db6.asm` for `set_2c98` and `set_346c` name labels that do not exist (the two operands stay instructions, KOM-36) (SPEC 19).
- Nits in `tools/annotate.py`: the `walk` docstring lacks `'set'`; `proc_19ce` in comments versus "DailyEvents" in the usage line (QUAL 19, 20). `tools/regen.sh` header and the build-process § Checks regen comment list only sha256 and procedure count (QUAL 21). `Entry.grobl` doc comment covers all three Real48 fields but is attached to `grobl` (QUAL 22). The rec ordering test also asserts non-zero fields; split it (QUAL 23).
- Records the tech lead made at merge (for the implementers who own them): KOM-35 QUAL 2 gains the glossary and header field names (grobl, land, oil, time, total; ИМЯ ГРОБЛИ ЗЕМЛЯ НЕФТЬ ВРЕМЯ ДАТА ИТОГО) and KOM-35's owner is told Reset record size is described once in `re/decomp/rtl.md` ("File opening and record size"), before SPEC 5; KOM-36 QUAL 3 gains the cp866 header literal check (done in `tools/regen.sh` by PR-44).
