# KOM-48 — Follow-up to PR-20: non-blocking review items

- **Status:** Done (PR-48, merge 3648576; follow-up KOM-57)
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-20 review round 1, `tracker/prs/PR-20.md`. None of these is a class (a), (b) or (c) item. Files: `tools/catalogue/`, `spec/catalogue/`, `docs/component-versions.md`.

**Must land before TR2 (KOM-22) writes any Ukrainian** (KOM-22 and KOM-23 are held on this issue):
1. `catalogue generate` must merge by id and keep hand-edited uk, speaker and context, and keep each row in its part file (or refuse when any uk cell is non-empty). Today it rewrites all three files from a fresh extraction with empty uk and speaker, and re-splits rows when the entry count changes (SPEC 4, QUAL 8).
2. Add the author credit block (DS:0354..039F, 4 rows of 19 bytes, stored encoded, read by `U0DB6.proc_57ae`; decoded: `Автор`, `Харченко В.А.`, `тел.  443-01-54`, `КИЕВ   1991`) as verbatim, untranslated entries, per `standards` S6 ("credit lines are never altered") and project-rules Value 2 (SPEC 2). The owner decides whether this needs a ruling.

Other items:
- issue: two user-visible texts outside criterion 1's sets: the CONTRACT HOUSE screen image after 0AB6:205B, and "Runtime error " / " at " in the System segment; hand them to TR4's check or catalogue them (SPEC 3)
- issue: DS context scan takes non-procedure words (`CREDIT`, `1991` in ds_0108, ds_010f, ds_0116); accept only `UNIT.proc_xxxx`, bare unit or `MAIN` tokens (SPEC 5, QUAL 1)
- issue: C0 control bytes and NULs written raw into the TSV (8 rows, e.g. `str_0000_50eb`, `str_0db6_32c2`); escape as `\xNN` or decode as glyphs; ask whether the two 0x1C+NUL literals are text (QUAL 2)
- issue: library panics on a malformed spec (`ds_tables` unwraps, `assert!`) and mixes `String` and `io::Error`; one error enum with the spec line number, as `RecError` in tools/rec (QUAL 3)
- issue: no test fails for deleted repeated-id, unknown-id or address checks, DS context, inline context, `DATA_FROM` cut, zero-run skip, nested-literal skip; add asserts or synthetic cases (QUAL 4)
- issue: CLI runs `extract` before dispatch so a bad subcommand reports a missing image; `generate` ignores the CATALOGUE_DIR argument (QUAL 5)
- suggestion: named `Proc` and `DsTable` types instead of tuples, split `extract`, longer names (QUAL 6)
- suggestion: constants copied across regen.sh, annotate.py, lib.rs and the test (segment list, 0x16290, 0x205b, pattern bytes); export `DS_BASE` (QUAL 7)
- note: `docs/component-versions.md` Rust row does not name tools/catalogue (QUAL 10); one DS test panics with a bare `NotFound` without naming `tools/regen.sh` (QUAL 9)
- Nit: ds_1b96 is catalogued though the spec says no code references it (SPEC 6); the binary test leaks its temp dir on failure; `cargo fmt` hunks; `sizes[0] - sizes[2]` can underflow (QUAL 11, 12)

— tech lead agent

### 2026-11-22 — Tech lead

Per R12 (hunt 3, H3-2): 22 of the 522 inline "literals" are Pascal set operands passed to `System.SetIn`, not text. The catalogue must drop them and add a test that no id is a SetIn operand (the operand pushed `mov di,X / push cs / push di` and followed by `lcall System.SetIn`; drop operands followed by `lcall System.Set*` in `inline_literals`). The literal count becomes 500. The 22 operands:
- 0000: 1ea1 2947 32af 3354 421c 423c 4338 50eb 5a90
- 05d0: 028b 0cf7 1186 1662
- 0ab6: 1ba2
- 0db6: 0adb 2123 2143 323b 33f4 341d 34ac 578e

str_0000_50eb and str_05d0_1186 currently write 0x1C and raw NUL bytes into part1.tsv. Regenerate, and correct the PR-20 text. The test must not use annotate.py's `str_` rule as its oracle (the old test shared it). annotate.py's matching fix is KOM-44 H8.

