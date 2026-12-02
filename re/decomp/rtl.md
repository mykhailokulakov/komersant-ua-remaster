# RTL contracts: Crt, System and U13F2 routines called by the game

Task RE2 (KOM-2). Contract = signature + purpose, per `standards` S5 and M1 story S3.1. Every row cites the listing
range that shows it; ranges are code addresses `SSSS:OOOO` (R13; CRT `1400`, SYSTEM `1462`, U13F2 `13F2`; a linear offset in `re/image.bin` is written `(lin 14000)`). Names are ours: the EXE holds no symbol names, so each name is the Turbo Pascal 5 routine whose
behaviour the listing shows. The same routines are in `re/symbols.tsv`, with a shorter note; where the two differ in wording, the table here is the fuller one and both cite the same code.

## Conventions (read first)

- Pascal calling convention (`re/DECOMPILING.md`): arguments pushed left to right, callee pops (`retf n`).
  A `var`/string argument is a far pointer (offset pushed last, segment first).
- **Left-on-stack results.** Several string, set and Write routines end in a `retf` that pops fewer bytes than
  they were given and leave their destination (a temp string, a 32-byte set, the file `f`) for the next call in
  the chain. The caller discards it (`add sp,4` at `0DB6:183F`) or a closing call pops it (`WriteLn`, `WriteEnd`).
  Each row says "leaves X".
- **Real48** in registers: first operand `dx:bx:ax` (exponent in `al`, sign in bit 7 of `dh`), second operand
  `cx:si:di` (exponent in `cl`). Result in `dx:bx:ax`. Decoder: `tools/real48.py`.
- **Longint** in `dx:ax`; second Longint operand in `bx:cx` (high:low), e.g. `0DB6:1A94-1A99` loads `cx=3Ch, bx=0`.
- `DS:1D06` is InOutRes. `IOCheck` turns a nonzero value into a runtime error. Runtime error codes seen in these
  routines: 200 divide by zero, 202 stack overflow, 205 float overflow, 207 invalid float op; text I/O sets 100/101
  (disk read/write), 104/105 (file not open for input/output), 106 (invalid numeric format).
- **File opening and record size.** `Reset(F, n)` and `Rewrite(F, n)` open the file *with record size n* (`System.FileReset` `1462:1A2A`, `System.FileRewrite` `1462:1A33`: the second argument is the size in bytes); `Read(F, rec)` and `Write(F, rec)` then move n bytes per call (`System.FileRead` `1462:1ADF`, DOS 3Fh with CX = n). The specs cite this paragraph and do not call such files typed or untyped (reasoned from the listing; the Turbo Pascal 5 source was not read).
- File records: a file is *closed* when its mode word (`+2`) is `D7B0h`, *input* `D7B1h`, *output* `D7B2h`,
  *inout* `D7B3h` (`1462:14C3`, `1462:151F`, `1462:1A45`).
- `listing range` = addresses `SSSS:OOOO`. `caller` cites an address in the game listings where the argument order was read.

## Crt (segment `1400`, 14 routines)

Crt state in the data segment: `DS:48F0` TextAttr, `DS:48F2/48f3` WindMin x,y (0-based), `DS:48F4/48f5` WindMax x,y,
`DS:48F6` Delay counts per ms, `DS:48FB` pending extended scan code, `DS:48FC` Ctrl-Break flag set by the INT 1Bh
handler at `1400:012F`.

