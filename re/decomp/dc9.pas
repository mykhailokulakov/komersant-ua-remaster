{ DC9 (KOM-15): U0AB6 1327..205A, code only.  Listing: re/asm/0ab6.asm lines 1825-2967.
  Addresses in comments are offsets in segment 0AB6 (the listing's first column is linear = 0AB6:0000 + offset); 0000:/0DB6: addresses carry their segment.  0AB6:205B.. is the 4000-byte screen image (data, not decompiled).
  Real48 immediates are shown as (AX,BX,DX) = decoded value from `tools/real48.py AX BX DX`.
  Russian text is quoted with its cs offset (0AB6:xxxx).  Names: see dc9.globals.tsv, dc9.calls.tsv.
  Every Write/WriteLn/WriteReal/WriteLong below writes to Output = DS:49FE; every Read/ReadLn to Input = DS:48FE.
  Stack frames (StackCheck, sub sp): proc_1327 0x262, proc_191c 0x10A0, proc_1c3a 0x102 bytes.
  Strings that the listing shows after a retf (str_18d3.. str_1c22) are inline literals of the procedure above them. }

const
  { Real48 constants used in this range }
  { 0AB6:13F5  (9F,2800,6E6B) = 2000000000.0   initial minimum }
  { 0AB6:14DA  (84,0000,5000) = 13.0 ;  also 1513 }
  { 0AB6:174D  (84,0000,4000) = 12.0 }
  { 0AB6:176B  (81,0000,0000) = 1.0 }
  { 0AB6:1DD7  (CD7C,CCCC,4CCC) = 0.05000000000001137  (the literal 0.05) }
  { DS:1C66 (bytes 89 16 86 12 D0 02, typed constant) = 261.6255653006956 ; note_freq[4] }

{ ------------------------------------------------------------------ }
{ 0AB6:1327 near-to-segment, called as far (push cs; call), retf 8.
  procedure price_chart(prices: array[1..12] of Real; name: string);
  Draws the "Биржевые ведомости" (stock news) bar chart of 12 monthly prices for one commodity
  `name`, plays one tone per bar, then waits for a key.  Stack args: [bp+0A] far ptr to 72 bytes
  (12 Real48), [bp+06] far ptr to string.  Locals: price copy at [bp-48..], title string [bp-148]. }
procedure price_chart(prices: array[1..12] of Real {copied to local, 1336-1344}; name: string {1349-1358});
var
  p: array[1..12] of Real;     { local copy, element i at [bp+6*i-4E]; overwritten below by bar heights }
  nm: string[255];             { [bp-148] }
  title: string;               { [bp-262] }
  { loop variable i is DS:468C (loop_index) }
  mn, mx: Real;                { [bp-156] min, [bp-150] max }
  k, step: Real;               { [bp-15C] rows per unit, [bp-162] units per row }
  h: Byte;                     { [bp-163] }
  j: Byte;                     { [bp-149] }
  i: Byte;                     { DS:468C is used as the loop variable }
begin
  p := prices;                 { MoveNoOverlap, 0x48 bytes, 133B-1344 }
  nm := name;                  { 134C-1358 }
  titled_box(6, 3, $4B {75}, $15 {21}, 'Биржевые ведомости' {0AB6:12E1});   { 135D-136E }
  TextColor(0);                { 1373 }
  Write('Изменение цен на ' {0AB6:12F4} + nm + ' в ' {0AB6:1306}:$28);    { 137B-13B3; string width 40 }
  Write(year {DS:03A8}:0, ' году.' {0AB6:130A}:0); WriteLn;             { 13B8-13DE }

  mn := 2000000000.0 {(9F,2800,6E6B)};  mx := 0;                          { 13E3-1401 }
  for i := 1 to 12 do begin    { 1407-14B7 }
    if p[i] < mn then mn := p[i];   { RealCmp, jae skip, 1436-145D }
    if p[i] > mx then mx := p[i];   { RealCmp, jbe skip, 1485-14AC }
  end;
  k    := 13.0 {(84,0,5000)} / (mx - mn);        { 14BA-14F2 }
  step := (mx - mn) / 13.0 {(84,0,5000)};        { 14F6-1528 }
  for i := 1 to 12 do          { 152C-15A4 }
    p[i] := Round((p[i] - mn) * k) + 1;         { LongToReal; height 1..14 rows }

  TextColor(15);                                 { 15A6 }
  for i := 2 to 16 do write_at(5, i, '│' {0AB6:1311});          { y axis, 15AE-15CF }
  for i := 6 to 64 do write_at(i, 16, '─' {0AB6:1313});         { x axis, 15D1-15F2 }
  write_at(5, 16, '└' {0AB6:1315});                             { 15F4 }
  write_at(5, 2,  #$18 {0AB6:1317; up arrow, CP866 18h});       { 1604 }
  write_at($41 {65}, 16, #$1A {0AB6:1319; right arrow});        { 1614 }
  for i := 1 to 12 do write_at(i*5 + 2, 16, '┬' {0AB6:131B});   { month ticks, 1624-164F }
  for i := 2 to 15 do          { 1651-16D9 }
    if odd(i) then begin       { shr al,1 ; jae skips even rows }
      GotoXY(2, i);
      Write(Real((15 - i) * step + mn) : 3 : 0);   { 166F-16BC: value label, width 3, 0 decimals }
      write_at(5, i, '┤' {0AB6:131D});
    end;
  TextColor(2);                { 16DC }
  for i := 1 to 12 do write_at(i*5 + 1, $11 {17}, month_names[i] {DS:0564+4*i});   { 16E4-171B }
  TextColor(14);               { 171B }
  for i := 1 to 12 do begin    { 1723-18BB }
    if sound_on {DS:469E} then
      Sound(Round(p[i] / 12.0 {(84,0,4000)} * note_freq_4 {DS:1C66=261.6255653006956} + 1.0 {(81,0,0)}));  { 172E-177D }
    Delay($50 {80}); NoSound; Delay($32 {50});    { 1782-1794 }
    TextColor(15);
    h := Round(p[i]);                              { 17A1-17BE }
    for j := 1 to h do write_at((i-1)*5 + 6, 16 - j, '▒▒▒' {0AB6:131F});          { bar face, 17C2-1805 }
    TextColor(8);
    h := Round(p[i]) - 1;                          { 180D-1830 }
    for j := 1 to h do write_at((i-1)*5 + 9, 16 - j, '█' {0AB6:1323});            { bar side, 1834-1877 }
    write_at((i-1)*5 + 9, 16 - Round(p[i]), '▄' {0AB6:1325});                     { bar top, 1877-18B6 }
  end;
  last_key {DS:1D0F} := read_key {not Crt.ReadKey: U0DB6.proc_01E4 returns scan+0x80 for extended keys};   { U0DB6.proc_01E4, 18C5-18CA }
end;                                               { retf 8 at 18D0 }

{ ------------------------------------------------------------------ }
{ 0AB6:191C far, retf.  Called from MAIN at 0000:0972.
  procedure new_year_screen;
  Year-change screen: saves the text screen, shows the two price charts (oil, land), then a greeting. }
procedure new_year_screen;
var
  saved: array[0..3999] of Byte;     { [bp-0FA0] }
  greeting: string;                  { [bp-10A0] }
begin
  Move(MemW[$B800:0], saved, $FA0 {4000});                       { 192B-193F }
  price_chart(oil_prices {DS:455A, 12 Real}, 'нефть' {0AB6:18D3});  { 1944-194F }
  ClrScr;                                                        { 1952 }
  price_chart(land_prices {DS:45A2, 12 Real}, 'землю' {0AB6:18D9}); { 1957-1962 }
  year_text {DS:46A2, string[80]} := Str(year {DS:03A8} + 1 : 4);            { LongInt, width 4, string[80], 1965-197A }
  if year = $7CF {1999} then begin                               { 197F }
    if sound_on {DS:469E} then begin                             { 198A }
      play_note(1, 5, 2); Delay($32); play_note(1, 5, 2); Delay($32);   { U0DB6.proc_194F (octave, semitone, duration) 1991-19BA }
      play_note(1, 5, 2); Delay($32); play_note(1, 1, 8);               { 19C1-19DF }
    end;
    last_key := message_box('Вперед' {0AB6:18DF}, 'К сияющим вершинам Бизнеса!' {0AB6:18E6});  { U0DB6.proc_0909, 19E4-19F3 }
    play_start_time {DS:4552, LongInt} := play_start_time + 2;   { start moves 2 s later: elapsed play time (now - play_start_time, 0DB6:1A08) shrinks by 2 s }   { 19F6-1A05 }
  end else begin
    greeting := 'С Новым ' {0AB6:190B} + year_text + ' Годом!' {0AB6:1914};   { 1A10-1A2F }
    last_key := message_box('Анонимка' {0AB6:1902}, greeting);                 { 1A0B, 1A34-1A39 }
  end;
  Move(saved, MemW[$B800:0], $FA0);                              { restore screen, 1A3C-1A50 }
  Window(2, 3, $4F {79}, $17 {23});                              { 1A55-1A61 }
end;                                                             { retf at 1A69 }

{ ------------------------------------------------------------------ }
{ 0AB6:1C3A far, retf.  Called from MAIN at 0000:5B29.
  procedure title_and_registration;
  Credits screen, sound toggle by the first key, player count (1..5) and player-name entry. }
procedure title_and_registration;
var
  n: Byte;                           { [bp-1] player count copy }
  s: string;                         { [bp-102] }
begin
  Window(2, 2, $4F {79}, $18 {24});  TextBackground(3);  TextColor(6);  ClrScr;   { 1C49-1C6A }
  intro_draw($24 {36});               { near call U0AB6.proc_0000, 1C6F-1C72 (DC8's range) }
  Window($B {11}, 3, $45 {69}, $A {10});  TextBackground(0);  TextColor(7);  ClrScr;   { 1C75-1C96 }
  write_at(2,    1, #$09 {0AB6:1A6A});   write_at($3A {58}, 1, #$09);       { 1C9B-1CB6 }
  write_at(2,    8, #$09);               write_at($3A {58}, 8, #$09);       { 1CBB-1CD6 }
  TextColor($C {12});  write_at(6, 2, 'КОММЕРСАНТЪ -' {0AB6:1A6C});        { 1CDB-1CEE }
  TextColor(3);  Write(' является не коммерческой программой,' {0AB6:1A7A}:0); WriteLn;   { 1CF3-1D12 }
  write_at($14 {20}, 3, 'свободной для тиражирования.' {0AB6:1AA0});       { 1D17-1D22 }
  write_at(5, 4, 'Будем благодарны Вам за Ваши предложения и замечания' {0AB6:1ABD});     { 1D27-1D32 }
  TextColor(15);  write_at($11 {17}, 6, '<<  Телефон для связи  >>' {0AB6:1AF2});         { 1D37-1D4A }
  TextColor(9);   write_at($E {14}, 7, '(044) 443-01-54' {0AB6:1B0C});                    { 1D4F-1D62 }
  TextColor($E {14});  Write('  Rada Ltd.  КИЕВ' {0AB6:1B1C}:0);                         { 1D67-1D86 }
  if sound_on {DS:469E} then
    for i {DS:468C} := 1 to $FA {250} do begin                       { 1D8B-1DC2 }
      Sound($139C {5020} - i * $14 {20});  Delay(8);                 { 1D9D-1DB8 }
    end;
  Delay($12C {300});  NoSound;                                       { 1DC4-1DCD }
  if RandomReal < 0.05 {(CD7C,CCCC,4CCC)} then                       { 1DD2-1DE5 }
    last_key := message_box('Rada' {0AB6:1B2E}, 'ДОБРО ПОЖАЛОВАТЬ В НЕСЧАСТНЫЙ БИЗНЕС!' {0AB6:1B33});  { 1DE7-1DF6 }
  { NOTE: no else: the next call runs in both cases (Open question 1) }
  last_key := message_box('Rada' {0AB6:1B2E}, 'ДОБРО ПОЖАЛОВАТЬ В ЧАСТНЫЙ БИЗНЕС!' {0AB6:1B59});    { 1DF9-1E08 }
  sound_on {DS:469E} := (last_key <> $D3);                           { 1E0B-1E18 }
  repeat                                                             { 1E1B-1E3B }
    last_key := message_box('Коммерсантъ' {0AB6:1B7C}, 'Количество игроков [1..5]' {0AB6:1B88});
  until last_key in ['1'..'5'] {set at 0AB6:1BA2: byte 6 = 3E};
  player_count {DS:4694} := last_key - $30;                          { 1E3D-1E45 }
  n := player_count;                                                 { 1E48-1E4B }
  for current_player {DS:4695} := 1 to n do begin                        { 1E4E-2054 }
    titled_box($F {15}, $A {10}, $41 {65}, $10 {16}, 'Бюрократ' {0AB6:1BC2});   { 1E61-1E72 }
    if sound_on then Sound($1E {30});                                { 1E77-1E82 }
    TextColor(3);
    Write('Игрок ' {0AB6:1BCB}:0, current_player:0, ' Вам необходимо зарегистрироваться' {0AB6:1BD2}:$28 {40}); WriteLn;   { 1E87-1EC5 }
    TextColor(4);
    if sound_on then Delay($2BC {700});  NoSound;                    { 1ECA-1EE2 }
    Write('Имя [10 букв] :' {0AB6:1BF5}:0);                          { 1EE7-1EFE }
    TextColor($E {14});
    i {DS:468C} := 1;                                                { 1F0B }
    repeat                                                           { 1F10-1F7F }
      if sound_on then repeat Sound(i * $A {10}) until KeyPressed;   { 1F15-1F2E: i is not changed in the loop }
      GotoXY($11 {17}, 2);  NoSound;                                 { 1F30-1F3B }
      Read(Input {DS:48FE}, player_names[current_player] {DS:4831 + 11*current_player, string[10]}:$A {10});  ReadLn;   { 1F40-1F65 }
      i := i + 1;                                                    { 1F6A }
    until length(player_names[current_player]) > 0;
    TextColor(7);  Write('____________________________' {0AB6:1C05}:0); WriteLn;   { 1F81-1FA0 }
    if sound_on then begin                                           { 1FA5-1FF7 }
      for i := 1 to $C8 {200} do begin                               { 1FAC-1FF5 }
        Sound($4E48 {20040} - i * $64 {100});  Delay(5);
        Sound(i * $64 {100});                  Delay(5);
      end;
    end;
    Delay($C8 {200});  NoSound;                                      { 1FF7-2000 }
    Write(player_names[current_player] + '   Приступайте к работе' {0AB6:1C22}:0);  WriteLn;   { 2005-203E }
    Delay($5DC {1500});                                              { 2043-2047 }
  end;
end;                                                                 { retf at 205A }
