{ ============================================================================
  dc2.pas -- MAIN (segment 0000) 11c9..298b, decompiled by KOM-8 (DC2).
  Addresses are linear = offset in segment 0000 (re/asm/0000.asm), written 0000:xxxx or just xxxx.
  Calling convention and Real48 register layout: re/DECOMPILING.md, re/decomp/rtl.md.
  Real48 immediates: first operand = ax:bx:dx, second operand = cx:si:di (rtl.md line 16).
  Each one is shown with the value `.venv/bin/python -I tools/real48.py AX BX DX` prints for the
  triple (for a second operand, AX BX DX = the cx si di immediates).
  Names for DS variables are proposals: see dc2.globals.tsv. Names of far targets: dc2.calls.tsv.
  p = DS:4695 (current_player) in every array subscript below; "[p]" means
  element p of the array that starts at the cited address (see dc2.notes.md, "Array layout").
  Uncertain names/semantics carry a "?" and an entry in dc2.notes.md, "Open questions".
  The range 11c9..298b ends one byte before proc_298c. The string literals at 0000:284C..0000:2967
  (market, insurance) are in range by address but belong to proc_298c (DC3); they are not used here.
  ============================================================================ }

{ ---------------------------------------------------------------------------
  0000:11C9  procedure WaitForKeyWithDailyTick;                      (near, no args)
  Purpose: idle loop of a player's turn. Polls the DOS clock; each time the second changes (and
  is divisible by tick_divisor) one game day passes and that day's charges, bank maturities,
  events and the date panel are processed for the CURRENT player. Returns when a key is pressed
  (the key stays in the buffer: KeyPressed does not read it) or when the player goes bankrupt.
  Callers: not in this range (DC4: 0000:5B51). Locals: two string[255] at bp-0x100 and bp-0x200.
  Frame: 0x200 bytes. Nested helper called with the frame: MonthEnd (proc_020e, `push bp` first).
  --------------------------------------------------------------------------- }
