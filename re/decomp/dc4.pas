{ DC4 (KOM-10): MAIN 0000:4399 to the end of the segment (0000:4399-5CFF).
  Source: re/asm/0000.asm (listing lines 5868-8145); procedure edges: re/procs.tsv.

  Conventions
  - Addresses are linear (segment 0000, so linear = offset). `{0000:4399}` is the instruction the statement comes from.
  - Calling convention and Real48 register order: re/DECOMPILING.md. A Real is three words; in memory the
    word at +0 is the low word (exponent in its low byte), +2 the middle word, +4 the high word (sign = bit 7).
  - Every Real48 immediate is written as `Real(AX BX DX) = value`, with the value printed by
    `.venv/bin/python -I tools/real48.py AX BX DX` (registers as the code loads them: cx/si/di count as ax/bx/dx).
  - Names are provisional and come from re/decomp/dc4.globals.tsv; a trailing `?` marks a guess
    (reason in re/decomp/dc4.notes.md, Open questions).
  - Per-player arrays: the listing indexes them as `base + stride*p`, p = DS:4695 (cur_player). They are written
    here as name[p]. Strides: byte arrays 1, word arrays 2, Real arrays 6, string[10] 11, string[12] 13.
    Whether p is 0-based or 1-based is not settled (Open question 1); the listing base address is kept in
    dc4.globals.tsv so nothing depends on the answer.
  - `Out` is the Output text file at DS:49FE. Write(...) of a string/number goes through System.WriteString /
    WriteLong / WriteReal / WriteChar, each followed at the end of a statement by WriteLn+IOCheck (or WriteEnd+IOCheck
    when there is no line break). IOCheck calls are not repeated here.
  - Data between the procedures: 0000:412D-4398 (29 items: 26 strings and 3 sets) belongs to this task and is cited per use in
    PropertyExchange (str_ labels and sets 0000:421C, 0000:423C, 0000:4338); the data at 0000:50DD-5A90 (strings and sets) is cited in the routines that use it.
  - Variable names are those of dc4.globals.tsv with any trailing `?` dropped.
  - Far routines outside the range are described in dc4.calls.tsv. FmtNum(r, money) is 0DB6:0B1E; Msg(title, text)
    is 0DB6:0909; AskReal(lo, hi) is 0DB6:02D8; Frame(x1,y1,x2,y2,title) is 0DB6:0662; GetKey is 0DB6:01E4.
}

{ ---------------------------------------------------------------------------------------------------------
  0000:4399  proc_4399  procedure PropertyExchange;
  Key F4 (extended key 0xBE) from the main loop at 0000:5B95/05b99. Screen "Ваша Собственность": lists what the current
  player owns (house, car, land, oil), lets him sell one of them (D house, A car, Z land, N oil, ESC = leave).
  Land and oil sales go through the exchange rules (closed on Sunday, trip risk, panic on a big sale).
  Locals: s106, s206: string[255]; bp-6 limit: Real (frame 0x206 bytes, StackCheck 0x206 at 0000:439C).
  --------------------------------------------------------------------------------------------------------- }
procedure PropertyExchange;                                              {0000:4399}
var
  s106, s206: string;          { bp-0x106, bp-0x206 }
  limit: Real;                 { bp-6 }
