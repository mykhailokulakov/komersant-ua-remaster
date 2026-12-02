{ DC3 - MAIN 298c-4398 (KOM-9).  Listing: re/asm/0000.asm, linear = offset (segment 0000).
  Pseudo-Pascal, address order.  Addresses in { } are the instruction linear addresses (hex, MAIN).
  Real48 immediates are decoded with  .venv/bin/python -I tools/real48.py AX BX DX  (value printed shown as 'R48 = ...').
  Names are proposals (see dc3.globals.tsv); a '?' marks a guess explained in dc3.notes.md.
  Range holds three procedures (re/procs.tsv): proc_298c, proc_31b5, proc_33a2 (called from the main body at 0000:5B85, 0000:5B8F).  Bytes 412d-4398 are the
  string literals and set constants of MAIN.proc_4399 (DC4); they hold no code here.

  Conventions used below
    p            = current_player  DS:4695 (byte); all per-player arrays are indexed [p], Real arrays have stride 6, byte arrays stride 1
    money[p]      = Real at DS:44F2 + 6*p
    Pascal calling convention: arguments listed left to right as pushed.
    ReadKeyExt   = U0DB6.proc_01e4 (extended keys come back as scan code + $80: Up $C8, Down $D0, Left $CB, Right $CD)
    MsgBox       = U0DB6.proc_0909(title, text): modal box, waits for a key, returns it
    Write(...)   = System.WriteString/WriteLong/WriteReal on Output (DS:49FE), each followed by System.IOCheck
}

{ ---------------------------------------------------------------------------------------------------------- }
{ 0000:298C  procedure MarketBuyCarOrHouse;     (MAIN.proc_298c, near, no args, frame 0x208 bytes)
  Market ("Рынок" {str_284c}) screen: list of cars and houses, pick one with the cursor keys, buy it (the old
  car/house is taken in part exchange), then offer insurance (insurance agency). }
procedure MarketBuyCarOrHouse;
var
  col, row   : Byte;     { bp-7, bp-8: cursor column (4 = cars, $1F = houses) and row (3..n+2) }
  n          : Byte;     { bp-9: copy of DS:4693 for the 'for' bound }
  premium    : Real;     { bp-6: insurance premium }
  s1, s2     : string;   { bp-$208 and bp-$108: message text parts }
