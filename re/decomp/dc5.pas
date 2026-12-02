{ DC5 (KOM-11): U05D0 0000-19cd, and U05D0.proc_19ce's prologue and first arms up to the first split.
  Segment 05D0, linear = 05D0:0000 + offset.  Pseudo-Pascal, address order.  Not compilable.
  Conventions
    p            = current_player = DS:4695 (byte).  Players are 1..5 (prompt 'Количество игроков [1..5]', 0AB6:1E1B..0AB6:1E45).
                   Per-player arrays are written a[p].  The code indexes them as [di + displaced_base] with di = p (bytes),
                   2p (words) or 6p (Real48); the true address of a[1] is the displaced base plus one element.
                   dc5.globals.tsv keys every array by its true a[1] address and gives the displaced base as evidence.
                   A name ending in ? is a guess, with an Open question in dc5.notes.md.
    Real48       every Real48 immediate is written  Real48(AX BX DX)=<value printed by tools/real48.py AX BX DX>.
                 RealCmp operands are (dx:bx:ax  vs  cx:si:di); "jb" = first < second.  A literal 0 is Real48(0 0 0).
    Random(n)    System.Random, 0..n-1 (System:0E4F).   RandomReal = System.RandomReal, [0,1) (System:0E65).
    Rnd1(n)      U0DB6.proc_19c0(n) = Random(n) + 1, i.e. 1..n (0DB6:19C0).
    Msg(t,s)     U0DB6.proc_0909(title, text): modal box, returns the key at DS:1D0F (last_key).  Always called as
                 last_key := Msg(title, text).
    Money(u,r)   U0DB6.proc_0b1e(u, r): Real to text; u=1 appends the currency word ("Гробл"), u=0 gives the number only.
    Real strings are Pascal strings; string literals are cs:<offset> and are named str_<offset> (listing label).
    "arm" and "split" are RE1's labels in re/asm/05d0.asm and re/procs.tsv.
}

type
  Real48 = Real;                         { 6 bytes, dx:bx:ax }
  PlayerRange = 1..5;

{ ---------------------------------------------------------------------------------------------- }
{ 05D0:0000 (05D0:0000)  Gain/Charge  far, called as  push cs; call proc_0000
  procedure Gain(A, B, C: Real); retf 12h
  Args pushed left to right: A at [bp+12h], B at [bp+0Ch], C at [bp+6].
  Purpose: draw a random amount A + Random*B, remember it in last_amount (DS:448C) and add C * amount to the
  current player's cash (DS:44F2[p]).  C = +1.0 gives the money, C = -1.0 takes it.                       }
procedure Gain(A, B, C: Real);                                              { 05D0:0000 }
begin
  if not (B > Real48(0000 0000 0000)=0.0) then                              { 05D0:0013..05D0:001E RealCmp, ja skips }
    B := Abs(B) * A;                                                        { 05D0:0029 and dh,127 {0x7f} clears sign; 05D0:0035 RealMul }
  last_amount := RandomReal * B + A;                                        { 05D0:0043..05D0:006B -> DS:448C }
  if last_amount = Real48(0000 0000 0000)=0.0 then                          { 05D0:0080 }
    last_amount := Real48(0081 0000 0000)=1.0;                              { 05D0:0087..05d93: a zero draw becomes 1.0 }
  player_cash[p] := player_cash[p] + C * last_amount;                       { 05D0:0099..05D0:00F6, DS:44F2 }
end;

{ ---------------------------------------------------------------------------------------------- }
{ 05D0:0100 (05D0:0100)  PlayJingle  near, nested in proc_02e6 (hidden parent bp at [bp+4])
  procedure PlayJingle(octave: Byte);  ret 4
  Purpose: the fallback tune played at the restaurant when COMCASE.CMR is not open (comcase_open = 0): two
  arpeggios of PlayNote with a pause between.
  U0DB6.proc_194f(octave, note, length) = Sound(Round(tbl_1c84[note] * tbl_1c4e[octave])), Delay(length*100), NoSound.  }
procedure PlayJingle(octave: Byte);                                         { 05D0:0100 }
begin
  PlayNote(octave,     1, 2);   PlayNote(octave,     5, 2);                 { 05D0:010A..05D0:0123 }
  PlayNote(octave,     8, 4);   PlayNote(octave + 1, 1, 8);                 { 05D0:0128..05D0:0144 }
  Delay(100 {0x64});                                                        { 05D0:0149 Crt.Delay(100) ms }
  PlayNote(octave + 1, 8, 2);   PlayNote(octave + 1, 5, 2);                 { 05D0:0152..05D0:0171 }
  PlayNote(octave + 1, 1, 4);                                               { 05D0:0176 }
  Delay(100 {0x64});                                                        { 05D0:0188 }
  PlayNote(octave + 1, 1, 8);                                               { 05D0:0191 }
end;
{ 05D0:01A9-02E5 is data: string literals str_01a9..str_02bd and the 32-byte set literal at cs:028b (05D0:028B..05D0:02AA). }

{ ---------------------------------------------------------------------------------------------- }
{ 05D0:02E6 (05D0:02E6)  RestaurantVisit  near, nested in proc_19ce (hidden parent bp at [bp+4]); frame sub sp,768 {0x300}
  procedure RestaurantVisit;  ret 2
  Purpose: the player goes to the restaurant ("ресторан"): optional friends' party (the birthday and bride arms set
  party_pending; the anniversary arm does not), music from COMCASE.CMR or the fallback jingle, a chance of a stranger's
  oil offer, then the waiter's bill (larger when party_pending or anniversary_on).
  Local [bp-1] (byte) = loop limit for the music steps; [bp-100h], [bp-200h], [bp-300h] = string temps.   }