begin
  Frame(10, 8, 70, 20, 'Ваша Собственность' {str_412d});                {0000:43A8-43B9}
  ClrScr;                                                                 {0000:43BE}
  WriteLn(Out, '      Наименование            Цена' {str_4140});          {0000:43C3-43DA}
  WriteLn(Out, '_______________________________' {str_4163});             {0000:43DF-43FA}

  if (house_rooms[p] <> 0) and (house_price <> 0.0) then begin           {0000:43FB-4422: RealCmp vs 0.0 at 0000:4417}
    s206 := '-комнатный        ' {str_418b} + FmtNum(house_price, 1);     {0000:444F-4479}
    WriteLn(Out, 'D. Дом ' {str_4183}, house_rooms[p]:0, s206);          {0000:4429-448B}
  end;
  if (car_type[p] <> 0) and (car_price <> 0.0) then begin                {0000:4490-44B7: RealCmp vs 0.0 at 0000:44AC}
    s106 := 'A. Автомобиль ' {str_419e} + car_names[car_type[p]];         {0000:44C4-44E8: DS:16F8 + 13*car_type}
    s206 := FmtNum(car_price, 1);
    WriteLn(Out, s106 + s206);                                            {0000:44ED-4519}
  end;
  s206 := 'Z. Земли       -       ' {str_41ad};                           {0000:451E-452E}
  WriteLn(Out, s206 + FmtNum(land_acres[p], 0) + ' акров' {str_41c5});    {0000:4533-4578}
  s206 := 'N. Нефть       -       ' {str_41cc};                           {0000:457D-458D}
  WriteLn(Out, s206 + FmtNum(oil_barrels[p], 0) + ' баррелей' {str_41e4});{0000:4592-45D7}
  TextColor(5);                                                           {0000:45DC}
  WriteLn(Out);                                                           {0000:45E4-45EE}
  WriteLn(Out, 'ESC - выход без продажи; D, A, Z, N - продажа' {str_41ee});{0000:45F3-460A}

  repeat last_key := GetKey until last_key in [#$1B,'A','D','N','Z','a','d','n','z']; {0000:460F-4625; set at 0000:421C}
  if last_key = #$1B then Exit;                                                {0000:4627-462E: goto 0000:50D9}

  if last_key in ['N','Z','n','z'] then begin                                  {0000:4631-4641; set at 0000:423C}
    { exchange checks, land and oil only }
    if player_sick_days[p] > 0 then begin proc_1d0d; Exit end;                {0000:4644-4655: near call 1d0d, no arguments}
    if exchange_closed_flag <> 0 then begin                                          {0000:4658-4686}
      Msg('Биржа' {str_425c}, 'Приходите в другой раз! ' {str_4262} + msg_text);
      Exit
    end;
    if weekday = 7 then begin                                             {0000:4689-46A2: DS:03A2}
      Msg('Биржа' {str_425c}, 'Сегодня воскресенье' {str_427b});
      Exit
    end;
    if car_type[p] = 0 then begin proc_1c73('Биржи' {str_428f}); Exit end;{0000:46A5-46BB: near call with a cs string}
    n := car_type[p];                                                     {0000:46BE-46D8}
    { chance of a trip event: Random < 0.01 / (n*n + 1) }
    if (RandomReal < Real(717A 0A3D 23D7) {= 0.010000000000005116} / (n*n + 1))   {0000:46DE-4707: LongToReal(n*n+1), RealDiv, RealCmp, jb}
       or (car_trip_flag[n] <> 0) then begin                              {0000:4709-471D}
      proc_1b21; Exit                                                     {0000:471F-4722: near call, no arguments}
    end;
    { oil_price_bc[p] = DS:44D4+6p, the BC of the player (Open question 2 closed, H2-3) }
    x := Round(oil_price_bc[p] / Real(0086 0000 1800) {= 38.0} - Real(0081 0000 0000) {= 1.0});  {0000:4725-4759}
    if not (car_type[p] >= x) then                                        {0000:475E-4777: unsigned byte vs signed long}
      if not (oil_price_bc[p] / 38.0 - 1.0 >= Real(0084 0000 0000) {= 8.0}) then begin  {0000:477B-47BB}
        proc_15e3; Exit                                                   {0000:47BD-47C2: far 0DB6:15E3}
      end;
  end;

  case last_key of
   'D','d': begin                                                         {0000:47C5-483B}
      cash[p] := cash[p] + house_price;  house_price := 0.0;  house_rooms[p] := 0;
      Exit
    end;
   'A','a': begin                                                         {0000:483E-48B1}
      cash[p] := cash[p] + car_price;    car_price := 0.0;    car_type[p] := 0;
      Exit
    end;
   'Z','z': begin                                                         {0000:48B4-4CC5}
      Write(Out, 'Сколько акров:' {str_4295});  {WriteEnd}                {0000:48BF-48D6}
      amount_entered := AskReal(Real(0081 0000 0000) {= 1.0},
                        Real(F4DA 8F27 4ECB) {= 9.99999999999859e+26});   {0000:48DB-48F1: far 0DB6:02D8, result DS:448C}
      if land_acres[p] < amount_entered then begin                                {0000:4910-492D}
        Msg('Простите' {str_42a4}, 'У вас нет столько земли' {str_42ad}); Exit
      end;
      limit := land_acres[p] / Real(0082 0000 0000) {= 2.0} * RandomReal
               + land_acres[p] / 2.0;                                     {0000:495F-49AD}
      if (amount_entered > limit)
         and (amount_entered > RandomReal * Real(008D 0000 7D20) {= 8100.0}
                       + Real(008B 0000 7A00) {= 2000.0}) then begin      {0000:49B6-4A04: RealCmp(threshold, amount_entered), jb}
        Msg('Брокер' {str_42c5}, 'Такая крупная продажа вызвала панику на бирже!' {str_42cc});
        f := RandomReal * Real(0082 0000 4000) {= 3.0} + Real(0082 0000 0000) {= 2.0};   {0000:4A1B-4A39}
        Str(f:1:2, scratch_string);                                               {0000:4A42-4A5C: StrReal(width 1, decimals 2, maxlen 80)}
        land_price := land_price / f;                                     {0000:4A61-4A81}
        land_price_history[month] := land_price;                             {0000:4A85-4AA4: index DS:03A6}
        Msg('Брокер', 'Цена на землю упала в ' {str_42fb} + scratch_string + ' раза до ' {str_4312} + FmtNum(land_price, 1));
        Msg('Брокер', 'Будете продавать?  [1 - да]' {str_431c});          {0000:4AF8-4B07}
        if not (last_key in ['1','Y']) then begin                              {0000:4B0A-4B18; set at 0000:4338}
          proc_31b5;                                                      {04b1a: near call, no arguments}
          land_price := land_price * Real(0082 0000 0000) {= 2.0};        {0000:4B1D-4B3B}
          land_price_history[month] := land_price;                           {0000:4B3F-4B5E}
          Exit                                                            {04b62: goto 0000:50D9}
        end
      end;
      cash[p]        := cash[p] + amount_entered * land_price;                    {0000:4B65-4BC4}
      land_acres[p]  := land_acres[p] - amount_entered;                           {0000:4BC8-4C11}
      land_sold[p]   := land_sold[p] + amount_entered;                            {0000:4C15-4C5E: DS:042E+6p}
      land_result[p] := land_result[p] + amount_entered * land_price;             {0000:4C62-4CC1: DS:046A+6p}
    end;
   'N','n': begin                                                         {0000:4CC8-50D5}
      Write(Out, 'Сколько баррелей:' {str_4358});  {WriteEnd}             {0000:4CD3-4CEA}
      amount_entered := AskReal(Real(0081 0000 0000) {= 1.0},
                        Real(F9DE 3978 013F) {= 1.0000000000007597e+28}); {0000:4CEF-4D05}
      if oil_barrels[p] < amount_entered then begin                               {0000:4D24-4D41}
        Msg('Простите', 'У вас нет столько нефти' {str_436a}); Exit
      end;
      limit := oil_barrels[p] / Real(0082 0000 0000) {= 2.0} * RandomReal
               + oil_barrels[p] / 2.0;                                    {0000:4D58-4DC1}
      if (amount_entered > limit)
         and (amount_entered > RandomReal * Real(0093 0000 7424) {= 500000.0}
                       + Real(0091 0000 4350) {= 100000.0}) then begin    {0000:4DCA-4E13: RealCmp(threshold, amount_entered), jb}
        Msg('Брокер', 'Такая крупная продажа вызвала панику на бирже!');
        f := RandomReal * Real(0082 0000 4000) {= 3.0} + Real(0082 0000 0000) {= 2.0};   {0000:4E2F-4E4D}
        Str(f:1:2, scratch_string);                                               {0000:4E56-4E70}
        oil_price_bc[0] := oil_price_bc[0] / f;                                       {0000:4E75-4E95}
        oil_price_history[month] := oil_price_bc[0];                               {0000:4E99-4EB8: DS:4554 + 6*DS:03A6}
        Msg('Брокер', 'Цена на нефть упала в ' {str_4382} + scratch_string + ' раза до ' + FmtNum(oil_price_bc[0], 1));
        Msg('Брокер', 'Будете продавать?  [1 - да]');
        if not (last_key in ['1','Y']) then begin                              {0000:4F1E-4F2C}
          proc_31b5;
          oil_price_bc[0] := oil_price_bc[0] * 2.0;                                   {0000:4F31-4F4F}
          oil_price_history[month] := oil_price_bc[0];                             {0000:4F53-4F72}
          Exit
        end
      end;
      cash[p]       := cash[p] + amount_entered * oil_price_bc[0];                      {0000:4F79-4FD8}
      oil_barrels[p]:= oil_barrels[p] - amount_entered;                           {0000:4FDC-5025}
      oil_sold[p]   := oil_sold[p] + amount_entered;                              {0000:5029-5072: DS:044C+6p}
      oil_result[p] := oil_result[p] + amount_entered * oil_price_bc[0];                {0000:5076-50D5: DS:0488+6p}
    end;
  end;
end;                                                                     {0000:50D9-50DC}

{ ---------------------------------------------------------------------------------------------------------
  0000:5294  proc_5294  procedure SecretaryReport;
  Key F9 (extended key 0xC3) from the main loop at 0000:5BB1/05bb5. Window "Секретарь": reminders for the current player
  and his oil/land trade totals. Ends by waiting for a key.
  Locals: s100, s200, s300: string[255] (frame 0x300).
  --------------------------------------------------------------------------------------------------------- }
procedure SecretaryReport;                                               {0000:5294}
var s100, s200, s300: string;                                            { bp-0x100, bp-0x200, bp-0x300 }
begin
  Frame(8, 9, 72, 19, 'Секретарь' {str_50dd});                           {0000:52A3-52B4}
  ClrScr;
  TextColor(3);                                                           {0000:52BE-52C1}
  Write(Out, 'На ' {str_50e7});                                           {0000:52C6-52DD}
  if month in [1,2,3,10,11,12] then                                       {0000:52E2-52F0: set at 0000:50EB, DS:03A6}
    Write(Out, 'отопление дома и ' {str_510b});                           {0000:52F2-5309}
  WriteLn(Out, 'энергетическую установку в этом месяце' {str_511d});      {0000:530E-5325}
  Write(Out, 'понадобится ' {str_5144}, oil_needed_this_month:3:0, ' баррл. нефти' {str_5151});   {0000:532A-5366: DS:44B6 Real, WriteReal width 3 decimals 0}
  WriteLn(Out);
  if loan_owed_to_you_day[month,p] > 0 then                                        {0000:536B-5385: word at DS:437E + 10*month + 2*p}
    WriteLn(Out, 'Вам должны вернуть деньги ' {str_515f}, loan_owed_to_you_day[month,p]:0, '-числа.' {str_517a});  {0000:5387-53D0}
  if loan_you_owe_day[month,p] > 0 then                                            {0000:53D5-53EF: word at DS:43F6 + 10*month + 2*p}
    WriteLn(Out, 'Вы должны вернуть деньги ' {str_5182}, loan_you_owe_day[month,p]:0, '-числа.');   {0000:53F1-543A}
  if player_in_court[p] <> 0 then                                                {0000:543F-544B: byte at DS:04E3+p}
    WriteLn(Out, 'Ваше дело находится на рассмотрении в суде' {str_519c});{0000:544D-5464}
  WriteLn(Out, 'Ваш день рождения ' {str_51c7}, birthday_day[p]:0, '-', birthday_month[p]:0);   {0000:5469-54BD: words DS:4672+2p, DS:467C+2p; '-' = 0x2d}
  if player_sick_days[p] > 0 then begin                                        {0000:54C2-54CE: byte DS:03BD+p}
    Write(Out, 'Доктор говорит, что Вам нужно полежать еще ' {str_51da}, player_sick_days[p]:0);   {0000:54D3-5503}
    n := player_sick_days[p];
    if n in [1,21,31] then       scratch_string := ' денек.' {str_5206}          {0000:550F-5532}
    else if n in [2..4, 22..24] then scratch_string := ' денька.' {str_520e}     {0000:5534-5552}
    else if n in [5..20, 25..30] then scratch_string := ' деньков.' {str_5217};  {0000:5559-5577: other n (0 excluded above, >31): scratch_string unchanged}
    WriteLn(Out, scratch_string);                                                 {0000:557C-5593}
  end;
  WriteLn(Out, '---------------------------------------------' {str_5221});          {0000:5598-55AF}
  TextColor(0);                                                           {0000:55B4}
  WriteLn(Out, '              Куплено       Продано        Результат' {str_524f});   {0000:55BC-55D3}
  { oil row: bought DS:0410+6p, sold DS:044C+6p, result DS:0488+6p (money format) }
  s100 := FmtNum(oil_bought[p], 0);  s200 := FmtNum(oil_sold[p], 0);  s300 := FmtNum(oil_result[p], 1);   {0000:55EA-567B}
  WriteLn(Out, 'Нефти  ' {str_5284}, s100:14, s200:14, s300:15);          {0000:55D8-5685: widths 0x0e, 0x0e, 0x0f}
  { land row: bought DS:03F2+6p, sold DS:042E+6p, result DS:046A+6p }
  s100 := FmtNum(land_bought[p], 0); s200 := FmtNum(land_sold[p], 0); s300 := FmtNum(land_result[p], 1); {0000:569C-572D}
  WriteLn(Out, 'Земли  ' {str_528c}, s100:14, s200:14, s300:15);          {0000:568A-5737}
  last_key := GetKey;                                                          {0000:573C-5741}
end;                                                                     {0000:5744-5747}

{ ---------------------------------------------------------------------------------------------------------
  0000:5748  proc_5748  procedure ShowYearResults;
  Called once, at 0000:5CD1, after the main loop ends. DS:03A3 is the year minus 1999 (its only store is 0000:0B01-0B07,
  `sub ax,0x7cf` on DS:03A8); 0DB6:1783 builds the file name "Comers<n>.rec" from it, so the loop is over the
  years played, not over the players (the player count is DS:4694). For i := 0 to year_minus_1999-1 it calls
  0DB6:1783(i) and 0DB6:40CB(i) and stops early on ESC. Key F8 (0xC2) in the main loop calls 0DB6:40CB(year_minus_1999-1) only.
  Local: last: Byte (bp-1).
  --------------------------------------------------------------------------------------------------------- }
procedure ShowYearResults;                                               {0000:5748}
var last: Byte;                                                          { bp-1 }
begin
  last := year_minus_1999 - 1;                                            {0000:5756-575C: DS:03A3, one byte}
  for loop_player_index := 0 to last do begin                             {0000:575F-5790: DS:468E is the loop variable (name kept from the globals table)}
    proc_1783(loop_player_index);                                         {0000:5772-5773: far 0DB6:1783}
    proc_40cb(loop_player_index);                                         {0000:577B-577C: far 0DB6:40CB}
    if last_key = #$1B then Break                                         {0000:5781-5788: DS:1D0F}
  end
end;                                                                      {0000:5792-5795}

{ ---------------------------------------------------------------------------------------------------------
  0000:57B9  proc_57b9  procedure PauseScreen;
  Key F10 (extended key 0xC4) from the main loop at 0000:5BEB/05bef (DR-1 F11 b). Saves the 80x25 text screen, then until
  a key is pressed fills random cells of video memory with the characters 0xB0/0xB1 in random colours, shows
  " К О М Е Р С А Н Т Ъ " and " П А У З А  " and the number of seconds passed, then restores the screen
  and adds the seconds to DS:4552 (longint).
  Locals (frame 0xFAA): saved: array[0..3999] of Byte (bp-0xFA0); secs: Word (bp-0xFA4);
  attr: Byte (bp-0xFA5); cell: Word (bp-0xFA2); vp: ^Byte, far pointer (bp-0xFAA/bp-0xFA8).
  --------------------------------------------------------------------------------------------------------- }
procedure PauseScreen;                                                   {0000:57B9}
var saved: array[0..3999] of Byte;  secs, cell: Word;  attr: Byte;  vp: ^Byte;
begin
  if proc_03a1 then                                                       {0000:57C8-57CD: far 0DB6:03A1, Boolean in AL}
    Move(Mem[$B800:0], saved, 4000)                                       {0000:57D1-57E5: colour text segment}
  else
    Move(Mem[$B000:0], saved, 4000);                                      {0000:57EC-5800: monochrome segment}
  TextBackground(0);                                                      {0000:5805-5808}
  last_second_seen := 0;                                                       {0000:580D-580F: DS:1D14 word}
  secs := 0;                                                              {0000:5812-5814}
  attr := (Random(8) shl 4) + Random(16);                                 {0000:5818-5833; Random(8) is called first}
  last_key := pause_fill_chars[Random(2)];                                        {0000:5837-5846: byte table DS:00E4 = B0 B1 DB 00; index 0..1 = $B0 '░', $B1 '▒'}
  repeat                                                                  {05849: loop head}
    GetTime(clock_hour, clock_minute, clock_second, clock_sec100);            {0000:5849-585D: U13F2.GetTime(@1d10,@1d12,@1d16,@1d18)}
    if clock_second <> last_second_seen then begin                              {0000:5862-5869}
      last_second_seen := clock_second;  Inc(secs)                              {0000:586B-5871}
    end;
    cell := Random(2000) + 1;                                             {0000:5875-587F: Random(0x7D0)+1}
    if RandomReal < Real(8D78 6E97 0312) {= 0.0019999999999988916} then   {0000:5883-5896}
      attr := (Random(8) shl 4) + Random(16);                             {0000:5898-58B3}
    if RandomReal < Real(8D78 6E97 0312) {= 0.0019999999999988916} then   {0000:58B7-58CA: second, independent draw}
      last_key := pause_fill_chars[Random(2)];                                    {0000:58CC-58DB}
    if proc_03a1 then vp := Ptr($B800, cell*2 - 2)                        {0000:58DE-58FA}
                 else vp := Ptr($B000, cell*2 - 2);                       {0000:5916-5929}
    vp[1] := attr;  vp[0] := Byte(last_key);                                   {0000:58FE-5914, 0000:592D-5940: attribute at +1, character at +0}
    TextColor(15);                                                        {0000:5943}
    proc_0458(28, 10, ' К О М Е Р С А Н Т Ъ ' {str_5796});                {0000:594B-5956: far 0DB6:0458(col,row,text)}
    TextColor($8F);                                                       {0595b: white, blink}
    proc_0458(32, 12, ' П А У З А  ' {str_57ac});                         {0000:5963-596E}
    TextColor(14);                                                        {0000:5973}
    Write(Out, secs:0);  {WriteEnd}                                       {0000:597B-5995: at the current cursor position}
  until KeyPressed;                                                       {0000:599A-59A3}
  last_key := GetKey;                                                          {0000:59A6-59AB: consumes the key; does not use its value}
  play_start_time_base := play_start_time_base + LongInt(secs);                           {0000:59AE-59BF: 32-bit add, low word DS:4552, high DS:4554}
  TextColor(14);  TextBackground(1);                                      {0000:59C3-59CE}
  if proc_03a1 then Move(saved, Mem[$B800:0], 4000)                       {0000:59D3-59F0}
               else Move(saved, Mem[$B000:0], 4000);                      {0000:59F7-5A0B}
end;                                                                     {0000:5A10-5A13}

{ ---------------------------------------------------------------------------------------------------------
  0000:5AB0  program entry (the EXE entry point CS:IP = 0000:5AB0): System.Init; Crt.Init; falls into proc_5aba.
  --------------------------------------------------------------------------------------------------------- }
{0000:5AB0} { System.Init; Crt.Init; }                                        {0000:5AB0-5AB5}

{ ---------------------------------------------------------------------------------------------------------
  0000:5ABA  proc_5aba  main program body (begin..end.) of the game.
  Sets up, runs the game loop on one key per pass, asks to confirm a quit, shows the final results and halts.
  Local: s100: string[255] (bp-0x100; the quit question).
  --------------------------------------------------------------------------------------------------------- }
procedure MainBody;                                                      {0000:5ABA}
var s100: string;
begin
  proc_0031;                                                              {05ac1: far 0DB6:0031, no arguments}
  ui_attr_48e5 := 2;  ui_attr_48e6 := 1;  ui_attr_48e7 := 15;  ui_attr_48e8 := 1;     {0000:5AC6-5AD5}
  byte_1d0e := 0;                                                         {0000:5ADA}
  if proc_03a1 then Move(Mem[$B800:0], start_screen_save, 4000)                 {0000:5ADF-5AFB: save the start screen to DS:1D1A}
               else Move(Mem[$B000:0], start_screen_save, 4000);                {0000:5B02-5B15}
  flag_469e := 0;                                                         {0000:5B1A}
  proc_084d;  proc_0c5c;  proc_1c3a;  proc_0d4d;                          {0000:5B1F-5B2E: far U0AB6, no arguments each}
  proc_1a62;                                                              {05b33: near MAIN, no arguments}
  ui_attr_48e5 := 2;  ui_attr_48e6 := 1;                                        {0000:5B36-5B3B: once, before the loop}
  repeat                                                                  {05b40: loop head (the jump back at 0000:5CCE goes here)}
    Window(2, 3, 79, 23);                                                 {0000:5B40-5B4C: 0x02,0x03,0x4F,0x17}
    proc_11c9;                                                            {05b51: near MAIN, no arguments (calendar tick loop, DC2)}
    Move(Mem[$B800:0], main_screen_save, 4000);                                {0000:5B54-5B67: save the screen to DS:2CBA}
    last_key := GetKey;                                                        {0000:5B6C-5B71}
    case last_key of
      #$BB: proc_1f4c;                                                    {0000:5B77-5B7E: F1}
      #$BC: proc_298c;                                                    {0000:5B81-5B88: F2}
      #$BD: proc_33a2;                                                    {0000:5B8B-5B92: F3}
      #$BE: PropertyExchange;                                             {0000:5B95-5B9C: F4, proc_4399}
      #$C2: proc_40cb(year_minus_1999 - 1);                                  {0000:5B9F-5BAF: F8, far 0DB6:40CB, one byte argument}
      #$C3: SecretaryReport;                                              {0000:5BB1-5BB8: F9, proc_5294}
      #$D3: flag_469e := 1 - flag_469e;                                   {0000:5BBA-5BCE: Del; flag toggles 0/1}
      #$C7: if game_speed_divisor = 2 then game_speed_divisor := 1 else game_speed_divisor := 2;     {0000:5BD0-5BE9: Home; DR-1 F11 a divisor}
      #$C4: PauseScreen;                                                  {0000:5BEB-5BF2: F10}
      'A':  begin                                                         {0000:5BF4-5C16: Latin capital A only}
              last_key := Msg('(c) 1991, Rada Ltd.' {str_5a14},
                         ' *** Commersant V1.0  ***   Kiev, tel. 443-01-54 ' {str_5a28});
              if last_key = #$0D then proc_57ae                                {0000:5C0A-5C11: far 0DB6:57AE, no arguments}
            end;
      #$1B: quit_flag := 1;                                               {0000:5C18-5C1C: ESC, DS:03A0}
    end;
    if quit_flag <> 0 then begin                                          {0000:5C21-5C26}
      s100 := player_name[p] {DS:4831 + 11*p, string[10]} ;               {0000:5C36-5C48}
      last_key := Msg('Коммерсантъ' {str_5a5a},
                 s100 + ', Вы действительно хотите выйти [1 - Да]?' {str_5a66});  {0000:5C2B-5C5C}
      if last_key in ['1','Y'] then quit_flag := 1 else quit_flag := 0;        {0000:5C5F-5C75: set at 0000:5A90}
      if quit_flag <> 0 then begin                                        {0000:5C78-5C7D}
        player_quit[p] := 1;                                              {0000:5C7F-5C86: byte DS:04DD+p}
        month := 1;  day_counter := 1;                                    {0000:5C8B, 05c91: DS:03A6, DS:03A4 words}
        loop_player_index := p;                                                      {0000:5C97-5C9A: DS:468E}
        proc_148b;                                                        {05c9d: far 0DB6:148B, no arguments; moves cur_player to the next player still in the game (wraps to 1), or Halt(1) with a message if all have quit and quit_flag was 0}
        if p < loop_player_index then Inc(year)                                 {0000:5CA2-5CAB: DS:03A8; unsigned compare of the two bytes after the call}
      end
    end;
    Move(main_screen_save, Mem[$B800:0], 4000);                                {0000:5CAF-5CC2: restore the saved screen}
  until quit_flag <> 0;                                                   {0000:5CC7-5CCE: jump back to 0000:5B40 while the flag is 0}
  ShowYearResults;                                                  {05cd1: proc_5748}
  proc_4454;  proc_61cc;  proc_4454;  proc_0049;                          {0000:5CD4-5CE3: far U0DB6, no arguments each}
  Halt(0);                                                                {0000:5CEB-5CED: xor ax,ax; System.Halt}
end.                                                                     {0000:5CF2-5CFF: zero padding to the segment end}