procedure WaitForKeyWithDailyTick;
var s_title, s_text: string;   { bp-0x200, bp-0x100 }
begin
  repeat                                                          { 11d8 loop head }
    GetTime(clock_hour {1d10}, clock_minute {1d12}, clock_second {1d16}, clock_sec100 {1d18}); { 11ec }
    { tick condition, 11f1-120b: both must hold, else skip to the KeyPressed test at 1a45 }
    if (clock_second mod tick_divisor {4672}) = 0 then            { 11f6: div word [DS:4672] -> RTL error 200 if 0 }
    if clock_second <> last_tick_second {1d14} then               { 1205 }
    begin
      { ------- one game day -------- }
      rating {4876} := ComputeRating;                             { 120e  U0DB6.proc_1b34 }
      last_tick_second {1d14} := clock_second;                    { 1219 }
      inc(day_of_month {03a4});                                   { 121c  Word }
      inc(weekday {03a2});                                        { 1220  Byte }
      if weekday = 8 then weekday := 1;                           { 1224-122b }

      { --- hospital: bill on the last day (1230-12f3) --- }
      if hospital_days[p] {03bd} = 1 then                         { 1237 }
      begin
        { X = owed_to_player[p] / 100000.0 + cash[p] / 1000.0 }
        X := owed_to_player[p] {3ffa} / 100000.0 {91:0000:4350 -> 100000.0}   { 125c-1264 }
             + cash[p] {44f2} / 1000.0            {8a:0000:7A00 -> 1000.0};   { 1287-128f }  { RealAdd 1297 }
        { U05D0.proc_0000(base, spread, sign): see dc2.calls.tsv.  If spread <= 0 then spread := |spread|*base.
          It then sets amount {448c} := base + RandomReal * spread, replaces 0.0 by 1.0,
          and cash[p] := cash[p] + sign * amount }
        ApplyRandomCashChange(X,
            -20.0 {85:0000:A000 -> -20.0},                        { 129f-12a4: sign bit set: negative }
            -1.0  {81:0000:8000 -> -1.0});                        { 12aa-12af }  { call at 12b5 }
        { net effect: cash[p] := cash[p] - X*(1 + 20*RandomReal) }
        s_title := 'Cчет за лечение' {str_10bf};                  { 12ba; note the Latin "C" in the original }
        s_text  := 'Лечение стоило Вам ' {str_10cf} + FormatMoney(amount {448c}, 1); { 12c5-12e9 }
        last_key {1d0f} := ShowMessage(s_title, s_text);          { 12ee-12f3 }
      end;
      if hospital_days[p] > 0 then dec(hospital_days[p]);         { 12fd-130b }

      { --- end of month: the day counter ran past the month's last day (130f-1380) --- }
      if day_of_month > 28 then                                   { 130f: 0x1c }
        if month {03a6} = 2 then                                  { 1319 }
        begin
          if (year {03a8} mod 4 = 0) and (day_of_month = 30) then MonthEnd;   { 1323-1335: 0x1e }
          if (year mod 4 <> 0) and (day_of_month = 29) then MonthEnd;         { 1338-134f: 0x1d }
        end
        else if month in [4, 6, 9, 11] then                       { 1354-1363 }
        begin
          if day_of_month = 31 then MonthEnd                      { 1368-1370: 0x1f }
        end
        else if day_of_month = 32 then MonthEnd;                  { 1375-137d: 0x20 }
      { MonthEnd = MAIN.proc_020e (DC1). It is not entered with a normal `call`: `push bp; call` passes
        this routine's frame, so it can use this routine's two string locals. }

      { --- loan maturity: bank loan due today (1380-14f3) --- }
      if loan_due_day[month, p] {43f6 + 10*m + 2*p} = day_of_month then        { 1395-139d }
      begin
        cash[p]       := cash[p] - loan_amount[month, p] {4186 + 30*m + 6*p};  { 13bd-13ea RealSub, store 1404 }
        owed_by_player[p] {4018} := owed_by_player[p] - loan_amount[month, p]; { 142b-1458, store 1472 }
        loan_amount[month, p] := 0;                               { 1499-14a5 }
        loan_due_day[month, p] := 0;                              { 14c2 }
        if cash[p] < 0.0 {0:0:0 -> 0.0} then                      { 14d5-14ec RealCmp, jae 14f6 }
        begin
          Bankruptcy;                                             { 14ee  U0DB6.proc_4796 }
          exit;                                                   { 14f3 -> 1a51, leaves the whole routine }
        end;
      end;

      { --- deposit maturity: money the player lent to the bank is returned (14f6-1638) --- }
      if deposit_due_day[month, p] {437e + 10*m + 2*p} = day_of_month then     { 150b-1513 }
      begin
        cash[p] := cash[p] + deposit_amount[month, p] {401e + 30*m + 6*p};     { 1533-1560, store 157a }
        owed_to_player[p] {3ffa} := owed_to_player[p] - deposit_amount[month, p]; { 15a1-15ce, store 15e8 }
        deposit_amount[month, p] := 0;                            { 160f-161b }
        deposit_due_day[month, p] := 0;                           { 1638 }
        { no bankruptcy test here: cash only grew }
      end;

      { --- date and account panel (163c-1969) --- }
      TextBackground(3); TextColor(0); GotoXY(6, 3);              { 163c-1652 }
      Write(Output {49fe}, 'Сегодня :' {str_10e3},                { 1657-1664 }
            day_of_month:2, '-', month_abbr {564 + 4*month}, '-', year); { 1669-16b4; WriteLong width 2, then width 0 }
      if weekday > 5 then TextColor(4) else TextColor(5);         { 16be-16d2: Saturday and Sunday in colour 4 }
      PrintAt(10, 4, weekday_name {508 + 12*weekday});           { 16d7-16ef }
      if day_of_month mod 7 = 0 then                              { 16f4-1701 }
      begin                                                       { blank rows 3..6 at column 52 }
        loop_row {468e} := 3;                                     { 1703 }
        repeat                                                    { 170a/170e }
          PrintAt(52 {0x34}, loop_row, '                        ' {str_10ed, 24 blanks});   { 170e-171a }
          inc(loop_row);                                          { 170a, entered at 170e the first time }
        until loop_row = 6;                                       { 171f-1724: rows 3,4,5,6 are blanked }
      end;
      PrintStatLine(3, 'У Вас на счету:' {str_1106}, cash[p]);                   { 1726-1749 }
      PrintStatLine(4, 'Вы должны     :' {str_1116}, owed_by_player[p] {4018});  { 174e-1771 }
      PrintStatLine(5, 'Вам должны    :' {str_1126}, owed_to_player[p] {3ffa});  { 1776-1799 }
      PrintStatLine(6, 'Итого прибыль :' {str_1136}, cash[p] - money_snapshot {447a}); { 179e-17d5 }
      PrintAt(36 {0x24}, 7, '____________________________________' {str_1146});  { 17da-17e5 }
      PrintAt(37 {0x25}, 8, 'Плата за дом :' {str_116b});                          { 17ea-17f5 }
      Write(Output, (house_fee_rate {4480} * 100.0 {87:0000:4800 -> 100.0}):2:1, '%'); { 17fa-1837 }
      PrintAt(37, 9, 'Плата за землю :' {str_117a});                                 { 183c-1847 }
      Write(Output, (land_fee_rate {4486} * 100.0 {87:0000:4800 -> 100.0}):2:1, '%'); { 184c-1889 }
      { second panel, left box: labels at column 4, value written at the cursor right after the label }
      PrintAt(4, 9, 'Процент под кредит:' {str_118b});            { 188e-1899 }
      Write(Output, borrow_rate_pct {4688}:4);                    { 189e-18b8 }
      PrintAt(4, 10, 'Процент под долг  :' {str_119f});           { 18bd-18c8 }
      Write(Output, lend_rate_pct {468a}:4);                      { 18cd-18e7 }
      PrintAt(4, 11, 'Подоходный налог:' {str_11b3});             { 18ec-18f7 }
      Write(Output, income_tax {449e}:2:0);                       { 18fc-191e }
      PrintAt(4, 12, 'BC:' {str_11c5});                           { 1923-192e }
      Write(Output, bc_rating[p] {44d4}:5:0);                     { 1933-1964 }
      TextBackground(1); TextColor(2);                            { 1969-1974 }

      { --- daily events (1979-19d1): day 2.. of the month, player not in hospital --- }
      if (day_of_month > 1) and (hospital_days[p] = 0) then       { 1979-198c }
      begin
        Move(screen B800:0000 -> screen_save {2cba}, 4000 {0xfa0});    { 198e-19a1 }
        DailyEvents;                                              { 19a6  U05D0.proc_19ce }
        Window(2, 3, 79 {0x4f}, 23 {0x17});                       { 19ab-19b7 }
        Move(screen_save {2cba} -> screen B800:0000, 4000);       { 19bc-19cf }
      end;

      { --- bankruptcy / poverty check (19d4-1a42) --- }
      if cash[p] < 0.0 then begin Bankruptcy; exit end            { 19e3-1a01: RealCmp vs 0, jae 1a03 }
      else if cash[p] < 1000.0 {8a:0000:7A00 -> 1000.0} then      { 1a12-1a2b: RealCmp, jae 1a45 }
        if RandomReal < 0.1 {cd7d:cccc:4ccc -> 0.10000000000002274} then   { 1a2d-1a40 }
          PoorPlayerTip;                                          { 1a42  `call proc_0111`, plain near call }
    end;
  until KeyPressed;                                               { 1a45-1a4e }
end;

{ ---------------------------------------------------------------------------
  0000:1A62  procedure DrawMainScreen;                               (near, no args)
  Purpose: draws the title window "Коммерсантъ" and the three inner panels of the turn screen.
  --------------------------------------------------------------------------- }
procedure DrawMainScreen;
begin
  DrawWindow(1, 1, 80 {0x50}, 23 {0x17}, 'Коммерсантъ' {str_1a55});   { 1a6c-1a7d }
  FillWindow(177 {0xb1});                                              { 1a82-1a85  U0DB6.proc_5aab }
  box_bg {48e6} := 3;  box_fg {48e5} := 0;  box_style {48e8} := 2;     { 1a8a-1a94 }
  DrawWindow(3, 3, 30 {0x1e}, 6, '' {str_1a61});                       { 1a99-1aaa }
  box_style := 1;                                                      { 1aaf }
  DrawWindow(3, 9, 30, 14 {0xe}, '');                                  { 1ab4-1ac5 }
  DrawWindow(35 {0x23}, 3, 77 {0x4d}, 11 {0xb}, '');                   { 1aca-1adb }
end;

{ ---------------------------------------------------------------------------
  0000:1B21  procedure CarBreakdownNotice;                           (near, no args)
  Purpose: the mechanic tells the player the car is broken; if it was working, it is now marked
  broken, loses its owner and gets a reduced second-hand price.
  Called from the bank (22c4), and also at 0000:37A3 and 0000:471F (outside the range), when the car has just broken down or is already broken.
  --------------------------------------------------------------------------- }
procedure CarBreakdownNotice;
var s: string;   { bp-0x100 }
begin
  car := player_car[p] {4878};                                         { 1b45-1b4c }
  s := 'У Вас слома' {str_1aec} + suffix_broken_car {00da + 5*car_broken[car]} { 1b5c-1b66: 'лась' when 0, 'на' when 1 }
       + ' машина' {str_1af8};                                         { 1b6b-1b70 }
  last_key := ShowMessage('Механик' {str_1ae4}, s);                    { 1b30-1b7a }
  if car_broken[car] {3ff3} = 0 then                                   { 1b8c }
  begin
    { price drop: divisor is 4.0 .. 20.0 }
    car_price_a {44c2} := car_price_a / (RandomReal * 16.0 {85:0000:0000 -> 16.0} + 4.0 {83:0000:0000 -> 4.0}); { 1b96-1bc9 }
    used_car_price[car] {45e4} := car_price_a;                         { 1bd4-1c04 }
    car_broken[car] := 1;                                              { 1c17 }
    player_car[p] := 0;                                                { 1c23 }
    last_key := ShowMessage('Механик', 'Ее только можно по дешевке сдать' {str_1b00}); { 1c28-1c37 }
  end;
end;

{ ---------------------------------------------------------------------------
  0000:1C73  procedure NoCarNotice(where_to: string);                (near, 1 string arg, ret 4)
  Purpose: the secretary says there is no car, so the player cannot walk to <where_to>.
  Only caller in range: 225d with where_to = 'Банка' (str_1e65).
  --------------------------------------------------------------------------- }
procedure NoCarNotice(where_to: string {bp+4});
var tmp, msg: string;   { bp-0x100, bp-0x200 }
begin
  tmp := where_to;                                                     { 1c82-1c91 }
  msg := 'У Вас нет автомобиля, пешком до ' {str_1c48} + tmp + ' не дойти' {str_1c69}; { 1ca1-1cbb }
  last_key := ShowMessage('Секретарь' {str_1c3e}, msg);                { 1cc0-1cc5 }
end;

{ ---------------------------------------------------------------------------
  0000:1D0D  procedure HospitalNotice;                               (near, no args)
  Purpose: the doctor refuses to let a player in hospital go out. Called from the bank (21fb: 2202) and also at 0000:2B3B, 0000:35ED, 0000:4652 (outside the range).
  --------------------------------------------------------------------------- }
procedure HospitalNotice;
begin
  last_key := ShowMessage('Доктор' {str_1cce},
      'Из больницы не выходить! Вы не прошли еще курс лечения!' {str_1cd5});   { 1d17-1d26 }
end;

{ ---------------------------------------------------------------------------
  0000:1D4B  procedure AskLoanTerm;     nested in BankVisit, parent frame passed as bp+4, ret 2
  Purpose: asks "На какой срок [1-11 месяцев]:" and stores the maturity month in the parent's
  local term_month (parent [bp-4]).
  --------------------------------------------------------------------------- }
procedure AskLoanTerm;   { uses BankVisit.term_month }
begin
  GotoXY(1, 8); ClrEol;                                                { 1d55-1d60 }
  Write(Output, 'На какой срок [1-11 месяцев]:' {str_1d2d});           { 1d65-1d7c }
  term_month := ReadIntInRange(1, 11);                                 { 1d81-1d91  U0DB6.proc_00e9 }
  term_month := month {03a6} + term_month;                             { 1d95-1da2 }
  if term_month > 12 then term_month := term_month - 12;               { 1da6-1dba }
end;

{ ---------------------------------------------------------------------------
  0000:1F4C  procedure BankVisit;                                    (near, no args)
  Purpose: the player goes to "Банк Ivanov & Co.": checks whether the bank is reachable and
  open, then lets the player borrow from it or lend to it, for 1..11 months.
  Locals (frame 4): term_month: Word at bp-4 (used by AskLoanTerm), ok: Boolean at bp-1.
  --------------------------------------------------------------------------- }
procedure BankVisit;
var term_month: Word;   { bp-4 }
    ok: Boolean;        { bp-1 }
begin
  DrawWindow(5, 10 {0xa}, 75 {0x4b}, 20 {0x14}, 'Банк Ivanov & Co.' {str_1dc7});   { 1f5a-1f6b }

  { --- the table of maturities (1f70-21dd). Columns are months; Write goes to the window cursor --- }
  for loop_i {468c} := 1 to 6 do Write(Output, loop_i:10);            { 1f70-1fa1 }
  WriteLn(Output);                                                     { 1fa3-1fad }
  TextColor(7);                                                        { 1fb2 }
  Write(Output, '+ ' {str_1dd9});                                      { 1fba-1fd1 }
  for loop_i := 1 to 6 do Write(Output, deposit_amount[loop_i, p] {401e+30*i+6*p}:10:0);   { 1fd6-202a }
  WriteLn(Output);                                                     { 202c-2036 }
  Write(Output, '+ ');                                                 { 203b-2052 }
  for loop_i := 7 to 12 {0xc} do Write(Output, deposit_amount[loop_i, p]:10:0);            { 2057-20ab }
  WriteLn(Output);                                                     { 20ad-20b7 }
  TextColor(3);                                                        { 20bc }
  Write(Output, '- ' {str_1ddc});                                      { 20c4-20db }
  for loop_i := 1 to 6 do Write(Output, loan_amount[loop_i, p] {4186+30*i+6*p}:10:0);      { 20e0-212f }
  WriteLn(Output);                                                     { 2136-2140 }
  Write(Output, '- ');                                                 { 2145-215c }
  for loop_i := 7 to 12 do Write(Output, loan_amount[loop_i, p]:10:0); { 2161-21b5 }
  WriteLn(Output);                                                     { 21b7-21c1 }
  WriteLn(Output, '________________________________________________________________' {str_1ddf, 64 chars}); { 21c6-21dd }

  { --- can the player be served? Each refusal leaves the routine (jmp 2848) --- }
  last_key := ReadKeyCode;                                             { 21e2-21e7  U0DB6.proc_01e4 }
  if last_key = 27 {ESC} then exit;                                    { 21ea-21f1 }
  if hospital_days[p] > 0 then begin HospitalNotice; exit end;         { 21f4-2205 }
  if day_of_month = 1 then                                             { 2208 }
    begin last_key := ShowMessage('Простите' {str_1e20}, '1-го числа мы не работаем с клиентами!' {str_1e29}); exit end; { 220f-2221 }
  if weekday = 7 then                                                  { 2224 }
    begin last_key := ShowMessage('Простите', 'Сегодня Воскресенье!' {str_1e50}); exit end;   { 222b-223d }
  if HolidayGreeting then exit;                                        { 2240-2247  MAIN.proc_0052: true on 1 Jan, 7 Jan, 8 Mar }
  if player_car[p] {4878} = 0 then begin NoCarNotice('Банка' {str_1e65}); exit end;           { 224a-2260 }
  k := player_car[p];                                                  { 2263-2279 }
  { breakdown on the way: chance 0.01/(k*k+1), or the car is already marked broken }
  if (RandomReal < 0.01 {717a:0a3d:23d7 -> 0.010000000000005116} / LongToReal(k*k + 1))        { 227f-22ac: RealDiv, RealCmp, jb 22c4 }
     or (car_broken[k] {3ff3} <> 0) then                               { 22ae-22c2 }
  begin CarBreakdownNotice; exit end;                                  { 22c4-22c7 }

  { --- borrow or lend? (22ca-2309) --- }
  repeat
    last_key := ShowMessage('Вы хотите' {str_1e6b}, 'взять [1] или дать [0] деньги под проценты?' {str_1e75});  { 22ca-22d9 }
    if last_key = 'Y' {0x59} then last_key := '1';                     { 22dc-22e3 }
    if last_key = 'N' {0x4e} then last_key := '0';                     { 22e8-22ef }
  until last_key in [#27, '0', '1'] {set at cs:1ea1: bytes 00 00 00 08 00 00 03 ... = {27,48,49}};   { 22f4-2302 SetIn }
  if last_key = #27 then exit;                                         { 2304-230b }

  if last_key = '1' then                                               { 2311 }
  begin
    { ===== borrow ===== }
    { refusal: bc_rating[p] > asset_4510[p] and cash above 50000.0 -- see Open questions }
    if (bc_rating[p] {44d4} > asset_4510[p] {4510}) and                { 2327-2359: RealCmp(asset_4510 first, bc_rating second), jae 239a skips when asset_4510 >= bc_rating }
       (cash[p] > 50000.0 {90:0000:4350 -> 50000.0}) then              { 236a-2383: RealCmp, jbe 239a }
    begin
      last_key := ShowMessage('Извините' {str_1ec1}, 'Мы не можем Вам помочь, Вы бедны, у Вас мало земли!' {str_1eca}); { 2385-2394 }
      exit;
    end;
    repeat                                                             { 239a }
      GotoXY(1, 7); ClrEol;                                            { 239a-23a5 }
      Write(Output, 'Какую сумму вы хотели бы взять:' {str_1efe});     { 23aa-23c1 }
      amount {448c} := ReadRealInRange(1.0 {81:0000:0000 -> 1.0},      { 23c6-23cb }
                                       1.0e29 {37e1:07d7:218f -> 1.0000000000003994e+29}); { 23d0-23e4 }
      ok := (cash[p] * 2.0 {82:0000:0000 -> 2.0}) > amount;            { 23ec-2428: RealMul, RealCmp, ja 242a }
      if not ok then Write(Output, 'Это многовато!' {str_1f1e});       { 242f-244c }
    until ok;                                                          { 2451-2457 }
    cash[p] := cash[p] + amount;                                       { 245a-24a3 }
    owed_by_player[p] {4018} := owed_by_player[p] + amount;            { 24a7-24f0 }
    AskLoanTerm;                                                       { 24f4-24f5: push bp; call proc_1d4b }
    if loan_due_day[term_month, p] {43f6+10*t+2*p} = 0 then            { 24fb-250d }
      if (day_of_month > 28) and (term_month = 2) then
        loan_due_day[term_month, p] := 28 {0x1c}                       { 2514-253c }
      else
        loan_due_day[term_month, p] := day_of_month - 1;               { 253e-2559 }
    loan_amount[term_month, p] {4186+30*t+6*p} := loan_amount[term_month, p] + amount;   { 255d-25be }
    loan_rate[term_month, p] {430c + 5*t + p, Byte} := Lo(borrow_rate_pct {4688});        { 25c2-25d9 }
    { the rate climbs with every loan taken (borrow_count {1d0e}, Byte, starts at 0) }
    borrow_rate_pct := borrow_rate_pct + (borrow_rate_pct div 2) * borrow_count
                       + Round(LongToReal(Random(borrow_count * borrow_rate_pct)));        { 25dd-2619: low word kept }
    inc(borrow_count);                                                 { 261c }
  end
  else if last_key = '0' then                                          { 2623 }
  begin
    { ===== lend ===== }
    repeat                                                             { 262a }
      GotoXY(1, 7); ClrEol;                                            { 262a-2635 }
      Write(Output, 'Какую сумму вы хотели бы дать:' {str_1f2d});      { 263a-2651 }
      amount := ReadRealInRange(1.0 {81:0000:0000 -> 1.0}, 1.0e29 {37e1:07d7:218f -> 1.0000000000003994e+29}); { 2656-2678 }
      ok := cash[p] > amount;                                          { 267c-26b0: RealCmp, ja 26ae }
      if not ok then NoMoneyNotice;                                    { 26b9  MAIN.proc_0021: 'Простите' / 'У Вас нет столько денег' }
    until ok;                                                          { 26bc-26c2 }
    AskLoanTerm;                                                       { 26c5-26c6 }
    if deposit_due_day[term_month, p] {437e+10*t+2*p} = 0 then         { 26c9-26de }
      if (day_of_month > 28) and (term_month = 2) then
        deposit_due_day[term_month, p] := 28                           { 26e5-270d }
      else
        deposit_due_day[term_month, p] := day_of_month - 1;            { 270f-272a }
    deposit_amount[term_month, p] {401e+30*t+6*p} := deposit_amount[term_month, p] + amount; { 272e-278f }
    cash[p] := cash[p] - amount;                                       { 2793-27dc }
    owed_to_player[p] {3ffa} := owed_to_player[p] + amount;            { 27e0-2829 }
    deposit_rate[term_month, p] {4348 + 5*t + p, Byte} := Lo(lend_rate_pct {468a});  { 282d-2844 }
  end;
end;   { 2848-284b }

{ ----- end of range. 0000:284C..0000:2967 are string literals and a set constant of MAIN.proc_298c (DC3). ----- }
