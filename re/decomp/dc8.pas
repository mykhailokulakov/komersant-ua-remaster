{ DC8 (KOM-14): U0AB6 0000-1326 = 0AB6:0000-1326, listing re/asm/0ab6.asm lines 2-1824.
  Five procedures: proc_0000, proc_0097, proc_084d, proc_0c5c, proc_0d4d (re/procs.tsv).
  Pseudo-Pascal, address order. Linear addresses are written 0AB6:0000-style (the listing's own); "seg:off" is
  0AB6:off = 0AB6:0000+off. Names are ours (the EXE has no symbols). A name with ? is a guess, see dc8.notes.md.
  Calling convention and Real48: re/DECOMPILING.md. Real48 immediates are shown "AX BX DX = value", decoded by
  .venv/bin/python -I tools/real48.py AX BX DX (operand in cx:si:di is read as AX=cx, BX=si, DX=di).
  Screen cell index: U0DB6.proc_03dc(x, y) = (y-1)*80 + x (x, y 1-based); a text cell is a word (char, attr),
  video memory is B800:0000, so cell k (1-based) is at B800:2*(k-1).
  Strings after a procedure's retf (str_083c ..., str_0c4b ...) are the literals of the procedure that follows or
  precedes them (re/DECOMPILING.md "inline strings"); str_12e1..str_1325 (0AB6:12E1-1326) belong to
  proc_1327 (DC9) and are not decompiled here.
  Short names used below: i = DS:468C (loop_i), p = DS:4695 (player_idx), n = DS:4694 (player_count); the other
  names map to DS addresses in dc8.globals.tsv. }

type
  ScreenImage = array[1..2000] of Word;     { 80x25 text cells, 4000 bytes }

{ ---------------------------------------------------------------------------------------------------------
  U0AB6.proc_0000   0AB6:0000 (0AB6:0000-0094), near, args: ch: Byte (retn 2)
  Purpose: write the character ch into every cell of the current Crt window (chars only, attributes untouched).
  Near-called only from U0AB6.proc_1c3a at 0AB6:1C72 (outside this range). ---------------------------------- }
procedure FillWindowChars(ch: Byte);                       { 0AB6:0000 }
var x, y, x1, y1, x2, y2: Byte;                            { [bp-1],[bp-2], [bp-3..-6] }
begin
  x1 := WindMinX + 1;  y1 := WindMinY + 1;                 { DS:48F2, DS:48F3 (Crt window, 0-based) 0AB6:000E-001D }
  x2 := WindMaxX + 1;  y2 := WindMaxY + 1;                 { DS:48F4, DS:48F5, 0AB6:0020-002F }
  for x := x1 to x2 do                                     { 0AB6:0038-008F }
    for y := y1 to y2 do                                   { 0AB6:0048-0087 }
      Mem[$B800 : 2 * ScreenCellIndex(x, y) - 2] := ch;    { es:[di-2], di = 2*proc_03dc(x,y), 0AB6:006E-007D }
end;                                                       { retn 2 at 0AB6:0094 }

{ ---------------------------------------------------------------------------------------------------------
  U0AB6.proc_0097   0AB6:0097 (0AB6:0097-0839), near (called with push cs at 0AB6:0895), args:
      var newscreen: ScreenImage [bp+8, far ptr, pushed first]; mode: Byte [bp+6]; delay_ms: Byte [bp+4, pushed last]   (ret 8)
  Purpose: screen transition. Copies the current screen into a work buffer, then step by step overwrites the
  buffer with the new image in one of 10 patterns (mode 1..10), copies the buffer to video RAM after each step,
  waits delay_ms, and ends with a 60 Hz beep (Sound(60), Delay(2), NoSound). Any other mode value does nothing
  but the beep (jump 0AB6:0736 -> 0AB6:081F). Only call site: proc_084d at 0AB6:0895 (arguments pushed in order: image pointer, mode = Random(10)+1, delay 50). --- }
procedure ScreenTransition(var newscreen: ScreenImage; mode, delay_ms: Byte);   { 0AB6:0097 }
var
  N: ScreenImage;           { [bp-0xfa0]: copy of newscreen, 4000 bytes }
  W: ScreenImage;           { [bp-0x1f44]: work buffer = screen copy }
  color_adapter: Boolean;   { [bp-0xfa3]; written, never read in this procedure (?) }
  a: Byte;                  { [bp-0xfa1]  step counter (columns) in the column modes }
  b: Byte;                  { [bp-0xfa2]  row counter 1..25 (or step counter in the row modes) }
begin
  MoveNoOverlap(newscreen, N, 4000);                       { 0AB6:00A6-00B5 }
  color_adapter := U0DB6.proc_03a1;                        { 0AB6:00BA (IsColorAdapter?: INT 11h equipment bits) }
  MoveNoOverlap(Ptr($B800, 0)^, W, 4000);                  { 0AB6:00C3-00D7 }
  { In every mode, after each step: MoveNoOverlap(W, Ptr($B800,0)^, 4000); Delay(delay_ms) } 
  case mode of
    1: { new image's right part grows in from the left edge }                          { 0AB6:00E6-017D }
       for a := 1 to 80 do begin                           { until a = 0x50, 0AB6:0173 }
         for b := 1 to 25 do                               { until b = 0x19, 0AB6:0148 }
           Move(N[idx(81-a, b)], W[idx(1, b)], 2*a);       { W[1..a] := N[81-a..80] on row b }
         show; Delay(delay_ms)
       end;
    2: { new image's left part grows in from the right edge }                          { 0AB6:0187-021E }
       for a := 1 to 80 do begin
         for b := 1 to 25 do Move(N[idx(1, b)], W[idx(81-a, b)], 2*a);   { W[81-a..80] := N[1..a] }
         show; Delay(delay_ms)
       end;
    3: { rows: bottom of new image grows in from the top }                              { 0AB6:0228-02A7 }
       for b := 1 to 25 do begin
         Move(N[idx(1, 26-b)], W[idx(1, 1)], 160*b);       { W rows 1..b := N rows 26-b..25 }
         show; Delay(delay_ms)
       end;
    4: { rows: top of new image grows in from the bottom }                              { 0AB6:02B1-0330 }
       for b := 1 to 25 do begin
         Move(N[idx(1, 1)], W[idx(1, 26-b)], 160*b);       { W rows 26-b..25 := N rows 1..b }
         show; Delay(delay_ms)
       end;
    5: { whole screen scrolls right, new image enters from the left }                   { 0AB6:033A-0400 }
       for a := 1 to 80 do begin
         for b := 1 to 25 do begin
           Move(W[idx(1, b)], W[idx(2, b)], 158);          { 0x9e: shift row b right one cell }
           W[idx(1, b)] := N[idx(81-a, b)]                 { one word }
         end;
         show; Delay(delay_ms)
       end;
    6: { whole screen scrolls left, new image enters from the right }                   { 0AB6:040A-04C6 }
       for a := 1 to 80 do begin
         for b := 1 to 25 do begin
           Move(W[idx(2, b)], W[idx(1, b)], 158);
           W[idx(80, b)] := N[idx(a, b)]
         end;
         show; Delay(delay_ms)
       end;
    7: { whole screen scrolls down, new image enters from the top, bottom row first }   { 0AB6:04D0-0581 }
       for b := 1 to 25 do begin
         Move(W[idx(1, 1)], W[idx(1, 2)], $0F00);          { 3840 bytes = 24 rows down by one }
         Move(N[idx(1, 26-b)], W[idx(1, 1)], 160);         { new top row := N row 26-b }
         show; Delay(delay_ms)
       end;
    8: { whole screen scrolls up, new image enters from the bottom, top row first }     { 0AB6:058B-0635 }
       for b := 1 to 25 do begin
         Move(W[idx(1, 2)], W[idx(1, 1)], $0F00);
         Move(N[idx(1, b)], W[idx(1, 25)], 160);           { new bottom row := N row b }
         show; Delay(delay_ms)
       end;
    9: { comb: odd rows as mode 1, even rows as mode 2 }                                { 0AB6:063F-072F }
       for a := 1 to 80 do begin
         for b := 1 to 25 do
           if Odd(b) then Move(N[idx(81-a, b)], W[idx(1, b)], 2*a)         { 0AB6:065D-06A4 }
                     else Move(N[idx(1, b)], W[idx(81-a, b)], 2*a);        { 0AB6:06AB-06F2 }
         show; Delay(delay_ms)
       end;
    10: { from the middle: the 40-column strips next to the centre of N move to both screen edges }   { 0AB6:0739-081A }
       for a := 1 to 40 do begin                           { until a = 0x28, 0AB6:0815 }
         for b := 1 to 25 do begin
           Move(N[idx(41-a, b)], W[idx(1, b)], 2*a);       { W[1..a]     := N[41-a..40] }
           Move(N[idx(41, b)],   W[idx(81-a, b)], 2*a)     { W[81-a..80] := N[41..40+a] }
         end;
         show; Delay(delay_ms)
       end;
  end;
  Sound(60);  Delay(2);  NoSound                           { 0AB6:081F-0831, 0x3c = 60 Hz }
end;
{ idx(x,y) = U0DB6.proc_03dc(x, y); N[k]/W[k] address cell k at [bp+2k-0xfa2] / [bp+2k-0x1f46]; show = the copy
  of W to video at 0AB6:014F-0163 (and its twins). The "until" tests at the loop ends are written as the listing
  has them (cmp ...,0x50 / 0x19 / 0x28). }

{ ---------------------------------------------------------------------------------------------------------
  U0AB6.proc_084d   0AB6:084D (0AB6:084D-0C4A), far, no args
  Purpose: intro. Wipes in the title picture, runs the animated "tunnel" boxes, the title banner
  "    КОММЕРСАНТЪ" and a short four-note tune (intro_tune_notes[1..4]) until a key is pressed, then collapses the boxes.
  Called from MAIN at 0000:5B1F (then 0c5c at 0000:5B24, 1c3a at 0000:5B29, 0d4d at 0000:5B2E). ---------------------------- }
procedure Intro;                                           { 0AB6:084D }
var
  pic: ScreenImage;        { [bp-0xfa2] (0x10a2 frame) }
  tmp: string[255];        { [bp-0x10a2] one-char / substring temp for proc_0458 }
  tune_pos: Byte;          { [bp-1] }
begin
  intro_flag_469c? := 0;                                            { 0AB6:085C, flag ?, not read here }
  Randomize;                                               { 0AB6:0861 }
  Move(Mem[$0AB6:$205B], pic, 4000);                       { 0AB6:0866-087C; picture = text-screen image, DR-1 F3 }
  ScreenTransition(pic, Random(10) + 1, 50);               { 0AB6:0881-0895: pointer, then Random(10)+1 (0AB6:088B), then 0x32 }
  last_key := ReadKeyExt;                                  { 0AB6:0898 -> DS:1D0F }
  OpenCaseFile?;                                            { 0AB6:08A0  U0DB6.proc_5488, sets DS:46A1 }
  TextBackground(3);  ClrScr;                              { 0AB6:08A5-08AD }
  intro_boxes_colored := True;  i := 1;                            { DS:4699 := 1, DS:468C := 1, 0AB6:08B2-08B7 }
  repeat                                                   { 0AB6:08BE..0AB6:09BA (loop i = 1..12, exit when i = 12 at 0AB6:09BA) }
    if i < 4 then intro_text := Mem_str($101 + 7*i)        { 0AB6:08C2-08E4: ' Rada ', ' (c) ', ' 1991 ' (DS:0108,010f,0116) }
             else intro_text := '';                        { 0AB6:08EB }
    if i < 8 then                                          { 0AB6:08F0 }
      DrawBox?(4*i, i+1, 80-4*i, 24-2*i, intro_text);       { U0DB6.proc_0662, 0AB6:08F7-092F }
    if i < 8 then Delay(10*i) else Delay(160);             { 0AB6:0934-0951 (0xa, 0xa0) }
    NoSound;  Delay(10);                                   { 0AB6:0956-095F }
    if sound_enabled? then                                  { DS:469E, 0AB6:0964 }
      Sound(Round(semitone_ratio[intro_tune_notes[i]] * c3_base_freq));     { 0AB6:096B-09A5; intro_tune_notes = DS:00FC..0107 (1,3,5,3,5,6,5,6,8,8,5,1),
                                                             semitone_ratio = Real table DS:1C84+6k, c3_base_freq = DS:1C60 = 130.8127826503478 }
    if i = 12 then Delay(160);                             { 0AB6:09AA-09B5 }
  until i = 12;                                            { 0AB6:09BA (i := i+1 at 0AB6:08BE) }
  intro_boxes_colored := False;  NoSound;                          { 0AB6:09C4-09C9 }
  intro_text := '    КОММЕРСАНТЪ' {str_083c, cs:083c};      { 0AB6:09CE-09DC }
  TextColor(0);
  for i := 1 to 15 do begin                                { 0AB6:09E9-0A37 }
    TextColor(i);
    WriteAt(3, 1, Copy(intro_text, 16 - i, 15));           { 0AB6:09FD-0A24; Copy index 0x10-i, count 0xf }
    Delay(100)                                             { 0x64 }
  end;
  i := 3;  tune_pos := 5;  intro_flag_468d? := 1;  intro_tick := 0; sound_enabled? := True;   { 0AB6:0A39-0A4C }
  repeat                                                   { 0AB6:0A51-0BBB: one frame per pass }
    if i < 15 then Inc(i) else i := 4;                     { 0AB6:0A51-0A5E }
    TextColor((i - 4) mod 6 + 1);                          { 0AB6:0A63-0A74 (idiv 6, remainder; i>=4 so non-negative) }
    WriteAt(i + 2, 1, intro_text[i]);                      { 0AB6:0A79-0A9C, one letter of the banner }
    TextColor(0);
    if sound_enabled? then Delay(80);                       { 0AB6:0AA9-0AB4 (0x50) }
    if (i < 8) and sound_enabled? then                      { 0AB6:0AB9-0AC5 }
      Sound(Round(semitone_ratio[intro_tune_notes[i-3]] * c3_base_freq))    { 0AB6:0AC7-0B04; same tables as above }
    else NoSound;                                          { 0AB6:0B0B }
    if (i = 13) and sound_enabled? then begin               { 0AB6:0B10-0B68 }
      Sound(Round(note_freq[tune_pos] * d_ratio));       { Real48 table note_freq[1..9] = DS:1C4E+6k (tune_pos 2..5 = 65.4,130.8,261.6,523.3 Hz)
                                                             times DS:1C96 = 1.1224620483098988 }
      if tune_pos > 2 then Dec(tune_pos) else tune_pos := 5;   { 0AB6:0B55-0B60 }
      Delay(40)                                            { 0x28 }
    end;
    Inc(intro_tick);                                       { DS:4874, 0AB6:0B6D }
    if (intro_tick > 499) and cmr_file_open then begin     { 0x1f3, 0AB6:0B74-0B81; DS:46A1 }
      sound_enabled? := False;                              { 0AB6:0B83 }
      ReadNextCaseRecord?;                                  { U0DB6.proc_54d3, 0AB6:0B88 }
      intro_tick := 500                                    { 0x1f4, 0AB6:0B8D }
    end;
    WriteAt(i + 2, 1, intro_text[i])                       { 0AB6:0B93-0BB6 (redrawn in colour 0) }
  until KeyPressed;                                        { 0AB6:0BBB-0BC4 }
  NoSound;
  last_key := ReadKeyExt;                                  { 0AB6:0BCC }
  sound_enabled? := (last_key <> $D3);                      { 0AB6:0BD4-0BE1; $D3 = extended code 0x53 (Del) + 0x80 per proc_01e4 }
  for i := 10 downto 1 do                                  { 0AB6:0BE4-0C2A }
    DrawBox?(3*i, i+1, 80-3*i, 24-i, '' {str_084c});        { 0AB6:0BEF-0C25 }
  Window(1, 1, 80, 25);                                    { 0AB6:0C31-0C3D }
  Randomize                                                { 0AB6:0C42 }
end;

{ ---------------------------------------------------------------------------------------------------------
  U0AB6.proc_0c5c   0AB6:0C5C (0AB6:0C5C-0D4C), far, no args
  Purpose: draw the copyright line and the function-key bar at the screen edges: "Rada Ltd." and "1991" on row 1,
  and on row 25 the labels F1 Банк, F2 Рынок, F3 Биржа, F4 Хозяйство, F9 Секретарь, Esc Выход.
  Called from MAIN at 0000:5B24. ------------------------------------------------------------------------- }
procedure DrawCreditsAndKeyBar;                            { 0AB6:0C5C }
var s: string[255];                                        { [bp-0x100] }
begin
  TextBackground(0);  ClrScr;  TextColor(7);               { 0AB6:0C6B-0C7B }
  WriteAt(2, 1, 'Rada Ltd.' {str_0c4b});                   { 0AB6:0C80-0C8B }
  WriteAt(75, 1, '1991' {str_0c55});                       { 0x4b, 0AB6:0C90-0C9B }
  TextBackground(15);  TextColor(4);                       { 0AB6:0CA0-0CAB (0xf, 4) }
  for i := 0 to 5 do                                       { 0AB6:0CB0-0CE5 }
    WriteAt(frame_chars[0][i] + 7, 25, key_labels[i]);             { frame_chars[0] = DS:0178.. = 1,9,18,27,40,54; key_labels = 4-byte strings at DS:011E+4i:
                                                             ' F1',' F2',' F3',' F4',' F9','Esc' }
  TextColor(0);
  for i := 0 to 5 do begin                                 { 0AB6:0CF4-0D47 }
    s := '-' {str_0c5a} + menu_names[i];                    { 0AB6:0D16-0D38; menu_names = 11-byte strings at DS:0136+11i }
    WriteAt(frame_chars[0][i] + 3 + 7, 25, s)                     { 0AB6:0D12 }
  end                                                      { menu_names: 'Банк ','Рынок ','Биржа ','Хозяйство ','Секретарь ','Выход ' }
end;
{ NOTE: the listing prints the string stored by StrLoad+StrConcat as StrLoad('-') then StrConcat(menu_names[i]),
  i.e. '-' + 'Банк ' etc.; the text of the label starts right of the key name. }

{ ---------------------------------------------------------------------------------------------------------
  U0AB6.proc_0d4d   0AB6:0D4D (0AB6:0D4D-12E0), far, no args
  Purpose: starting-state initialisation of the random game data: base rates, per-month price histories, per-player
  random starting values and (?) birthdays. Runs once from MAIN at 0000:5B2E, after the intro, with the player count in
  DS:4694 already set. n = DS:4694, p = DS:4695 (player), i = DS:468C (loop index 1..12 -- 12 months?). ------- }
procedure InitRandomGameData;                              { 0AB6:0D4D }
var n: Byte;                                               { [bp-1] }
begin
  OpenCaseFile?;                                            { U0DB6.proc_5488, 0AB6:0D5B }
  rate_a? := (Random(15) + 7) / 100.0;                      { DS:4480; 87 0 4800 = 100.0; 0AB6:0D60-0D87: 0.07..0.21 }
  rate_b? := (Random(7) + 1) / 100.0;                       { DS:4486; 87 0 4800 = 100.0; 0AB6:0D8B-0DB0: 0.01..0.07 }
  base_x? := 200 + Random(200);                             { DS:44CE Real, 0AB6:0DB4-0DCE }
  per_player_real?[0] := 20 + Random(20);                             { DS:44D4 Real (element 0 of the array at DS:44D4, 6 bytes each), 0AB6:0DD2-0DEC }
  n := player_count;                                       { DS:4694, 0AB6:0DF0 }
  for p := 1 to n do                                       { 0AB6:0DF6-0E63 }
    per_player_real?[p] := Sqr(Ln(Random * 50000.0 + 50000.0) / 3.0); { RealMul 90 0 4350 = 50000.0 (0AB6:0E0B), RealAdd same (0AB6:0E18),
                                                             RealDiv 82 0 4000 = 3.0 (0AB6:0E2A), Ln 0AB6:0E25, RealSqr 0AB6:0E37, store 0AB6:0E51 }
  total_a? := (per_player_real?[1] * Random) / 4.0 + per_player_real?[1] / 4.0;     { DS:44B6, per_player_real?[1] = DS:44DA; RealDiv 83 0 0 = 4.0 at 0AB6:0E7B and 0AB6:0E95; 0AB6:0E65-0EB0 }
  for i := 1 to 12 do begin                                { 0AB6:0EB4-101C (until i = 0xc) }
    land_price_history[i] := 200 + Random(200);                    { Real, DS:459C+6i, 0AB6:0EBF-0EEF }
    oil_price_history[i] := 20  + Random(20);                     { Real, DS:4554+6i, 0AB6:0EF3-0F23 }
    for p := 1 to n do begin                               { 0AB6:0F27-1012 }
      credit_due_day[i, p] := 0;                                  { word, DS:43F6 + 10i + 2p, 0AB6:0F59 }
      debt_due_day[i, p] := 0;                                  { word, DS:437E + 10i + 2p, 0AB6:0F76 }
      debt_balance[i, p] := 0.0;                                { Real (3 words), DS:401E + 30i + 6p, 0AB6:0F97-0FA3 }
      credit_balance[i, p] := 0.0;                                { Real, DS:4186 + 30i + 6p, 0AB6:0FC6-0FD2 }
      credit_rate[i, p] := 0;                                  { byte, DS:430C + 5i + p, 0AB6:0FED }
      debt_rate[i, p] := 0                                   { byte, DS:4348 + 5i + p, 0AB6:1007 }
    end
  end;
  game_speed_divisor := 2;                                 { DS:4672 word, 0AB6:1021; name from DR-1 F11 a (reasoned there) }
  rand_a? := Random(3) + 1;                                 { DS:449E Real, 0AB6:1027-103F: 1..3 }
  word_4688? := Random(10) + 8;                                { word, 0AB6:1043-104F: 8..17 }
  word_468a? := Random(10) + 8;                                { word, 0AB6:1052-105E: 8..17 }
  byte_4691? := Random(50) + 50;                               { byte, 0AB6:1061-106D: 50..99 }
  byte_4692? := Random(50) + 50;                               { byte, 0AB6:1070-107C: 50..99 }
  for i := 0 to 11 do flags_3ff3?[i] := 0;                  { byte array, 0AB6:107F-109B }
  for p := 1 to n do begin                                 { 0AB6:10A3-12DA }
    pr_3ffa?[p] := 0.0;                                     { Real, DS:3FFA + 6p, 0AB6:10C5 }
    pr_4018?[p] := 0.0;                                     { Real, DS:4018 + 6p, 0AB6:10E6 }
    pr_4510?[p] := 50 + Random(50);                         { Real, 0AB6:10F8-1128: 50..99 }
    pr_452e?[p] := 150 + Random(150);                       { Real, 0AB6:112C-1158: 150..299 (0x96) }
    pr_44f2?[p] := pr_4510?[p] * base_x? + Random(20000)      { 0x4e20 = 20000: LongToReal(Random(20000)) pushed, then the product, RealAdd }
                  + 20000.0;                               { RealAdd 8f 0 1c40 = 20000.0 (0AB6:11A7); store 0AB6:11C9 }
    kind_a?[p] := Random(7) + 1;                            { byte, DS:4878+p, 0AB6:11D5-11E8 }
    kind_b?[p] := Random(7) + 1;                            { byte, DS:487E+p, 0AB6:11EC-11FF }
    U0DB6.proc_0fd1;                                       { 0AB6:1203 (uses p, per_player_real?[p], kind_a?[p], kind_b?[p]) }
    U0DB6.proc_12f1;                                       { 0AB6:1208 (uses DS:03A6, base_x?, per_player_real?[0]) }
    tbl_c2_value? := tbl_45e4?[kind_a?[p]];                         { Real -> DS:44C2, source DS:45E4 + 6*kind_a?[p], 0AB6:120D-1237 }
    tbl_c8_value? := tbl_4626?[kind_b?[p]];                         { Real -> DS:44C8, source DS:4626 + 6*kind_b?[p], 0AB6:123B-1265 }
    birthday_month?[p] := RandomOneBased(12);               { word, DS:467C + 2p, U0DB6.proc_19c0(0xc), 0AB6:1269-127E }
    if birthday_month?[p] = 2
      then birthday_day?[p] := RandomOneBased(28)           { word, DS:4672 + 2p; proc_19c0(0x1c), 0AB6:1292-12AB }
      else birthday_day?[p] := RandomOneBased(30);          { proc_19c0(0x1e), 0AB6:12AD-12C2 }
    flag_403b?[p] := 0                                      { byte, 0AB6:12C6-12CD }
  end
end;