| addr | name | signature | purpose | evidence |
|---|---|---|---|---|
| `1400:0000` | `Crt.Init` | `procedure` (unit initialiser, no args) | Reads the BIOS video mode (INT 10h AH=0Fh), forces mode 3 if it is neither 0-3 nor 7, reads screen size and the cursor attribute into TextAttr/StartAttr, sets the full-screen window, measures the Delay count against the BIOS tick (`0040:006C`), hooks INT 1Bh, then runs AssignCrt+Reset on Input and AssignCrt+Rewrite on Output. | listing 1400:0000-002F, helpers 1400:0030-0144, 1400:032E-0355 |
| `1400:0182` | `Crt.Window` | `Window(X1, Y1, X2, Y2: Byte)` | Sets the text window (1-based, inclusive) and homes the cursor in it. Arguments with X1>X2, Y1>Y2, a zero, or beyond the screen are ignored without error. | 1400:0182-01BF |
| `1400:01C2` | `Crt.ClrScr` | `ClrScr` | Clears the current window with attribute TextAttr and homes the cursor. | 1400:01C2-01DB |
| `1400:01DC` | `Crt.ClrEol` | `ClrEol` | Clears from the cursor to the window right edge on the cursor row; the cursor does not move. | 1400:01DC-01EF |
| `1400:0215` | `Crt.GotoXY` | `GotoXY(X, Y: Byte)` | Moves the cursor to window-relative column X, row Y (1-based). Out of window: ignored. | 1400:0215-023E |
| `1400:0241` | `Crt.WhereX` | `WhereX: Byte` | Cursor column relative to the window, 1-based. | 1400:0241-024C |
| `1400:024D` | `Crt.WhereY` | `WhereY: Byte` | Cursor row relative to the window, 1-based. | 1400:024D-0258 |
| `1400:0259` | `Crt.TextColor` | `TextColor(Color: Byte)` | Sets the foreground nibble of TextAttr; any bit in 4-7 of Color turns blink (bit 7) on. | 1400:0259-0270 |
| `1400:0273` | `Crt.TextBackground` | `TextBackground(Color: Byte)` | Sets the background bits (4-6) of TextAttr from Color and 7. | 1400:0273-0288 |
| `1400:029E` | `Crt.Delay` | `Delay(ms: Word)` | Busy-waits ms milliseconds, using the per-ms count that Crt.Init measured. Speed is tied to the BIOS timer at start-up (R7 class: 1991 hardware limit). | 1400:029E-02BB, 1400:02BE-02C5 |
| `1400:02C6` | `Crt.Sound` | `Sound(Hz: Word)` | Starts a tone on the PC speaker: PIT channel 2 divisor 1234DDh div Hz, speaker gate via port 61h. Hz <= 18 does nothing. | 1400:02C6-02F0 |
| `1400:02F3` | `Crt.NoSound` | `NoSound` | Switches the PC speaker off (port 61h and 0FCh). | 1400:02F3-02F9 |
| `1400:02FA` | `Crt.KeyPressed` | `KeyPressed: Boolean` | True if an extended scan code is pending or the BIOS keyboard buffer holds a key (INT 16h AH=1). Does not consume the key. | 1400:02FA-030B |
| `1400:030C` | `Crt.ReadKey` | `ReadKey: Char` | Waits for a key (INT 16h AH=0) and returns its ASCII code. For an extended key it returns #0 and the next call returns the scan code. After the read it calls 1400:0145 (1400:032A), which handles a pending Ctrl-Break (`DS:48FC`): flush buffer, echo ^C, INT 23h. The output driver calls the same check (1400:0467); no other Crt routine does. | 1400:030C-032D, 1400:0145-016C |

## System (segment `1462`, 53 routines called by the game; `System.RealTrunc` is listed too and is not called)