— tech lead

### 2026-11-22 — implementer agent (design)

**Pre-flight: matched the tree.** Run: `tools/regen.sh` gives sha256 bdd87d78…f27b; `cargo test --workspace` passes (7 catalogue, 3 rec); the catalogue has 522 inline and 209 DS rows. A byte scan of `re/image.bin` (`bf lo hi 0e 57` followed by far call `9a de 05 62 14` = `1462:05DE`, System.SetIn) finds 24 operands: the 22 of the TL comment (exactly, no extra, none missing) plus `0DB6:2C98` and `0DB6:346C`, which are already dropped as false matches. Of the 8 control-byte rows, 2 are SetIn operands (`str_0000_50eb`, `str_05d0_1186`, the 0x1C+NUL ones, so that question answers itself); 6 remain (`str_05d0_165b`, `str_0ab6_1317`, `1319`, `str_0db6_21e2`, `2b51`, `32c2`).

**Files**
- `tools/catalogue/src/lib.rs` (R12, item 3): `inline_literals` drops a literal whose every site is followed by `9a de 05 62 14`; named constants for the pattern bytes. Inline count becomes 500.
- Same file, item 2: `ds_tables` also reads the 19-byte-row table (§16 `author_rows`): row k, column c, character = byte + c (1..19), CP866. Four rows `ds_0354`, `ds_0367`, `ds_037a`, `ds_038d`, with `ru` = decoded text and `uk` = `ru` (verbatim, untranslated), context `CREDIT, verbatim`. A fresh entry with non-empty `uk` is by definition verbatim: `merge` takes its `uk` from the fresh entry, and `check` reports it if the committed `uk` differs (S6 "never altered"). No new column.
- Same file, item 1: `merge(committed parts, fresh) -> Result<parts, CatalogueError>`, used by `generate`; with no committed rows it splits in thirds as today. Rules below. `write` takes the catalogue dir.
- Quality items, same file: DS context accepts only `MAIN`, `U` + 4 hex, or either followed by `.proc_` + 4 hex (drops `CREDIT`, `1991`); `esc`/`unesc` write other C0 bytes and 0x7F as `\xNN` (backslash is already `\\`, so no ambiguity); one `CatalogueError` enum (Io with path, Spec with line number, Tsv with file and line, Merge) replaces the panics in `ds_tables`/`hex`/`assert!` and the `String`/`io::Error` mix, as `RecError` does; `Proc` and `DsTable` structs, `extract` split into inline and DS parts, longer names; `DS_BASE` exported.
- `tools/catalogue/src/main.rs`: dispatch on the subcommand before `extract`; `generate` reads and writes the CATALOGUE_DIR argument.
- `tools/catalogue/tests/extract.rs`: new tests below; `DS_BASE` replaces the literal 0x16290; the dump test fails with a message naming `tools/regen.sh`; the temp dir is removed by a drop guard; the `sizes[0] - sizes[2]` balance assertion is dropped (after a merge the parts are legitimately uneven; it is replaced by "three files, none empty, sum = all").
- `spec/catalogue/part*.tsv`: regenerated once from an empty directory (0 hand-edited cells exist today, so nothing is lost): 500 inline + 213 DS = 713 rows, 238/238/237. `docs/component-versions.md`: the Rust row names `tools/catalogue`. Not touched: `tools/annotate.py` (KOM-44 H8), `re/`, `regen.sh`.

**Merge by id** (key = `id`; each existing row stays in its part file and position)
- *New id*: inserted right after its predecessor in the fresh extraction, into that row's part (part 1 start if it has none). Uk, speaker empty. Test: synthetic parts of sizes 3/1/2 plus one new id mid-part 2; assert it lands after its predecessor, every other row keeps part and order, and the sizes are not re-split to thirds.
- *Removed id* (no longer extracted): dropped when `uk` and `speaker` are empty; otherwise `generate` exits 1 naming the id and writes nothing (a translation is never silently deleted). Test: both cases; for the refusal the three files are byte-identical afterwards.
- *Changed Russian text or address on an existing id* (stale): `ru` and `addr` are refreshed when `uk` and `speaker` are empty; otherwise `generate` exits 1 listing old and new `ru` and writes nothing, so the translator decides. Test: both cases, plus `check` still reports the difference.
- *Edited uk, speaker, context*: kept verbatim for every existing id (a verbatim credit row excepted, above). Test: edit cells in all three parts, merge, assert equal; plus a file-level test that `generate` twice on a temp copy of `spec/catalogue` is byte-identical (idempotent) and that an edited uk survives `generate`.
Each test will be shown red by mutation (e.g. repartition by thirds, drop the stale refusal) and the failure quoted in the PR file.

