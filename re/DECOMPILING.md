# Decompiling Komersant (Коммерсантъ, 1991)

Goal: a **behaviour-exact specification** of the original game, precise enough to
re-implement it cleanly (new code, new architecture) and verify it against the
original running in DOSBox. We do not aim to recompile the original.

## Inputs

| File | What |
|---|---|
| `original/COMERSNT.EXE` | untouched original (LZEXE 0.91 packed) |
| `re/image.bin` | unpacked load image (`tools/unlzexe.py`). File offset = linear address, load segment 0 |
| `re/segments.tsv` | segment map (code units, Crt, System, DS) |
| `re/symbols.tsv` | RTL names (Crt, System, U13F2) plus the game routines X1 settled; DS variables are in `re/globals.tsv`. Decompile tasks add to neither (R11 item 2). Where the `re/decomp/dc*.calls.tsv` and `dc*.globals.tsv` files differ from them, `re/symbols.tsv` and `re/globals.tsv` win; the dc files are kept as history |
| `re/decomp/dc*.calls.tsv`, `dc*.globals.tsv` | per-assignment proposals, superseded by `re/symbols.tsv` and `re/globals.tsv` (X1, KOM-21); never edited after their merge |
| `re/asm/<seg>.asm` | annotated listing per segment (`tools/annotate.py <seg>`) |
| `tools/disasm.py image START END` | raw disassembly of any linear range (hex) |
| `tools/real48.py AX BX DX` | decode a Real48 constant loaded as three register immediates |

Run Python tools with `.venv/bin/python` (capstone installed there).
Use `/usr/bin/grep -a` (plain `grep` is wrapped by the shell).

## Runtime facts

- Compiler: Turbo Pascal 5.x. Pascal calling convention: args pushed left to right,
  callee pops. Function results: byte/word in `al`/`ax`, LongInt in `dx:ax`,
  **Real (Real48) in `dx:bx:ax`**; string results via a pointer the caller pushes first.
- `[bp+4]` / `[bp+6]` begins the args for near / far procs; nested procs get the
  parent's frame pointer as a hidden last argument.
- DS = segment `0x1629` → linear `0x16290`. `[0x1234]` is `DS:1234` = linear `0x16290+0x1234`.
  DS offsets `< 0x1d10` are initialised typed constants (bytes in `image.bin`);
  above that are uninitialised variables (zero at start).
- String literals live inline in code just before the procedure that uses them
  (`mov di, ofs / push cs / push di`); the listing prints their text.
- Text is CP866. Screen is 80x25 colour text; `B800:0000` is video memory,
  4000-byte moves are screen save/restore.
- Real48 routines: `RealAdd/Sub/Mul/Div/Cmp`, `LongToReal`, `RealRound/Trunc`.
  `Random(N)` returns 0..N-1, `RandomReal` returns [0,1). Seed lives at `DS:1D08`.

## Output (per assignment `<name>`)

1. `re/decomp/<name>.pas` – pseudo-Pascal for every procedure in your range, in
   address order. Header comment per routine: address, signature, one-line purpose.
   Keep **every** numeric constant, probability, threshold and formula exact
   (decode Real48 immediates). Name things in English, keep Russian UI text as
   quoted literals with their literal address, e.g. `Msg('Мафия' {str_01cf}, ...)`.
2. `re/decomp/<name>.notes.md` – for a game designer, not a compiler:
   - each routine: purpose, inputs, outputs, globals read/written, random rolls (range
     and what they decide), formulas, UI texts shown;
   - "Mechanics" summary of the rules you found;
   - "Open questions" for anything you could not settle (say why).
3. `re/decomp/<name>.globals.tsv` – `DS:OFFS<TAB>proposed_name<TAB>type<TAB>evidence`
   for every DS variable you touched. Prefer domain names (`player_cash`, `land_acres`),
   one term per concept.
   **Array key rule:** key an array at its first real element, not at the displaced base
   constant the code adds (`[di+0x4554]` with `di = 6*month` is `DS:455A`, element 1) and give
   the index range in the type (`array[1..12] of Real48`). Where element 0 is real (it is
   read or written), key at it and say so (`DS:44D4 array[0..5]`). Two variables then never
   share a key, and the typed-constant tables use the key and range of
   `spec/ds-typed-constants.md`.
4. `re/decomp/<name>.calls.tsv` – `target<TAB>proposed_name<TAB>signature<TAB>evidence` for
   far/near routines **outside** your range that you had to understand.


Do not edit any file outside `re/decomp/<name>.*`. Do not guess silently:
mark uncertain names/semantics with `?` and explain in Open questions.