| addr | name | signature | purpose | evidence |
|---|---|---|---|---|
| `1462:0000` | `System.Init` | `procedure` (start-up, no args) | Program start-up: PSP segment, heap/stack limits, saves 18 interrupt vectors, installs INT 00h/23h/24h/3Fh handlers, opens Input (`DS:48FE`) and Output (`DS:49FE`) as text files. Called once from `0000:5AB0`. | 1462:0000-009C |
| `1462:00D8` | `System.Halt` | `Halt` with the exit code in `AX` | Stops the program: runs the ExitProc chain if set, closes Input/Output, restores the saved vectors, prints "Runtime error N at seg:off" if ErrorAddr is set, ends with INT 21h AH=4Ch. Callers: `0000:5CED` (code 0), `0DB6:1500`, `0DB6:5436` (code 1). | 1462:00D8-0192 |
| `1462:0207` | `System.IOResult` | `IOResult: Word` (in AX) | Returns InOutRes (`DS:1D06`) and clears it. | 1462:0207-020D |
| `1462:020E` | `System.IOCheck` | `IOCheck` | If InOutRes is nonzero, raises runtime error with that code. Emitted after every I/O statement ({$I+}). | 1462:020E-0219 |
| `1462:0244` | `System.StackCheck` | `StackCheck(AX = bytes of locals)` | Runtime error 202 if the stack pointer minus the request minus 200h falls below the stack limit `DS:1D04`. Emitted in procedure prologues (e.g. `0DB6:1A86`). | 1462:0244-025A |
| `1462:025D` | `System.MoveNoOverlap` | `(src, dst: Pointer; n: Word)` | Copies n bytes forward (cld, rep movsb), no overlap handling; used for 4000-byte screen save/restore. | 1462:025D-0272 |
| `1462:0279` | `System.LongMul` | `dx:ax := dx:ax * bx:cx` | 32-bit multiply, overflow bits lost. Used for seconds-of-day arithmetic (x * 3600). | 1462:0275-0293 (1462:0275 is the x*x entry) |
| `1462:0294` | `System.LongDivMod` | `dx:ax div/mod bx:cx` | Signed 32-bit divide. Quotient in `dx:ax`, remainder in `bx:cx` (sign of the dividend). Divisor 0: runtime error 200. | 1462:0294-02FF |
| `1462:0329` | `System.StrLoad` | `(dst temp: ^string; src: ^string)` | Copies src into the temp string, leaves dst on the stack for StrConcat/StrStore. | 1462:0329-0340 |
| `1462:0343` | `System.StrStore` | `(src, dst: ^string; maxlen: Word)`, src pushed first | Assigns src to dst (`dst := src`), truncating to maxlen. Reads `lds si,[bx+0Ah]` (src), `les di,[bx+6]` (dst). | 1462:0343-0364 |
| `1462:0375` | `System.StrCopy` | `Copy(s: string; index, count: Integer): string` | Substring into a temp string, leaves dst on the stack; clamps index and count. | 1462:0375-03B3 |
| `1462:03B6` | `System.StrConcat` | `(dst temp, src: ^string)` | Appends src to the temp string, length capped at 255; the `+` operator. | 1462:03B6-03DF |
| `1462:03E2` | `System.Pos` | `Pos(substr, s: string): Byte` (in AX) | Index of the first match, 0 if none. | 1462:03E2-042B |
| `1462:042E` | `System.StrCmp` | `(s1, s2: ^string)`, result in flags | Compares two strings: ZF for equal, CF for less; callers branch with je/jne/jb/ja. | 1462:042E-0456 |
| `1462:0459` | `System.CharToStr` | `(dst: ^string; ch: Char)` | Makes the one-character string for ch. | 1462:0459-0468 |
| `1462:0530` | `System.SetLoad` | `(dst32 left on stack; src: ^bytes; word)` | Builds a 32-byte set (256 bits): high byte of the word = zero bytes first, low byte = bytes copied from src, rest zero; dst stays on the stack. The game keeps small sets (16 elements, 2 bytes) at `DS:4882+2i`. | 1462:0530-0557 |
| `1462:055A` | `System.SetEmpty` | `(dst32)` | Zeroes a 32-byte set; dst stays on the stack. | 1462:055A-0568 |
| `1462:0569` | `System.SetAdd` | `(dst32; elem: Byte)` | Sets bit elem; dst stays on the stack. Implements `[e]`. | 1462:0569-0587 |
| `1462:05BE` | `System.SetStore` | `(src32; dst: ^bytes; word)` | Copies bytes of a 32-byte set (high byte of the word = bytes skipped, low byte = bytes copied) back into a small set variable. All arguments popped. | 1462:05BE-05DB |
| `1462:05DE` | `System.SetIn` | `(elem: Byte; set: ^set32)`, result in ZF | The `in` operator: tests bit elem; ZF=0 if it is a member. | 1462:05DE-05FC |
| `1462:05FF` | `System.SetUnion` | `(dst32, src32)` | dst := dst + src over 16 words; dst stays on the stack. The `+` operator on sets. | 1462:05FF-0618 |
| `1462:0992` | `System.RealAdd` | `dx:bx:ax += cx:si:di` | Real48 add. Overflow: runtime error 205. | 1462:0992-0997, core 1462:068E |
| `1462:0998` | `System.RealSub` | `dx:bx:ax -= cx:si:di` | Real48 subtract (flips the sign of the second operand, then adds). | 1462:0998-099D, core 1462:068A |
| `1462:099E` | `System.RealSqr` | `dx:bx:ax := x * x` | Real48 square; copies the operand to cx:si:di and continues into RealMul. | 1462:099E-09A9 |
| `1462:09A4` | `System.RealMul` | `dx:bx:ax *= cx:si:di` | Real48 multiply. Overflow: 205. | 1462:09A4-09A9, core 1462:0751 |
| `1462:09AA` | `System.RealDiv` | `dx:bx:ax /= cx:si:di` | Real48 divide. Divisor exponent 0: runtime error 200. | 1462:09AA-09B3, core 1462:0856 |
| `1462:09B4` | `System.RealCmp` | `cmp dx:bx:ax, cx:si:di`, result in flags | Real48 compare for < = > (jb/je/ja); sign handled. | 1462:09B4-09B7, core 1462:08CD |
| `1462:09B8` | `System.LongToReal` | `dx:ax (Longint) -> dx:bx:ax (Real)` | Longint to Real48 conversion. | 1462:09B8-09BB, core 1462:08F7 |
| `1462:09BC` | `System.RealTrunc` | `dx:bx:ax -> dx:ax` | Trunc: Real48 to Longint, toward zero. Not called by the game; the row is kept because the table was started before RE2. | 1462:09BC-09CB (ch=0) |
| `1462:09C4` | `System.RealRound` | `dx:bx:ax -> dx:ax` | Round: Real48 to Longint, to nearest. Out of range: runtime error 207. | 1462:09C4-09CB (ch=1), 1462:0936-098A |
| `1462:0B66` | `System.Ln` | `Ln(x: Real): Real` | Natural logarithm in Real48; x <= 0 is runtime error 207. Called at `0AB6:0E25` and `0DB6:1CB8`. | 1462:0B66-0BEA |
| `1462:0E4F` | `System.Random` | `Random(N: Word): Word` (in AX) | Advances the seed and returns the high word of it mod N (0 when N = 0). Seed step: `seed := seed * 08088405h + 1` (F6). | 1462:0E4F-0E62, seed step 1462:0E9E-0ED3 |
| `1462:0E65` | `System.RandomReal` | `Random: Real` | Advances the seed and returns a Real48 in [0, 1) built from the new seed. | 1462:0E65-0E81 |
| `1462:0ED6` | `System.Randomize` | `Randomize` | Seeds the generator from the DOS clock: INT 21h AH=2Ch, `DS:1D08 := CX`, `DS:1D0A := DX` (F6; called at `0AB6:0861`, `0AB6:0C42`). | 1462:0ED6-0EE2 |
| `1462:133C` | `System.StrLong` | `Str(l: Longint; width: Integer; var s: string; maxlen: Word)` | Number to string, right-aligned to width, truncated to maxlen. | 1462:133C-1384 (digits via 1462:0EE3) |
| `1462:1387` | `System.ValLong` | `Val(s: string; var code: Integer): Longint` (in `dx:ax`) | String to Longint; code = 0 or the 1-based position of the first bad character. | 1462:1387-13B5 |
| `1462:13B8` | `System.StrReal` | `Str(r: Real; width, decimals: Integer; var s: string; maxlen: Word)` | Real to string: fixed format when decimals >= 0, else exponent form with 6 - width digits (-2 at most, -11 at least); `remake/domain/src/real48_text.rs`. | 1462:13B8-1418 (via 1462:0FF5) |
| `1462:141B` | `System.ValReal` | `Val(s: string; var code: Integer): Real` (in `dx:bx:ax`) | String to Real; code as ValLong. | 1462:141B-144B |
| `1462:1771` | `System.ReadLn` | `ReadLn(var f: Text)` | Skips the rest of the input line (to CR LF), flushes, pops f. Needs a file open for input, else error 104. | 1462:1771-1798, 1462:17BF |
| `1462:179A` | `System.WriteLn` | `WriteLn(var f: Text)` | Writes CR LF, flushes through the file function, pops f. Needs a file open for output, else error 105. | 1462:179A-17B7, 1462:17BF |
| `1462:17B9` | `System.WriteEnd` | `(var f: Text)` closing a Write list | Flushes the file buffer through its FlushFunc and pops f. Used after Write without Ln. | 1462:17B9-17C6 |
| `1462:17FD` | `System.WriteChar` | `Write(f, ch:width)`: `(var f: Text; ch: Char; width: Word)` | Writes ch padded with leading spaces to width; f stays on the stack. | 1462:17FD-1827 |
| `1462:182A` | `System.ReadString` | `Read(f, s)`: `(var f: Text; var s: string; maxlen: Word)` | Reads characters up to CR (not consumed) or maxlen into s; f stays on the stack. | 1462:182A-185F |
| `1462:1862` | `System.WriteString` | `Write(f, s:width)`: `(var f: Text; s: string; width: Word)` | Writes s right-aligned to width; f stays on the stack. | 1462:1862-189D |
| `1462:18F8` | `System.WriteLong` | `Write(f, l:width)`: `(var f: Text; l: Longint; width: Word)` | Writes a Longint right-aligned to width; f stays on the stack. | 1462:18F8-193E |
| `1462:199B` | `System.WriteReal` | `Write(f, r:width:decimals)`: `(var f: Text; r: Real; width, decimals: Integer)` | Writes a Real; f stays on the stack. | 1462:199B-19F9 |
| `1462:19FC` | `System.FileAssign` | `Assign(var f: file; name: string)` | Initialises a file record (closed, handle 0) and stores the name (up to 79 characters, ASCIIZ) at +30h. | 1462:19FC-1A27 |
| `1462:1A2A` | `System.FileReset` | `Reset(var f: file; recsize: Word)` | Opens an existing file with DOS open (mode `DS:1D0C`); error 102 if f was not assigned (mode not `D7B0h`/`D7B3h`). | 1462:1A2A-1A8C |
| `1462:1A33` | `System.FileRewrite` | `Rewrite(var f: file; recsize: Word)` | Creates or truncates the file (DOS create). | 1462:1A33-1A8C |
| `1462:1AAB` | `System.FileClose` | `Close(var f: file)` | Closes the DOS handle (handles 0-4 are left open) and marks the record closed. | 1462:1AAB-1ACD |
| `1462:1ADF` | `System.FileRead` | `Read(var f: file; var rec)` | Reads one record of recsize bytes; a short read sets error 100. Pops rec only; f stays on the stack. | 1462:1ADF-1B12 |
| `1462:1AE6` | `System.FileWrite` | `Write(var f: file; var rec)` | Writes one record; a short write sets error 101. Same frame as FileRead. | 1462:1AE6-1B12 |
| `1462:1BDF` | `System.FileEof` | `Eof(var f: file): Boolean` (in AL) | True when the file position is at or after the size. | 1462:1BDF-1BF1, 1462:1BF4-1C37 |
| `1462:1C39` | `System.Move` | `Move(src, dst: Pointer; n: Word)` | Block copy that is safe for overlap: copies backwards when src is below dst. | 1462:1C39-1C59 |