begin
  { 0000:299B } Frame?(15 {color $F}, $16 - catalogue_size - 5, $41 {65}, $16 {22}, 'Рынок' {str_284c});  { U0DB6.proc_0662; argument meaning of the 2nd..4th args unresolved, see notes Q7 }
  { 0000:29BE } ClrScr;
  { 0000:29C3 } TextColor(5);
  { 0000:29CB } WriteLn('A. Автомобили                    D. Дома' {str_2852});
  { 0000:29E7 } WriteLn('____________________________________________' {str_287b});  { 44 underscores }
  { 0000:2A03 } TextColor(14);
  { 0000:2A0B } for i := 1 to catalogue_size do            { DS:468C is the loop counter; DS:4693 = catalogue_size }
              WriteLn(i, '. ' {str_28a8}, car_name[i] {DS:16F8 + 13*i, String[12]}, '-',
                    car_price[i] {R48 at DS:45E4 + 6*i} : 6 : 0,
                    '   I   ' {str_28ab}, i, '-комн. -' {str_28b3},
                    house_price[i] {R48 at DS:4626 + 6*i} : 7 : 0);   { Write list ends with System.WriteLn at 02ae5: one row per line }
  { 0000:2AFA } TextColor(4);
  { 0000:2B02 } WriteLn;
  { 0000:2B11 } Write('Выбор товара - CR, Выход без покупки - ESC' {str_28bc});   { WriteEnd, no newline }
  { 0000:2B2D } if treatment_left[p] {DS:03BD + p} > 0 then begin TreatmentBlocksVisit {MAIN.proc_1d0d}; exit end;

  { 0000:2B41 } col := 4; row := 3;
  repeat                                               { 0000:2B49 }
    { 0000:2B49 } TextBackground(15); TextColor(0);        { highlight bar: white on black text }
    { 0000:2B59 } if col = 4 then WriteAt(col, row, car_name[row - 2])   { U0DB6.proc_0458(x,y,s); s = DS:16F8 + 13*(row-2) }
              else            WriteAt(col, row, '-комн. -' {str_28b3});
    { 0000:2B95 } prev_col := col {DS:468F}; prev_row := row {DS:4690};
    { 0000:2BA1 } last_key := ReadKeyExt;                      { U0DB6.proc_01e4 }
    { 0000:2BAC } case last_key of
                $C8 {Up}:    if row > 3 then Dec(row);
                $D0 {Down}:  if not (row >= catalogue_size + 2) then Inc(row);   { signed compare, 0000:2BCE }
                $CB {Left}:  if col = $1F then col := 4;
                $CD {Right}: if col = 4 then col := $1F;
                $1B {Esc}:   exit;                      { 0000:2BFB -> 0000:3194 }
              end;
    { 0000:2BFE } if (row <> prev_row) or (col <> prev_col) then begin   { un-highlight the old cell }
                TextBackground(1); TextColor(14);
                if prev_col = 4 then WriteAt(prev_col, prev_row, car_name[prev_row - 2])
                else                 WriteAt(prev_col, prev_row, '-комн. -');
              end;
  until last_key = $0D {CR};                            { 0000:2C5D }

  if col = 4 then begin                                 { ---- car: 0000:2C67 }
    k := row - 2;
    { 0000:2C7A } if car_broken[k] {DS:3FF3 + k} <> 0 then begin
                MsgBox('Механик' {str_28e7}, 'Эта машина сломана!' {str_28ef}); exit end;   { 0000:2C8B }
    { 0000:2CA5 } if car_price[k] < money[p] + car_value {R48 DS:44C2} then begin    { RealCmp, 'jb' at 0000:2CEB }
                car_owned[p] {DS:4878 + p} := k;        { 0000:2D01 }
                money[p] := money[p] + car_value;         { sell old car at its value }
                car_value := car_price[car_owned[p]];   { DS:44C2 := DS:45E4 + 6*k }
                money[p] := money[p] - car_value;
              end else begin NotEnoughMoney {MAIN.proc_0021}; exit end;           { 0000:2DCF }
  end else begin                                        { ---- house: 0000:2DD8 }
    k := row - 2;
    { 0000:2DE9 } house_owned[p] {DS:487E + p} := k;        { QUIRK: stored BEFORE the affordability test, see notes Q4 }
    { 0000:2E33 } if house_price[k] {DS:4626 + 6*k} < money[p] + house_value {R48 DS:44C8} then begin   { 0000:2E42-2E47 }
                money[p] := money[p] + house_value;
                house_value := house_price[house_owned[p]];
                money[p] := money[p] - house_value;
              end else begin NotEnoughMoney; exit end;                            { 0000:2F16 }
  end;

  { 0000:2F1C } premium := 0.0;                              { bp-6..bp-2 := 0,0,0 }
  if col = 4 then begin                                 { ---- insure the car: 0000:2F34 }
    { 0000:2F34-2FA9 }
    premium := Random_real * (car_value / 4.0     {R48 83 0000 0000 = 4.0})
             + (car_value / 10.0                  {R48 84 0000 2000 = 10.0});
    { 0000:2F87-2FC0 } car_insurance_pct? {DS:4691, Byte} := Round(100.0 {R48 87 0000 4800} * premium / car_value + 70.0 {R48 87 0000 0C00});
    { 0000:2FC3 } s := 'Вы не хотели бы застраховать машину за ' {str_2916} + FormatMoney?(premium, 1) + ' [1- да]' {str_293e};
    { 0000:2FFE } last_key := MsgBox('Страховое агенство' {str_2903}, s);
    { 0000:300F } car_insured? {DS:4697} := last_key in ['1', 'Y'] {set cs:2947 = {$31, $59}};
  end else begin                                        { ---- insure the house: 0000:3022 }
    premium := Random_real * (house_value / 4.0) + (house_value / 10.0);                 { same constants }
    house_insurance_pct? {DS:4692} := Round(100.0 * premium / house_value + 70.0);
    s := 'Вы не хотели бы застраховать дом за ' {str_2967} + FormatMoney?(premium, 1) + ' [1- да]';
    last_key := MsgBox('Страховое агенство' {str_2903}, s);
    house_insured? {DS:4698} := last_key in ['1', 'Y'];
  end;
  { 0000:310D } if (house_insured? <> 0) or (car_insured? <> 0) then money[p] := money[p] - premium;   { both flags are tested whichever was just asked: Q3 }
  { 0000:3165 } if money[p] < 0.0 {R48 00 0000 0000 = 0.0} then Bankruptcy {U0DB6.proc_4796};
