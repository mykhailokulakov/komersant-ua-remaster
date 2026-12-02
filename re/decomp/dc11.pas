{ DC11 (KOM-17): U0DB6 1e2e..40ca — pseudo-Pascal, address order.
  Source: re/asm/0db6.asm lines 3021-6114 (0DB6:1E2E-40CA). Procedure headers use 0DB6:off; the bare 5-hex numbers in { } comments are LINEAR addresses (linear = 0DB6:0000 + off).
  Classification (DC10 rule G1-G3, re/decomp/dc10.notes.md on kom-16): 1e2e, 2b53, 2c30 are LIBRARY (their header carries the contract; the short pseudo-code is kept), the other nine are GAME. See dc11.notes.md.
  Conventions: Pascal calling order (first argument pushed first). 'frame' = the enclosing procedure's locals,
  reached through the hidden parent-bp argument (re/DECOMPILING.md). Real48 immediates are shown with the value
  `tools/real48.py AX BX DX` prints. Money values are Real48. DS names are proposals (dc11.globals.tsv).
  Called procedures outside the range are named in dc11.calls.tsv; the call sites keep the proposed names.
  The range is two blocks of code: a high-score record builder (1e2e, 1ef8), then the racetrack (225b) and the
  casino (2a8b..34cc: slot machine "Однорукий Джо" and roulette "Рулетка"). }

{ ---- DS variables used (see dc11.globals.tsv) ----
  current_player: Byte         DS:4695   index into the per-player arrays below
  player_money: array of Real  DS:44F2   element p at DS:44F2 + 6*p
  land: array of Real          DS:4510   same stride
  oil:  array of Real          DS:452E   same stride
  bet_amount: Real                 DS:448C   the bet just entered
  clock_offset: Longint        DS:4552   game clock = wall-clock seconds-of-day - clock_offset (0DB6:19E6)
  sound_on: Boolean            DS:469E
  last_key: Char               DS:1D0F
}

{ ====================================================================================================
  0DB6:1E2E  (0DB6:1E2E)  nested in 1ef8
  LIBRARY. Contract: function TodayString: string   -- result pointer at [bp+6], parent-frame link at [bp+4], 'ret 2'
  Purpose: today's date from DOS as 'D-MM-YY' (day unpadded, month and year padded to two digits).
  ==================================================================================================== }
function TodayString: string;                       { 0DB6:1E2E }
var year, month, day, dow: Word; s: string;
begin
  GetDate(year, month, day, dow);                   { 0DB6:1E5A U13F2.GetDate, args pushed year,month,day,dow }
  Str(day, s);                                      { 0DB6:1E74 StrLong(day, width 0, max 255) }
  if year < 2000 then year := year - 1900           { 0DB6:1E79 cmp 0x7d0 ; 0DB6:1E85 sub 0x76c }
                 else year := year - 2000;          { 0DB6:1E92 sub 0x7d0 }
  TodayString := s + '-' {str_1e2c} + Pad2(month)   { 0DB6:1EBF call 167b }
                   + '-' + Pad2(year);              { 0DB6:1EDC call 167b }
end;

{ ====================================================================================================
  0DB6:1EF8  (0DB6:1EF8)  far
  procedure InsertHighScore
  Purpose: build the current player's record, insert it into the 15-row high-score table by total score
  (best first), shifting lower rows down; high_score_rank gets the row (1..15) or stays 0 if not good enough.
  Table: row k is at DS:3D34 + 0x2c*k, k = 1..15 (row 1 = DS:3D60; row 0 is never read or written; k = 16 means "not placed").
  Row layout (0x2c bytes): +00 Name string[10]  +0b Money Real  +11 Land Real  +17 Oil Real
                           +1d PlayTime Longint  +21 Score Word  +23 Date string[8]
  ==================================================================================================== }
procedure InsertHighScore;                          { 0DB6:1EF8 }
var time_text: string;                              { [bp-0x102] }
    j: Byte;                                        { [bp-1] }
    row: ^HighScoreRow;                             { [bp-6] }
