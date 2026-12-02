{ dc12.pas -- U0DB6 40cb..end (KOM-18, DC12). Pseudo-Pascal, address order.
  Addresses: `0DB6:xxxx` (4 hex digits) is a segment offset; a bare 5-hex-digit number in a comment is the LINEAR address in re/image.bin as printed in re/asm/0db6.asm (linear = 0DB6:0000 + offset).
  Classification by the rule at the top of re/decomp/dc10.notes.md (commit ab18c62 on branch kom-16-dc10-classify-u0db6-procedures-contracts-for; not on main yet): game = pseudo-code,
  library = contract only. See dc12.notes.md for each verdict and its evidence.
  Real48 immediates are shown as  Real48(cx,si,di) = value  as printed by tools/real48.py.
  Procedure calls give the callee's proposed name (dc12.calls.tsv); every callee is outside this range
  and below 40cb unless marked. FormatAmount(r, m) stands for the 0b1e call with its string temporary left out. 'row'/'p' = current player index DS:4695 (1-based, Byte). }

{ ---------------------------------------------------------------------------------------------- }
{ 0DB6:40CB (0DB6:40CB)  procedure ShowHighScores(table_no: Byte);   { callers: MAIN 0000:09C9 and 0000:5BAA pass DS:03A3 - 1; MAIN 0000:577C passes DS:468E; 0DB6:541B passes DS:03A3 }   far, retf 2
  Shows the high-score table "Лучшие коммерсанты <2000+table_no> года" (table_no looks like the COMERSnn file
  number, Open question 7): saves the screen, lists 15 rows of DS:3D34, highlights the player's row, plays a jingle, waits for a key. GAME (G1, G2). }
procedure ShowHighScores(table_no: Byte);   { callers: MAIN 0000:09C9 and 0000:5BAA pass DS:03A3 - 1; MAIN 0000:577C passes DS:468E; 0DB6:541B passes DS:03A3 }
var
  is_mine: Boolean;            { [bp-1] }
  rec: ^HighScoreRow;          { [bp-6]:[bp-4], far pointer into DS:3D34 }
  tmp1, tmp2, tmp3: string;    { [bp-106h], [bp-206h], [bp-306h]; locals 0306h bytes in all }
  title: string;               { [bp-102h] }
begin
  MoveNoOverlap(src=B800:0000, dst=DS:2CBA, 4000);                    { 40cb+0x4e..11c4d: save screen (0FA0h) }
  title := 'Лучшие коммерсанты ' {str_3fb2 @0DB6:3FB2} + Str(2000 + table_no {0DB6:40F2..11c57: ax = param + 07D0h}, width 4)
           + ' года' {str_3fc6};                                       { StrLong(.., 4, DS:46A2, 0x50) at 0DB6:410A; concat 0DB6:412B..0DB6:413A }
  DrawTitledWindow(3, 2, 78 {4Eh}, 21 {15h}, title);   { 0662(x1,y1,x2,y2,title), pushes at 0DB6:410F..0DB6:411A; Open question 6 }
  TextColor(15);                                                        { 0DB6:4143 }
  Write('    ИМЯ          ГРОБЛИ       ЗЕМЛЯ         НЕФТЬ   ВРЕМЯ   ДАТА   ИТОГО' {str_3fcc}); WriteLn;   { 0DB6:4150..0DB6:4162 }
  TextColor(14);
  Write('_________________________________________________________________________' {str_4015}); WriteLn;    { 0DB6:4174..11ce6: 73 underscores }
  for DS:468C := 1 to 15 do                                             { 0DB6:418B..0DB6:4325; loop var is the global DS:468C }
  begin
    is_mine := (DS:03A1 = DS:468C) and (table_no = DS:03A3 - 1);      { 0DB6:4196..0DB6:41B6 }
    rec := Ptr(ds, 3d34h + 2Ch * DS:468C);                              { 0DB6:41B9..11d2c: record size 2Ch }
    if is_mine then TextColor(4) else TextColor(3);                     { 0DB6:41CF..0DB6:41E7 }
    Write(rec^.Name {+0x00, string[10]}:10);                            { 0DB6:41EC..11d55: width 0Ah }
    if not is_mine then TextColor(2);                                   { 0DB6:4204..0DB6:420D }
    Write(FormatAmount(rec^.A {+0x0b}, as_money=False):13);             { 0b1e at 0DB6:4230; width 0Dh }
    Write(FormatAmount(rec^.B {+0x11}, False):13);                      { 0DB6:4255 }
    Write(FormatAmount(rec^.C {+0x17}, False):13);                      { 0DB6:427A }
    if not is_mine then TextColor(14);                                  { 0DB6:4290..0DB6:4299 }
    Write(FormatSeconds(rec^.Time {+0x1d, Longint}):9);                 { 1a80 at 0DB6:42B5; width 9 }
    if not is_mine then TextColor(7);                                   { 0DB6:42CB..0DB6:42D4 }
    Write(rec^.Date {+0x23, string[8]}:9);                              { 0DB6:42E1..11e4b: width 9 }
    TextColor(15);
    WriteLn(rec^.Score {+0x21, Word as Longint}:6);                     { 0DB6:430A..11e7b: WriteLong width 6 }
  end;
  if DS:469E <> 0 then                                                  { 11e8f: sound on? }
  begin                                                                 { jingle, notes as (octave, semitone, duration) of PlayNote 194f }
    PlayNote(2,1,2); PlayNote(2,3,2); PlayNote(2,5,4);                  { 0DB6:4336..0DB6:435A }
    Delay(200);                                                         { 11ebd: 0C8h }
    PlayNote(3,1,8); PlayNote(3,5,2); PlayNote(3,3,2); PlayNote(3,1,4); { 0DB6:4366..0DB6:4397 }
    Delay(200);
    PlayNote(2,1,8);                                                    { 0DB6:43A3..0DB6:43AD }
  end;
  DS:1D0F := ReadKeyExt;                                                { 0DB6:43B0 }
  if DS:1D0F = 32 {20h} then                                            { 11f17: space }
    DS:1D0F := MessageBox('Правило подсчета очков в конце игры' {str_405f},
                          'Учитывается стоимость всего имущества, отношения с кредиторами и время.' {str_4083});  { 0DB6:43BE..0DB6:43CC }
  MoveNoOverlap(src=DS:2CBA, dst=B800:0000, 4000);                      { 0DB6:43CF..11f42: restore screen }
end;

{ ---------------------------------------------------------------------------------------------- }
{ 0DB6:43ED (0DB6:43ED)  procedure RestoreCell;  near, nested in 4454, hidden parent-frame arg [bp+4], ret 2.
  Purpose: copies one screen cell (word) from the backdrop buffer DS:1D18 to the video page, cell = (parent.x, parent.y).
  LIBRARY: contract only (no game state); full contract in dc12.notes.md "Library routines". }

{ 0DB6:4454 (0DB6:4454)  procedure ScreenWipeOut;  far, no args.
  Purpose: closing-rectangle wipe that redraws the screen from the backdrop buffer, then a 2000 Hz beep. LIBRARY: contract in dc12.notes.md. }

{ ---------------------------------------------------------------------------------------------- }
{ 0DB6:4599 (0DB6:4599)  nested procedure of 4796: AvoidCollapse;  near, ret 2, parent frame arg unused.
  Tells the player the sale was enough. GAME (G1: bankruptcy). }
procedure AvoidCollapse;
begin
  DS:1D0F := MessageBox('Судебный исполнитель' {str_455b @0DB6:455B},
                        'Вам удалось избежать краха, продолжайте!' {str_4570 @0DB6:4570});   { 12103..0DB6:45AE }
  MoveNoOverlap(src=DS:2CBA, dst=B800:0000, 4000);                      { 12114..12127: restore the screen saved in 4796 }
end;

{ ---------------------------------------------------------------------------------------------- }
{ 0DB6:4796 (0DB6:4796)  procedure Bankruptcy;  far, no args, locals 041Eh bytes.
  Bailiff sells the current player's assets (car, house, oil, land) at reduced prices, then the money owed to the
  player (debt_total) is recovered with a haircut; if money is still <= 0 the player is out (or the game ends). GAME (G1, G2, G3). }
procedure Bankruptcy;
var
  ratio: Real;                 { [bp-1eh]: price divisor, 2.0 or 3.0 }
  oil_unit, land_unit: Real;   { [bp-6] oil, [bp-0ch] land: price per unit after the haircut }
  oil_amt: Real;               { [bp-12h] barrels to sell }
  land_amt: Real;              { [bp-18h] acres to sell }
  s1, s2, s3, s4: string;      { [bp-21eh], [bp-11eh], [bp-31eh], [bp-41eh]: scratch }
begin
  p := DS:4695;
  s := 'Простите, но Вы прогорели! Вы должны ' {str_45db @0DB6:45DB} + FormatAmount(money[p], as_money=True);   { 12310..0DB6:47DF }
  DS:1D0F := MessageBox('Банкрот!' {str_45d2 @12132}, s);               { 12305, 12348 }
  ratio := LongToReal(Random(2) + 2);                                   { 0DB6:47EE..1235c: 2.0 or 3.0 }
  DS:46A2 := Str(ratio:1:2);                                            { 12373..12384: StrReal width 1, decimals 2 }
  DS:1D0F := MessageBox('Судебный исполнитель' {str_4601 @12161},
      'Будем продавать Ваше имущество по ценам в ' {str_4616 @12176} + DS:46A2 + ' раз ниже существующих' {str_4641 @0DB6:4641});  { 0DB6:482E..0DB6:4853 }
  MoveNoOverlap(src=B800:0000, dst=DS:2CBA, 4000);                      { 0DB6:4859..123cc: save the screen (restored in 4599 or at 0DB6:53F7) }
  DrawTitledWindow(12, 12, 68 {44h}, 21 {15h}, 'Акт на продажу имущества' {str_4658 @0DB6:4658});   { 0DB6:4871..123e3: x1,y1,x2,y2 as above }
  TextColor(0);                                                         { 0DB6:4886 }

  { --- 1. car: 12406..12512 --- }
  car_value := Round(car_value / ratio);                                { 0DB6:488E..1241c: DS:44C2 := LongToReal(RealRound(DS:44C2 / ratio)) }
  Write('1. Автомобиль ' {str_4671 @0DB6:4671});
  Write(car_name[ player_car_type[p] ] {DS:16F8 + 0Dh*DS:4878[p], 13-byte records, 0DB6:48CE..12446});
  Write(' ............... ' {str_4680 @0DB6:4680});
  Write(FormatAmount(car_value, True)); WriteLn;                        { 0DB6:48FD..12483 }
  Pause(2);                                                             { 1248c: 1919(2) }
  money[p] := money[p] + car_value;                                       { 0DB6:493E..124d8: DS:44F2 + 6*p }
  car_value := 0;                                                       { 0DB6:497C..0DB6:4988 }
  if money[p] > 0 then begin AvoidCollapse; exit end;                     { 0DB6:498E..1251a: RealCmp(money, 0); 'ja' }

  { --- 2. house: 0DB6:49BD..12640 --- }
  house_value := Round(house_value / ratio);                            { 0DB6:49BD..1254b: DS:44C8 }
  Write('2. Дом ' {str_4692 @0DB6:4692});
  Write(player_house_rooms[p] {DS:487E[p]}:0);                                 { 12564..12571: WriteLong width 0 }
  Write('-комнатный        ................ ' {str_469a @0DB6:469A});
  Write(FormatAmount(house_value, True)); WriteLn;                      { 12583..0DB6:4A49 }
  Pause(2);
  money[p] := money[p] + house_value;  house_value := 0;                  { 0DB6:4A55..0DB6:4AAE }
  if money[p] > 0 then begin AvoidCollapse; exit end;                     { 12614..12640 }

  { --- 3. oil: 12643..0DB6:4D99 --- }
  oil_unit := oil_price_bc[0] / ratio;                                        { 12643..12662: DS:44D4 / ratio -> [bp-6] }
  proceeds := player_oil[p] * oil_unit;                                  { DS:452E + 6*p; 12665..12699; proceeds = DS:448C }
  oil_amt  := player_oil[p];                                             { 0DB6:4B48..0DB6:4B5A }
  if Abs(money[p]) < proceeds then                                       { 0DB6:4B6C..126e7: RealCmp(money with sign bit cleared (and dh,7Fh), proceeds); 'jae' skips }
  begin                                                                 { sell only what covers the debt, rounded up by one unit }
    oil_amt  := Abs(money[p]) / oil_unit + 1.0;                          { 0DB6:4B9D..12721: + Real48(0081,0000,0000) = 1.0 }
    proceeds := oil_amt * oil_unit;                                     { 0DB6:4BCF..0DB6:4BED }
  end;
  player_oil[p] := player_oil[p] - oil_amt;                               { 12760..12797 }
  if player_oil[p] < 0 then player_oil[p] := 0;                           { 0DB6:4C4A..0DB6:4C7E }
  money[p] := money[p] + proceeds;                                        { 0DB6:4C93..0DB6:4CCD }
  Write('3. Нефть - ' {str_46be @0DB6:46BE} + FormatAmount(oil_amt, False) + ' Баррл. по ' {str_46ca @0DB6:46CA}
        + FormatAmount(oil_unit, True));                                { 0DB6:4CDC..12889: composed in a string, then written }
  Write('. Итого :' {str_46d6 @12236});
  Write(FormatAmount(proceeds, True)); WriteLn;                         { 0DB6:4D3B..0DB6:4D5C }
  Pause(2);                                                             { 0DB6:4D6A }
  if money[p] > 0 then begin AvoidCollapse; exit end;                     { 0DB6:4D6D..0DB6:4D99 }

  { --- 4. land: 0DB6:4D9C..0DB6:5050 --- }
  land_unit := land_price / ratio;                                      { 0DB6:4D9C..1291b: DS:44CE / ratio -> [bp-0ch] }
  proceeds  := player_land[p] * land_unit;                               { DS:4510 + 6*p; 0DB6:4DBE..0DB6:4DEE }
  land_amt  := player_land[p];                                           { 12961..12973 }
  if Abs(money[p]) < proceeds then                                       { 12985..0DB6:4E40 }
  begin
    land_amt := Abs(money[p]) / land_unit + 1.0;                         { 0DB6:4E4E..129da: + 1.0 }
    proceeds := land_amt * land_unit;                                   { 0DB6:4E88..0DB6:4EA6 }
  end;
  player_land[p] := player_land[p] - land_amt;                            { 0DB6:4EB9..0DB6:4EF0 }
  if player_land[p] < 0 then player_land[p] := 0;                         { 0DB6:4F03..0DB6:4F37 }
  money[p] := money[p] + proceeds;                                        { 0DB6:4F4C..0DB6:4F86 }
  Write('4. Земля - ' {str_46e0 @12240}, FormatAmount(land_amt, False), ' акр. по ' {str_46ec @0DB6:46EC},
        FormatAmount(land_unit, True), '. Итого :' {str_46d6}, FormatAmount(proceeds, True)); WriteLn;   { 0DB6:4F8A..0DB6:5013 }
  Pause(2);                                                             { 0DB6:5021 }
  if money[p] > 0 then begin AvoidCollapse; exit end;                     { 0DB6:5024..0DB6:5050 }

  { --- 5. money owed to the player (DS:3FFA, Вам должны): 0DB6:5053..0DB6:5257 --- }
  pct := LongToReal(Random(30) + 30);                                   { 0DB6:5053..12bcd: 30..59, in DS:448C }
  debt_total[p] := debt_total[p] * pct / 100.0;                                   { 0DB6:5071..12c2b: DS:3FFA + 6*p; / Real48(0087,0000,4800) = 100.0 }
  if debt_total[p] > 0 then                                                  { 0DB6:50DA..0DB6:50F1 }
  begin
    Write('5. Долг без ' {str_46f6 @12256}, pct:2:0, ' процентов - ' {str_4703 @12263}, FormatAmount(debt_total[p], True)); WriteLn;   { 0DB6:50F6..12cc2: WriteReal(f, pct, 2, 0) }
    money[p] := money[p] + debt_total[p];                                      { 0DB6:5167..0DB6:51C5 }
    debt_total[p] := 0;                                                      { 0DB6:51C9..0DB6:51E4 }
    for k := 1 to 12 do debt_balance[k, p] := 0;                      { 0DB6:51EA..12d89: DS:4042 + 6*(p-1) + 1Eh*(k-1) = base DS:401E + 1Eh*k + 6*p (array[1..12] of array[player]), 3 words each; k in DS:468E }
  end;
  if money[p] > 0 then begin AvoidCollapse; exit end;                     { 0DB6:522B..0DB6:5257 }

  { --- final statement: 0DB6:525A..0DB6:540A --- }
  Write('________________________________________________' {str_4711 @12271}); WriteLn;   { 0DB6:525A..12dd1: 48 underscores }
  Write('Итого Остаток Долга:' {str_4742 @0DB6:4742}, FormatAmount(Abs(money[p]), True)); WriteLn;   { 0DB6:5276..0DB6:52C3; and dh,7Fh at 0DB6:52A9 }
  if DS:469E <> 0 then                                                  { 0DB6:52C8 }
  begin                                                                 { 11-note farewell tune: PlayNote(octave, semitone, duration) then Delay }
    PlayNote(1,5,10); Delay(100);  PlayNote(1,5,10); Delay(50);         { 0DB6:52D2..0DB6:52F9 }
    PlayNote(1,5,3);  Delay(50);   PlayNote(1,5,7);  Delay(200);        { 0DB6:52FE..0DB6:5325 }
    PlayNote(1,8,10); Delay(200);  PlayNote(1,7,3);  Delay(50);         { 0DB6:532A..0DB6:5351 }
    PlayNote(1,7,7);  Delay(100);  PlayNote(1,5,3);  Delay(50);         { 0DB6:5356..0DB6:537D }
    PlayNote(1,5,7);  Delay(100);  PlayNote(1,5,3);  Delay(50);         { 0DB6:5382..0DB6:53A9 }
    PlayNote(1,5,7);  Delay(800 {320h});                                { 0DB6:53AE..0DB6:53BF }
  end;
  DS:1D0F := MessageBox('Прощайте ' {str_4757 @0DB6:4757} + player_names[p] {DS:4831 + 0Bh*p, string[10]},
                        'Буду Рада видеть Вас в любой удобный для Вас момент!' {str_4761 @0DB6:4761});   { 0DB6:53C4..0DB6:53F1 }
  MoveNoOverlap(src=DS:2CBA, dst=B800:0000, 4000);                      { 0DB6:53F7..12f6a: restore the screen }
  if DS:4694 {player_count} = 1 then
  begin                                                                 { single-player game (DS:4694 = 1): game over }
    ShowHighScores(DS:03A3);                                            { 0DB6:5416..0DB6:541B }
    Window(1, 1, 80, 25);                                               { 0DB6:541E..0DB6:542A }
    ScreenWipeOut;                                                      { 0DB6:5430 }
    Halt(1);                                                            { 0DB6:5433..0DB6:5436 }
  end
  else
  begin
    player_bankrupt[p] := 1;                                                   { 0DB6:543D..12fa4: DS:04DD + p }
    DS:468E := p;                                                       { 0DB6:5449..0DB6:544C }
    AdvanceToNextPlayer;                                                { 12fb0: 148b }
    DS:03A6 {month} := 1;  DS:03A4 {day?} := 1;                         { 0DB6:5453, 0DB6:5459 }
    if DS:4695 < DS:468E then Inc(DS:03A8 {year});                      { 0DB6:545F..12fc8: current player index wrapped to a lower number }
  end;
end;

{ ---------------------------------------------------------------------------------------------- }
{ 0DB6:5488 (0DB6:5488)  procedure OpenMusicFile;  far, no args.
  Opens COMCASE.CMR for reading as 2-byte records and records whether it exists. GAME by tie-break (Q3). }
procedure OpenMusicFile;
begin
  if FileExists('Comcase.cmr' {str_5470 @0DB6:5470}) then                   { 0DB6:5492..0DB6:549D }
  begin
    Assign(DS:3C5A {music_file}, 'comcase.cmr' {str_547c @0DB6:547C});      { 13004..13009 }
    Reset(DS:3C5A, 2);                                                  { 13013..13017: record size 2 }
    IOCheck;
    DS:46A1 := 1;                                                       { 13021 }
  end
  else DS:46A1 := 0;                                                    { 13028 }
end;

{ ---------------------------------------------------------------------------------------------- }
{ 0DB6:54D3 (0DB6:54D3)  procedure PlayMusicStep;  far, no args, locals 021Ah bytes.
  Reads the next 2-byte note record of COMCASE.CMR (wrapping at end of file), sounds it if sound is on and
  draws a flicker animation if the music display is on. GAME by tie-break (Q3). }
procedure PlayMusicStep;
var
  rec: array[0..1] of Byte;    { [bp-1ah], [bp-19h] }
  hi, lo, i: Byte;             { [bp-1bh] (hi/lo shift count), [bp-17h] loop }
  s: string[20];               { [bp-16h] }
begin
  if Eof(DS:3C5A) then begin Close(DS:3C5A); OpenMusicFile end;         { 13047..0DB6:551E }
  Read(DS:3C5A, rec);                                                   { 0DB6:54FF..13090 }
  octave   := rec[0] mod 10;  { DS:3CDA; index into note_freq (DS:1C4E), spec/comcase-cmr.md }   { 13098..0DB6:5544 }
  semitone := rec[0] div 10;  { DS:3CDB; index into semitone_ratio (DS:1C84), 13 = rest }        { 0DB6:5547..0DB6:5552 }
  gap := 1;  dur := 1;       { DS:3CDC (Byte) and DS:3CDD (Word) }      { 0DB6:5555, 0DB6:555A }
  hi := rec[1] div 16;                                                  { 0DB6:5560..0DB6:556B }
  for i := 1 to hi do gap := gap * 2;                                   { 0DB6:556E..0DB6:558D (Byte arithmetic) }
  gap := Round(gap * Real48(cd80,cccc,4ccc) {= 0.8000000000001819, printed by real48.py});     { 0DB6:558F..0DB6:55AE }
  lo := rec[1] mod 16;                                                  { 13111..0DB6:55BD }
  for i := 1 to lo do dur := dur * 2;                                   { 13120..0DB6:55DD (Word arithmetic) }
  dur := Round(dur * Real48(cd80,cccc,4ccc) {= 0.8000000000001819});   { 0DB6:55DF..0DB6:55FB }
  if DS:469E <> 0 then                                                  { 0DB6:55FE }
    Sound(Round(note_freq[octave] {DS:1C4E + 6*octave} * semitone_ratio[semitone] {DS:1C84 + 6*semitone}));   { 13165..0DB6:564C }
  if DS:469C <> 0 then                                                  { 131b1: music display on }
  begin
    Inc(DS:4696);  if DS:4696 = 16 then DS:4696 := 0;                   { 0DB6:565B..0DB6:566B }
    semitone := (DS:4696 + semitone) mod 10;                            { DS:3CDB is overwritten here; 0DB6:5670..0DB6:5685 }
    TextBackground(semitone);  GotoXY(1, semitone);  TextColor(semitone);   { 0DB6:5688..13201: uses the value before the 7 -> 13 replacement }
    s := '';                                                            { 13206: [bp-16h] := 0 }
    if semitone = 7 then semitone := 13;                                { 0DB6:56AA..13211 }
    for i := 1 to 10 do s := s + Chr(semitone);                         { 13216..13255; s is never written out (dead code, Q4) }
    ClrEol;                                                             { 13257 }
    for i := 1 to dur div 8 do                                          { 0DB6:56FC..0DB6:575A }
      WriteAt(Random(8) + Random(semitone) + 1,  Random(4) + Random(octave) + 1,  ' ' {str_54d1 @13031});   { 13277..132b1: x then y; 0458 }
  end;
  Delay(dur div 2);                                                     { 0DB6:575C..0DB6:5766 }
  NoSound;                                                              { 0DB6:576B }
  Delay(dur div 4);                                                     { 0DB6:5770..0DB6:577A }
  Delay(gap);                                                           { 0DB6:577F..0DB6:5785 }
end;

{ ---------------------------------------------------------------------------------------------- }
{ 0DB6:57AE (0DB6:57AE)  procedure ShowAuthorCredits;  far, no args, locals 046Ah bytes.
  A 20 x 5 credit box with a drop shadow rises from the bottom of the screen to row 16, waits for a key and
  disappears. The text is kept in an obfuscated 4 x 19 byte table at DS:0340. GAME by tie-break (Q3). }
procedure ShowAuthorCredits;
var
  author_rows: array[1..4] of string[19];   { [bp-92h] + 14h*row; the scratch string is [bp-46ah] / [bp-36ah] }
  saved: array[1..20, 0..4] of Word;  { [bp-26ah] + 10h*x + 2*y: the screen words under the box }
  x: Byte;                            { [bp-2], 1..20 }
  col: Byte;                          { [bp-1], 1..19 }
  top: Byte;                          { [bp-3], bottom row of the box, 30 down to 16 }
  y: Byte;                            { [bp-4], 0..4 }
  attr: Byte;                         { [bp-5] }
begin
  for row := 1 to 4 do                                                  { 0DB6:57BD..0DB6:5857 }
  begin
    author_rows[row] := '';                                                   { 13332: length byte := 0 }
    for col := 1 to 19 do
      author_rows[row] := author_rows[row] + Chr( author_rows_table[19*row + col] {DS:0340} + col );    { 13340..133a8: byte at DS:0340 + 13h*row + col, plus col }
  end;
  { decoded by the loop above, run on image.bin (command in PR-18): 1 '       Автор       ' 2 '   Харченко В.А.   ' 3 '  тел.  443-01-54  ' 4 '    КИЕВ   1991    ' }
  top := 30;                                                            { 133bc: 1Eh }
  if IsColorDisplay then                                                { 133c1: 03a1 }
  begin
    repeat                                                              { frame loop, 0DB6:586B..0DB6:5A71 }
      for y := 0 to 4 do                                                { 0DB6:586F..13534 }
        for x := 1 to 20 do
          if (top - y) < 26 then                                        { 0DB6:587D..133f0: signed compare with 1Ah; rows >= 26 are off screen }
          begin
            c := Cell(29 + x, top - y);                                 { 03dc(x+1Dh, top-y) }
            saved[x, y] := VideoWord[c];                                { 13418..13432: B800:2*c-2 }
            if ((y = 0) and (x <> 1)) or ((x = 20) and (y <> 4)) then   { 13436..0DB6:58EC }
              VideoAttr[c] := 7                                         { 0DB6:58EE..13473: shadow cell (bottom row and right column) }
            else if (x <> 20) and (y <> 0) then
            begin
              DS:1D0F := author_rows[5 - y][x];                               { 0DB6:592D..134ad: [bp + 14h*(5-y) + x - 92h] }
              VideoChar[c] := DS:1D0F;                                  { 0DB6:5950..0DB6:597A }
              if DS:1D0F in ['0'..'9'] {set literal at 0DB6:578E, bytes ff 03 at 0DB6:5794} then attr := 15 else attr := 2;   { 0DB6:597E..0DB6:5998 }
              VideoAttr[c] := attr + 16;                                { 0DB6:5998..13527: blue background (10h) }
            end;
          end;
      Delay(100);                                                       { 1353d: 64h }
      if top = 16 then DS:1D0F := ReadKeyExt;                           { 13546..13550 }
      for y := 0 to 4 do                                                { 13553..135c6: put back what was under the box }
        for x := 1 to 20 do
          if (top - y) < 26 then
            VideoWord[Cell(29 + x, top - y)] := saved[x, y];            { 13578..0DB6:5A58 }
      Dec(top);                                                         { 0DB6:5A68 }
    until top = 15;                                                     { 0DB6:5A6B..0DB6:5A6F }
  end
  else                                                                  { monochrome path: 0DB6:5A76..13605 }
    for row := 1 to 6 do                                                { upper bound 6, though only 4 lines are built (Q5) }
      WriteAt(30, row + 10, author_rows[row]);                                { 0DB6:5A81..135fe: 0458(x=30 {1Eh}, y=row+10 {0Ah}, s) }
end;

{ ---------------------------------------------------------------------------------------------- }
{ 0DB6:5AAB (0DB6:5AAB)  procedure FillWindow(ch: Char);  far, retf 2.
  Purpose: writes ch into every character cell of the current Crt window, attributes unchanged. LIBRARY: contract in dc12.notes.md. }

{ 0DB6:5B45 (0DB6:5B45)  procedure WriteStyledLine(var s: string; pad: Byte); far, retf 6.
  Purpose: writes pad spaces then s, colouring each character by class (digit, letter, other), then a newline. LIBRARY: contract in dc12.notes.md. }

{ 0DB6:61CC (0DB6:61CC)  procedure ShowToolkitAdvert;  far, no args.
  Purpose: two full-screen advert pages for the SoftMaker Tools toolkit and its vendor, each waiting for a key. LIBRARY: contract in dc12.notes.md. }