**Other tests.** (a) No id is a SetIn operand, fresh and committed: the oracle is `re/asm/*.asm` (capstone-made), three listing lines `mov di,X / push cs / push di` followed by `lcall System.SetIn`; `str_` in annotate.py is not used. The existing listing test is adjusted to expect the listing's `str_` set minus those operands, and the inline count is asserted to be exactly 500. (b) Credit rows decode to the four strings of the issue text, with `uk` = `ru`; `check` flags an altered one. (c) QUAL 4: `check` cases for repeated id, unknown id, address change; synthetic image/spec/segments in a temp root for DS context, inline context, `DATA_FROM` cut, zero-run skip, nested-literal skip; each red when its code is mutated. (d) `\xNN` round trip for 0x00, 0x1C, 0x7F. (e) A bad subcommand reports usage, not a missing image; a malformed spec reports its line number.

**Questions**
1. Policy for removed or stale rows that hold a translation: I chose refuse and exit 1 (smallest, loses nothing). Alternative: keep and flag. Please confirm.
2. The three intro credit words `ds_0108`, `ds_010f`, `ds_0116` (" Rada ", " (c) ", " 1991 "; the spec says "CREDIT ROW, kept verbatim") are the same kind of credit text (Value 2, S6). I propose to make them verbatim too (`uk` = `ru`), same mechanism. The author block itself needs no ruling in my reading, since S6 and Value 2 already say so; your call.
3. The two out-of-set texts (CONTRACT HOUSE screen image after `0AB6:205B`; "Runtime error " / " at " in System) are not catalogued: neither follows the string-reference pattern, so cataloguing means new extraction kinds. I will state in the PR file that they are for TR4's check (KOM-31). Confirm.
4. "Correct the PR-20 text": `tracker/prs/PR-20.md` says 522 inline and 209 DS entries, and I may edit only my own PR file. I will put the correction (500 inline, 213 DS, 713) in my PR file unless you want PR-20.md edited. Which PR number is mine?
5. `ds_1b96` ("Переворот в Гаити", the spec says no code references it) stays catalogued with its empty context: it is a string table row and a translator loses nothing. The segment lists in `regen.sh` and `annotate.py` are not deduplicated (different languages; annotate.py is KOM-44's).

### 2026-11-22 — implementer agent (owner-session answers recorded)

The owner session answered the design note's questions in its message to this agent (relayed by the coordinator, before the build). The one that is not in the tracker elsewhere: the three intro credit words are verbatim only where they are credit or copyright text itself (names, company, year, contact); a label of the credit screen such as `Автор` is ordinary text and is translated, with its context noting that it belongs to the credit screen. So `ds_0354` (`Автор`) is translatable and `ds_0367`, `ds_037a`, `ds_038d` (name, phone, city and year) and `ds_0108`, `ds_010f`, `ds_0116` (" Rada ", " (c) ", " 1991 ") are verbatim. This departs from item 2's "all four rows verbatim" and from R14's wording; PR-48 says so. The same answer fixed the removed or stale policy (refuse, exit 1, name the id), put the CONTRACT HOUSE screen and the "Runtime error" texts with TR4 (KOM-31), and gave the PR file name `tracker/prs/PR-48.md`.

— implementer agent

### 2026-11-30 — implementer agent (KOM-232 note)

SPEC 3's screen image: KOM-232 keeps the whole picture as data, `spec/catalogue/img_0ab6_205b.bin` (the 4000 bytes at `0AB6:205B`, written by `catalogue generate` and checked by `catalogue check`). Its row of letters stays the verbatim entry `img_0ab6_205b`.

— implementer agent
