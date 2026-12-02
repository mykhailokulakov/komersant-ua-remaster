{ DC1 (KOM-7): MAIN 0000:0000-11C8 (listing re/asm/0000.asm lines 1-1556).
  Pseudo-Pascal, address order. `0000:xxxx` and bare `xxxx` are MAIN offsets (= linear); `SEG:xxxxx` (five digits) is the linear address in re/asm/SEG.asm; arrays: the key is the code's base, see dc1.notes.md 'Conventions'.
  Conventions: re/DECOMPILING.md. Names are proposals; `?` = uncertain (see dc1.notes.md, Open questions).
  Real48 immediates: second operand is cx:si:di (cx = low word, exponent in cl), decoded with
  `tools/real48.py CX SI DI`; each value below was printed by that tool.
  Arrays: Real48 arrays are 6 bytes per element, index p = current_player (DS:4695), address = base + 6*p.
  `Msg(title, text)` is U0DB6.proc_0909 (result byte stored in DS:1D0F at every call site: last_key := Msg(...)).
  `MoneyStr(v, 1)` is U0DB6.proc_0b1e(var result; v: Real; flag: Byte): String.
  Strings referenced as 'text' (str_xxxx) give the literal's offset in MAIN (re/asm/0000.asm labels). }

{ ===== 0000:0000-0020 : two string literals used by proc_0021 ===== }
{ str_0000 'Простите', str_0009 'У Вас нет столько денег' }

{ ---------------------------------------------------------------------------------------------
  0000:0021  procedure NotEnoughMoney;            (* near, no args *)
  Shows the "you do not have that much money" box. Called from the buy screens at 0000:26B9 (DC2 range) and 2dcf..3f52 (DC3 range).
  --------------------------------------------------------------------------------------------- }
procedure NotEnoughMoney;
begin
  last_key := Msg('Простите' {str_0000}, 'У Вас нет столько денег' {str_0009});   { 0035 }
end;

{ str_0041 'С праздником!', str_004f 'C ' (first char is Latin C, 0x43) }

{ ---------------------------------------------------------------------------------------------
  0000:0052  function HolidayGreeting: Boolean;    (* near, no args; result in al *)
  Decides whether today (DS:03A4 day, DS:03A6 month) is one of three holidays, stores the index in
  holiday_index (DS:468D), and if so shows the greeting box. Result = (holiday_index > 0).
  Local: bp-0x102 string[255] (greeting text).
  --------------------------------------------------------------------------------------------- }
function HolidayGreeting: Boolean;
begin
  holiday_index := 0;                                             { 0061 }
  if month = 1 then begin                                         { 0066-006c: DS:03A6 = 1 }
    if day_of_month = 1 then holiday_index := 1                   { 0071-0076: New Year }
    else if day_of_month = 7 then holiday_index := 2;             { 007d-0082: 7 January (Christmas) }
  end else if (month = 3) and (day_of_month = 8) then             { 0089-0093 }
    holiday_index := 3;                                           { 0095: 8 March }
  if holiday_index > 0 then begin                                 { 009a-009f: unsigned > 0 }
    (* text := 'C ' {str_004f} + holiday_greetings[holiday_index]; table element = ds:(0002 + 28*(holiday_index-1)),
      i.e. di = holiday_index*0x1c + 0xffe6 (00bb-00c2); string[27] elements:
        1 'Новым Годом!'  2 'Рождеством Христовым!'  3 'Международным Женским Днем!' *)
    last_key := Msg('С праздником!' {str_0041}, 'C ' + holiday_greetings[holiday_index]);   { 00a1-00d2 }
  end;
  HolidayGreeting := holiday_index > 0;                           { 00d5-00e5 }
end;

{ str_00ec 'Дорогой ', str_00f5 '!', str_00f7 'На эти деньги Вы сможете ' }

{ ---------------------------------------------------------------------------------------------
  0000:0111  procedure DreamBox;                   (* near, no args *)
  Shows "Dear <player name>! With this money you could <random daydream>".
  Locals: bp-0x100 title string, bp-0x200 text string.
  --------------------------------------------------------------------------------------------- }
procedure DreamBox;
begin
  title := 'Дорогой ' {str_00ec} + player_name[current_player] + '!' {str_00f5};   { 0120-014c; name = string[10] at ds:(4831 + 11*p) }
  text  := 'На эти деньги Вы сможете ' {str_00f7}
           + dream_phrases[RandomRange1(3)];                                      { 0161-0178: U0DB6.proc_19c0(3) = Random(3)+1;
                                                                                    element = ds:(002a + 44*r), r=1..3, string[43]:
                                                                                    1 'купить прекрасный Кольт и 1 патрон'
                                                                                    2 'целый день кататься на трамвае'
                                                                                    3 'наконец-то плюнуть на все и сходить в музей' }
  last_key := Msg(title, text);                                                   { 017d }
end;

{ str_0189 'С Вас за прошлый месяц - ', str_01a3 'Налоговая инспекция', str_01b7 'С вашего счета снимаем ',
  str_01cf 'Мафия', str_01d5 'Должок ', str_01dd 'Счет за дом', str_01e9 'Вы должны ', str_01f4 'Счет за землю',
  str_0202 'Comers', str_0209 '.rec' }

{ ---------------------------------------------------------------------------------------------
  0000:020E  procedure MonthEnd(static_link: Word);    (* near, ret 2; the word is the caller's bp, never read here *)
  Called from MAIN's day loop (calls at 0000:1335/134f/1370/137d, DC2 range) when the day counter has passed the last day of
  the month (day 30 for a 29-day February in a leap year, 29 for Feb otherwise, 31 for 30-day months, 32 for
  31-day months). Charges the current player's monthly bills, advances the calendar, and at the end of December
  closes the player's year: score, high-score file, next player, new year, interest on credits and debts, new
  interest rates, price history, month beep.
  Locals: total: Real48 (bp-8..bp-3), i: Byte (bp-1), bp-0x208 / bp-0x108 string[255] buffers.
  p = current_player (DS:4695) is read at every use; it changes at 0ac7 (NextPlayer).
  --------------------------------------------------------------------------------------------- }
procedure MonthEnd(static_link: Word);
var total: Real; i: Byte; s1, s2: string;   (* profit, tax_or_share, bill_amount, elapsed_seconds are globals (dc1.globals.tsv) *)
begin
  if month_number > 0 then begin                                   { 021d-0224: DS:03C4 > 0 (word, unsigned); first call has 0 and skips to 0933 }
    total := 0.0;                                                  { 0227-0231 }
    profit := cash[p] - money_snapshot;                             { 0236-0269: DS:44F2[p] - DS:447A -> DS:4498 }

    { --- 1. monthly fee of the hired detective (hired at U05D0 05D0:1EA4) --- }
    if (detective_hired[p] <> 0)                                { 0274: byte DS:04FB[p] }
       and (RealCmp(detective_fee_due[p], 0.0) > 0) then begin       { 028d-02a4: DS:04A6[p] > 0.0 }
      total := detective_fee_due[p];                                 { 02ab-02c7 }
      last_key := Msg(hired_detective_name[p],                              { 02cf-02db: string[16] at ds:(487f + 17*p) is the title }
                      'С Вас за прошлый месяц - ' {str_0189} + MoneyStr(detective_fee_due[p], 1));  { 02e2-031f }
    end;

    money_snapshot := cash[p];                                      { 0322-0344: DS:447A := DS:44F2[p] }

    if profit > 0.0 then begin                                     { 0348-0360: DS:4498 > 0.0 }
      { --- 2. income tax --- }
      tax_or_share := profit * income_tax_percent / 100.0;                  { 0363-0393: DS:449E (Real), /100.0 (cx=0087 si=0000 di=4800 -> 100.0); DS:44A4 }
      last_key := Msg('Налоговая инспекция' {str_01a3},
                      'С вашего счета снимаем ' {str_01b7} + MoneyStr(tax_or_share, 1));   { 0397-03d0 }
      total := total + tax_or_share;                                        { 03d3-03f3 }

      { --- 3. mafia share --- }
      if mafia_share_percent[p] > 0 then begin                     { 03f6-0402: byte DS:403B[p] (unsigned > 0) }
        tax_or_share := LongToReal(mafia_share_percent[p]) * profit / 100.0;   { 040e-0440: DS:44A4 reused }
        last_key := Msg('Мафия' {str_01cf},
                        'Должок ' {str_01d5} + MoneyStr(tax_or_share, 1));     { 0444-047d }
        total := total + tax_or_share;                                    { 0480-04a0 }
      end;
    end;

    { --- 4. oil used this month (seasonal) --- }
    oil_stock[p] := oil_stock[p] - oil_usage;                      { 04a3-04ca, 04e1-04f0: DS:452E[p] - DS:44B6 }
    if oil_stock[p] < 0.0 then oil_stock[p] := 0.0;                { 04f0-0533 (RealCmp, jae skips): clamp }
    (* oil_usage (DS:44B6, Real) is computed for the NEXT use as: x := oil_price[p] / D; oil_usage := x + RandomReal*x,
      D chosen by the month number m = DS:03A6 (month being closed):
        m in {1,2,11,12}   D = 2.0   (cx=0082 si=0000 di=0000)   -> usage in [0.5, 1.0) * oil_price[p]   { 0539-0550, 055f-05c4 }
        m in {3,10}        D = 3.0   (cx=0082 si=0000 di=4000)   -> usage in [1/3, 2/3) * oil_price[p]   { 05c7-05d1, 05e0-0647 }
        otherwise (4..9)   D = 4.0   (cx=0083 si=0000 di=0000)   -> usage in [1/4, 1/2) * oil_price[p]   { 0649-06b9 }
      The value is stored to DS:44B6 AFTER it was used above, so each month uses the previous roll (see Open questions). *)
    oil_usage := x + RandomReal * x;                               { x = oil_price[p] / D; second RealDiv repeats the same division (0572/05ac, 05f4/062f, 066b/06a5); RandomReal at 057a / 05fc / 0673; stored to DS:44B6 at 05b9 / 063c / 06b2 }

    { --- 5. quarterly house bill: month mod 3 = 0 --- }
    if (month mod 3 = 0) and (house_value > 0.0) then begin        { 06bd-06e5: DS:03A6 mod 3 = 0; DS:44C8 > 0.0 }
      total := total + house_value * house_rate;                   { 06ea-0717: DS:44C8 * DS:4480 (rate drawn LAST quarter) }
      house_rate := (Random(15) + 7) / 100.0;                      { first value from U0AB6.proc_0d4d (0AB6:0D80), a single global; 071d-073d: Random(15)+7 = 7..21 ; /100.0 (0087:0000:4800) }
      bill_amount := house_rate * house_value;                            { 0748-0767: DS:448C }
      last_key := Msg('Счет за дом' {str_01dd},
                      'Вы должны ' {str_01e9} + MoneyStr(bill_amount, 1));   { 076f-07a8 }
    end;

    { --- 6. land bill: month mod 4 = 0 --- }
    if (month mod 4 = 0) and (land_acres[p] > 0.0) then begin      { 07ab-07e5: DS:03A6 mod 4 = 0; DS:4510[p] > 0.0 }
      total := total + land_acres[p] * land_price * land_rate;     { 07e8-082e: DS:4510[p] * DS:44CE * DS:4486 (rate drawn LAST time) }
      land_rate := (Random(7) + 1) / 100.0;                        { first value from U0AB6.proc_0d4d (0AB6:0DA9), a single global; 083c-085d: Random(7)+1 = 1..7 ; /100.0 }
      bill_amount := land_acres[p] * land_rate * land_price;              { 0865-08a9: DS:448C }
      last_key := Msg('Счет за землю' {str_01f4},
                      'Вы должны ' {str_01e9} + MoneyStr(bill_amount, 1));   { 08ad-08e6 }
    end;

    cash[p] := cash[p] - total;                                    { 08e9-092f: DS:44F2[p] }
  end;

  { ===== calendar advance (0933) ===== }
  day_of_month := 1;                                               { 0933 }
  exchange_notice_shown := 0;                                      { 0939: DS:469B := 0 }
  month := month + 1;                                              { 093e }
  month_number := year_number * 12 + month;                        { 0942-0950: byte DS:03A3 * 12 + DS:03A6 -> DS:03C4 (signed imul) }
  if credit_counter > 0 then credit_counter := credit_counter div 2;           { 0953-0965: byte DS:1D0E (idiv by 2) }

  if month = 13 then begin                                         { 0968-0972 }
    { ===== end of the player's year ===== }
    YearChartsScreen;                                              { 0972: U0AB6.proc_191c (call by far) }
    if year_number > 0 then begin                                  { 0977-097e: byte DS:03A3 > 0 }
      elapsed_seconds := ElapsedSeconds;                                   { 0981: U0DB6.proc_19e6 -> DS:4556 (LongInt) }
      play_seconds[p] := play_seconds[p] + elapsed_seconds;                { 098d-09b9: LongInt table at DS:04C6, 4 bytes per player }
      ScoreCurrentPlayer;                                          { 09bd: U0DB6.proc_1ef8 }
      ShowHighScores(year_number - 1);                             { 09c2-09c9: U0DB6.proc_40cb(Byte) }
      Assign(rec_file, 'Comers' {str_0202} + TwoDigits(year_number - 1) + '.rec' {str_0209});   { 09ce-0a04: DS:3CE0; TwoDigits = U0DB6.proc_167b }
      Rewrite(rec_file, 44);                                       { 0a09-0a1c: record size 0x2c, IOCheck }
      for i := 1 to 15 do Write(rec_file, high_score_table[i]);    { 0a1c-0a49: record i at ds:(3d34 + 44*i); IOCheck after each }
      Close(rec_file);                                             { 0a4f-0a59 }
      Window(2, 3, 79, 23);                                        { 0a5e-0a6a: pushes 2,3,0x4f,0x17 }
    end;
    GetTime(clock_hour, clock_minute, clock_second, clock_sec100); { 0a6f-0a83: DS:1D10, 1d12, 1d16, 1d18 }
    session_start_seconds := clock_hour * 3600                     { 0a88-0abd: LongMul(clock_hour, 0xe10); + minute*60 + second -> DS:4552 (LongInt) }
                             + clock_minute * 60 + clock_second;
    month := 1;                                                    { 0ac1 }
    NextPlayer;                                                    { 0ac7: U0DB6.proc_148b; changes current_player (DS:4695) }
    special_day_flag := 0;                                                  { 0acc: special_day_flag }
    jubilee_year := (year > 2000) and (year mod 5 = 0);            { 0ad1-0aee: DS:03A8 > 0x7d0 and DS:03A8 mod 5 = 0 -> DS:46A0 }
    if year_wrapped <> 0 then year := year + 1;                    { 0af1-0af8: byte DS:03B1 (set by NextPlayer) }
    year_wrapped := 0;                                             { 0afc }
    year_number := year - 1999;                                    { 0b01-0b07: DS:03A8 - 0x7cf }
    LoadYearRecords(year_number - 1);                              { 0b0a-0b11: U0DB6.proc_1783(Byte) }
    if sound_enabled <> 0 then                                     { 0b16: byte DS:469E }
      for i := 1 to 11 do begin                                    { 0b1d-0b4a }
        Sound((13 - i) * 100);                                     { signed imul: 1200, 1100, ... , 200 Hz }
        Delay(100);                                                { 100 ms each }
      end;
  end;

  { ===== start of the (new) current player's month (0b4c) ===== }
  credit_total[p] := 0.0;                                          { 0b4c-0b6b: DS:4018[p] }
  debt_total[p]   := 0.0;                                          { 0b6d-0b8c: DS:3FFA[p] }
  for slot := 1 to 12 do begin                                { 0b8e-0e7e: DS:468E (Byte) }
    { credit_balance[slot][p]: Real at ds:(4186 + 30*slot + 6*p); credit_rate[slot][p]: Byte at ds:(430c + 5*slot + p) }
    if credit_balance[slot][p] > 0.0 then begin                    { 0b99-0bcd }
      credit_balance[slot][p] := credit_balance[slot][p]
        + LongToReal(credit_rate[slot][p]) * credit_balance[slot][p] / 100.0;   { 0bd2-0c94 }
      credit_total[p] := credit_total[p] + credit_balance[slot][p];             { 0c98-0d04 }
    end;
    { debt_balance[slot][p]: Real at ds:(401e + 30*slot + 6*p); debt_rate[slot][p]: Byte at ds:(4348 + 5*slot + p) }
    if debt_balance[slot][p] > 0.0 then begin                      { 0d08-0d3e }
      debt_balance[slot][p] := debt_balance[slot][p]
        + LongToReal(debt_rate[slot][p]) * debt_balance[slot][p] / 100.0;       { 0d41-0dfb }
      debt_total[p] := debt_total[p] + debt_balance[slot][p];                   { 0e07-0e73 }
    end;
  end;                                                             { 0e77-0e7e: loop ends when DS:468E = 12 }

  { --- new interest rates for the month (m = DS:03A6, the month just started; A = oil_price[p]) --- }
  (* Both formulas are the same expression, evaluated twice with fresh RandomReal draws:
      t1 := RandomReal * (A / (m + 2));      { RealDiv(A, LongToReal(m+2)) at 0e89-0eaf; RandomReal at 0eb7 and 0f7d }
      t2 := RandomReal * (A / 8.0);          { 8.0 = cx 0084, si 0000, di 0000 (0ee2-0ee9, 0fa8-0faf); RandomReal at 0ef1 and 0fb7 }
      d  := A / 10.0;                        { 10.0 = cx 0084, si 0000, di 2000 (0f1c-0f24, 0fe2-0fea) }
      value := Round(d + t2 + t1) + 3;       { RealAdd(d, t2), RealAdd(., t1), RealRound (LongInt dx:ax), add ax,3 / adc dx,0; low word stored }
    The FIRST evaluation (0e81-0f44) is stored to DS:468A, the SECOND (0f47-100a) to DS:4688.
    Screen 0000:1894-18D2 prints DS:4688 under 'Процент под кредит:' and DS:468A under 'Процент под долг  :';
    0000:25C2-25D9 stores DS:4688 into credit_rate and 0000:282D-2844 stores DS:468A into debt_rate. *)
  debt_rate_percent   := Round(d + t2 + t1) + 3;                   { first evaluation  -> DS:468A (word) }
  credit_rate_percent := Round(d + t2 + t1) + 3;                   { second evaluation -> DS:4688 (word) }
  if debt_rate_percent > 40 then                                   { 100d-1012: DS:468A, unsigned > 0x28 }
    debt_rate_percent := RandomRange1(9) + 30;                     { 1014-1021: 19c0(9) = Random(9)+1 -> 31..39 }

  if RandomReal < 0.7 then UpdateCarHouseMarket;                           { 1024-1039: RealCmp(r, 0.7) with cx=3380 si=3333 di=3333 = 0.6999999999998181; jae skips; U0DB6.proc_0fd1 }
  if RandomReal < 0.75 then LandPriceDrift;                        { 103e-1052: cx=0080 si=0000 di=4000 = 0.75; U0DB6.proc_12f1 }

  land_price_history[month] := land_price;                         { 1057-1076: DS:459C + 6*DS:03A6 := DS:44CE }
  oil_price_history[month]  := oil_price;                          { 107a-1099: DS:4554 + 6*DS:03A6 := DS:44D4 (element [0]) }
  Sound(month * 100); Delay(100); NoSound;                         { 109d-10b4: 100 ms tone, month*100 Hz (word mul) }
end;

{ ===== 0000:10BF-11C8 : string literals belonging to proc_11c9 (DC2 range), listed here only because they lie
  inside the address range: str_10bf 'Cчет за лечение', str_10cf 'Лечение стоило Вам ', str_10e3 'Сегодня :',
  str_10ed (24 spaces), str_1106 'У Вас на счету:', str_1116 'Вы должны     :', str_1126 'Вам должны    :',
  str_1136 'Итого прибыль :', str_1146 (36 underscores), str_116b 'Плата за дом :', str_117a 'Плата за землю :',
  str_118b 'Процент под кредит:', str_119f 'Процент под долг  :', str_11b3 'Подоходный налог:', str_11c5 'BC:' ===== }