## U13F2 (segment `13f2`, 3 routines called by the game)

| addr | name | signature | purpose | evidence |
|---|---|---|---|---|
| `13F2:000B` | `U13F2.Intr` | `Intr(IntNo: Byte; var Regs: Registers)` | Calls a software interrupt through the IVT with registers loaded from the 20-byte Registers record (AX BX CX DX BP SI DI DS ES: 9 words read at 13F2:0028-003E) and stored back with Flags added (10 words written at 13F2:004F-0066). The game uses INT 10h (`0DB6:0026`) and INT 11h (`0DB6:03B7`). | 13F2:000B-0069 |
| `13F2:006C` | `U13F2.GetDate` | `GetDate(var Year, Month, Day, DOW: Word)` | INT 21h AH=2Ah. Used for the high-score date (`0DB6:1E5A`, F11). | 13F2:006C-008B |
| `13F2:00A2` | `U13F2.GetTime` | `GetTime(var Hour, Minute, Second, Sec100: Word)` | INT 21h AH=2Ch. Results are stored at `DS:1D10`, `1d12`, `1d16`, `1d18` (F11). | 13F2:00A2-00C4 |

## Open questions

None for the 70 routines: every one is named, with a contract and listing evidence. Residual points, none blocking:

1. **Names are conventional.** The EXE has no symbols. Each name is the Turbo Pascal 5 routine the listing
   behaviour matches. The set helpers (`SetLoad`, `SetEmpty`, `SetAdd`, `SetStore`, `SetIn`, `SetUnion`) and
   `MoveNoOverlap`, `WriteEnd`, `LongDivMod` are descriptive names of ours, not Borland's.