begin
  scratch_a := 0;                                { DS:468C := 0   0DB6:1F07 }
  time_text := FormatHMS(player_play_time[current_player]); { 0DB6:1F26 call 1a80, longint at DS:04C6 + 4*p }
  play_time_text  := time_text;                           { 0DB6:1F32 StrStore(DS:46A2, max 0x50) }
  score := ComputeScore;                            { 0DB6:1F38 call 1b34 -> DS:4876 }
  repeat
    scratch_a := scratch_a + 1;               { 0DB6:1F3E }
  until (scratch_a = 16) or (high_score_table[scratch_a].Score < score);   { 0DB6:1F42..0FABD: row[i].Score >= score continues }
  high_score_rank := 0;                             { DS:03A1 := 0   0DB6:1F5F }
  if scratch_a < 16 then begin                   { 0DB6:1F64 }
    high_score_rank := scratch_a;                { 0DB6:1F71 }
    j := 15;                                        { 0DB6:1F74 }
    while j <> scratch_a do begin                { 0DB6:1F78 }
      high_score_table[j] := high_score_table[j - 1];                     { 0DB6:1FAA MoveNoOverlap, 0x2c bytes, rows j-1 -> j }
      j := j - 1;
    end;
    row := @high_score_table[scratch_a];                    { 0DB6:1FB4..0DB6:1FC7 }
    row^.Name     := player_name[current_player];   { 0DB6:1FE5 StrStore max 10; names DS:4831 stride 11 }
    row^.Money     := player_money[current_player];          { 0DB6:1FF9.. DS:44F2 }
    row^.Land     := player_land[current_player];          { 0DB6:2023.. DS:4510 }
    row^.Oil      := player_oil[current_player];           { 0DB6:204D.. DS:452E }
    row^.PlayTime := player_play_time[current_player];     { 0DB6:2073 les ax,[di+4c6] -> +1d dword }
    row^.Score    := score;                         { 0DB6:2084 DS:4876 -> +21 }
    row^.Date     := TodayString;                   { 0DB6:2095 call 1e2e ; 0DB6:20A5 StrStore max 8 -> +23 }
  end;
end;

{ ====================================================================================================
  0DB6:225B  (0DB6:225B)  far
  procedure Racetrack      "Ипподром" {str_20ce}
  Purpose: four horses race; the player bets on one; payout = bet * that horse's odds.
  Locals: chosen: set of 0..15 [bp-0x22] (horses already picked; 32-byte temp at [bp-0x68]);
          lap[1..4]: Byte [bp-8..-5]; horse[1..4]: Byte [bp-4..-1]  (index 1..12 into the horse names);
          odds[1..4]: Real [bp-0x3a..]   (stride 6, base bp-0x40);
          pos[1..4]: Real  [bp-0x20..]   (stride 6, base bp-0x26);
          running[1..4]: Boolean [bp-0x3e..]; mishap_pending[1..4]: Boolean [bp-0x42..];
          finished: Boolean [bp-0x43]; winner: Byte [bp-0x44]; t0: Longint [bp-0x48].
  ==================================================================================================== }