procedure RestaurantVisit;                                                  { 05D0:02E6 }
var step_limit: Byte;                                                       { [bp-1] }
begin
  restaurant_visits[p] := restaurant_visits[p] + 1;                         { 05D0:02FC inc byte [di+3B7] }
  restaurant_active := 1;                                                   { 05D0:0300 DS:469C }
  colour_cycle_counter := 0;                                                           { 05D0:0305 }

  if party_pending <> 0 then begin                                          { 05D0:030A DS:469F }
    Gain(player_rank?[p] * LongToReal(years_in_business?) * Real48(0089 0000 7A00)=500.0,   { 05D0:0314..05D0:0346 }
         Real48(0083 0000 8000)=-4.0,                                       { 05D0:0356 }
         Real48(0081 0000 0000)=1.0);                                       { 05D0:0361; so amount = A + Random*4*A }
    last_key := Msg('Друзья' {str_01a9},
                    'Прими скромную сумму в ' {str_01b0} + Money(1, last_amount));   { 05D0:036F..05D0:03A3 }
    WaitSeconds(1);                                                         { 05D0:03AB U0DB6.proc_1919(1) }
    last_key := Msg('Метрдотель' {str_01c8}, 'Добро пожаловать в наш ресторан!' {str_01d3});   { 05D0:03B3..05D0:03BD }
  end;

  if comcase_open <> 0 then                                               { 05D0:03C5 DS:46A1 }
    OpenPanel(30 {0x1e}, 12 {0x0c}, 50 {0x32}, 20 {0x14}, 'Color Music' {str_01f4});   { 05D0:03CC..05D0:03DD U0DB6.proc_0662 }

  { music block 1 }
  roll := Rnd1(3);  visit_roll := roll;  visit_total := roll;               { 05D0:03E2..060f0: DS:468D, DS:468E }
  if comcase_open <> 0 then begin                                         { 05D0:03F3 }
    step_limit := roll * 60 {0x3c};                                         { 05D0:03FA..05D0:0404 imul, kept as a Byte }
    for loop_counter := 1 to step_limit do PlayComcaseNote;                             { 05D0:0407..05D0:0422, U0DB6.proc_54d3, i = DS:468C }
  end else
    for loop_counter := 3 to 6 do PlayJingle(loop_counter);                                       { 05D0:0426..0613e: 468c := 3 .. 6 }

  { oil offered by a stranger (waiter): 30% per visit if no stolen oil is pending }
  if RandomReal < Real48(9A7F 9999 1999)=0.3000000000001819 then            { 05D0:0440..05D0:0453 (decimal intent 0.3) }
  if not stolen_oil_flag[p] then begin                                      { 05D0:045F DS:04E9[p] }
    stolen_oil_timer[p] := 0;  timer_3c4?[p] := 0;                           { 05D0:0474, 05D0:0483 (words) }
    last_key := Msg('Официант' {str_0200},
                    'Извините, с Вами хочет поговорить какой-то странный тип' {str_0209});   { 05D0:0487..05D0:0491 }
    roll := Rnd1(3);  visit_roll := roll;  visit_total := visit_total + roll;   { 05D0:0499..05D0:04B2 (byte add) }
    if comcase_open <> 0 then begin                                       { 05D0:04B5 }
      step_limit := roll * 40 {0x28};                                       { 05D0:04BC..05D0:04C6 }
      for loop_counter := 1 to step_limit do PlayComcaseNote;                           { 05D0:04C9..05D0:04E4 }
    end else
      for loop_counter := 2 to 4 do PlayJingle(loop_counter);                                     { 05D0:04E8..05D0:0500 }

    { chance that the oil is stolen: Random < 0.005 * rank }
    stolen_oil_flag[p] := RandomReal < player_rank?[p] * Real48(7179 0A3D 23D7)=0.005000000000002558;   { 05D0:0502..05D0:0550 (intent 0.005) }
    oil_offer_price := oil_base_price? / LongToReal(Random(3) + 2);          { 05D0:0550..0627c: DS:44D4 read WITHOUT index, see Q2 }
    oil_offer_barrels[p] := player_rank?[p] * Real48(008B 0000 7A00)=2000.0 * RandomReal
                          + player_rank?[p] * Real48(008A 0000 7A00)=1000.0; { 05D0:0584..05D0:060C, DS:03D4[p] }
    if oil_offer_barrels[p] * oil_offer_price > player_cash[p] then         { 05D0:0610..05D0:065D RealCmp, ja }
      oil_offer_barrels[p] := (player_cash[p] * RandomReal / Real48(0082 0000 4000)=3.0
                             + player_cash[p] / Real48(0086 0000 4800)=50.0) / oil_offer_price;   { 05D0:0667..05D0:06FC }
    if oil_offer_barrels[p] = Real48(0000 0000 0000)=0.0 then
      oil_offer_barrels[p] := Real48(0081 0000 0000)=1.0;                   { 05D0:0704..05D0:0747 }
    last_key := Msg(stranger_address[Rnd1(4)],                                 { 0644d: title = DS:1C0C = a[1], displaced base 1bfa + 18 {0x12} * Rnd1(4), string[17] }
        'Я могу продать Вам ' {str_0241} + Money(0, oil_offer_barrels[p])
        + ' баррл. нефти по ' {str_0255} + Money(1, oil_offer_price));      { 05D0:076A..05D0:07D0 }
    roll := Rnd1(3);  visit_roll := roll;  visit_total := visit_total + roll;   { 05D0:07D3..05D0:07EC }
    if comcase_open <> 0 then begin                                       { 05D0:07EF }
      step_limit := roll * 20 {0x14};                                       { 05D0:07F6..05D0:0800 }
      for loop_counter := 1 to step_limit do PlayComcaseNote;                           { 05D0:0803..05D0:081E }
    end else
      for loop_counter := 1 to 2 do PlayJingle(loop_counter);                                     { 05D0:0822..05D0:083A }
    last_key := Msg('Думай скорее' {str_0267}, 'Если согласен, нажми 1' {str_0274});   { 05D0:083C..05D0:0846 }
    if last_key in {'1', 'Y'} {32-byte set literal at cs:028b, bytes 05f8b: bit 0x31 and bit 0x59} then begin   { 05D0:084E..05D0:085C }
      if stolen_oil_flag[p] then
        stolen_oil_timer[p] := Rnd1(10) + 6;                                { 05D0:086F..06587: 7..16 }
      player_oil_barrels[p] := oil_offer_barrels[p] + player_oil_barrels[p];   { 05D0:088B..05D0:08E9, DS:452E }
      oil_deal_cost := oil_offer_barrels[p] * oil_offer_price;              { 05D0:08ED..05D0:0920, DS:4492 }
      player_cash[p] := player_cash[p] - oil_deal_cost;                     { 05D0:0924..05D0:096D }
    end;
    roll := Rnd1(3);  visit_roll := roll;  visit_total := visit_total + roll;   { 05D0:0971..05D0:098A }
    if comcase_open <> 0 then begin                                       { 05D0:098D }
      step_limit := roll * 20 {0x14};                                       { 05D0:0994..05D0:099E }
      for loop_counter := 1 to step_limit do PlayComcaseNote;                           { 05D0:09A1..05D0:09BC }
    end else
      for loop_counter := 3 to 3 do PlayJingle(loop_counter);                                     { 05D0:09C0..05D0:09D8 }
    session_clock_offset? := session_clock_offset? + LongInt((visit_total div 4) * 34 {0x22});   { 05D0:09DA..05D0:09F6, DS:4552 (idiv 4, imul 22h) }
  end;

  { the waiter's bill }
  half := player_rank?[p] / Real48(0082 0000 0000)=2.0;                      { 05D0:09FA..05D0:0A1C }
  last_amount := Sqr(half) * Real48(0084 0000 2000)=10.0 * RandomReal + Sqr(half);   { 05D0:0A21..05D0:0A7D, DS:448C }
  if (party_pending <> 0) or (anniversary_on <> 0) then                     { 05D0:0A85, 05D0:0A8C }
    Gain(last_amount * Real48(0084 0000 2000)=10.0,                         { 05D0:0A93..05D0:0AAB }
         player_cash[p] / Real48(008A 0000 7A00)=1000.0,                    { 05D0:0AAE..05D0:0AD1 }
         Real48(0081 0000 8000)=-1.0)                                       { 05D0:0AD9 }
  else
    player_cash[p] := player_cash[p] - last_amount;                         { 05D0:0AEA..05D0:0B33 }
  last_key := Msg('Официант' {str_0200}, 'С Вас по счету - ' {str_02ab} + Money(1, last_amount));   { 05D0:0B37..05D0:0B6B }
  if comcase_open <> 0 then TextBackground(1);                            { 05D0:0B73..05D0:0B7D }
  if player_cash[p] < Real48(0000 0000 0000)=0.0 then begin                 { 05D0:0B82..05D0:0BA8 RealCmp, jae skips }
    last_key := Msg('Официант' {str_0200}, 'Нечего ходить по кабакам если денег нет!' {str_02bd});   { 05D0:0BAA..05D0:0BB9 }
    Bankrupt;                                                               { 05D0:0BBC U0DB6.proc_4796 }
  end;
  party_pending := 0;  restaurant_active := 0;                              { 05D0:0BC1, 05D0:0BC6 }
end;
{ 05D0:0BD1-19CD is data: 150 string literals (str_0bd1..str_19a7) used by proc_19ce, 32-byte set literals at
  cs:0cf7 (069f7: {'1','Y'}), cs:0d75 (06a75: empty set), cs:1662 (07362: {'0'..'9'}), and filler.  See notes.  }

{ ---------------------------------------------------------------------------------------------- }
{ 05D0:19CE (05D0:19CE)  DailyEvents  far, called from MAIN.proc_11c9 (DR-1 F13); frame sub sp,1792 {0x700}
  procedure DailyEvents;   PARTIAL: this file covers 05D0:19CE .. 05D0:21F4 only (prologue and the first four stretches,
  to the split at 05D0:21F5).  The rest is DC6 (05D0:21F5..) and DC7.  The procedure is a chain of independent checks.
  Purpose: the player's daily events: birthday, anniversary, house fire roll, mafia demand, detective offer and advice,
  freedom from the mafia, bride news, house fire.  Some events end with a jump to the epilogue 05D0:4E59, others fall through.
  Locals (15 offsets, see notes): [bp-200h] and [bp-300h] string temps; [bp-120h] and [bp-140h] 32-byte set temps.   }
procedure DailyEvents;                                                      { 05D0:19CE }
begin
  { --- prologue stretch: birthday, anniversary, fire roll, countdowns, mafia demand (05D0:19DD..05D0:1C24) --- }
  if (birthday_month?[p] = calendar_month?) and (birthday_day?[p] = calendar_day?) then begin   { 05D0:19DD..05D0:19FD  DS:467E[p] vs DS:03A6; DS:4674[p] vs DS:03A4 (words; displaced bases 467c, 4672) }
    party_pending := 1;                                                     { 05D0:1A03 }
    last_key := Msg('Секретарь' {str_0bd1}, 'Поздравляю с днем рождения!' {str_0bdb});   { 05D0:1A08..05D0:1A17 }
    RestaurantVisit;                                                        { 05D0:1A1A push bp; call proc_02e6 }
  end;

  if (anniversary_on <> 0) and (RandomReal < Real48(717A 0A3D 23D7)=0.010000000000005116) then begin   { 05D0:1A1E..05D0:1A33 (intent 0.01) }
    text_scratch := Str(LongInt(years_in_business?), 3);                     { 05D0:1A3A..07750: StrLong(width 3, DS:46A2, maxlen 80 {0x50}) }
    last_key := Msg('Друзья' {str_0bf7},
                    'Поздравляем с юбилем - ' {str_0bfe} + text_scratch + ' лет в Бизнесе' {str_0c16});   { 05D0:1A55..05D0:1A7E }
    WaitSeconds(1);                                                         { 05D0:1A86 U0DB6.proc_1919(1) }
    RestaurantVisit;                                                        { 05D0:1A8E }
  end;

  { house fire roll: probability 0.009 / (n*n + 1), n = house_rooms[p] }
  if RandomReal < Real48(7F7A BC6A 1374)=0.009000000000000341 / LongToReal(house_rooms[p] * house_rooms[p] + 1) then   { 05D0:1A92..05D0:1AD6 (intent 0.009) }
    house_fire_pending[p] := house_rooms[p] > 0;                            { 05D0:1ADD..05D0:1AFA }

  if stolen_oil_timer[p] > 1 then stolen_oil_timer[p] := stolen_oil_timer[p] - 1;   { 05D0:1AFE..05D0:1B17 }
  if timer_3c4?[p]        > 1 then timer_3c4?[p]        := timer_3c4?[p] - 1;        { 05D0:1B1B..05D0:1B34 }

  { the mafia notices a rich player: probability 0.0002 * rank }
  if ransom_refused[p] and (not mafia_extorting[p])                          { 05D0:1B38..05D0:1B57 DS:04EF[p], DS:04F5[p] }
     and (RandomReal < player_rank?[p] * Real48(E274 1758 51B7)=0.00019999999999997797) then begin   { 05D0:1B5A..05D0:1B93 (intent 0.0002) }
    last_key := Msg('Мафия' {str_0c25}, 'Ты помнишь как ты не пожалел своей жены?' {str_0c2b});   { 05D0:1B98..05D0:1BA7 }
    mafia_extorting[p] := true;                                             { 05D0:1BB1 }
    mafia_share_percent[p] := Rnd1(8) + 2;                                  { 05D0:1BB6..078cc: 3..10, DS:403B[p] }
    text_scratch := Str(mafia_share_percent[p], 2);                         { 05D0:1BD0..05D0:1BEE }
    last_key := Msg('Мафия' {str_0c25},
                    'Теперь ежемесячно ты будешь платить нам ' {str_0c54} + text_scratch + '% от дохода!' {str_0c7d});   { 05D0:1BF3..05D0:1C21 }
    goto Epilogue;                                                          { 05D0:1C24 jmp 05D0:4E59 }
  end;

  { --- arm 1 (05D0:1C27): the mafia victim is offered a detective --- }
  if mafia_extorting[p] and (not detective_hired[p]) then                      { 05D0:1C27..05D0:1C46 DS:04F5[p], DS:04FB[p] }
  if RandomReal < Real48(717B 0A3D 23D7)=0.020000000000010232 then begin    { 05D0:1C49..05D0:1C5C (intent 0.02) }
    if RandomReal < Real48(CD7D CCCC 4CCC)=0.10000000000002274 then begin   { 05D0:1C61..05D0:1C74 (intent 0.1) }
      detective_pick := Rnd1(4);                                               { 05D0:1C76..05D0:1C7E, DS:488E; free detectives 1..4 }
      detective_fee_due[p] := Real48(0000 0000 0000)=0.0;                          { 05D0:1C81..05D0:1C9C, DS:04A6[p] }
    end else begin
      detective_pick := Rnd1(7) + 4;                                           { 05D0:1CA5..079b2: paid detectives 5..11 }
      detective_fee_due[p] := player_rank?[p] * RandomReal * Real48(008B 0000 7A00)=2000.0
                     + player_rank?[p] * Real48(008A 0000 7A00)=1000.0;      { 05D0:1CB5..05D0:1D3D }
    end;
    hired_detective_name[p] := detective_name[detective_pick];                            { 05D0:1D41..07a69: StrStore(displaced 587 + 17 {0x11} * pick -> displaced 487f + 17 {0x11} * p, 16; true a[1] at 598 and 4890) }
    last_key := Msg(greeting_word[Rnd1(6)],                                  { 05D0:1D6E..07a84: DS:1048 + 12 {0x0c} * Rnd1(6) }
                    'Я ' {str_0c8a} + hired_detective_name[p] + '. Я могу помочь Вам' {str_0c8d});   { 05D0:1D85..05D0:1DBB }
    if detective_fee_due[p] = Real48(0000 0000 0000)=0.0 then                      { 05D0:1DCD..05D0:1DE4 }
      text_scratch := 'бесплатны, у меня свои счеты с Мафией' {str_0ca1}
    else
      text_scratch := 'будут стоить Вам в Месяц ' {str_0cc7} + Money(1, detective_fee_due[p]);   { 05D0:1DFB..05D0:1E42 }
    last_key := Msg(hired_detective_name[p],
                    'Мои услуги ' {str_0ce1} + text_scratch + ' [1 - Да]' {str_0ced});   { 05D0:1E47..05D0:1E82 }
    detective_hired[p] := last_key in {'1', 'Y'} {set literal cs:0cf7, bytes 05D0:0CF7};   { 05D0:1E85..05D0:1EA4 }
    detective_advice_count[p] := 0;                                              { 05D0:1EAF DS:03B1[p] }
  end;

  { the detective's advice: probability 0.04 per day, each of 10 pieces once }
  if detective_hired[p] then                                                   { 05D0:1EB4..05D0:1EC0 }
  if RandomReal < Real48(717C 0A3D 23D7)=0.040000000000020464 then begin    { 05D0:1EC5..05D0:1ED8 (intent 0.04) }
    advice := Rnd1(10);                                                     { 05D0:1EDD..05D0:1EE5, DS:468E }
    if advice in detective_advice_seen[p] then goto Epilogue;                    { 05D0:1EE8..07c11: SetLoad(displaced 4882 + 2p, 2 bytes; true a[1] at 4884), SetIn }
    { arm 2 (05D0:1F14) }
    detective_advice_count[p] := detective_advice_count[p] + 1;                       { 05D0:1F14..05D0:1F1B }
    detective_advice_seen[p] := detective_advice_seen[p] + [advice];                  { 05D0:1F1F..07c69: SetLoad, SetEmpty, SetAdd, SetUnion, SetStore }
    last_key := Msg(hired_detective_name[p], detective_report[advice]);                 { 05D0:1F6E..07c92: DS:116E + 62 {0x3e} * advice, string[61] }
  end;

  { the police or the radio free the player from the mafia }
  if mafia_extorting[p] then                                                { 05D0:1F9A..05D0:1FA6 }
  if (RandomReal < Real48(7179 0A3D 23D7)=0.005000000000002558 / player_rank?[p])   { 05D0:1FAB..05D0:1FEA (intent 0.005) }
     or (detective_advice_count[p] = 7) then begin                               { 05D0:1FEC..05D0:1FF8 }
    last_key := Msg('Радио Россия' {str_0d17}, 'Разоблачена крупная мафиозная группировка!' {str_0d24});   { 05D0:1FFD..05D0:200C }
    last_key := Msg('Полиция' {str_0d4f}, 'Теперь Вы свободны от выплат!' {str_0d57});   { 05D0:200F..05D0:201E }
    mafia_share_percent[p] := 0;                                            { 05D0:2028 }
    detective_advice_seen[p] := [];                                              { 05D0:202D..07d54: SetLoad of the empty set literal cs:0d75 (05D0:0D75), SetStore }
    detective_hired[p] := false;  detective_advice_count[p] := 0;                   { 05D0:2060, 05D0:206C }
    mafia_extorting[p] := false;  ransom_refused[p] := false;                { 05D0:2078, 05D0:2084 }
  end;

  { the bride: probability 0.004 per day while wife_lost }
  if wife_lost[p] then                                                  { 05D0:2089..05D0:2095 }
  if RandomReal < Real48(8D79 6E97 0312)=0.003999999999997783 then begin    { 05D0:2097..05D0:20AA (intent 0.004) }
    wife_lost[p] := false;                                              { 05D0:20B3 }
    last_key := Msg('Соседи' {str_0d95}, 'У Вас невеста? Поздравляем! Приглашай на свадьбу!' {str_0d9c});   { 05D0:20B8..05D0:20C7 }
    party_pending := 1;                                                     { 05D0:20CA }
    RestaurantVisit;                                                        { 05D0:20D0 }
    goto Epilogue;                                                          { 05D0:20D3 jmp 05D0:4E59 }
  end;

  { --- arm 3 (05D0:20D6): the house burns down --- }
  if house_fire_pending[p] then begin                                       { 05D0:20D6..05D0:20E2 DS:0507[p] }
    house_fire_pending[p] := false;                                         { 05D0:20EE }
    text_scratch := Str(house_insurance_percent?, 0);                        { 05D0:20F3..07e08: StrLong(byte DS:4692, width 0) }
    if house_insured <> 0 then                                              { 05D0:210D DS:4698 }
      player_cash[p] := player_cash[p]
        + LongToReal(house_insurance_percent?) * house_value? / Real48(0087 0000 4800)=100.0;   { 05D0:2114..05D0:2181 }
    house_value? := Real48(0000 0000 0000)=0.0;                              { 05D0:2185..05D0:2191 DS:44C8 }
    house_rooms[p] := 0;                                                    { 05D0:219E }
    last_key := Msg('Примите соболезнования' {str_0dce}, 'Ваш дом сгорел дотла' {str_0de5});   { 05D0:21A3..05D0:21B2 }
    if house_insured <> 0 then
      last_key := Msg('Страховое агенство' {str_0dfa},
                      'Мы выплатим ' {str_0e0d} + text_scratch + '% стоимости дома' {str_0e1a});   { 05D0:21BC..05D0:21EA }
    house_insured := 0;                                                     { 05D0:21ED DS:4698 }
    goto Epilogue;                                                          { 05D0:21F2 }
  end;
  { fall through to arm 4 at 05D0:21F5 (split point): DC6 continues here }
end;