end;
{ 0000:3197  ret }  { 0000:3198-31B4: str_3198 'Брокер', str_319f 'Паника немного утихла' (used by proc_31b5) }

{ ---------------------------------------------------------------------------------------------------------- }
{ 0000:31B5  procedure BrokerCalmPanic;     (MAIN.proc_31b5, near, no args)
  Broker message that the panic has calmed a little; closes the exchange until the month changes (flag DS:469B, cleared at 0000:0939 at the month rollover). }
procedure BrokerCalmPanic;
begin
  { 0000:31BF } MsgBox('Брокер' {str_3198}, 'Паника немного утихла' {str_319f});
  { 0000:31D1 } exchange_closed_this_month {DS:469B, Byte} := 1;
end;
{ 0000:31D9  ret }

{ ---------------------------------------------------------------------------------------------------------- }
{ 0000:33A2  procedure ExchangeBuy;     (MAIN.proc_33a2, near, no args, frame 0x206 bytes; code ends 0000:412C)
  Exchange ("Биржа" {str_31da}): shows the month-by-month land and oil price table, today's prices, and lets the
  player buy land (Z) or oil (N).  Large buys can cause a price panic. }
procedure ExchangeBuy;
var
  cost : Real;           { bp-6 }
  last : Byte;           { bp-7: upper bound of the for loops (= month, DS:03A6 low byte) }
  s1, s2 : string;       { bp-$106, bp-$206 }
