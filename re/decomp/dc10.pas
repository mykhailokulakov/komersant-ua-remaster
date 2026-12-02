{ DC10 — U0DB6 (segment 0DB6), offsets 0000..1E2D: 35 procedures, address order.
  Addresses: 0DB6:xxxxx is the linear address xxxxx printed in re/asm/0db6.asm (the prefix names the unit); ds:xxxx is a data
  segment offset. Procedure headers give the listing offset (e.g. 0B1E) and the linear start (e.g. 0DB6:0B1E).
  Every procedure here ends in retf (far) except 08B1 and 16F0, which are near nested helpers (ret); a far procedure
  called with push cs; call is still far. A function returning a string leaves the result pointer, pushed by the caller
  first, on the stack: retf n does not pop it.
  G = game procedure (pseudo-code), L = library/UI routine (contract only: signature and purpose).
  Classification rule: re/decomp/dc10.notes.md. Real48 constants decoded with tools/real48.py.
  Pascal calling convention: first argument pushed first; a string or var argument is a far pointer.
  Names are proposals (re/decomp/dc10.calls.tsv); a name that ends in ? in dc10.globals.tsv or dc10.calls.tsv is not settled; it is written here without the mark.
  Names for fields of the score record follow spec/formats.md (value A, B, C, Time, Score, Date). }

{ ---- 0000 L 0DB6:0000 ---- }
procedure SetCursorShape(startLine, endLine: Byte);   { far; retf 4; INT 10h AH=1 via U13F2.Intr (0DB6:0026) }
{ Sets the text cursor shape: CH=startLine, CL=endLine. }

{ ---- 0031 L 0DB6:0031 ---- }
procedure HideCursor;                                  { far; SetCursorShape($20, 0) (0DB6:003B-0042) }
{ Hides the text cursor ($20 in the start line sets the cursor-off bit). }

{ ---- 0049 L 0DB6:0049 ---- }
procedure ShowCursor;                                  { far; SetCursorShape(6, 7) (0DB6:0053-005A) }
{ Restores the usual underline cursor, scan lines 6 to 7. }

{ ---- 0061 L 0DB6:0061 ---- }
function ReadInt: Integer;                             { far; retf }
{ At the cursor: GotoXY(x, y) of entry, ClrEol, ReadLn(Input, s); Val(s, v, code). Repeats from the
  GotoXY while code <> 0, calling Beep each time (0DB6:00D0). Returns the low word of v (0DB6:00DB). }

{ ---- 00E9 L 0DB6:00E9 ---- }
function ReadIntInRange(min, max: Integer): Integer;   { far; retf 4 }
{ repeat v := ReadInt until (min <= v) and (v <= max); out of range: Beep, GotoXY back, ClrEol (0DB6:011E-012F). }

{ ---- 0153 L 0DB6:0153 ---- }
function FileExists(name: string): Boolean;            { far; retf 4 }
{ Assign(f, name); Reset(f, 128); Close(f); result := IOResult = 0 (0DB6:0182-01AE). Clears InOutRes. }

