{ ============================================================================
  dc7.pas -- KOM-13 / DC7: U05D0.proc_19ce, arms from RE1's second split (05D0:3A40) to the epilogue.
  Listing: re/asm/05d0.asm lines 4475-6441 (05D0:3A40-4E5C).  Pseudo-Pascal, Turbo Pascal 5 semantics.

  Conventions used below
    Addresses   05D0:XXXX is a code offset; the linear address in re/image.bin is 05D00h+XXXX.  A "{LLLLL}" comment is a
                linear address in the listing.  A Russian literal carries its code offset: 'Мафия' {05D0:01CF}.
    Real48      every Real48 immediate is written as the value tools/real48.py prints for it, with the three register
                immediates (AX BX DX, or CX SI DI for a second operand): e.g.  4E-5 {real48 1b72 ac47 27c5 = 3.999999999998449e-05}.
                A Real48 cannot hold 4E-5 exactly; the printed figure is the stored value, the short form is the intended one.
    Arrays      player-indexed Real arrays have stride 6 and are indexed by cur_player (DS:4695);
                Byte arrays have stride 1.  Names are proposals; X1 settles them (dc7.globals.tsv has the evidence).
    Random      Random(N) = 0..N-1;  RandomReal = [0,1);  RandomRange1(N) = 0DB6:19C0 = Random(N)+1 = 1..N.
    Msg         Msg(title, text): Char = 0DB6:0909 (modal message box, returns the key; the key goes to last_key DS:1D0F).
}

const
  { U05D0 string-table data lives in the data segment (DS = 1629h), typed constants below 1d10h }
  HonorificTable = $1091;   { DS:1091 + 11*k, k = 1..5, string[10]: 'товарищ ' 'господин ' 'мистер ' 'гражданин ' 'сэр ' (DS:109C..10c8) }
  SurnameTable   = $10C8;   { DS:10C8 + 12*k, k = 1..18, string[11]: Сидоров Иванопуло Надирадзе Флейшман Акопян Сидоренко Сидарян
                               Сидаридзе Петренко Саркисян Козлов Ищенко Тарасов Лукьянов Сухов Стародубцев Новодубцев Столыпин }
  CityTable      = $1960;   { DS:1960 + 12*k, k = 1..10, string[11]: Москва Киев Нью-Йорк Монреаль Задрыпинск Одесса Ереван Жмеринка
                               Баден-Баден Гомель }
  HijackDestTable = $19D1; { DS:19D1 + 19*k, k = 1..6, string[18]: ' Финляндию' ' Турцию' ' Татарстан' ' Израиль'
                               ' Арабские Эмираты' ' Ташкент' }
  { cs sets (32-byte bitmaps inline in code, used as System.SetIn(ch, set)) }
  DIGIT_SET = ['0'..'9'];    { 05D0:1662 (05D0:1662): bytes 06,07 = ff 03 }
  YES_SET   = ['1', 'Y'];    { 05D0:0CF7 (05D0:0CF7): bit 49 and bit 89; the same bytes are also used as the empty title '' at 05D0:4292 }

var
  { --- ds globals this range touches (full table: dc7.globals.tsv) --- }
  cur_player      : Byte;            { DS:4695 }
  oil_price_bc       : array[0..5] of Real;   { DS:44D4; [0] is the oil price, [1..5] the BC of each player, printed by the daily panel after the label 'BC:' (0000:194F) }
  player_cash     : array[player] of Real;   { DS:44F2 }
  player_land     : array[player] of Real;   { DS:4510, acres }
  owed_to_player  : array[player] of Real;   { DS:3FFA, panel label 'Вам должны    :' (0000:1779) }
  hospital_days_left : array[player] of Byte;   { DS:03BD }
  car_kind        : array[player] of Byte;   { DS:4878 }
  house_kind      : array[player] of Byte;   { DS:487E  ? }
  ransom_refused  : array[player] of Byte;   { DS:04EF }
  kidnap_flag     : array[player] of Byte;   { DS:0501 }
  land_price      : Real;            { DS:44CE, grobls per acre }
  car_value       : Real;            { DS:44C2  ? }
  house_value     : Real;            { DS:44C8  ? }
  last_amount     : Real;            { DS:448C, result of ApplyRandomAmount and scratch for messages }
  offer_price     : Real;            { DS:44AA }
  offer_acres     : Real;            { DS:44B0 }
  weekday         : Byte;            { DS:03A2, 1..7, wraps 8 -> 1 (0000:1220-122B) }
  sound_on        : Byte;            { DS:469E }
  clock_origin    : LongInt;         { DS:4552 }
  last_key        : Char;            { DS:1D0F }
  tmp_a, tmp_b, tmp_c : Byte;        { DS:468C, DS:468D, DS:468E: shared loop counters and scratch bytes }
  caller_name     : string[80];      { DS:46F4 }
  city_name       : string[80];      { DS:4746 }
  phone_line      : string[80];      { DS:46A2 }

