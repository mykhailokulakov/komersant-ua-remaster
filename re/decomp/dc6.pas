{ ======================================================================================
  dc6.pas -- U05D0.proc_19ce (events procedure), arms between RE1's first and second split
  Task DC6 (KOM-12).  Range: 05D0:21F5 .. 05D0:3A3F  (05D0:21F5 .. 05D0:3A3F), listing lines 2078-4473 of re/asm/05d0.asm.
  Every address below is a linear address in re/image.bin (as in the listing's first column).

  READ THIS FIRST
  * proc_19ce is ONE procedure (prologue 05D0:19CE, epilogue 05D0:4E59). Its body is a chain of independent "arms": each arm rolls its own
    chance and, if the event does not happen, falls or jumps to the next arm. Every event arm ends with  jmp 05D0:4E59  (= exit).
    The routines below are therefore labelled  Arm_<start>  and are NOT separate procedures; "exit" means  jmp 05D0:4E59.
  * re/procs.tsv lists no other procedure inside this range, so there is one routine per arm (criterion 1).
  * The listing has 16 "; ---- arm start" labels in the range; 14 are real arm starts. 05D0:25EB and 05D0:34A5 are NOT arm edges:
    05D0:25EB is unreachable (it follows  jmp 05D0:4E59  at 05D0:25E8 and is  jmp 05D0:2604); 05D0:34A5 (jmp 05D0:34AB) is unreachable too: it follows jmp 05D0:4E59 at 05D0:34A2 and nothing jumps to it; it lies inside Arm_0914f.
    Both are treated as part of the arm before them (KOM-36 nit).
  * Locals of proc_19ce used here (frame sub sp,0700; StackCheck 0700 at 05D0:19D1; DC5-DC7 name all 15):
        [bp-0200] strbuf_a  : string[255]  (title text / first message part)      -- 22 uses in range
        [bp-0300] strbuf_b  : string[255]  (second message part / body text)      -- 13 uses
        [bp-0400] strbuf_c  : string[255]  (third piece, only in Arm_08e75)       --  1 use
    No other local is touched in this range.
  * Notation. p = current_player = DS:4695 (byte). Arrays indexed by p: Real arrays have stride 6 (shl di,1; mov si,di; shl di,1;
    add di,si = p*6), word arrays stride 2, byte arrays stride 1.   Rnd = System.RandomReal (Real in [0,1)),
    Random(n) = System.Random (0..n-1), Roll(n) = U0DB6.proc_19c0(n) = Random(n)+1 (1..n).
    Msg(title, text) = U0DB6.proc_0909(title, text): modal box, key pressed -> al; the arm always stores it:  last_key := al (DS:1D0F).
    MoneyToStr(var s, amount, with_unit) = U0DB6.proc_0b1e(@s, amount: Real, with_unit: Boolean): amount as text: plain below 1,000,000, with ' млн' up to 1e9, ' млрд'/' трлн' above, and a
    ' Гробл'/' Гроблей' suffix when with_unit = 1  (see dc6.calls.tsv).
    AmountEvent(A, B, C) = U05D0.proc_0000 (retf 0012h; three Real args pushed A, B, C), at 05D0:0000-00FD:
          if B <= 0 then B := |B| * A;                    { negative B = fraction of A }
          amount := A + Rnd * B;  if amount = 0 then amount := 1.0;       { amount kept in DS:448C }
          player_cash[p] := player_cash[p] + C * amount;  { C = +1.0 pays the player, C = -1.0 charges him }
    Real48 constants: "{r48 LO:MID:HI = value}" gives the three register words (AX BX DX, or CX SI DI for the second operand) and
    the value  .venv/bin/python -I tools/real48.py LO MID HI  prints. Values such as 0.0090000000000003 are decimal 0.009 rounded
    to 39 bits; the comment says which decimal was meant.
  * Conditions are written as the original tests them: "Rnd < x" is  RandomReal; RealCmp(rand, x); jb  (event).
====================================================================================== }

{ ------------------------------------------------------------------------------------------------
  Arm_07ef5   05D0:21F5 (05D0:21F5)-0807d    Car accident
  signature : (inline arm of proc_19ce; first arm of DC6's range; entered by jmp 05D0:21F5 at 05D0:20E4 in DC5's range, 05D0:21F2 is jmp 05D0:4E59 so not by fall-through)
  purpose   : a player who owns a car can have an accident; with insurance he is paid a share of the car's value.
  ------------------------------------------------------------------------------------------------ }
Arm_07ef5:
  { 05D0:21F5-225D } if Rnd < 0.009 / (player_car[p] * player_car[p] + 1)            { 05D0:221D r48 7F7A:BC6A:1374 = 0.009000000000000341 (0.009); player_car = byte DS:4878[p]; 05D0:21F5-221D imul, inc, LongToReal }
                  then car_accident[p] := (player_car[p] > 0)                      { byte DS:050D[p]; 05D0:2247 cmp [di+4878],0 }
  { 05D0:2261 }       if car_accident[p] = 0 then goto Arm_08080                      { 05D0:2268-226F }
  { 05D0:2272 }       car_accident[p] := 0
  { 05D0:227E }       Str(insurance_percent, text46a2)                                { DS:4691 byte -> DS:46A2, StrLong width 0 }
  { 05D0:2298 }       if car_insured <> 0 then                                       { DS:4697 }
                     player_cash[p] := player_cash[p] + insurance_percent * car_value / 100.0
                                                                                  { 05D0:22A6 LongToReal(4691) * DS:44C2 (Real) ; 05D0:22BC r48 0087:0000:4800 = 100.0 ; 05D0:22EA RealAdd to DS:44F2[p] }
  { 05D0:2310 }       car_value := 0                                                  { DS:44C2..44c7 := 0 }
  { 05D0:2322 }       player_car[p] := 0
  { 05D0:232E }       Msg('Примите соболезнования' {0dce}, 'Вашa машина попала в аварию' {0e2b; the "a" in "Вашa" is Latin in the original})
  { 05D0:2340 }       if house_insured <> 0 then                                     { DS:4698 -- MAIN sets 4698 from the HOUSE insurance question (0000:310A); 4697 (car) gates the payout at 05D0:2298, 4698 only this message; see dc6.notes.md Open question 3 }
                     Msg('Страховое агенство' {0dfa}, 'Мы выплатим ' {0e0d} + text46a2 + '% стоимости машины!' {0e47})
  { 05D0:2378 }       house_insured := 0                                              { DS:4698 }
  { 05D0:237D }       exit

{ ------------------------------------------------------------------------------------------------
  Arm_08080   05D0:2380 (05D0:2380)-0825a    Relative dies: inheritance or debts of the estate
  signature : inline arm; entered from Arm_07ef5 by  jmp 0x8080 (05D0:226F)
  purpose   : rare daily event; the player either inherits money or must pay the dead relative's creditors.
  ------------------------------------------------------------------------------------------------ }
Arm_08080:
  { 05D0:2380-2393 } if not (Rnd < 0.003) then goto Arm_0825b                        { 05D0:2385 r48 5478:A5E3:449B = 0.0030000000000001137 (0.003) }
  { 05D0:2398 }       relative := Roll(12)                                           { U0DB6.proc_19c0(0Ch) -> DS:468C; 0Ch = 12 }
  { 05D0:23A3 }       Msg('Инюрколлегия' {0e5b},
                      'С прискорбием сообщаем, что у Вас умер' {0e68} + relative_text[Roll(6)])
                                                                                  { 05D0:23B8 Roll(6); table DS:14CA stride 0Eh (14 bytes), index 1..6: ' дедушка', 'ла бабушка', ' дядя', 'ла тетя', ' прадедушка', 'ла прабабушка' (suffix completes "умер"/"умерла") }
  { 05D0:23EB-2419 } if Rnd < 8.0 / player_wealth[p] then                           { 05D0:23FA r48 0084:0000:0000 = 8.0 ; player_wealth = Real DS:44D4[p], name uncertain }
                  begin                                                           { 0811b: inheritance }
                     AmountEvent(1000.0,                                         { 05D0:241B r48 008A:0000:7A00 = 1000.0 }
                                 -100.0,                                         { 05D0:2426 r48 0087:0000:C800 = -100.0 }
                                 1.0)                                            { 05D0:2431 r48 0081:0000:0000 = 1.0 ; so amount = 1000 + Rnd*(100*1000) }
                     Msg('Завещание' {0e8f}, 'Вы получили наследство ' {0e99} + MoneyToStr(amount_448c, true))
                  end
                  else begin                                                      { 0817e: estate is in debt }
                     A := deposit[p] / 10000.0                                    { DS:3FFA[p] Real; 05D0:2499 r48 008E:0000:1C40 = 10000.0 }
                          + player_cash[p] / 1000.0                               { 05D0:24C4 r48 008A:0000:7A00 = 1000.0 }
                     B := player_wealth[p] / 4.0, negated if it is not 0         { 05D0:24FE r48 0083:0000:0000 = 4.0 ; 05D0:24F7-24FB  or al,al / je / xor dh,80h }
                     AmountEvent(A, B,
                                 -1.0)                                           { 05D0:250D r48 0081:0000:8000 = -1.0 }
                     Msg('Завещание' {0e8f}, 'Вы, как наследник, должны кредиторам ' {0eb1} + MoneyToStr(amount_448c, true))
                  end
  { 05D0:2558 }       exit

{ ------------------------------------------------------------------------------------------------
  Arm_0825b   05D0:255B (05D0:255B)-0836a    New income tax rate
  signature : inline arm; entered from Arm_08080 (05D0:2395)
  purpose   : government sets a new income tax rate (percent); announced under one of three authorities.
  note      : 05D0:25EB (jmp 05D0:2604) is unreachable (follows jmp ab59 at 05D0:25E8); it is not an arm edge.
  ------------------------------------------------------------------------------------------------ }
Arm_0825b:
  { 05D0:255B-2570 } if not (Rnd < 0.005) then goto Arm_0836b                        { 05D0:2560 r48 7179:0A3D:23D7 = 0.005000000000002558 (0.005) }
  { 05D0:2573 }       if month_number <= 1 then goto Arm_0836b                      { word DS:03C4 (unindexed) > 1 ; MAIN 0000:0947-0950 computes it as year*12 + month }
  { 05D0:257D }       new_rate := Round(player_wealth[p] / 6.0 * Rnd + 1.0)            { 05D0:2598 r48 0083:0000:4000 = 6.0 ; 05D0:25B5 r48 0081:0000:0000 = 1.0 ; RealRound, low byte kept in byte DS:468D }
  { 05D0:25C9 }       if LongToReal(new_rate) = income_tax_rate then exit            { Real DS:449E..44a3; equal -> exit at 05D0:25E8 }
  { 05D0:25ED }       income_tax_rate := LongToReal(new_rate)
  { 05D0:2604 }       Str(income_tax_rate : 2 : 0, text46a2)                           { StrReal(x, width=2, decimals=0): 05D0:2610 mov ax,2 pushed first, 05D0:2614 xor ax,ax second }
  { 05D0:2625 }       Msg(tax_source[Roll(3)] {1b87 + 21h*i : 'Решение райисполкома', 'Постановление Кабинета Министров', 'Указ президента'},
                      'Установить подоходный налог в размере ' {0ed8} + text46a2 + '%' {0eff})
  { 05D0:2668 }       exit

{ ------------------------------------------------------------------------------------------------
  Arm_0836b   05D0:266B (05D0:266B)-085c6    A bank fails and returns only part of the deposits
  signature : inline arm; entered from Arm_0825b (05D0:257A, 05D0:2570, 05D0:25E8 is exit)
  purpose   : if the player has money in the bank, a small chance the bank "Ivanov & Co." goes bankrupt.
  ------------------------------------------------------------------------------------------------ }
Arm_0836b:
  { 05D0:266B-2693 } if not (deposit[p] > 0.0) then goto Arm_085c7                    { 05D0:2686 r48 0000:0000:0000 = 0.0 ; DS:3FFA[p] }
  { 05D0:2696-26CF } if not (Rnd < player_wealth[p] * 0.00005) then goto Arm_085c7   { 05D0:26B1 r48 E272:1758:51B7 = 4.999999999999449e-05 (0.00005) }
  { 05D0:26D4 }       Msg('Программа 120+30' {0f01}, 'Обанкротился банк Ivanov & Co.' {0f12})
  { 05D0:26E6 }       deposit[p] := (((deposit[p] / 3.0) * Rnd2)                       { 05D0:2767 r48 0082:0000:4000 = 3.0 ; second Rnd, 05D0:2777 }
                               + ((deposit[p] / 5.0) * Rnd1))                    { 05D0:272C r48 0083:0000:2000 = 5.0 ; first Rnd, 05D0:273C ; added at 05D0:2787 }
                               + (deposit[p] / 10.0)                             { 05D0:2701 r48 0084:0000:2000 = 10.0 ; added at 05D0:278F }
  { 05D0:27B5 }       Msg('Банк Ivanov & Co.' {0f31}, 'Мы сможем вернуть лишь ' {0f43} + MoneyToStr(deposit[p], true))
  { 05D0:2800 }       player_cash[p] := player_cash[p] + deposit[p]
  { 05D0:2862 }       deposit[p] := 0
  { 05D0:2883 }       for k := 1 to 12 do term_deposit[k][p] := 0                      { Real at DS:401E + 1Eh*k + 6*p (8585-085bd, loop counter byte DS:468E, ends when k = 0Ch) }
  { 05D0:28C4 }       exit

{ ------------------------------------------------------------------------------------------------
  Arm_085c7   05D0:28C7 (05D0:28C7)-08922    Confiscations and the President's decree on banknotes
  signature : inline arm; entered from Arm_0836b (05D0:2693, 05D0:26D1)
  purpose   : three independent rolls: car confiscated, house requisitioned, 50/100-Grobl notes withdrawn.
  cross-arm : the third roll jumps to Arm_08923 (05D0:29D8 -> 05D0:2C23; F12 lists this jump).
  ------------------------------------------------------------------------------------------------ }
Arm_085c7:
  { 05D0:28C7-2900 } if Rnd < player_wealth[p] * 0.00004 then                         { 05D0:28E2 r48 1B72:AC47:27C5 = 3.999999999998449e-05 (0.00004) }
                  begin
                     Msg('ОМОН' {0f5b}, 'Мы тут ревизию провели у Вас и изъяли Вашу машину.' {0f60})
                     player_car[p] := 0 ; car_value := 0                           { 05D0:291B DS:4878[p] ; 05D0:2920 DS:44C2..44c7 }
                  end
  { 05D0:2932-296B } if Rnd < player_wealth[p] * 0.00004 then                         { 05D0:294D r48 1B72:AC47:27C5 = 3.999999999998449e-05 }
                  begin
                     Msg('Горсовет' {0f93}, 'Мы решили передать Ваш дом ветеранам перестройки.' {0f9c})
                     house_rooms[p] := 0 ; house_value := 0                       { 05D0:2986 byte DS:487E[p] ; 05D0:298B Real DS:44C8..44cd }
                  end
  { 05D0:299D-29D6 } if not (Rnd < player_wealth[p] * 0.00001) then goto Arm_08923   { 05D0:29B8 r48 1B70:AC47:27C5 = 9.999999999996123e-06 (0.00001) }
  { 05D0:29DB }       newspaper := Roll(10)                                          { DS:468E }
  { 05D0:29E6 }       Msg('Указ ПРЕЗИДЕНТА' {0fce}, 'Изъять из обращения 50-ти и 100-Гроблевые купюры' {0fde})
  { 05D0:29F8 }       lost := player_cash[p] * (Random(30) + 10) / 100.0             { 05D0:29F8 Random(1Eh) = 30 ; 05D0:2A01 +0Ah ; 05D0:2A31 r48 0087:0000:4800 = 100.0 ; kept in DS:448C }
  { 05D0:2A49 }       Msg('ГосБанк' {100f}, 'У Вас было таких купюр на сумму ' {1017} + MoneyToStr(lost, true))
  { 05D0:2A85 }       player_cash[p] := player_cash[p] - lost
  { 05D0:2AD2 }       lost := lost / (Rnd * 3.0 + 1.2)                                { 05D0:2AD7 r48 0082:0000:4000 = 3.0 ; 05D0:2AE4 r48 9A81:9999:1999 = 1.2000000000007276 (1.2) }
  { 05D0:2B13 }       Msg('ГосБанк' {100f}, 'Мы можем обменять лишь ' {1038} + MoneyToStr(lost, true))
  { 05D0:2B4F }       player_cash[p] := player_cash[p] + lost
  { 05D0:2B9C }       text46a2 := news_comment[ord(newspaper > 5)]                    { DS:1794 + 44h * i : i=0 'Так вам и надо спекулянтам!', i=1 'Это является сильным ударом по перестройке экономических отношений' }
  { 05D0:2BC5 }       Msg('Газета ' {1050} + newspaper_name[newspaper], text46a2)     { DS:1807 + 15h * i, i = 1..10: Правда, Советская Россия, Пульс Тушино, Московский Литератор, Молодая Гвардия, Московские новости, Коммерсантъ, Мегаполис-Экспресс, Комсомольская правда, Комсомольский Огонек }
  { 05D0:2BF9-2C0C } if Rnd < 0.2 then                                              { 05D0:2BFE r48 CD7E:CCCC:4CCC = 0.20000000000004547 (0.2) }
                     Msg('Реклама' {1058}, 'Храните деньги в Банке Ivanov & Co.' {1060})
  { 05D0:2C20 }       exit

{ ------------------------------------------------------------------------------------------------
  Arm_08923   05D0:2C23 (05D0:2C23)-08b21    Oil price shock (news report)
  signature : inline arm; entered by jmp 05D0:2C23 at 05D0:29D8 (Arm_085c7); 05D0:2C20 is jmp 05D0:4E59, so not by fall-through
  purpose   : if the player holds more than 1000 barrels of oil, news can move the oil price by a factor 1.12 .. 4.12.
  ------------------------------------------------------------------------------------------------ }
Arm_08923:
  { 05D0:2C23-2C36 } if not (Rnd < 0.006) then goto Arm_08b22                         { 05D0:2C28 r48 5479:A5E3:449B = 0.006000000000000227 (0.006) }
  { 05D0:2C3B-2C63 } if not (oil_barrels[p] > 1000.0) then goto Arm_08b22             { Real DS:452E[p]; 05D0:2C56 r48 008A:0000:7A00 = 1000.0 }
  { 05D0:2C68 }       factor := Random(4) + 1.12                                      { 05D0:2C6C Random(4) ; 05D0:2C78 r48 C381:28F5:0F5C = 1.1200000000008004 (1.12); kept in DS:448C }
  { 05D0:2C91 }       Str(factor : 1 : 2, text46a2)                                    { StrReal(x, width=1, decimals=2): 05D0:2C9D mov ax,1 then 05D0:2CA1 mov ax,2 }
  { 05D0:2CB3-2CCE } oil_fell := (Rnd < 0.3)                                        { 05D0:2CB8 r48 9A7F:9999:1999 = 0.3000000000001819 (0.3) ; byte DS:469A := 1 when rand < 0.3, else 0 }
  { 05D0:2CD1 }       if oil_fell <> 0 then oil_price := LongToReal(Round(oil_price / factor))     { Real DS:44D4 (slot [0], unindexed); 05D0:2CEF RealDiv, 05D0:2CF4 RealRound }
                  else                  oil_price := LongToReal(Round(oil_price * factor))     { 05D0:2D22 RealMul, 05D0:2D27 RealRound }
  { 05D0:2D3C }       news := Roll(5)                                                { DS:468C }
  { 05D0:2D47 }       if news = 4 then
                     Msg('Программа "Время"' {1084}, news_text[news] + city[Roll(10)])
                                                                                  { news_text DS:1A3F + 39h*i, i=1..5: Кризис в Персидском заливе; Обанкротилась Petroleum Corp.; Забастовка рабочих нефтеперерабатывающей промышленности; Паника на бирже в городе ; Инфаркт у нефтяного короля шейха Абу-Стебая }
                                                                                  { city DS:1960 + 0Ch*i, i=1..10: Москва, Киев, Нью-Йорк, Монреаль, Задрыпинск, Одесса, Ереван, Жмеринка, Баден-Баден, Гомель }
                  else Msg('Программа "Время"' {1084}, news_text[news])
  { 05D0:2DB5 }       Msg('Super Channel' {1096},
                      'В результате чего нефть' {10a4} + rose_or_fell[oil_fell] + text46a2 + ' раза!' {10bc})
                                                                                  { DS:1A56 + 11h*i : i=0 ' подорожала в ', i=1 ' упала в цене в ' }
  { 05D0:2DFC }       oil_price_history[month] := oil_price                           { Real at DS:4554 + 6*[word DS:03A6]; 03a6 = month ; 05D0:2E07-2E1B }
  { 05D0:2E1F }       exit

{ ------------------------------------------------------------------------------------------------
  Arm_08b22   05D0:2E22 (05D0:2E22)-08b9a    A homeless player falls ill
  signature : inline arm; entered from Arm_08923 (05D0:2C38, 05D0:2C65 skips)
  purpose   : no house -> 5% daily chance of illness and a hospital stay.
  ------------------------------------------------------------------------------------------------ }
Arm_08b22:
  { 05D0:2E22-2E43 } if house_rooms[p] = 0 and Rnd < 0.05 then                       { byte DS:487E[p] ; 05D0:2E35 r48 CD7C:CCCC:4CCC = 0.05000000000001137 (0.05) }
                  begin
                     Msg('Больница' {10c3}, 'Ночуя на улице вы заболели ' {10cc} + disease[Roll(6)])
                                                                                  { DS:18D9 + 15h*i, i=1..6: грипом, простатитом, воспалением легких, свинкой, дизинтерией, корью }
                     hospital_days[p] := Roll(14) + 10                            { byte DS:03BD[p] ; 05D0:2E7E Roll(0Eh)=14, 05D0:2E88 +0Ah }
                     exit
                  end                                                             { else fall to Arm_08b9b }

{ ------------------------------------------------------------------------------------------------
  Arm_08b9b   05D0:2E9B (05D0:2E9B)-08c1d    Food poisoning after restaurants
  signature : inline arm; entered from Arm_08b22
  purpose   : on exactly the 5th restaurant visit, 5% chance of poisoning and a hospital stay.
  ------------------------------------------------------------------------------------------------ }
Arm_08b9b:
  { 05D0:2E9B-2EBC } if restaurant_visits[p] = 5 and Rnd < 0.05 then                 { byte DS:03B7[p] ; 05D0:2EAE r48 CD7C:CCCC:4CCC = 0.05000000000001137 }
                  begin
                     restaurant_visits[p] := restaurant_visits[p] + 1            { 05D0:2EC5 inc }
                     Msg('Больница' {10c3}, 'Будучи намедни в ресторане вы отравились ' {10e8} + dish[Roll(10)])
                                                                                  { DS:0554 + 100h*i (shl 8), i=1..10: манной кашей, шашлыками по карски, дичью с шампиньонами, акульими плавниками, уткой по Пекински, суточными щами, супом Любительским, портвейном "Приморским", морковными котлетами, салатом оливье }
                     hospital_days[p] := Roll(7) + 10                             { 05D0:2F01 Roll(7), 05D0:2F0B +0Ah }
                     exit
                  end                                                             { else fall to Arm_08c1e }

{ ------------------------------------------------------------------------------------------------
  Arm_08c1e   05D0:2F1E (05D0:2F1E)-08c9f    Alcoholism from restaurants
  signature : inline arm; entered from Arm_08b9b
  purpose   : too many restaurant visits can end in alcoholism and a month in a clinic.
  ------------------------------------------------------------------------------------------------ }
Arm_08c1e:
  { 05D0:2F1E-2F51 } if restaurant_visits[p] > Roll(5) + 15 and Rnd < 0.005 then     { 05D0:2F28 +0Fh ; 05D0:2F43 r48 7179:0A3D:23D7 = 0.005000000000002558 }
                  begin
                     restaurant_visits[p] := 0
                     Msg('Доктор' {1112}, 'Частые походы в ресторан обернулись алкоголизмом!' {1119})
                     Msg('НаркДиспансер' {114b}, 'Ничего, полежите у нас месяцок, поправитесь!' {1159})
                     hospital_days[p] := Roll(10) + 20                            { 05D0:2F83 Roll(0Ah), 05D0:2F8D +14h }
                     exit
                  end                                                             { else fall to Arm_08ca0 }

{ ------------------------------------------------------------------------------------------------
  Arm_08ca0   05D0:2FA0 (05D0:2FA0)-08e74    Trouble at home: no heating (illness) or no power (flood / burglary)
  signature : inline arm; entered from Arm_08c1e
  purpose   : a player with a house and no oil in stock can be hit by a winter illness, a flood, or a burglary.
  ------------------------------------------------------------------------------------------------ }
Arm_08ca0:
  { 05D0:2FA0-2FC6 } if oil_barrels[p] <> 0.0 then goto Arm_08e75                    { 05D0:2FBB r48 0000:0000:0000 = 0.0 ; DS:452E[p]; je = continue only when it equals 0 }
  { 05D0:2FCB-2FDE } if not (Rnd < 0.05) then goto Arm_08e75                          { 05D0:2FD0 r48 CD7C:CCCC:4CCC = 0.05000000000001137 }
  { 05D0:2FE3 }       if not (house_rooms[p] > 0) then goto Arm_08e75
  { 05D0:2FF4 }       if month in {1, 2, 10, 11, 12} then                             { SetIn(byte DS:03A6, cs:1186); the 32-byte set at 05D0:0000+1186 has bits 1,2,10,11,12 }
                  begin
                     Msg('Больница' {10c3}, 'Ночуя в доме без отопления вы заболели ' {11a6} + disease[Roll(6)])
                                                                                  { disease: DS:18D9 table as in Arm_08b22 }
                     hospital_days[p] := Roll(10) + 7                             { 05D0:303D Roll(0Ah), 05D0:3047 +7 }
                     exit
                  end
  { 05D0:305A }       Msg('Секретарь' {0bd1}, 'Не работает энергетическая установка!' {11ce})
  { 05D0:306C }       dice := Roll(4)                                                { DS:468C }
  { 05D0:3077 }       if dice < 2 then                                               { flood }
                  begin
                     AmountEvent(house_value / 4.0,                              { Real DS:44C8; 05D0:3089 r48 0083:0000:0000 = 4.0 }
                                 -2.0,                                           { 05D0:3098 r48 0082:0000:8000 = -2.0 }
                                 -1.0)                                           { 05D0:30A3 r48 0081:0000:8000 = -1.0 }
                     Msg('Cчет за ремонт' {11f4; the first letter is Latin "C"}, 'Дом затопило, с Вас ' {1203} + MoneyToStr(amount_448c, true))
                  end
                  else begin                                                      { burglary }
                     AmountEvent(player_cash[p] / 100.0,                         { 05D0:310C r48 0087:0000:4800 = 100.0 }
                                 -25.0,                                          { 05D0:311C r48 0085:0000:C800 = -25.0 }
                                 -1.0)                                           { 05D0:3127 r48 0081:0000:8000 = -1.0 }
                     Msg('Полиция' {0d4f}, 'Отказала сигнализация, у Вас украли ' {1218} + MoneyToStr(amount_448c, true))
                  end
  { 05D0:3172 }       exit

{ ------------------------------------------------------------------------------------------------
  Arm_08e75   05D0:3175 (05D0:3175)-08fcd    Bill from a shop, wife or mistress
  signature : inline arm; entered from Arm_08ca0
  purpose   : the player gets a bill for what his wife or mistress bought.
  ------------------------------------------------------------------------------------------------ }
Arm_08e75:
  { 05D0:3175-31AE } if not (Rnd < player_wealth[p] * 0.0001) then goto Arm_08fce    { 05D0:3190 r48 E273:1758:51B7 = 9.999999999998899e-05 (0.0001) }
  { 05D0:31B3 }       shop := Roll(8)                                                { DS:468C }
  { 05D0:31BE }       AmountEvent(player_cash[p] / 4000.0,                            { 05D0:31D9 r48 008C:0000:7A00 = 4000.0 }
                              -(shop / 2.0),                                      { 05D0:31F5 r48 0082:0000:0000 = 2.0 ; negated unless 0 (05D0:3201-3205) }
                              -1.0)                                              { 05D0:320B r48 0081:0000:8000 = -1.0 }
  { 05D0:321A }       if shop > 5 then text46a2 := ' магазина' {123d} else text46a2 := ''
  { 05D0:323B }       strbuf_a := 'Счет из ' {1247} + shop_name[shop] + text46a2      { DS:1400 + 18h*i, i=1..8: парикмахерской, сауны, супермаркета, ресторана, косметического кабинета, мебельного, комиссионного, ювелирного }
  { 05D0:326C }       strbuf_b := 'Ваша ' {1250} + debtor_relation[wife_lost[p]] + ' должна нам ' {1256}
                                                                                  { byte DS:0501[p]; table DS:00E8 + 0Ah*i, i=0 'жена', i=1 'любовница' }
  { 05D0:32A4 }       strbuf_c := MoneyToStr(amount_448c, true) ;  Msg(strbuf_a, strbuf_b + strbuf_c)
  { 05D0:32CB }       exit

{ ------------------------------------------------------------------------------------------------
  Arm_08fce   05D0:32CE (05D0:32CE)-090a0    Parking fine
  signature : inline arm; entered from Arm_08e75
  purpose   : a car owner can get a fine from the police.
  ------------------------------------------------------------------------------------------------ }
Arm_08fce:
  { 05D0:32CE-3307 } if Rnd < player_wealth[p] * 0.00005 and player_car[p] > 0 then   { 05D0:32E9 r48 E272:1758:51B7 = 4.999999999999449e-05 (0.00005) }
                  begin
                     AmountEvent(player_cash[p] / 10000.0,                       { 05D0:3338 r48 008E:0000:1C40 = 10000.0 }
                                 -2.0,                                           { 05D0:3348 r48 0082:0000:8000 = -2.0 }
                                 -1.0)                                           { 05D0:3353 r48 0081:0000:8000 = -1.0 }
                     Msg('Полиция' {0d4f}, 'За стоянку в неположенном месте с Вас штраф ' {1263} + MoneyToStr(amount_448c, true))
                     exit
                  end                                                             { else fall to Arm_090a1 }

{ ------------------------------------------------------------------------------------------------
  Arm_090a1   05D0:33A1 (05D0:33A1)-0914e    Lottery win
  signature : inline arm; entered from Arm_08fce
  purpose   : a rare lottery win (the month_number > 3 guard is always true in play, F3).
  ------------------------------------------------------------------------------------------------ }
Arm_090a1:
  { 05D0:33A1 }       if month_number <= 3 then goto Arm_0914f                      { word DS:03C4 unindexed }
  { 05D0:33AB-33EA } if not (Rnd < 0.01 / player_wealth[p]) then goto Arm_0914f       { 05D0:33C9 r48 717A:0A3D:23D7 = 0.010000000000005116 (0.01) }
  { 05D0:33EC }       AmountEvent(1000.0,                                             { 05D0:33EC r48 008A:0000:7A00 = 1000.0 }
                              -1000.0,                                            { 05D0:33F7 r48 008A:0000:FA00 = -1000.0 }
                              1.0)                                                { 05D0:3402 r48 0081:0000:0000 = 1.0 ; amount = 1000 + Rnd * 1000 * 1000 }
  { 05D0:3410 }       Msg('Банк Petrov & Co.' {1290}, 'Вы выграли в лотерею ' {12a2} + MoneyToStr(amount_448c, true))
  { 05D0:344C }       exit

{ ------------------------------------------------------------------------------------------------
  Arm_0914f   05D0:344F (05D0:344F)-0973f    Restaurant invitation, stolen-oil case, court verdict, oil depot fire
  signature : inline arm; entered from Arm_090a1; last arm of DC6 (its last event exits at 05D0:3A3D; when D does not fire, 05D0:3908 / 05D0:3920 jump to DC7's first arm at 05D0:3A40)
  purpose   : four consecutive sections; sections B, C and D run on every pass that reaches them (they are not gated by A).
  note      : 05D0:34A5 (jmp 05D0:34AB) is unreachable dead code inside section A (it follows jmp 05D0:4E59 at 05D0:34A2), not an arm edge.
  ------------------------------------------------------------------------------------------------ }
Arm_0914f:
  { --- A. restaurant offer (05D0:344F-34AA) --- }
  { 05D0:344F-3462 } if Rnd < 0.005 and stolen_oil_bought[p] = 0 and court_wanted[p] = 0 then      { 05D0:3454 r48 7179:0A3D:23D7 = 0.005000000000002558 ; byte DS:04E9[p], byte DS:04E3[p] }
                  begin
                     Msg('Секретарь' {0bd1}, 'Не хотите ли расслабиться, сходить в ресторан [1 - да]' {12b8})
                     if last_key in {'1', 'Y'} then Restaurant(parent frame)      { SetIn(DS:1D0F, cs:0cf7): bits 49 and 89 = '1' and 'Y'; 05D0:34A7 push bp; call proc_02e6 }
                                                else exit                         { 05D0:34A2 }
                  end
  { --- B. police and the stolen oil (05D0:34AB-36D5) --- }
  { 05D0:34AB-34B9 } if stolen_case_timer[p] = 1 then                               { word DS:03CE[p] }
                  begin
                     if stolen_oil_bought[p] <> 0 then                           { byte DS:04E9[p] }
                     begin
                        oil_barrels[p] := oil_barrels[p] - stolen_oil[p]          { Real DS:452E[p] -= DS:03D4[p] }
                        stolen_oil[p] := 0
                        Msg('Полиция: Вам продали ворованную нефть!' {12ef}, 'Мы вынуждены ее изъять. Не хотите ли обратиться в суд [1-Да]' {1316})
                        court_wanted[p] := (last_key = '1')                       { 05D0:3564 cmp DS:1D0F, 31h }
                        if oil_barrels[p] < 0.0 then
                        begin                                                     { 05D0:3599 r48 0000:0000:0000 = 0.0 }
                           AmountEvent(|oil_barrels[p]| * oil_price,              { 05D0:35C4 and dh,7Fh ; Real DS:44D4 }
                                       0.0,                                       { 05D0:35DB r48 0000:0000:0000 = 0.0 }
                                       -1.0)                                      { 05D0:35E4 r48 0081:0000:8000 = -1.0 }
                           Msg('Полиция' {0d4f}, 'Кстати, за торговлю ворованной нефтью - штраф ' {1353} + MoneyToStr(amount_448c, true))
                           oil_barrels[p] := 0
                        end
                        stolen_oil_bought[p] := 0
                        if court_wanted[p] <> 0 then stolen_case_timer[p] := Roll(5) + 5     { 05D0:366A Roll(5), 05D0:3674 +5 }
                                                else stolen_case_timer[p] := 0
                     end
                     else begin                                                   { 05D0:3699 }
                        Msg('Суд' {1382}, 'Мы приняли дело на рассмотрение' {1386})
                        court_timer[p] := Roll(20) + 10                           { word DS:03C4[p] ; 05D0:36AB Roll(14h)=20, 05D0:36B5 +0Ah }
                        stolen_case_timer[p] := 0
                     end
                  end
  { --- C. court verdict (05D0:36D6-38DD) --- }
  { 05D0:36D6-36E4 } if court_timer[p] = 1 then
                  begin
                     court_wanted[p] := 0 ; court_timer[p] := 0
                     value := stolen_oil[p] * stolen_oil_price                    { DS:03D4[p] * Real DS:03AA; into DS:448C }
                     if Rnd < 0.1 then                                           { 05D0:3740 r48 CD7D:CCCC:4CCC = 0.10000000000002274 (0.1) }
                     begin                                                       { case lost }
                        Msg('Суд' {1382}, 'К сожалению, ничем не можем помочь!' {13a6})
                        costs := value / 100.0 * Rnd + 1.0                       { 05D0:376D r48 0087:0000:4800 = 100.0 ; 05D0:378A r48 0081:0000:0000 = 1.0 }
                     end
                     else begin                                                  { case won }
                        Msg('Суд' {1382}, 'Поздравляем, дело выграно, Вам вернут деньги!' {13ca})
                        player_cash[p] := player_cash[p] + court_refund                { Real DS:4492..4497 ; then zeroed (05D0:3803-380F) }
                        court_refund := 0
                        costs := value / 20.0 * Rnd + 10.0                       { 05D0:3820 r48 0085:0000:2000 = 20.0 ; 05D0:383D r48 0084:0000:2000 = 10.0 }
                     end
                     Msg('Суд' {1382}, 'Судебные издержки составили ' {13f8} + MoneyToStr(costs, true))
                     player_cash[p] := player_cash[p] - costs
                  end
  { --- D. fire at the oil depot (05D0:38DE-3A3D) --- }
  { 05D0:38DE-3906 } if oil_barrels[p] > 900.0 then                                  { 05D0:38F9 r48 008A:0000:6100 = 900.0 }
                  if Rnd < 0.001 then                                             { 05D0:3910 r48 8D77:6E97:0312 = 0.0009999999999994458 (0.001) ; 05D0:3908 / 09620: otherwise jmp 05D0:3A40 (next arm, DC7) }
                  begin
                     Msg('Пожарная часть' {1415}, 'На нефтехранилище пожар' {1424})
                     burnt := oil_barrels[p] / 100.0                              { 05D0:3950 r48 0087:0000:4800 = 100.0 }
                              + oil_barrels[p] / 2.0 * Rnd                        { 05D0:397B r48 0082:0000:0000 = 2.0 }
                     Msg('Сводка' {143c}, 'Сгорело ' {1443} + MoneyToStr(burnt, false) + ' баррл. нефти' {144c})
                     oil_barrels[p] := oil_barrels[p] - burnt
                     exit
                  end
  { 05D0:3A40 }       { not taken: control reaches 05D0:3A40 = DC7's first arm (cross-range jump, not an error) }