2. **`System.RealTrunc` is not called by the game** (`09bc`); it stays in `re/symbols.tsv` because it was there
   before RE2. Test case 1 of KOM-2 then reads "70 called routines = 70 rows plus this one"; whether to delete the row
   is for the CTO.
3. **Weak points.** `WriteReal`, `ValLong` and the bodies of `Crt.Init`, `System.Init`, `RandomReal` were checked by their frames, pops and call sites, not by tracing every instruction. A decompile task that depends on one of them reopens it here. Struck: `StrReal` and `ValReal` (KOM-97: traced in full, `1462:0FF5`, `10ED`, `1178` and their helpers, and executed in the vectors of `remake/domain/tests/str_val_vectors.txt`; `WriteReal` shares the core `0FF5` and its own wrapper stays untraced), `RealCmp` and `LongToReal` (KOM-114: executed on edge and random operands by KOM-93's vectors).
4. **`Crt.Delay`** speed depends on the start-up calibration (`1400:006B-0089`) and `DS:48F6`; the remake treats it
   as a 1991 hardware limit (R7), to be recorded in `spec/departures.md` by AR1.

## Open questions: game routines (X1, KOM-21, S1.3)

None. Every far-call target of the game segments has a name in `re/symbols.tsv`, and none of the 68 game rows carries a `?`. Names come from the dc file whose range holds the routine and whose notes describe its body (for example `0000:31B5 BrokerCalmPanic` from dc3, not dc4's `SaleRefused?`, which names a call site). Rows that dc10 or dc4 left "not settled" (`0DB6:0FD1`, `0DB6:12F1`, `0DB6:4454`) are settled in their note from the listing evidence quoted there.