{ ---------------------------------------------------------------------------
  Locals of proc_19ce seen in this range ([bp-..], frame 0700h; shared with the earlier arms, see dc7.notes.md)
    bp-0x100  s            string[255]  7-digit phone number; length byte at bp-0x100, digits at bp-0xff..bp-0xf9
    bp-0x101  ring_limit   Byte         copy of the ring count (FOR-loop limit temp)
    bp-0x200  txt          string[255]  formatted-number temp (FormatReal result) and CharToStr temp
    bp-0x300  msg          string[255]  message text being built
    bp-0x400, bp-0x500, bp-0x600, bp-0x700   string[255]  expression temporaries of the phone-line concatenation
  --------------------------------------------------------------------------- }

{ ---------------------------------------------------------------------------
  05D0:0000  procedure ApplyRandomAmount(a, b, c: Real);   near-in-far-frame (push cs; call), retf 12h
  Purpose: draw a random amount around a, store it in last_amount and add c*amount to the current player's cash.
  a = [bp+12h], b = [bp+0Ch], c = [bp+6].  (Outside this range; read to understand the calls; see dc7.calls.tsv.)
  --------------------------------------------------------------------------- }
procedure ApplyRandomAmount(a, b, c: Real);
begin
  if b <= 0 then b := Abs(b) * a;                        { 05D0:0019-003D: RealCmp(b,0) ja skips; dh and 7f clears the sign }
  last_amount := RandomReal * b + a;                     { 05D0:0043-006B }
  if last_amount = 0 then last_amount := 1.0;            { 05D0:0080-0093: 81h,0,0 }
  player_cash[cur_player] := player_cash[cur_player] + c * last_amount;   { 05D0:0099-00F6 }
end;

{ ===========================================================================
  05D0:19CE  procedure proc_19ce;   far, no arguments, frame 0700h   -- the events procedure (DR-1 F12/F13)
  Purpose: once per game-day tick (called from MAIN at 0000:19A6), roll for one random event. Each arm that fires ends
           at the epilogue (05D0:4E59), so at most one arm of this range acts per call.
  THIS FILE: the part from 05D0:3A40 (05D0:3A40) to the epilogue, 13 labelled arm starts counting the epilogue (the listing's "; ---- arm start"
  lines at 05D0:3A40 05D0:3BB5 05D0:3D2A 05D0:4076 05D0:44F6 05D0:4675 05D0:471E 05D0:4AA2 05D0:4BDA 05D0:4D8D 05D0:4DEE 05D0:4E0A 05D0:4E59), in address order.
  Entered at 05D0:3A40 only by jumps from DC6's arms (05D0:3908, 05D0:3920 jmp 0x9740); the arm before it ends with jmp 05D0:4E59 at 05D0:3A3D.
  =========================================================================== }