{ ---- 01BC L 0DB6:01BC ---- }
procedure Beep;                                        { far; retf }
{ Write(Output, #7) (0DB6:01CB-01DB). }

{ ---- 01E4 L 0DB6:01E4 ---- }
function ReadKeyExt: Char;                             { far }
{ c := ReadKey; while c = 0 do begin c := ReadKey; if c > $7F then c := 0 else r := c + $80 end;
  if r was not set then r := c (0DB6:01F2-022B). The loop test at 0DB6:022B goes back to the second ReadKey (0DB6:0200),
  so after a scan code above $7F (stored as 0 in the loop byte, 0DB6:0208-020E) the next key is read as a scan code and the
  press is swallowed (spec/turn-calendar.md fault 6). An extended key therefore comes back as $80 + scan code,
  e.g. F1 ($3B) as $BB (compare 0DB6:3538, cmp DS:1D0F,0BBh, in proc_34cc). An ASCII key comes back unchanged. }

{ ---- 0234 L 0DB6:0234 ---- }
function ReadReal: Real;                               { far; retf; Real48 in dx:bx:ax }
{ Same as ReadInt with ValReal; repeats on a parse error, Beep each time (0DB6:0287-02B4). }

{ ---- 02D8 L 0DB6:02D8 ---- }
function ReadRealInRange(min, max: Real): Real;        { far; retf 0Ch }
{ repeat v := ReadReal until (min <= v) and (v <= max), compared with RealCmp (0DB6:0315, 0DB6:032E, 0DB6:035D, 0DB6:0376);
  out of range: Beep, GotoXY back, ClrEol. }

{ ---- 03A1 L 0DB6:03A1 ---- }
function IsColorAdapter: Boolean;                      { far }
{ Intr($11) (BIOS equipment word); result := (AL and $1F) < $10 (0DB6:03BC-03D2), i.e. bit 4 of the
  equipment word is clear. Chooses video segment B800 (true) or B000 (false) in the callers. }

{ ---- 03DC L 0DB6:03DC ---- }
function CellIndex(col, row: Word): Word;              { far; retf 4 }
{ (row - 1) * 80 + col (0DB6:03EA-03F6). }

{ ---- 0402 L 0DB6:0402 ---- }
procedure ShadeCell(col, row: Byte);                   { far; retf 4 }
{ If IsColorAdapter then Mem[$B800: 2*CellIndex(col,row) - 1] := 7 else Mem[$B000: ...] := 0 (0DB6:040C-044D).
  Writes the attribute byte of one screen cell: the drop shadow of a window. }

{ ---- 0458 L 0DB6:0458 ---- }
procedure WriteAt(x, y: Byte; s: string);              { far; retf 8 }
{ GotoXY(x, y); Write(Output, s) (0DB6:0483-04A0). }

{ ---- 04AB L 0DB6:04AB ---- }
procedure DrawFrame(x1, y1, x2, y2: Byte);             { far; retf 8 }
{ Draws a box outline with the six characters DS:0178 + 6 * DS:48E8 [0..5] (0DB6:04C8 etc.):
  [0] top-left (x1,y1), [1] top-right (x2,y1), [2] bottom-right (x2,y2), [3] bottom-left (x1,y2),
  [4] horizontal edge for x1+1..x2-1 at rows y1 and y2, [5] vertical edge for y1+1..y2-1 at columns x1 and x2. }

{ ---- 0662 L 0DB6:0662 ---- }
procedure DrawWindowBox(x1, y1, x2, y2: Byte; title: string);   { far; retf 0Ch }
{ Window(1, 2, 80, 25); colours: if DS:4699 <> 0 then TextColor(x1 div 4 + 1), TextBackground(x1 div 4)
  else TextColor(DS:48E5), TextBackground(DS:48E6) (0DB6:06A5-06DE); DrawFrame(x1,y1,x2,y2).
  If x2 < $4F and y2 < $18: ShadeCell along row y2+2 for columns x1+2..x2+2, and along columns x2+1, x2+2
  for rows y1+2..y2+1 (0DB6:06F2-079D); Delay(50). TextColor(DS:48E7). If title <> '' then
  title := ' ' + title + ' ' (0DB6:07BE-07D3); WriteAt(x1 + (x2 - x1 - Length(title)) div 2, y1, title).
  Window(x1+1, y1+2, x2-1, y2); ClrScr (0DB6:083D-0842). }

{ ---- 084D L 0DB6:084D ---- }
procedure SaveWindowState(var max, min, attr: Word);   { far; retf 0Ch }
{ max := WindMax (DS:48F4, word: x low, y high), min := WindMin (DS:48F2), attr := TextAttr (DS:48F0) (0DB6:0857-0871). }

{ ---- 087A L 0DB6:087A ---- }
procedure RestoreWindowState(max, min, attr: Word);    { far; retf 6 }
{ Window(min.x+1, min.y+1, max.x+1, max.y+1); TextAttr := Lo(attr) (0DB6:0884-08A8). }

{ ---- 08B1 L 0DB6:08B1 ---- }
procedure CenterMessageBox;                            { near, nested in MessageBox (static link at bp+4); ret 2 }
{ Uses the parent's width w and title s1: left := (76 - w) div 2 + 1; right := left + w + 4;
  DrawWindowBox(left, 14, right, 18, s1) (0DB6:08BF-08FE). }

{ ---- 0909 L 0DB6:0909 ---- }
function MessageBox(title, text: string): Char;        { far; retf 8 }
{ Modal one-line message. Drains the keyboard (while KeyPressed do DS:1D0F := ReadKeyExt, 0DB6:0940-0950).
  Saves WindMax, WindMin, TextAttr (SaveWindowState) and the 4000 bytes of screen from B800 or B000
  (IsColorAdapter, MoveNoOverlap, 0DB6:0969-0984). w := Max(Length(title), Length(text)) (0DB6:09AE-09CA);
  CenterMessageBox; WriteLn; Write(' ' + text) (0DB6:09D2-0A0E); DS:1D0F := ReadKeyExt (0DB6:0A13-0A17).
  Restores the screen; w := 4; CenterMessageBox again, restores the screen again (0DB6:0A56-0A9C);
  RestoreWindowState; Sound(1000); Delay(2); NoSound (0DB6:0AB2-0AC4). Returns the key (0DB6:0AAC). }

{ ---- 0B1E G 0DB6:0B1E ---- }
{ Money text: an amount of grobl (the currency) with an optional unit word; also used with the unit off. }
function FormatGrobl(amount: Real; withUnit: Boolean): string;   { far; retf 8: the result pointer, pushed first, stays on the stack }
var neg: Boolean; a: Real; s: string[20]; unit: string[20]; unitShort: string[8]; sign: string; tmp: string;
    last, prev: Char; e: Byte;
begin
  { result is the function result }
  neg := amount < 0.0;                                     { 0DB6:0B3C RealCmp(amount, 0.0): jb -> TRUE (0DB6:0B47) }
  a := amount with sign bit cleared;                       { and dh, 7Fh (0DB6:0B55) }
  Str(a:6:0, s);                                           { StrReal width 6, decimals 0 (0DB6:0B67-0B7A); right-aligned in 6 columns }
  if withUnit then begin
    last := s[Length(s)];                                  { 0DB6:0B95 }
    if Length(s) > 1 then prev := s[Length(s)-1] else prev := '0';   { 0DB6:0BA1-0BB1 }
    if last = '1' then unit := 'ь '                        { str_0ad2 'ь ' (0DB6:0BBC) -> "Гробль" }
    else if last in ['2','3','4'] then unit := 'я '        { str_0ad5 'я ' (0DB6:0BDD) -> "Гробля" }
    else begin
      unit := 'ей';                                        { str_0ad8 (0DB6:0BF2) -> "Гроблей" }
      if (prev = '1') and (last in ['1'..'4']) then unit := 'ей'   { 0DB6:0C05-0C25; set constant at 0DB6:0ADB = {'1'..'4'}; cannot be true here }
    end;
    unit := ' Гробл' + unit;                               { str_0afb (0DB6:0C34) }
    unitShort := ' Гроблей'                                { str_0b02 (0DB6:0C56) }
  end else begin unit := ''; unitShort := '' end;          { 0DB6:0C6B, 0DB6:0C6F }
  sign := DS:018A[neg];                                    { Pascal strings: '' for 0, '-' for 1 (bytes 00 00 / 01 2D at DS:018A, DS:018C) }
  if a < 1000000.0 then                                    { Real48 0x94,0,0x7424 = 1.0e6 (0DB6:0C7C) }
    result := sign + s + unit                              { 0DB6:0C8B-0CC1 }
  else if a < 1000000000.0 then begin                      { 0x9E,0x2800,0x6E6B = 1.0e9 (0DB6:0CD2) }
    a := a / 1000000.0;                                    { 1.0e6 (0DB6:0CEE-0CF6) }
    Str(a:6:3, s);                                         { 0DB6:0D0D-0D1E }
    result := sign + s + ' млн' + unitShort                { str_0b0b (0DB6:0D46) }
  end else if a < 1000000000000.0 then begin               { 0xA8,0xA510,0x68D4 = 1.0e12 (0DB6:0D74) }
    a := a / 1000000000.0;                                 { 1.0e9 (0DB6:0D90-0D99) }
    Str(a:6:3, s);
    result := sign + s + ' млрд' + unitShort               { str_0b10 (0DB6:0DE9) }
  end else if a < 1000000000000000.0 then begin            { 0xA0B2,0xA931,0x635F = 1.0e15 (0DB6:0E17) }
    a := a / 1000000000000.0;                              { 1.0e12 (0DB6:0E33-0E3C) }
    Str(a:6:3, s);
    result := sign + s + ' трлн' + unitShort               { str_0b16 (0DB6:0E8C) }
  end else begin
    Str(amount:17:-1, s);                                  { original signed amount, width 17 (0x11), decimals -1 = exponent form (0DB6:0EB1-0ECB) }
    e := Pos('E', s);                                      { str_0b1c 'E' (0DB6:0ED0-0EDA) }
    if e < 10 then result := s + unitShort                 { 0DB6:0EE2-0F10 }
    else result := Copy(s, 1, 7) + Copy(s, e, Length(s)) + unitShort   { 0DB6:0F12-0F5E }
  end
end;
{ Note: with withUnit true and a < 1e6 the unit word is 'Гробль/Гробля/Гроблей' by the last digit.
  11..14 give 'Гробль' / 'Гробля' (the original does not treat the teens); this is reproduced as is. }

{ ---- 0F69 G 0DB6:0F69 ---- }
{ Writes a label and an amount of grobl at column 37 of a row. }
procedure WriteAmountAt(row: Byte; label: string; amount: Real);   { far; retf 0Ch }
begin
  TextColor(0);                                            { 0DB6:0F8F }
  tmp := label;                                            { 0DB6:0FA7 }
  s := FormatGrobl(amount, True);                          { 0DB6:0FBF }
  tmp := tmp + s;                                          { 0DB6:0FC2 }
  WriteAt(37, row, tmp)                                    { column $25 (0DB6:0F94), 0DB6:0FC8 }
end;

{ ---- 0FD1 G 0DB6:0FD1 ---- }
{ Fills the car and house price tables for the current player p = DS:4695. count is first capped to 11, then raised to DS:4878[p]
  or DS:487E[p] when those are larger, so it can exceed 11. }
procedure UpdateCarHouseMarket;                                  { far }
var count: Byte; t, kr: Real;
begin
  DS:4693 := RealRound(DS:44D4[p] / 20.0) + 6;             { Real48 0x85,0,0x2000 = 20.0 (0DB6:0FFA); RealRound, add 6 (0DB6:100C-1012) }
  if DS:4693 > 11 then DS:4693 := 11;                      { 0DB6:1015-101C }
  if DS:4878[p] > DS:4693 then DS:4693 := DS:4878[p];      { 0DB6:102C-103D }
  if DS:487E[p] > DS:4693 then DS:4693 := DS:487E[p];      { 0DB6:104B-105C }
  count := DS:4693;
  for DS:468C := 1 to count do begin                       { 0DB6:1065-1272 }
    if DS:468C < 8 then t := 1.0                           { 0x81,0,0 (0DB6:107F) }
    else t := RandomReal + 1.0;                            { 0DB6:1090-109C }
    kr := LongToReal(DS:468C);
    DS:45E4[DS:468C] := LongToReal(RealRound(             { 0DB6:1157-1173, array of Real, stride 6 }
        ( 7000.0 * kr                                      { 0x8D,0,0x5AC0 = 7000.0 (0DB6:1123) }
          + RandomReal * ((kr - 1.0) * 3000.0)             { 3000.0 (0DB6:1103); the 1.0 in (kr - 1.0) is 0DB6:10F7 }
          + (RandomReal * 3000.0 * kr) / 2.0 )             { 3000.0 (0DB6:10C4), 2.0 = 0x82,0,0 (0DB6:10DF) }
        * t ));
    DS:4626[DS:468C] := LongToReal(RealRound(              { 0DB6:1233-1256 }
        ( ( (1000.0 * kr                                   { 0x8A,0,0x7A00 = 1000.0 (0DB6:11EA) }
              + RandomReal * ((kr - 1.0) * 800.0) )        { 800.0 (0DB6:11CA); the 1.0 in (kr - 1.0) is 0DB6:11BE }
            + RandomReal * 800.0 )                         { 800.0 (0DB6:11A5) }
          * DS:44D4[p] ) / 3.0                             { 0x82,0,0x4000 = 3.0 (0DB6:1218) }
        * t ));
    DS:3FF3[DS:468C] := 0                                  { 0DB6:1265 }
  end;
  if DS:4878[p] <> 0 then DS:44C2 := DS:45E4[DS:4878[p]];  { 0DB6:1275-12AD }
  if DS:487E[p] <> 0 then DS:44C8 := DS:4626[DS:487E[p]]   { 0DB6:12B1-12E9 }
end;
{ RandomReal calls in listing order: 0DB6:10BF (3000*k/2 term), 0DB6:1113 ((k-1) term), 0DB6:11A0 (800 term), 0DB6:11DA ((k-1)*800 term);
  plus 0DB6:1090 for t when k >= 8. Operand order follows the pops; Real48 add and multiply commute, so only the association
  matters and it is the one written here. }

{ ---- 12F1 G 0DB6:12F1 ---- }
{ Random walk of two global market values. }
procedure UpdateMarketPrices;                              { far }
var a, b, c, d: Integer;
begin
  a := Random(DS:03A6 * 20);                               { 16-bit MUL (0DB6:12FB-1301); draw 1 (0DB6:1304) }
  b := Random(200);                                        { draw 2 (0DB6:1317) }
  DS:44CE := (b + DS:44CE) - a;                            { RealAdd then RealSub (0DB6:132F, 0DB6:1337) }
  if (DS:44CE < 150.0) or (DS:44CE > 800.0) then          { 0x88,0,0x1600 = 150.0 (0DB6:1352); 0x8A,0,0x4800 = 800.0 (0DB6:136C) }
    DS:44CE := Random(200) + 200;                          { draw 3, only on reset (0DB6:137F) }
  c := Random(DS:03A6 * 2);                                { SHL 1 (0DB6:139C); draw (0DB6:139F) }
  d := Random(20);                                         { draw (0DB6:13B2) }
  DS:44D4 := (DS:44D4 - d) + c;                            { RealSub then RealAdd (0DB6:13CF, 0DB6:13D7) }
  if (DS:44D4 < 15.0) or (DS:44D4 > 60.0) then            { 0x84,0,0x7000 = 15.0 (0DB6:13F2); 0x86,0,0x7000 = 60.0 (0DB6:140C) }
    DS:44D4 := Random(20) + 20                             { draw, only on reset (0DB6:141F) }
end;
{ Draw order is the listing's: Random(DS:03A6*20), Random(200), [Random(200) on reset], Random(DS:03A6*2), Random(20),
  [Random(20) on reset]. DS:44CE and DS:44D4 are Real48 scalars (3 words each). DS:44D4 is also element 0 of a per-player
  array: element p (p >= 1) is at DS:44D4 + 6*p, read as DS:44D4[p] in UpdateCarHouseMarket and ComputeScore. }

{ ---- 148B G 0DB6:148B ---- }
{ Ends the turn: game over if every player is out, otherwise moves to the next player still in the game and announces it. }
procedure NextPlayerTurn;                                  { far }
var allOut: Boolean; prev: Byte; i: Byte; msg: string;
begin
  allOut := True;
  for i := 1 to DS:4694 do allOut := allOut and (DS:04DD[i] <> 0);    { 0DB6:149A-14D6 }
  if allOut then begin                                     { 0DB6:14D8 }
    if DS:03A0 = 0 then begin                              { 0DB6:14DE }
      MessageBox('Коммерсант' {str_143d}, 'Увы, Вы обанкротились, прощайте!' {str_1448});  { 0DB6:14F3 }
      DS:1D0F := result;                                   { 0DB6:14F6 }
      proc_4454;                                           { far procedure called with push cs; call, 0DB6:14FA; screen wipe (outside DC10 range) }
      Halt(1)                                              { 0DB6:1500 }
    end
  end else begin
    DS:03A0 := 0;                                          { 0DB6:1505 }
    prev := DS:4695;                                       { 0DB6:150A }
    repeat
      if DS:4695 < DS:4694 then DS:4695 := DS:4695 + 1 else DS:4695 := 1   { 0DB6:1510-1524 }
    until DS:04DD[DS:4695] = 0;                            { 0DB6:152B }
    DS:03B1 := (DS:4695 <= prev);                          { 0DB6:1532-1540; True when the turn order wrapped }
    if DS:4694 > 1 then begin                              { 0DB6:1543 }
      msg := DS:4831[11 * DS:4695] + ', теперь Ваша очередь' {str_1475};   { Pascal string[10] at DS:4831 + 11*p, 0DB6:1555-1571 }
      MessageBox('Коммерсантъ' {str_1469}, msg);           { 0DB6:1576 }
      DS:1D0F := result                                    { 0DB6:157A }
    end;
    DS:447A := DS:44F2[DS:4695]                            { 3 words, 0DB6:1584-159F }
  end
end;

{ ---- 15E3 G 0DB6:15E3 ---- }
{ The exchange refuses to serve the player: a random insult (one names the player's car), then a refusal. }
procedure BrokerRefusesService;                            { far }
var roll: Byte; line: string;
begin
  roll := RandomRange(5);                                  { 0DB6:15F2-15F9 }
  if roll = 3 then DS:46A2 := DS:16F8[13 * DS:4878[DS:4695]]   { car name, Pascal string[12] at DS:16F8 + 13*car, 0DB6:1602-162A }
  else DS:46A2 := '';                                      { 0DB6:162C }
  line := DS:015E[$30 * roll] + DS:46A2;                   { insult 1..5 at DS:015E + 48*roll, 0DB6:163C-1658 }
  MessageBox('СЭР!' {str_15a7}, line);                     { 0DB6:165E }
  DS:1D0F := result;
  MessageBox('Биржа' {str_15ac}, 'К глубокому сожалению мы не можем ВАС обслужить!' {str_15b2});   { 0DB6:166F }
  DS:1D0F := result
end;

{ ---- 167B L 0DB6:167B ---- }
function ZeroPad2(n: Word): string;                        { far; retf 2 }
{ Str(n, s); if Length(s) = 1 then s := '0' + s (0DB6:169E-16CF; str_1679 '0'). }

{ ---- 16F0 L 0DB6:16F0 ---- }
function ZeroPad2Nested(n: Word): string;                  { near, nested in LoadScoreTable (static link bp+4); ret 4 }
{ Same as ZeroPad2 (0DB6:1713-1744; str_16ee '0'). }

{ ---- 1783 G 0DB6:1783 ---- }
{ Loads the 15-record score table of one score file, or fills it with empty records when the file does not exist. }
procedure LoadScoreTable(tableNo: Byte);                   { far; retf 2 }
var name: string; i: Byte;
begin
  name := 'Comers' {str_1763} + ZeroPad2Nested(tableNo) + '.rec' {str_176a};   { 0DB6:1798-17BC }
  if FileExists(name) then begin                           { 0DB6:17C1 }
    Assign(DS:3CE0, name); Reset(DS:3CE0, $2C);            { 44-byte records, 0DB6:1800-180E }
    for DS:468C := 1 to 15 do Read(DS:3CE0, DS:3D34[DS:468C]);   { 0DB6:1818-184C; each record at DS:3D34 + 44*i }
    Close(DS:3CE0)
  end else
    for DS:468C := 1 to 15 do begin                        { 0DB6:1860-190E }
      rec := DS:3D34[DS:468C];
      rec.name := '**********' {str_176f};                 { Name, String[10], at +0 }
      rec.valueA := 0; rec.valueB := 0; rec.valueC := 0;   { three Real48 at +0Bh, +11h, +17h (all words zero), 0DB6:189B-18D3 }
      rec.time := 0;                                       { Time, Longint at +1Dh }
      rec.score := 0;                                      { Score, Word at +21h }
      rec.date := 'DD-MM-YY' {str_177a}                    { Date, String[8] at +23h }
    end
end;
{ Record layout (0DB6:1883-1904): Name String[10] +00h; value A, B, C Real48 +0Bh, +11h, +17h; Time Longint +1Dh; Score Word +21h;
  Date String[8] +23h; 2Ch bytes. Field names follow spec/formats.md. }

{ ---- 1919 G 0DB6:1919 ---- }
{ Waits a number of seconds without counting them as play time. }
procedure WaitSeconds(sec: Byte);                          { far; retf 2 }
begin
  Delay(sec * 1000);                                       { 16-bit IMUL, low word pushed (0DB6:1923-192E) }
  DS:4552 := DS:4552 + sec                                 { Longint add (0DB6:1933-1945); shifts the play-time origin by the waited seconds }
end;

{ ---- 194F L 0DB6:194F ---- }
procedure PlayNote(a, b, len: Byte);                       { far; retf 6 }
{ Sound(RealRound(DS:1C4E[a] * DS:1C84[b])); Delay(len * 100); NoSound. Tables of Real48, stride 6, indexed by
  the first and second argument (0DB6:1968-19BA). }

{ ---- 19C0 L 0DB6:19C0 ---- }
function RandomRange(n: Byte): Byte;                       { far; retf 2 }
{ Random(n) + 1 (0DB6:19D4-19DA): uniform 1..n (n = 0 gives 1). }

{ ---- 19E6 G 0DB6:19E6 ---- }
{ Seconds of play since the origin DS:4552, from the clock. }
function ElapsedPlaySeconds: Longint;                      { far }
var t: Longint;
begin
  GetTime(DS:1D10, DS:1D12, DS:1D16, DS:1D18);             { hour, minute, second, hundredths, 0DB6:1A08 }
  t := DS:1D10 * 3600 + DS:1D12 * 60 + DS:1D16 - DS:4552;  { LongMul by $0E10 (0DB6:1A1D-1A22); minute*60 is a 16-bit MUL (0DB6:1A2C-1A2F); 0DB6:1A3D-1A48 }
  if t < 0 then t := t + 86400;                            { $15180 (0DB6:1A5E-1A61) }
  ElapsedPlaySeconds := t
end;

{ ---- 1A80 L 0DB6:1A80 ---- }
function FormatHMS(secs: Longint): string;                 { far; retf 4: the result pointer stays on the stack }
{ q := secs div 60; h := q div 60; result := ZeroPad2(h) + ':' + ZeroPad2(q mod 60) + ':' + ZeroPad2(secs mod 60)
  (0DB6:1A99-1B29; str_1a7e ':'). Hours are not reduced modulo 24. }

{ ---- 1B34 G 0DB6:1B34 ---- }
{ Recomputes the weighted Score of the current player p = DS:4695 (the Score word of the score record, spec/formats.md) and
  returns it rounded; proc_1ef8 stores it in DS:4876. }
function ComputeScore: Word;                      { far }
var S, T1, T2, Q: Real;
begin
  if DS:04C6[p] < 370 then DS:04C6[p] := 800;              { Time of the score record, Longint, stride 4; $172 / $320 (0DB6:1B4D-1B6F) }
  T1 := DS:4510[p] * DS:44CE;                              { 0DB6:1B84-1B9C }
  T2 := DS:452E[p] * DS:44D4;                              { scalar DS:44D4 (0DB6:1BB3-1BCB) }
  S := (((((DS:44F2[p] + DS:3FFA[p]) - DS:4018[p]) + DS:44C2) + DS:44C8) + T2) + T1;   { 0DB6:1C00-1C67 }
  if S < 1.0 then DS:44D4[p] := 1.0                        { 0x81,0,0 (0DB6:1C7E, 0DB6:1C9B) }
  else DS:44D4[p] := Sqr(Ln(S) / 3.0);                     { 0x82,0,0x4000 = 3.0 (0DB6:1CBD); RealSqr (0DB6:1CCA) }
  Q := DS:44D4[p];
  ComputeScore := RealRound(
      (((( 10.0 * Q * (100.0 / (LongToReal(DS:04C6[p]) / LongToReal(DS:03A3 + 1)) + 1.0)   { 100.0 = 0x87,0,0x4800 (0DB6:1DAE); 1.0 (0DB6:1DBE); 10.0 = 0x84,0,0x2000 (0DB6:1DE8) }
          + Ln(DS:4510[p] + 1.0) )                         { 0DB6:1D6A-1D76, added at 0DB6:1E00 }
          + Ln(DS:452E[p] + 1.0) )                         { 0DB6:1D3B-1D47, added at 0DB6:1E08 }
          + Sqr(DS:4878[p]) )                              { Longint square of the byte, then LongToReal (0DB6:1D08-1D18), added at 0DB6:1E10 }
          + Sqr(DS:487E[p]) ))                             { 0DB6:1CFD-1D00, added at 0DB6:1E18 }
end;