begin
  { 0000:33B1 } Frame?(7 {color}, 9, $49 {73}, $14 {20}, 'Биржа' {str_31da});         { U0DB6.proc_0662 }
  { 0000:33C7 } ClrScr;  TextColor(0);
  { 0000:33D4 } for i := 1 to 12 do Write(i : 5);                                    { 0000:33DB-3405; month header, DS:468C = i }
  { 0000:340C } WriteLn;  TextColor(7);
  { 0000:341E } Write('  ' {str_31e0});
  { 0000:343A } for i := 1 to month {DS:03A6, low byte} do Write(Round(land_price_hist[i] {R48 DS:459C + 6*i}) : 5);
  { 0000:3492 } WriteLn;
  { 0000:34A1 } Write('  ' {str_31e0});
  { 0000:34BD } for i := 1 to month do Write(Round(oil_price_hist[i] {R48 DS:4554 + 6*i}) : 5);
  { 0000:3515 } WriteLn;
  { 0000:3524 } WriteLn('____________________________________________________' {str_31e3});   { 52 underscores }
  { 0000:3540 } TextColor(14);
  { 0000:354D } Write('Z. Земля   -  ' {str_3218}, Round(land_price {R48 DS:44CE}) : 5, ' за акр' {str_3227});  WriteLn;
  { 0000:3591 } Write('N. Нефть   -  ' {str_322f}, Round(oil_price_bc[0] {R48 DS:44D4}) : 5, ',  за баррель' {str_323e}); WriteLn;
  { 0000:35D5 } WriteLn;

  { 0000:35DF } if treatment_left[p] {DS:03BD + p} > 0 then begin TreatmentBlocksVisit {proc_1d0d}; exit end;
  { 0000:35F3 } if weekday {DS:03A2, Byte} = 7 then begin
              MsgBox('Простите' {str_324c}, 'Сегодня Воскресенье!' {str_3255}); exit end;
  { 0000:360F } if TodayIsHoliday {MAIN.proc_0052: shows the greeting, returns True on a holiday} then exit;

  { 0000:3619 } { dress-code test, see notes Q1: X = oil_price_bc[p] = DS:44D4 + 6*p, the BC of the player (notes Q1, MAIN 0000:194F) }
            t := Round(X / 38.0 {R48 86 0000 1800} - 1.0 {R48 81 0000 0000});     { Longint }
            if (car_owned[p] < t) and (X / 38.0 - 1.0 < 8.0 {R48 84 0000 0000 = 8.0}) then begin   { 0000:3665-36AA: Longint compare, then RealCmp 'jae' }
              BrokerRefusal {U0DB6.proc_15e3: 'СЭР!' + one of 5 refusals, then 'Биржа' / 'К глубокому сожалению мы не можем ВАС обслужить!'};
              exit
            end;

  { 0000:36B9 } if (Random_real < 0.08 {R48 717D 0A3D 23D7 = 0.08000000000004093}) or (exchange_closed_this_month {DS:469B} <> 0) then begin
              s := 'У нас ' {str_326a} + closed_excuse[Random(10)+1] {U0DB6.proc_19c0(10)*$2E + DS:14FE; String[45]};
              msg_text {DS:47EA, String[80]} := s;                                     { StrStore maxlen $50 }
              MsgBox('Просим прощения' {str_3271}, msg_text);
              exchange_closed_this_month := 1;
              exit
            end;

  { 0000:3729 } if car_owned[p] = 0 then begin NoCarCannotWalkTo('Биржи' {str_3281}) {MAIN.proc_1c73}; exit end;
  { 0000:3742 } c := car_owned[p];
            if (Random_real < 0.01 {R48 717A 0A3D 23D7 = 0.010000000000005116} / (c*c + 1))   { 'jb' at 0378b: r < threshold }
               or (car_broken[c] {DS:3FF3 + c} <> 0) then begin
              CarBreakdown {MAIN.proc_1b21: 'Механик', 'У Вас слома' + text; marks the car broken and drops it};
              exit
            end;

  { 0000:37A9 } WriteLn('ESC - выход без покупки; Z, N - покупка' {str_3287});
  { 0000:37C5 } repeat last_key := ReadKeyExt until last_key in [#$1B, 'N', 'Z', 'n', 'z'] {set cs:32AF};   { 0000:37D6 SetIn / 0000:37DB je }
  { 0000:37DD } if last_key = $1B then exit;

  if last_key in ['Z', 'z'] then begin                  { ---- buy land: 0000:37E7 }
    { 0000:37F5 } Write('Сколько акров:' {str_32cf});
    { 0000:3811 } trade_qty {DS:448C, Real} := ReadReal(1.0 {R48 81 0000 0000}, 1e27 {R48 F4DA 8F27 4ECB = 9.99999999999859e+26});   { U0DB6.proc_02d8(min, max) }
    { 0000:3837 } cost := land_price * trade_qty;
    { 0000:385C } if money[p] < cost then begin NotEnoughMoney; exit end;                            { RealCmp 'jae' at 0000:3880 }
    { 0000:3890 } trade_threshold {DS:44BC} := ((money[p] / land_price) / 2.0 {R48 82 0000 0000}) * Random_real
                              + (money[p] / land_price) / 2.0;
    { 0000:393D } if trade_qty > trade_threshold then                         { 'ja' }
    { 0000:3947 }   if Longint(Random(10000 {$2710}) + 2000 {$7D0}) < trade_qty then begin     { LongToReal, RealCmp 'jb' at 0000:396B }
                  { panic }
                  MsgBox('Брокер' {str_32de}, 'Такая крупная покупка вызвала панику на бирже!' {str_32e5});
                  trade_threshold := Random_real * 2.1 {R48 6682 6666 0666 = 2.099999999998545} + 2.0 {R48 82 0000 0000};
                  Str(trade_threshold : 1 : 2, text_scratch {DS:46A2, maxlen $50});
                  land_price := land_price * trade_threshold;
                  land_price_hist[month {DS:03A6}] := land_price;                              { DS:459C + 6*month }
                  MsgBox('Брокер', 'Цена на землю подскочила в ' {str_3314} + text_scratch + ' раза до ' {str_3330} + FormatMoney?(land_price, 1));
                  cost := land_price * trade_qty;
                  if money[p] < cost then begin NotEnoughMoney; last_key := $30 {'0'} end        { 0000:3AB8-3ABB }
                  else last_key := MsgBox('Брокер', 'Будете покупать? [1 - Да]' {str_333a});
                  if not (last_key in ['1', 'Y'] {set cs:3354}) then begin
                    BrokerCalmPanic;
                    land_price := land_price / 2.0 {R48 82 0000 0000};
                    land_price_hist[month] := land_price;
                    exit
                  end
                end;
    { 0000:3B2F } { purchase (reached directly when there was no panic, or after accepting the panic price) }
              money[p]            := money[p] - trade_qty * land_price;              { 0000:3B46-3B8E }
              land_acres[p]      := land_acres[p] + trade_qty;                     { DS:4510 + 6*p }
              land_bought?[p]    := land_bought?[p] + trade_qty;                   { DS:03F2 + 6*p }
              land_net_spend?[p] := land_net_spend?[p] - cost;               { DS:046A + 6*p; 'cost' = bp-6 as last computed }
  end
  else if last_key in ['N', 'n'] then begin             { ---- buy oil: 0000:3C79 }
    { 0000:3C84 } Write('Сколько баррелей:' {str_3374});
    { 0000:3CA0 } trade_qty := ReadReal(1.0, 1e28 {R48 F9DE 3978 013F = 1.0000000000007597e+28});
    { 0000:3CC6 } cost := oil_price_bc[0] * trade_qty;
    { 0000:3CEB } if money[p] < cost then begin NotEnoughMoney; exit end;
    { 0000:3D1F } trade_threshold := ((money[p] / oil_price_bc[0]) / 2.0) * Random_real + (money[p] / oil_price_bc[0]) / 2.0;
    { 0000:3DC0 } if trade_qty > trade_threshold then
    { 0000:3DD6 }   if (Random_real * 500000.0 {R48 93 0000 7424} + 100000.0 {R48 91 0000 4350}) < trade_qty then begin
                  MsgBox('Брокер', 'Такая крупная покупка вызвала панику на бирже!');
                  trade_threshold := Random_real * 3.0 {R48 82 0000 4000} + 2.0 {R48 82 0000 0000};
                  Str(trade_threshold : 1 : 2, text_scratch);
                  oil_price_bc[0] := oil_price_bc[0] * trade_threshold;
                  oil_price_hist[month] := oil_price_bc[0];                                          { DS:4554 + 6*month }
                  MsgBox('Брокер', 'Цена на нефть подскочила в ' {str_3386} + text_scratch + ' раза до ' + FormatMoney?(oil_price_bc[0], 1));
                  cost := oil_price_bc[0] * trade_qty;
                  if money[p] < cost then begin NotEnoughMoney; last_key := $30 end
                  else last_key := MsgBox('Брокер', 'Будете покупать? [1 - Да]');
                  if not (last_key in ['1', 'Y']) then begin   { 0000:3F77, set cs:3354 }
                    BrokerCalmPanic;
                    oil_price_bc[0] := oil_price_bc[0] / 2.0;
                    oil_price_hist[month] := oil_price_bc[0];
                    exit
                  end
                end;
    { 0000:3FC9 } money[p]             := money[p] - trade_qty * oil_price_bc[0];
              oil_barrels[p]      := oil_barrels[p] + trade_qty;                   { DS:452E + 6*p }
              oil_bought?[p]      := oil_bought?[p] + trade_qty;                   { DS:0410 + 6*p }
              oil_net_spend?[p]   := oil_net_spend?[p] - trade_qty * oil_price_bc[0];    { DS:0488 + 6*p; recomputed here, 0000:40DD }
  end;
end;
{ 0000:412C  ret }
{ 0000:412D-4398: str_412d..str_4382 and the set constants at 421c / 423c / 4338 belong to MAIN.proc_4399 (DC4). }