procedure proc_19ce_part3;
label Epilogue;     { 05D0:4E59 (05D0:4E59)  mov sp,bp; pop bp; retf }
var s: string[255]; ring_limit: Byte; txt, msg: string[255];
begin
  { ---------------- arm 1: 05D0:3A40 (05D0:3A40)  EARTHQUAKE  [glossary: earthquake, acre, land] ---------------- }
  if player_land[cur_player] > 200.0 {real48 88 0 4800 = 200.0} then                    { 05D0:3A63 RealCmp; ja }
    if RandomReal < oil_price_bc[cur_player] * 4E-5 {real48 1b72 ac47 27c5 = 3.999999999998449e-05} then   { 05D0:3A91-3AA6 }
    begin
      last_key := Msg('МетеоСлужба' {05D0:145A}, 'Крупное землетрясение!' {05D0:1466});    { 05D0:3AAB-3ABA }
      last_amount := Random(Word(Round(player_land[cur_player] / 2.0 {real48 82 0 0 = 2.0})))   { 05D0:3B0A RealDiv, 05D0:3B0F RealRound, only the low word (push ax) }
                       + player_land[cur_player] / 100.0 {real48 87 0 4800 = 100.0};            { 05D0:3AE0 RealDiv, 05D0:3B15 Random, 05D0:3B1C LongToReal, 05D0:3B24 RealAdd }
      last_key := Msg('Сводка' {05D0:143C},
                      FormatReal(last_amount, 0) + ' акр. земли непригодно для использования' {05D0:147D});   { 05D0:3B34-3B5D }
      player_land[cur_player] := player_land[cur_player] - last_amount;                { 05D0:3B65-3BAE }
      goto Epilogue;                                                                   { 05D0:3BB2 }
    end;
  { otherwise falls to arm 2 (05D0:3AA8 and 05D0:3A6A both jmp 05D0:3BB5) }

  { ---------------- arm 2: 05D0:3BB5 (05D0:3BB5)  ATOMIC BOMBER  ---------------- }
  if player_land[cur_player] > 600.0 {real48 8a 0 1600 = 600.0} then                    { 05D0:3BD8 RealCmp; ja }
    if RandomReal < oil_price_bc[cur_player] * 2E-5 {real48 1b71 ac47 27c5 = 1.9999999999992246e-05} then   { 05D0:3C06-3C1B }
    begin
      last_key := Msg('Министерство Обороны' {05D0:14A6},
                      'На Вашу землю случайно упал бомбардировщик с атомной бомбой!' {05D0:14BB});   { 05D0:3C20-3C2F }
      last_amount := Random(Word(Round(player_land[cur_player] / 2.0 {real48 82 0 0 = 2.0})))
                       + player_land[cur_player] / 10.0 {real48 84 0 2000 = 10.0};     { 05D0:3C55 RealDiv, 05D0:3C7F RealDiv, 05D0:3C84 RealRound, 05D0:3C8A Random, 05D0:3C99 RealAdd }
      last_key := Msg('Сводка' {05D0:143C},
                      FormatReal(last_amount, 0) + ' акр. земли непригодно для использования' {05D0:147D});   { 05D0:3CA9-3CD2 }
      player_land[cur_player] := player_land[cur_player] - last_amount;                { 05D0:3CDA-3D23 }
      goto Epilogue;                                                                   { 05D0:3D27 }
    end;
  { otherwise falls to arm 3 (05D0:3BDF and 05D0:3C1D both jmp 05D0:3D2A) }

  { ---------------- arm 3: 05D0:3D2A (05D0:3D2A)  PARCEL  [glossary: parcel] ---------------- }
  if RandomReal < 5E-4 {real48 8d76 6e97 0312 = 0.0004999999999997229} then               { 05D0:3D2A-3D3D; jb continues, 05D0:3D3F jmp 05D0:4076 otherwise }
  begin
    ApplyRandomAmount(oil_price_bc[cur_player] * 10.0 {real48 84 0 2000 = 10.0},
                      -5.0 {real48 83 0 a000 = -5.0}, -1.0 {real48 81 0 8000 = -1.0});    { 05D0:3D42-3D84: cash -= BC*10 + Random*5*(BC*10) }
    msg := 'Вам посылочка, за доставку -' {05D0:1502} + FormatReal(last_amount, 1);
    last_key := Msg('Почтальон' {05D0:14F8}, msg);                                         { 05D0:3D87-3DBB }
    if RandomReal < 0.8 {real48 cd80 cccc 4ccc = 0.8000000000001819} then                  { 05D0:3DC3-3DD6 }
    begin                                                                                  { good parcel }
      last_amount := player_cash[cur_player] / land_price * 0.5 {real48 80 0 0 = 0.5} * RandomReal
                       + 40.0 {real48 86 0 2000 = 40.0};                                   { 05D0:3DDB-3E2B: acres of land given }
      msg := 'Внучек, шлю тебе дарственную на ' {05D0:1527} + FormatReal(last_amount, 0) + ' акр. земли.' {05D0:1548};
      last_key := Msg('Дедушка' {05D0:151F}, msg);                                         { 05D0:3E3B-3E7E }
      player_land[cur_player] := player_land[cur_player] + last_amount;                    { 05D0:3E81-3ECA }
      goto Epilogue;                                                                       { 05D0:3ECE jmp 05D0:4073 -> 05D0:4073 jmp 05D0:4E59 }
    end;
    { bad parcel }
    last_key := Msg('Берегитесь' {05D0:1555}, 'В посылке БОМБА с часовым механизмом!!!' {05D0:1560});   { 05D0:3ED1-3EE0 }
    if sound_on <> 0 then                                                                  { 05D0:3EE3 }
    begin
      for tmp_a := 1 to 10 do                                                              { 05D0:3EED-3F3D, ten ticks }
      begin Sound(100); Delay(2); NoSound; Delay(200); Sound(200); Delay(2); NoSound; Delay(200) end;
      for tmp_a := 1 to 200 do begin Sound($FC8 {4040} - tmp_a * $14 {20}); Delay(5) end;  { 05D0:3F3F-3F6F; 16-bit imul }
    end;
    WaitSeconds(1);                                                                        { 05D0:3F71 }
    NoSound;
    car_value := 0; house_value := 0;                                                      { 05D0:3F7E-3F9C: six words 44c2..44cc }
    car_kind[cur_player] := 0; house_kind[cur_player] := 0;                                { 05D0:3FA2-3FB5 }
    last_key := Msg('Саперы' {05D0:1588}, 'Взрывом разнесло вдребезги дом и машину!' {05D0:158F});   { 05D0:3FBA-3FC9 }
    if sound_on <> 0 then
      for tmp_a := 1 to 100 do begin Sound(tmp_a * $28 {40}); Delay(tmp_a) end;            { 05D0:3FCC-3FFE }
    WaitSeconds(1);                                                                        { 05D0:4000 }
    NoSound;
    last_key := Msg('Страховое агенство' {05D0:0DFA}, 'Ущербы от взрывов не по нашей части!' {05D0:15B8});   { 05D0:400D-401C }
    if RandomReal < 0.1 {real48 cd7d cccc 4ccc = 0.10000000000002274} then                 { 05D0:401F-4032 }
    begin
      last_key := Msg('Доктор' {05D0:1112}, 'Вас ранило осколками - срочно в больницу!' {05D0:15DD});   { 05D0:4034-4043 }
      hospital_days_left[cur_player] := RandomRange1(12) + 12;                                  { 05D0:4046-405C: 13..24 }
    end;
    clock_origin := clock_origin + 3;                                                      { 05D0:4060-406F, on both paths }
    goto Epilogue;                                                                         { 05D0:4073 }
  end;
  { otherwise falls to arm 4 }

  { ---------------- arm 4: 05D0:4076 (05D0:4076)  PHONE CALL, LAND OFFER, FLIGHT, HIJACK ---------------- }
  if RandomReal < 4E-3 {real48 8d79 6e97 0312 = 0.003999999999997783} then                { 05D0:4076-4089; 05D0:408B jmp 05D0:4BDA otherwise }
  begin
    { who called: a surname, an honorific, a 7-digit phone number }
    tmp_a := RandomRange1(18);                                                             { 05D0:408E-4096 }
    caller_name := SurnameTable[tmp_a];                                                    { 05D0:4099-40B4: StrStore(DS:10C8+12*k, DS:46F4, 80) }
    s := '';                                                                               { 05D0:40B9 }
    for tmp_b := 1 to 7 do s := s + Chr(RandomRange1(10) + $2F);                           { 05D0:40BE-4107: digits '0'..'9' }
    if s[1] = '0' then s[1] := '9';                                                        { 05D0:410E-4115: no leading zero }
    msg := 'Вам звонил ' {05D0:1607} + HonorificTable[RandomRange1(5)] + caller_name
           + '. Просил срочно позвонить ему!' {05D0:1613};                                 { 05D0:411A-415A }
    last_key := Msg('Секретарь' {05D0:0BD1}, msg);                                         { 05D0:415F }
    phone_line := Copy(caller_name + '.........' {05D0:1632} + Copy(s,1,3) + '-' {05D0:163C} + s[4] + s[5] + '-' + s[6] + s[7], 1, 80);   { 05D0:4167-4210 }
    tmp_c := Length(phone_line);                                                           { 05D0:4215-4218 }
    { the telephone window }
    DrawBox(25 {19h}, 13 {0Dh}, tmp_c + 27 {1Bh}, 21 {15h}, 'Телефон' {05D0:163E});         { 05D0:421B-4232 }
    FillWindow(Chr($F0));                                                                  { 05D0:4237 }
    TextColor(7);
    Write(Output, ' ' : 0, phone_line : 0);                                                { 05D0:423F-4269 }
    tmp_c := tmp_c div 2 + 22 {16h};                                                       { 05D0:426E-427C }
    DrawBox(tmp_c, 15 {0Fh}, tmp_c + 8, 20 {14h}, '' {05D0:0CF7});                         { 05D0:427F-4297 }
    TextColor(0);
    WriteLn(Output, ' 1 2 3' {05D0:1646}); WriteLn(Output, ' 4 5 6' {05D0:164D});
    WriteLn(Output, ' 7 8 9' {05D0:1654}); Write(Output, ' ' + #$0F + ' 0 #' {05D0:165B});   { 05D0:42A4-430F; the 4th line has a #0Fh char }
    if sound_on <> 0 then Sound(600 {258h});                                               { 05D0:4314-431F }
    TextColor(2);
    { dialling: seven key presses, checked against s }
    tmp_a := 1;                                                                            { 05D0:432C }
    repeat                                                                                 { loop head 05D0:4337 }
      last_key := ReadKeyExt;                                                              { 05D0:4337 }
      if last_key in DIGIT_SET then                                                        { 05D0:4348 SetIn, jne 05D0:4352 = in set }
      begin
        tmp_c := Ord(last_key) - $30;                                                      { 05D0:4352-435A }
        TextColor(4);
        if tmp_c = 0 then PutTextAt(4, 4, last_key)                                        { 05D0:436A-4386 }
        else PutTextAt(((tmp_c - 1) mod 3) * 2 + 2, (tmp_c - 1) div 3 + 1, last_key);     { 05D0:4388-43B8 }
        if sound_on <> 0 then Sound(Ord(last_key) * 50 {32h});                             { 05D0:43BD-43CF }
        Delay(400 {190h}); NoSound;
        TextColor(0);
        { same PutTextAt again, now in colour 0 (05D0:43EA-443D) }
        if tmp_c = 0 then PutTextAt(4, 4, last_key)
        else PutTextAt(((tmp_c - 1) mod 3) * 2 + 2, (tmp_c - 1) div 3 + 1, last_key);
        if s[tmp_a] <> last_key then                                                       { 05D0:4442-4453: s[tmp_a], bp+di-0x100 }
        begin                                                                              { wrong digit: the window below, no further effect }
          Window(32 {20h}, 18 {12h}, 47 {2Fh}, 20 {14h});                                  { 05D0:4456-4462 }
          TextColor($82);
          WriteLn(Output, 'Вы неправильно' {05D0:1682}); WriteLn(Output, '   набрали    ' {05D0:1691});
          Write(Output, '    номер     ' {05D0:16A0});                                     { 05D0:446A-44BE }
          repeat
            if sound_on <> 0 then Sound(600 {258h});
            Delay(600 {258h}); NoSound; Delay(400 {190h});                                 { 05D0:44C3-44E5 }
          until KeyPressed;                                                                { 05D0:44EA-44F1 }
          goto Epilogue;                                                                   { 05D0:44F3 }
        end;
      end;
      { 05D0:44F6 is a listing 'arm start' label but is only the continue point of this loop. A non-digit key also reaches it
        (05D0:434F jmp 05D0:44F6, the same target as a correct digit at 05D0:4453): see Open question 1 in dc7.notes.md }
      if tmp_a = 7 then Break;                                                             { 05D0:44F6-44FB }
      Inc(tmp_a);                                                                          { 05D0:4333 }
    until False;
    { the phone rings }
    tmp_a := RandomRange1(7) + 2;                                                          { 05D0:4500-450D: 3..9 rings }
    ring_limit := tmp_a;                                                                   { 05D0:4513 }
    for tmp_b := 1 to ring_limit do                                                        { 05D0:451F-4554 }
    begin
      if sound_on <> 0 then Sound(600 {258h});
      WaitSeconds(1); NoSound; WaitSeconds(2);                                             { 05D0:453B-4548 }
    end;
    city_name := CityTable[RandomRange1(10)];                                              { 05D0:4556-4576 }
    offer_price := land_price / (Random(2) + 1.2 {real48 9a81 9999 1999 = 1.2000000000007276});   { 05D0:457B-45AF }
    offer_acres := (player_cash[cur_player] / 4.0 {real48 83 0 0 = 4.0} * RandomReal
                      + player_cash[cur_player] / 10.0 {real48 84 0 2000 = 10.0}) / offer_price;   { 05D0:45BA-463C }
    if (tmp_a > 7) or (offer_acres < 1.0 {real48 81 0 0 = 1.0}) then                       { 05D0:4640-465E }
    begin
      last_key := Msg('Секретарь' {05D0:0BD1}, 'Никого нет дома' {05D0:16AF});             { 05D0:4660-466F }
      goto Epilogue;                                                                       { 05D0:4672 }
    end;

    { ---------------- arm 5: 05D0:4675 (05D0:4675)  THE OFFER ---------------- }
    msg := 'Привет! Можно купить ' {05D0:16BF} + FormatReal(offer_acres, 0) + ' акр. земли по ' {05D0:16D5}
           + FormatReal(offer_price, 1);
    last_key := Msg(caller_name, msg);                                                     { 05D0:4675-46D7 }
    msg := 'Это город ' {05D0:16E5} + city_name + '. Ты можешь срочно вылететь?  [1 - Да]' {05D0:16F0};
    last_key := Msg(caller_name, msg);                                                     { 05D0:46DA-4708 }
    if not (last_key in YES_SET) then goto Epilogue;                                       { 05D0:470B-471B: SetIn, jne = in set }

    { ---------------- arm 6: 05D0:471E (05D0:471E)  THE TICKET  [glossary: plane ticket] ---------------- }
    ApplyRandomAmount(oil_price_bc[cur_player] * 50.0 {real48 86 0 4800 = 50.0},
                      -3.0 {real48 82 0 c000 = -3.0}, -1.0 {real48 81 0 8000 = -1.0});    { 05D0:471E-4760: cash -= BC*50*(1+3*Random) }
    msg := 'Билет на самолет стоил ' {05D0:1717} + FormatReal(last_amount, 1);
    last_key := Msg('Секретарь' {05D0:0BD1}, msg);                                         { 05D0:4763-479C }
    if sound_on <> 0 then
      for tmp_b := 1 to 100 do begin Sound(tmp_b * 40 {28h}); Delay(10 {0Ah}) end;         { 05D0:479F-47CF }
    WaitSeconds(2); NoSound;                                                               { 05D0:47D1-47D9 }
    if RandomReal < 0.1 {real48 cd7d cccc 4ccc = 0.10000000000002274} then                 { 05D0:47DE-47F1 }
    begin                                                                                  { plane crash news }
      last_key := Msg('Внимание!' {05D0:172F}, 'Самолет, следовавший рейсом 17567 потерпел аварию' {05D0:1739});
      last_key := Msg('Голос Америки' {05D0:176B}, 'Все пассажиры погибли!' {05D0:1779});   { 05D0:47F6-4817 }
      WaitSeconds(1);                                                                      { 05D0:481A }
      last_key := Msg('Не волнуйтесь' {05D0:1790}, 'Вы летели другим рейсом' {05D0:179E});  { 05D0:4822-4831 }
      if RandomReal < 0.1 {real48 cd7d cccc 4ccc = 0.10000000000002274} then               { 05D0:4834-4847 }
      begin
        last_key := Msg('Доктор' {05D0:1112}, 'После нервного потрясения Вам нужно полежать в больнице' {05D0:17B6});
        hospital_days_left[cur_player] := RandomRange1(5) + 5;                                  { 05D0:485B-4871: 6..10 }
      end;
    end;
    if RandomReal < 0.2 {real48 cd7e cccc 4ccc = 0.20000000000004547} then                 { 05D0:4875-4888; 05D0:488A jmp 05D0:4AA2 otherwise }
    begin                                                                                  { hijack  [glossary: terrorists, police, ...] }
      last_key := Msg('Стюардесса' {05D0:17EE}, 'Товарищи пассажиры! Наш самолет захвачен террористами.' {05D0:17F9});
      msg := 'И мы теперь летим в ' {05D0:1830} + HijackDestTable[RandomRange1(6)];        { 05D0:489F-48D5 }
      last_key := Msg('Стюардесса' {05D0:17EE}, msg);
      ApplyRandomAmount(oil_price_bc[cur_player] * 100.0 {real48 87 0 4800 = 100.0},
                        -10.0 {real48 84 0 a000 = -10.0}, -1.0 {real48 81 0 8000 = -1.0});  { 05D0:48D8-491A: the flight back }
      last_key := Msg(caller_name, 'Увы, ты опоздал на сделку, земля уже продана!' {05D0:1845});   { 05D0:491D-492C }
      msg := 'Билет на самолет обратно стоил ' {05D0:1873} + FormatReal(last_amount, 1);
      last_key := Msg('Секретарь' {05D0:0BD1}, msg);                                       { 05D0:492F-4968 }
      if RandomReal < oil_price_bc[cur_player] * 1E-3 {real48 8d77 6e97 0312 = 0.0009999999999994458} then   { 05D0:496B-49A4 }
      begin                                                                                { briefcase stolen }
        last_key := Msg('Полиция' {05D0:0D4F}, 'У вас террористы украли Ваш чемоданчик с деньгами' {05D0:1893});
        ApplyRandomAmount(oil_price_bc[cur_player] * 1000.0 {real48 8a 0 7a00 = 1000.0},
                          player_cash[cur_player] / 10.0 {real48 84 0 2000 = 10.0},
                          -1.0 {real48 81 0 8000 = -1.0});                                 { 05D0:49BB-4A1D }
        msg := 'Всего похищенно ' {05D0:18C9} + FormatReal(last_amount, 1);
        last_key := Msg('Акт' {05D0:18C5}, msg);                                           { 05D0:4A20-4A59 }
      end
      else if RandomReal < 0.1 {real48 cd7d cccc 4ccc = 0.10000000000002274} then          { 05D0:4A5E-4A71 }
      begin
        last_key := Msg('Доктор' {05D0:1112}, 'После нервного потрясения Вам нужно полежать в больнице' {05D0:17B6});
        hospital_days_left[cur_player] := RandomRange1(7) + 7;                                  { 05D0:4A85-4A9B: 8..14 }
      end;
      goto Epilogue;                                                                       { 05D0:4A9F }
    end;

    { ---------------- arm 7: 05D0:4AA2 (05D0:4AA2)  THE DEAL ---------------- }
    last_key := Msg(caller_name, 'Поздравляю с удачной сделкой!' {05D0:18DA});             { 05D0:4AA2-4AB1 }
    ApplyRandomAmount(last_amount, -4.0 {real48 83 0 8000 = -4.0}, -1.0 {real48 81 0 8000 = -1.0});   { 05D0:4AB4-4AD7: the flight back; a = the ticket price just paid }
    player_cash[cur_player] := player_cash[cur_player] - offer_price * offer_acres - last_amount;     { 05D0:4ADA-4B4A }
    player_land[cur_player] := player_land[cur_player] + offer_acres;                      { 05D0:4B4E-4B97 }
    msg := 'Билет на самолет обратно стоил ' {05D0:1873} + FormatReal(last_amount, 1);
    last_key := Msg('Секретарь' {05D0:0BD1}, msg);                                         { 05D0:4B9B-4BD4 }
    goto Epilogue;                                                                         { 05D0:4BD7 }
  end;

  { ---------------- arm 8: 05D0:4BDA (05D0:4BDA)  KIDNAPPING AND RANSOM  ---------------- }
  if (kidnap_flag[cur_player] = 0)                                                         { 05D0:4BDF-4BE8 }
     and (RandomReal < oil_price_bc[cur_player] * 4E-5 {real48 1b72 ac47 27c5 = 3.999999999998449e-05})   { 05D0:4BEB-4C26 }
     and (ransom_refused[cur_player] = 0) then                                             { 05D0:4C29-4C37 }
  begin
    last_key := Msg('Спокойно!' {05D0:18F8}, 'Ваша жена в надежном месте' {05D0:1902});    { 05D0:4C3A-4C49 }
    last_amount := RandomReal * (owed_to_player[cur_player] / 10.0 {real48 84 0 2000 = 10.0}
                                 + player_cash[cur_player] / 10.0 {real48 84 0 2000 = 10.0})
                   + player_cash[cur_player] / 1000.0 {real48 8a 0 7a00 = 1000.0};         { 05D0:4C4C-4CED: the ransom }
    msg := 'Если хочешь увидеть ее живой, гони ' {05D0:1924} + FormatReal(last_amount, 1);
    last_key := Msg('Выкуп!' {05D0:191D}, msg);                                            { 05D0:4CF5-4D2E }
    last_key := Msg('Последнее предупреждение' {05D0:1948},
                    'Если согласен, нажми единицу, если нет - хорошенько подумай!' {05D0:1961});   { 05D0:4D31-4D40 }
    ransom_refused[cur_player] := Ord(not (last_key in YES_SET));                          { 05D0:4D43-4D62: SetIn je -> 1 }
    kidnap_flag[cur_player] := ransom_refused[cur_player];                                 { 05D0:4D66-4D78 }
    if ransom_refused[cur_player] <> 0 then goto Epilogue;                                 { 05D0:4D7C-4D8A: refused, nothing else happens here }

    { ---------------- arm 9: 05D0:4D8D (05D0:4D8D)  RANSOM PAID ---------------- }
    last_key := Msg('Молодец!' {05D0:199E}, 'Ты себя спас от больших неприятностей!' {05D0:19A7});   { 05D0:4D8D-4D9C }
    player_cash[cur_player] := player_cash[cur_player] - last_amount;                      { 05D0:4D9F-4DE8 }
    goto Epilogue;                                                                         { 05D0:4DEC }
  end;

  { ---------------- arm 10: 05D0:4DEE (05D0:4DEE)  RACETRACK  [glossary: racetrack] ---------------- }
  if RandomReal < 2E-3 {real48 8d78 6e97 0312 = 0.0019999999999988916} then                { 05D0:4DEE-4E01 }
  begin Racetrack; goto Epilogue end;                                                      { 05D0:4E03 lcall U0DB6.proc_225b; 05D0:4E08 }

  { ---------------- arm 11: 05D0:4E0A (05D0:4E0A)  CASINO, weekends only ---------------- }
  if weekday > 5 then                                                                      { 05D0:4E0A-4E0F }
    if RandomReal < 0.05 {real48 cd7c cccc 4ccc = 0.05000000000001137} / oil_price_bc[cur_player] then   { 05D0:4E11-4E50 }
      Casino;                                                                              { 05D0:4E52 lcall U0DB6.proc_34cc }

Epilogue:                                                                                  { 05D0:4E59, 05D0:4E59 }
end;