procedure Racetrack;                                { 0DB6:225B }
var lane: Byte;   { DS:468D }  pick: Byte;  { DS:468C, later the lane the player bets on }
begin
  chosen := [];                                     { 0DB6:2278 SetLoad(empty set cs:20ae); SetStore }
  DrawWindow(3, 5, 77, 21, 'Ипподром' {str_20ce});  { 0DB6:229D, proc_0662; args 3,5,0x4d,0x15 }
  TextColor(3);
  for pick := 1 to 4 do begin                       { 0DB6:22A8..0DB6:242E, loop var DS:468C }
    lap[pick] := 0;                                 { 0DB6:22BA }
    pos[pick] := 3.0 {82 0000 4000};                { 0DB6:22CD }
    odds[pick] := (pick + 2) * RandomReal + 1.0 {81 0000 0000}; { 0DB6:22DC..0DB6:231B }
    repeat
      lane := RandomFrom1(12);                      { 0DB6:2324 call 19c0(0xc) -> DS:468D }
    until not (lane in chosen);                     { 0DB6:232E..0DB6:234A SetIn }
    chosen := chosen + [lane];                      { 0DB6:2357..0DB6:2381 }
    horse[pick] := lane;                            { 0DB6:2391 }
    Write(pick, '.', horse_name[horse[pick]]:14, ' ставка  1:' {str_20d7}, odds[pick]:1:1); WriteLn;  { 0DB6:23A5..0DB6:2409 }
    running[pick] := true;  mishap_pending[pick] := true;    { 0DB6:241A, 0DB6:2425 }
  end;
  WriteLn('______________________________________________' {str_20e3});   { 0DB6:2440 }
  TextColor(0);
  Write('Вы ставите на : ' {str_2112});             { 0DB6:2464 }
  repeat last_key := ReadKey; until last_key in [#27,'0'..'4'];   { 0DB6:2473..0DB6:2488, set cs:2123 }
  if last_key in [#27,'0'] then exit;               { 0DB6:248A..0DB6:249A, set cs:2143; jmp 0DB6:2A85 }
  Write('лошадь по кличке ' {str_2163});            { 10002 }
  TextColor(4);
  pick := Ord(last_key) - $30;                      { 10026 }
  Write(horse_name[horse[pick]]);  TextColor(0);    { 10038..0DB6:24FF }
  repeat                                            { 10064 }
    PutAt($2d, 6, '  Сколько:' {str_2175});         { 0DB6:250A call 0458 }
    bet_amount := ReadReal(1.0 {81 0000 0000}, 1.7000000000007894e+37 {86fc 4b63 4ca1});   { 10089 call 02d8 }
    if player_money[current_player] < bet_amount then begin     { 0DB6:255F RealCmp ; jae skips }
      last_key := MessageBox('Секретарь' {str_2180}, 'У Вас нет столько денег!' {str_218a});  { 0DB6:2571 }
      PutAt($28, 6, '            ' {str_21a3});     { 0DB6:2583 }
    end;
  until player_money[current_player] > bet_amount;              { 0DB6:25AD RealCmp ; ja. EQUAL repeats silently (cannot bet all money) }
  player_money[current_player] := player_money[current_player] - bet_amount;   { 0DB6:25DE RealSub }
  WriteLn('+++++++++++++++++++++++++++++++++++++++++++++++++' {str_21b0});   { 10171 }
  if sound_on then Sound(400 {0x190});              { 10180..0DB6:262B }
  GamePause(2);  NoSound;                           { 10194 call 1919(2): Delay(2000) and clock_offset += 2 }
  finished := false;                                { 0DB6:263C }
  t0 := GameClock;                                  { 0DB6:2641 call 19e6 }
  repeat                                            { 101AA: one sweep over the four lanes }
    for lane := 1 to 4 do begin                     { 0DB6:2655, DS:468D }
      if running[lane] then begin                   { 0DB6:265C }
        TextColor(lane + 1);                        { 0DB6:266C }
        PutAt(RoundToLong(pos[lane]) - 2, lane + 8, #32#32#$0B {str_21e2: 3 chars, 20 20 0B});   { 0DB6:2689..10204 }
        pos[lane] := pos[lane] + Random(2)
                     + 0.3000000000001819 {9a7f 9999 1999} * (RandomReal / odds[lane]);   { 10216..10296 }
        running[lane] := RandomReal > 0.000300000000000189 {aa75 5182 1d49};   { 10299..0DB6:275D  0.03% chance per tick to drop out }
        if RoundToLong(pos[lane]) >= 70 {0x46} then begin   { 0DB6:2778..102EC: dx>0, or dx=0 and ax>=0x46 }
          GotoXY(1, lane + 8);  ClrEol;                         { 0DB6:279B }
          pos[lane] := 3.0 {82 0000 4000};                      { 10314 }
          lap[lane] := lap[lane] + 1;                           { 0DB6:27CA }
          GotoXY(1, 14);  ClrEol;                               { 10333 }
          PutAt(1, 14, 'Круг ' {str_21e6});  Write(lap[lane]);  { 10349, 10364 }
          if sound_on then Sound(lap[lane] * 1000);             { 10373..0DB6:282C }
          Delay(400 {0x190});  NoSound;                         { 10395 }
          PutAt(9, 14, 'На очередной круг вышла лошадь ' {str_21ec} + horse_name[horse[lane]]);   { 0DB6:2874 }
          finished := (lap[lane] = 4);                          { 0DB6:287E..0DB6:288A   QUIRK: reset to false by any later lap }
          winner := lane;                                       { 0DB6:2890 }
        end;
      end
      else if mishap_pending[lane] then begin       { 0DB6:2895 }
        PutAt(9, 15, 'Лошадь ' {str_220c} + horse_name[horse[lane]]
                     + horse_mishap_text[RandomFrom1(3)]);        { 10439 call 19c0(3); texts DS:02FA + 20*r }
        mishap_pending[lane] := false;              { 0DB6:28FC }
      end;
      if sound_on then Sound(lane * 20);            { 10460..10472 }
      Delay(lane);  NoSound;                        { 0DB6:291D }
      Delay(lane * 10);                             { 10492 }
    end;
  until finished;                                   { 104A1: jne exit ; else jmp 0DB6:264A }
  clock_offset := clock_offset + (GameClock - t0);  { 0DB6:294B..104BF: race time does not count as game time }
  GotoXY(1, 14);  ClrEol;                           { 0DB6:2969 }
  PutAt(1, 14, 'Победила лошадь по кличке ' {str_2214} + horse_name[horse[winner]]);   { 10508 }
  if winner = pick then begin                       { 0DB6:29AB }
    bet_amount := odds[winner] * bet_amount;                { 0DB6:29DB RealMul }
    last_key := MessageBox('Поздравляю!' {str_222f},
                           'Вы выиграли ' {str_223b} + FormatMoney(bet_amount, 1));   { 0DB6:2A1F }
    player_money[current_player] := player_money[current_player] + bet_amount;   { 0DB6:2A4C }
  end else
    last_key := MessageBox('Увы!' {str_2248}, 'Вы проиграли!' {str_224d});   { 0DB6:2A7F }
end;

{ ====================================================================================================
  0DB6:2A8B  (0DB6:2A8B)  nested in 2af9; 'ret 6'
  procedure DrawReelSymbol(x, sym: Byte)       {x at [bp+8], sym at [bp+6]}
  Purpose: draw one slot-machine reel symbol: ' ' + glyph + ' ' at column x, row 4.
  ==================================================================================================== }
procedure DrawReelSymbol(x, sym: Byte);             { 0DB6:2A8B }
var color: Byte;
begin
  color := sym;  if color = 8 then color := 9;      { 0DB6:2A9A..10606 }
  TextColor(color);                                 { 0DB6:2AAD }
  PutAt(x, 4, ' ' {str_2a89} + Chr(marker_chars[sym]) + ' ');   { 10650: marker_chars[1..10], base DS:0349 }
end;

{ ====================================================================================================
  0DB6:2AF9  (0DB6:2AF9)  nested in 34cc; 'ret 2'
  procedure DrawReels      reels at frame[-1], frame[-2], frame[-3]
  Purpose: redraw the three slot-machine reel values of the casino frame at columns 0x30, 0x32, 0x34 and put the cursor on (2,10).
  ==================================================================================================== }
procedure DrawReels;                                { 0DB6:2AF9 }
begin
  TextBackground(0);
  DrawReelSymbol($30, frame.reel1);                 { 10677, ss:[bp4-1] }
  DrawReelSymbol($32, frame.reel2);                 { 10686, ss:[bp4-2] }
  DrawReelSymbol($34, frame.reel3);                 { 10695, ss:[bp4-3] }
  GotoXY(2, 10);                                    { 0DB6:2B3E }
  TextBackground(1);
end;

{ ====================================================================================================
  0DB6:2B53  (0DB6:2B53)  nested in 34cc; 'ret 2'
  procedure SpinAnimation  frame.shift = ss:[bp4-0x21] (1..7)
  LIBRARY. Contract: procedure SpinAnimation (needs the casino frame's byte at [bp4-0x21]).
  Purpose: one animation step: lamp counter 1..7 (7 wraps to 1), lamp marker in row 6, three sparkles.
  Random draws per call: 3 x Random(7) (sparkle column, +0x30) and 3 x Random(14) (sparkle colour, +2); nothing else.
  ==================================================================================================== }
procedure SpinAnimation;                            { 0DB6:2B53 }
var prev, i, r: Byte;
begin
  prev := frame.shift;                              { 0DB6:2B64 }
  if frame.shift < 7 then frame.shift := frame.shift + 1 else frame.shift := 1;   { 0DB6:2B6E..0DB6:2B81 }
  TextColor(12);  PutAt($37 - frame.shift, 6, #$0F {str_2b51});   { 0DB6:2B89..10708 }
  TextColor(15);  PutAt($37 - prev,        6, #$0F);              { 0DB6:2BAE..10729 }
  for i := 1 to 3 do begin                          { 0DB6:2BCC..10784 }
    r := Random(7);                                 { 10739 }
    GotoXY(r + $30, 2);                             { 10749 }
    r := Random(14) + 2;  TextColor(r);             { 10756..10765 }
    Write(#$0F:0);  { Output, width 0 }             { 10775 }
  end;
end;

{ ====================================================================================================
  0DB6:2C30  (0DB6:2C30)  nested in 2cb8; 'ret 4'
  LIBRARY. Contract: procedure PrintRouletteNumber(n: Byte)      n at [bp+6]
  Purpose: write n right-aligned in 3 columns at the roulette board cell for n.
  Board is 6 numbers per row: column = (n mod 6)*3 + 0x2c, row = n div 6 + 1.
  ==================================================================================================== }
procedure PrintRouletteNumber(n: Byte);             { 0DB6:2C30 }
begin
  GotoXY((n mod 6) * 3 + $2c, n div 6 + 1);         { 0DB6:2C49..0DB6:2C6C }
  Write(n:3);                                       { 0DB6:2C83 }
end;

{ ====================================================================================================
  0DB6:2CB8  (0DB6:2CB8)  nested in 34cc; 'ret 4'
  procedure DrawRouletteCell(n: Byte)         n at [bp+6]
  Purpose: draw cell n in its colour and un-highlight the previous cell (n-1, or 35 for n=0).
  Black cells are the set cs:2c98 = {0,1,2, 6,7,8, 12,13,14, 18,19,20, 24,25,26, 30,31,32}; all other
  numbers are red (36 cells, 0..35; 0 is in the black set).
  ==================================================================================================== }
const RouletteBlack = [0,1,2, 6,7,8, 12,13,14, 18,19,20, 24,25,26, 30,31,32];   { cs:2c98, 0DB6:2C98 }
procedure DrawRouletteCell(n: Byte);                { 0DB6:2CB8 }
var prev: Byte;
begin
  if n in RouletteBlack then TextBackground(0) else TextBackground(4);   { 0DB6:2CCF..10843 }
  if n = 0 then prev := $23 else prev := n - 1;     { 10848..0DB6:2CFA }
  if n = 0 then TextColor(4) else TextColor(2);     { 0DB6:2CFD..10875 }
  PrintRouletteNumber(n);                           { 0DB6:2D1A }
  TextColor(15);
  if prev in RouletteBlack then TextBackground(0) else TextBackground(4);   { 0DB6:2D2E..0DB6:2D47 }
  PrintRouletteNumber(prev);                        { 0DB6:2D4C }
end;

{ ====================================================================================================
  0DB6:2DA4  (0DB6:2DA4)  nested in 34cc; 'ret 2'
  procedure AskBet       frame: tries_left = ss:[bp4-6], forced_exit = ss:[bp4-0x13]
  Purpose: casino bet prompt shared by slot machine and roulette; takes the bet off the money and uses up one try.
  ==================================================================================================== }
procedure AskBet;                                   { 0DB6:2DA4 }
begin
  if frame.tries_left = 0 then begin                { 10911 }
    last_key := MessageBox('Вышибала' {str_2d55}, 'Уже поздно, закрываем' {str_2d5e});   { 10923 }
    frame.forced_exit := true;                      { 0DB6:2DCC }
    exit;
  end;
  repeat                                            { 10934 }
    TextColor(7);  GotoXY(2, 8);  ClrEol;           { 10937..10947 }
    PutAt(2, 8, 'Ваша Ставка:' {str_2d74});         { 10958 }
    bet_amount := ReadReal(0.0 {0000 0000 0000}, 1.7000000000007894e+37 {86fc 4b63 4ca1});   { 10971 call 02d8 }
    if player_money[current_player] < bet_amount then           { 0DB6:2E46 }
      last_key := MessageBox('Секретарь' {str_2d81}, 'У Вас нет столько денег!' {str_2d8b});   { 0DB6:2E58 }
  until player_money[current_player] >= bet_amount;             { 0DB6:2E85 jae ; equal is accepted (unlike the racetrack) }
  player_money[current_player] := player_money[current_player] - bet_amount;   { 0DB6:2EB6 }
  frame.tries_left := frame.tries_left - 1;         { 0DB6:2EDF  (also for a bet of 0) }
end;

{ ====================================================================================================
  0DB6:2F29  (0DB6:2F29)  nested in 34cc; 'ret 2'
  procedure ShowBalance      frame.leave = ss:[bp4-0xf]
  Purpose: show the player's money on row 10; if it is exactly zero, tell the player and set leave, which only the roulette
  reads (0DB6:3CC1, 0DB6:3F81); the slot loop ends only on a bet of 0 (je at 0DB6:3A01) (KOM-178, corrected).
  ==================================================================================================== }
procedure ShowBalance;                              { 0DB6:2F29 }
begin
  GotoXY(2, 10);  ClrEol;  TextColor(15);           { 0DB6:2F3E..0DB6:2F4B }
  PutAt(2, 10, 'У Вас на счету :' {str_2ee9} + FormatMoney(player_money[current_player], 1));   { 0DB6:2F8B, 0DB6:2F94 }
  if player_money[current_player] = 0.0 then begin          { 0DB6:2FB8 RealCmp vs 0 }
    last_key := MessageBox('Секретарь' {str_2efa}, 'Вы проигрались вчистую, пошли домой!' {str_2f04});   { 0DB6:2FCA }
    last_key := #$1B;                               { 0DB6:2FD0 (overwrites the key from the message box) }
    frame.leave := true;                            { 0DB6:2FD8 }
  end;
end;

{ ====================================================================================================
  0DB6:2FE9  (0DB6:2FE9)  nested in 34cc; 'ret 2'
  procedure SlotPayout      frame: reels ss:[bp4-1..-3] (1..10), multiplier Real at ss:[bp4-0x20]
  Purpose: payout multiplier of the three reels (0 = loss). Glyph of reel value v is DS:0349+v; v=10 is '$',
  v=3 is chr(3) (heart). Table on screen: "$$$ - 1:1000  $$ - 1:50  $ - 1:2 / три одинаковых - 1:50 /
  две одинаковых + $ - 1:10 / (две ♥) - 1:10" (str_3269..str_32c2).
  ==================================================================================================== }
procedure SlotPayout;                               { 0DB6:2FE9 }
var s: string[3]; p: Byte;
begin
  s := Chr(marker_chars[r1]) + Chr(marker_chars[r2]) + Chr(marker_chars[r3]);   { 0DB6:300E..0DB6:305C }
  p := Pos('$' {str_2fe3}, s);                      { 0DB6:306B }
  if p = 0 then mult := 0.0
           else mult := 2.0 {82 0000 0000};         { 0DB6:3079..0DB6:309F   one or more '$' }
  if s = '$$$' {str_2fe5} then mult := 1000.0 {8a 0000 7a00}        { 0DB6:30AF, 0DB6:30C5 }
  else if (r1 = r2) and (r2 = r3) then mult := 50.0 {86 0000 4800}  { 0DB6:30CE..0DB6:30FD }
  else if (r1 = r2) or (r2 = r3) or (r1 = r3) then begin            { 0DB6:3106..10C94: a pair }
    if p = 0 then begin                             { 10C99: no '$' at all }
      if ((r1 = 3) and (r2 = 3)) or ((r2 = 3) and (r3 = 3)) or ((r1 = 3) and (r3 = 3))
        then mult := 10.0 {84 0000 2000};           { 0DB6:3142..0DB6:318A }
        { other pairs without '$': mult stays 0 }
    end else begin                                  { 10CF4: with '$' }
      if ((r1 = 10) and (r2 = 10)) or ((r2 = 10) and (r3 = 10)) or ((r1 = 10) and (r3 = 10))
        then mult := 50.0 {86 0000 4800}            { 0DB6:319E..10D45: "$$" }
        else mult := 10.0 {84 0000 2000};           { 0DB6:31E9..10D58: pair + one '$' }
    end;
  end;
  { otherwise mult keeps the value from the '$' test: 0 or 2 }
end;

{ ====================================================================================================
  0DB6:34CC  (0DB6:34CC)  far
  procedure Casino         "Казино" {str_3204}
  Purpose: casino screen. Menu F1 slot machine ("Однорукий Джо"), F2 roulette ("Рулетка"), Esc leave.
  Locals: r1..r3 Byte [bp-1..-3] (reels, 1..10); bet_kind_value Byte [bp-4]; ball Byte [bp-5];
          tries_left Byte [bp-6]; n,a,b Word [bp-0xc,-0xa,-8]; k Word [bp-0xe]; leave Boolean [bp-0xf];
          has_color/has_parity/has_number Boolean [bp-0x10,-0x11,-0x12]; forced_exit Boolean [bp-0x13];
          acc Real [bp-0x1a]; mult Real [bp-0x20]; shift Byte [bp-0x21]; kmax Word [bp-0x24].
  The code after this procedure (0DB6:3FB2-40CA: strings 'Лучшие коммерсанты ', ' года', column header,
  'Правило подсчета очков...') belongs to 40cb (DC12), not here.
  ==================================================================================================== }
procedure Casino;                                   { 0DB6:34CC }
begin
  DrawWindow(3, 4, 77, 20, 'Казино' {str_3204});    { 0DB6:34ED; args 3,4,0x4d,0x14 }
  PutAt(10, 1, 'F1 - Однорукий Джо    F2 - Рулетка  Esc - Выход' {str_320b});   { 0DB6:34FC }
  ball := 35 {0x23};                                { 0DB6:34FF }
  tries_left := RandomFrom1(10) + 10;               { 11067: 11..20 visits to the money desk before closing }
  forced_exit := false;                             { 11072 }
  repeat                                            { label 11076: also the target of 'not leaving' at 0DB6:3FAB }
    leave := false;                                 { 11076 }
    repeat last_key := ReadKey; until last_key in [#27, #$BB {F1}, #$BC {F2}];   { 0DB6:351A..0DB6:352F, set cs:323b }
    FillWindow($B2);                                { 11095 call 5aab: window filled with chr(0xB2) }
    if last_key = #$BB then begin                   { 11098: F1 = slot machine }
      shift := 1;                                   { 0DB6:3542 }
      DrawWindow(8, 6, 72, 18, 'Однорукий Джо' {str_325b});   { 0DB6:3558; args 8,6,0x48,0x12 }
      r1 := RandomFrom1(10); r2 := RandomFrom1(10); r3 := RandomFrom1(10);   { 0DB6:355F, 0DB6:3569, 0DB6:3573 }
      WriteLn('$$$ - 1:1000    $$ - 1:50    $ - 1:2' {str_3269});          { 0DB6:3586 }
      WriteLn('Три одинаковых     - 1:50' {str_328e});                      { 11102 }
      WriteLn('Две одинаковых + $ - 1:10' {str_32a8});                      { 0DB6:35BE }
      WriteLn('                 - 1:10' {str_32c2});                        { 0DB6:35DA }
      PutAt($2f, 1, '┌───────┐' {str_32dc});  PutAt($2f, 2, '│       │' {str_32e6});   { 11155, 11164 }
      PutAt($2f, 3, '╞═══════╡' {str_32f0});  PutAt($2f, 4, '│       │');              { 11173, 11182 }
      PutAt($2f, 5, '╞═══════╡');             PutAt($2f, 6, '│       │');              { 11191, 0DB6:3640 }
      PutAt($2f, 7, '└───────┘' {str_32fa});                                          { 0DB6:364F }
      DrawReels;  ShowBalance;                      { 0DB6:3653, 0DB6:3657 }
      repeat                                        { 0DB6:365A }
        AskBet;                                     { 0DB6:365B }
        if forced_exit then exit;                   { 111BE: jmp 0DB6:3FAE }
        if bet_amount > 0.0 then begin                  { 0DB6:3678 RealCmp ; ja }
          TextBackground(0);  TextColor(4);         { 0DB6:3685, 0DB6:368D }
          n := Random(300) + 300;                   { 111F6: 300..599  (0x12c = 300) }
          a := n - Random(n div 2);                 { 11209..11218 }
          b := a - Random(a div 2);                 { 0DB6:36BE..11232 }
          acc := 0.0;                               { 11235 }
          for k := 1 to n do begin                  { 11247..11353 }
            if r3 = 10 then r3 := 1 else r3 := r3 + 1;                    { 0DB6:36FD..1126C: right reel always turns }
            if k < a then if r2 = 10 then r2 := 1 else r2 := r2 + 1;      { 0DB6:370F..11280: middle reel stops at k = a }
            if k < b then if r1 = 10 then r1 := 1 else r1 := r1 + 1;      { 11286..11297: left reel stops at k = b }
            SpinAnimation;  DrawReels;              { 0DB6:373B, 0DB6:373F }
            if sound_on then Sound(n + 40 - k);     { 0DB6:3742..0DB6:3753  (0x28 = 40) }
            if Odd(k) then Delay(2) else Delay(4);  { 0DB6:3758..0DB6:376E }
            NoSound;
            Delay(k div 10 + 8);                    { 0DB6:3778..0DB6:3786 }
            if k = a then Delay(25 {0x19});         { 0DB6:378E..0DB6:3797 }
            if k = b then Delay(50 {0x32});         { 0DB6:379C..11308 }
            acc := acc + 3.0 {82 0000 4000} + (k div 10 + 8);   { 0DB6:37AD..1133D: estimated ms spent }
          end;
          clock_offset := clock_offset + Round(acc / 1000.0 {8a 0000 7a00});   { 11356..1137C: ADD (time frozen) }
          SlotPayout;                               { 11381 }
          if mult = 0.0 then begin                  { 11393 }
            TextColor($84);                         { 1139D: red, blinking }
            PutAt($2d, 8, 'ВЫ ПРОИГРАЛИ!' {str_3304});   { 0DB6:384E }
            if sound_on then
              repeat                                { 0DB6:3858 }
                for n := 500 {0x1f4} to 2500 {0x9c4} do Sound(n);   { 0DB6:3858..0DB6:386F, no delay in the sweep }
                Delay(20);  NoSound;  Delay(40);    { 0DB6:3875..0DB6:3883 }
              until KeyPressed;                     { 0DB6:3888 }
          end else begin
            TextColor(6);                           { 0DB6:3897 }
            PutAt($1e, 8, 'ВАШ ВЫИГРЫШ : ' {str_3312});   { 11408 }
            Write(FormatMoney(bet_amount * mult, 1));   { 11436, 0DB6:38DC }
            if sound_on then begin                  { 11450 }
              n := 400 {0x190};
              for k := 1 to 6 do begin              { 0DB6:38FA..0DB6:394C }
                n := n + n div 12;  Sound(n);       { 0DB6:390C..11477 }
                Delay(200 {0xc8} - k * 10);  NoSound;   { 11486..11491 }
                Delay(40 {0x28} - k * 2);           { 0DB6:393D..0DB6:3942 }
              end;
              if n >= 400 then begin                { 0DB6:3951 }
                for k := n downto 400 do begin Sound(k); Delay(1); end;   { 0DB6:3956..0DB6:3971 }
                NoSound;
              end;
            end;
          end;
          last_key := ReadKey;  NoSound;            { 0DB6:397C, 0DB6:3982 (wait for a key) }
          player_money[current_player] := player_money[current_player] + bet_amount * mult;   { 0DB6:399B, 11521: also when mult = 0 (adds 0) }
          ShowBalance;                              { 11548 }
        end;
      until bet_amount = 0.0;                           { 0DB6:39EB..11561: bet 0 leaves the machine }
    end;
    if last_key = #$BC {F2} then begin              { 11566: roulette (reached by F2 in the menu or a keypress after a spin) }
      DrawWindow(9, 6, 71, 18, 'Рулетка' {str_3321});   { 11582; args 9,6,0x47,0x12 }
      for ds468c := 0 to 35 do DrawRouletteCell(ds468c);   { 0DB6:3A2A..0DB6:3A3D }
      TextBackground(1);  TextColor(2);             { 0DB6:3A42, 0DB6:3A4A }
      leave := false;                               { 0DB6:3A4F }
      GotoXY(1, 1);                                 { 0DB6:3A59 }
      WriteLn('F1 -  Цвет 1 - Черный  0 - Красный > 1:2' {str_3329});   { 0DB6:3A6B }
      WriteLn('F2 -       1 - Нечет   0 - Чет     > 1:2' {str_3352});   { 0DB6:3A87 }
      WriteLn('F3 - Число     > 1:36' {str_337b});                       { 11603 }
      WriteLn('Esc - Выход' {str_3391});                                 { 0DB6:3ABF }
      WriteLn('------------------------------------' {str_339d});        { 0DB6:3ADB }
      ball := 35;                                   { 0DB6:3AEA }
      repeat                                        { 0DB6:3AEE }
        TextBackground(1);  ShowBalance;            { 11651, 11657 }
        has_color := false;  has_parity := false;  has_number := false;  bet_kind_value := 0;   { 0DB6:3AFA..11666 }
        PutAt(2, 7, '                                  ' {str_33c2});   { 11676 }
        PutAt(2, 7, 'Вы ставите на ' {str_33e5});                         { 11685 }
        repeat last_key := ReadKey; until last_key in [#27, #$BB, #$BC, #$BD];   { 11689..0DB6:3B3D, set cs:33f4 }
        if last_key = #$BB {F1} then begin          { 116A2: colour }
          Write(' цвет - ' {str_3414});             { 0DB6:3B56..0DB6:3B60 }
          repeat last_key := ReadKey; until last_key in [#27, '0', '1'];   { 0DB6:3B65..0DB6:3B7A, set cs:341d }
          if last_key = '0' then begin TextColor(4); Write('Красный' {str_343d}); end        { 0DB6:3B7F..11707 }
          else if last_key = '1' then begin TextColor(0); Write('Черный' {str_3445}); end    { 11709..11731 }
          else if last_key = #27 then leave := true;                                         { 11733 }
          has_color := true;                        { 0DB6:3BDB }
          bet_kind_value := Ord(last_key) - $30;    { 11747 }
        end else if last_key = #$BC {F2} then begin { 1174D: parity }
          Write(' F2 - ' {str_344c});               { 11761 }
          repeat last_key := ReadKey; until last_key in [#27, '0', '1'];   { 11770..11785 }
          has_parity := true;                       { 11787 }
          bet_kind_value := Ord(last_key) - $30;    { 11793 }
          if last_key = '0' then Write(' Чет' {str_3453})         { 0DB6:3C3D }
          else if last_key = '1' then Write(' Нечет' {str_3458})  { 0DB6:3C5F }
          else if last_key = #27 then leave := true;              { 0DB6:3C7D }
        end else if last_key = #$BD {F3} then begin { 117E7: exact number }
          PutAt($10, 7, 'Число:      ' {str_345f});  { 0DB6:3C97 }
          GotoXY($17, 7);
          bet_kind_value := ReadInt(0, 35);         { 0DB6:3CAD call 00e9(min 0, max 0x23) }
          has_number := true;                       { 11813 }
        end else if last_key = #27 then leave := true;   { 11819 }
        if not leave then begin                     { 11821 }
          AskBet;                                   { 0DB6:3CCB }
          if forced_exit then exit;                 { 0DB6:3CCE }
          if bet_amount > 0.0 then begin                { 11848 }
            n := Random(200) + 200;                 { 1185B: 200..399 steps (0xc8 = 200) }
            acc := 0.0;                             { 11861 }
            for k := 1 to n do begin                { 11873..0DB6:3DAE }
              ball := ball + 1;  if ball = 36 {0x24} then ball := 0;   { 11889..11892 }
              DrawRouletteCell(ball);               { 0DB6:3D3B }
              if sound_on then Sound(100 {0x64});   { 0DB6:3D3E..0DB6:3D49 }
              Delay(2);  NoSound;  Delay(k div 2);  { 0DB6:3D52..0DB6:3D67 }
              acc := acc + 2.0 {82 0000 0000} + (k div 2);   { 0DB6:3D6C..0DB6:3D98 }
            end;
            clock_offset := clock_offset - Round(acc / 1000.0 {8a 0000 7a00});   { 11911..1193D: SUB (see Open questions Q3) }
            Sound(2000 {0x7d0});  GamePause(1);  NoSound;   { 11945..11951 }
            if has_number and (bet_kind_value = ball) then
              player_money[current_player] := player_money[current_player] + bet_amount * 36.0 {86 0000 1000};   { 11956..0DB6:3E5F }
            if has_parity and ((bet_kind_value + 1) mod 2 = (ball + 1) mod 2) then
              player_money[current_player] := player_money[current_player] + bet_amount * 2.0 {82 0000 0000};    { 0DB6:3E63..11A46: 0 = even (Чет) incl. ball 0 }
            if has_color then
              if ((bet_kind_value = 0) and not (ball in RouletteBlack))
              or ((bet_kind_value = 1) and (ball in RouletteBlack)) then      { 0DB6:3EF3..0DB6:3F1D }
                player_money[current_player] := player_money[current_player] + bet_amount * 2.0 {82 0000 0000};   { 0DB6:3F1F..0DB6:3F79 }
          end;
        end;
        ShowBalance;                                { 0DB6:3F7E }
      until leave;                                  { 0DB6:3F81 }
    end;
    last_key := MessageBox('Крупье' {str_348c}, 'Вы уже уходите? [1 - Да]' {str_3493});   { 0DB6:3F95 }
  until last_key in ['1', 'Y'];                     { 0DB6:3F9B..0DB6:3FA9, set cs:34ac = {'1','Y'}; jmp 11076 otherwise }
end;
