# Glossary (draft)

Draft by GL1 (`standards` S5.2). SP1-SP5 complete and extend it. One row per domain term: English
(used verbatim in spec, code and tracker), Russian (a word or phrase as printed in the game string, case aside and in the original's own spelling, e.g. «агенство» and «самолет», at
the source address, `seg:off` in `re/image.bin`, the `str_<off>` label in `re/asm/<seg>.asm`), and Ukrainian
(written with the `ukrainian` skill per `standards` S6 and R6). Checked by the `awk` command in
`docs/rules/build-process.md` § Checks.

| Capability | English | Russian | Ukrainian | Source |
|---|---|---|---|---|
| turn/calendar | month | месяцев | місяць | 0000:1D2D |
| turn/calendar | year | году | рік | 0AB6:130A |
| turn/calendar | Sunday | Воскресенье | неділя | 0000:1E50 |
| turn/calendar | holiday | праздник | свято | 0000:0041 |
| turn/calendar | birthday | день рождения | день народження | 0000:51C7 |
| turn/calendar | pause | П А У З А | пауза | 0000:57AC |
| turn/calendar | turn | очередь | хід | 0DB6:1475 |
| bank | bank | Банк | банк | 0000:1DC7 |
| bank | account | счету | рахунок | 0000:1106 |
| bank | bill | Счет | рахунок | 0000:01DD |
| bank | money | денег | гроші | 0000:0009 |
| bank | grobl | Гробл | гривня | 05D0:0FDE |
| bank | interest | Процент | відсоток | 0000:118B |
| bank | credit | кредит | кредит | 0000:118B |
| bank | interest on money lent | Процент под долг | Депозитна ставка | 0000:119F |
| bank | you owe | Вы должны | Ви винні | 0000:1116 |
| bank | owed to you | Вам должны | Вам винні | 0000:1126 |
| bank | to borrow | взять | взяти | 0000:1E75 |
| bank | to lend | дать | дати | 0000:1E75 |
| bank | term | срок | термін | 0000:1D2D |
| bank | BC | BC | внутрішній індекс | 0000:11C5 |
| market | market | Рынок | ринок | 0000:284C |
| market | goods | товара | товар | 0000:28BC |
| market | price | Цена | ціна | 0000:4140 |
| exchange | exchange | Биржа | біржа | 0000:31DA |
| exchange | broker | Брокер | брокер | 0000:3198 |
| exchange | oil | Нефть | нафта | 0000:322F |
| exchange | barrel | баррель | барель | 0000:323E |
| exchange | acre | акр | акр | 0000:3227 |
| exchange | exchange panic | панику на бирже | паніка на біржі | 0000:32E5 |
| exchange | to buy | покупать | купувати | 0000:333A |
| exchange | to sell | продавать | продавати | 0000:431C |
| exchange | refusal of service | не можем ВАС обслужить | відмова в обслуговуванні | 0DB6:15B2 |
| exchange | price chart | Биржевые ведомости | біржові відомості | 0AB6:12E1 |
| estate | property | Собственность | власність | 0000:412D |
| estate | house | Дом | будинок | 0000:4183 |
| estate | room | комнатный | кімнатний | 0000:418B |
| estate | land | Земли | земля | 0000:41AD |
| estate | house insurance | застраховать дом | страхування будинку | 0000:2967 |
| car | car | Автомобиль | автомобіль | 0000:419E |
| car | mechanic | Механик | механік | 0000:1AE4 |
| car | insurance agency | Страховое агенство | страхове агентство | 0000:2903 |
| car | car accident | аварию | аварія | 05D0:0E2B |
| car | fine | штраф | штраф | 05D0:1263 |
| car | car insurance | застраховать машину | страхування автомобіля | 0000:2916 |
| car | broken | сломана | зламана | 0000:28EF |
| car | to pay out | выплатим | виплатити | 05D0:0E0D |
| events | lottery | лотерею | лотерея | 05D0:12A2 |
| events | fire brigade | Пожарная часть | пожежна частина | 05D0:1415 |
| events | earthquake | землетрясение | землетрус | 05D0:1466 |
| events | inheritance | наследство | спадщина | 05D0:0E99 |
| events | will | Завещание | заповіт | 05D0:0E8F |
| events | hospital | Больница | лікарня | 05D0:10C3 |
| events | doctor | Доктор | лікар | 0000:1CCE |
| events | treatment | лечение | лікування | 0000:10BF |
| events | court | Суд | суд | 05D0:1382 |
| events | parcel | посылочка | посилка | 05D0:1502 |
| events | terrorists | террористами | терористи | 05D0:17F9 |
| events | ransom | Выкуп | викуп | 05D0:191D |
| events | plane ticket | Билет на самолет | квиток на літак | 05D0:1717 |
| events | advertisement | Реклама | реклама | 05D0:1058 |
| events | secretary | Секретарь | секретар | 05D0:0BD1 |
| events | phone | Телефон | телефон | 05D0:163E |
| events | land deal | сделкой | угода | 05D0:18DA |
| events | bomb | БОМБА | бомба | 05D0:1560 |
| events | hijack | захвачен | захоплення | 05D0:17F9 |
| mafia | mafia | Мафия | мафія | 0000:01CF |
| mafia | small debt | Должок | борг | 0000:01D5 |
| mafia | share of income | % от дохода | відсоток від доходу | 05D0:0C7D |
| mafia | police | Полиция | поліція | 05D0:0D4F |
| mafia | riot police | ОМОН | ОМОН | 05D0:0F5B |
| mafia | friends | Друзья | друзі | 05D0:01A9 |
| mafia | wife | жены | дружина | 05D0:0C2B |
| mafia | bride | невеста | наречена | 05D0:0D9C |
| restaurant | restaurant | ресторан | ресторан | 05D0:01D3 |
| restaurant | maitre d' | Метрдотель | метрдотель | 05D0:01C8 |
| restaurant | waiter | Официант | офіціант | 05D0:0200 |
| restaurant | to get poisoned | отравились | отруїтися | 05D0:10E8 |
| restaurant | alcoholism | алкоголизмом | алкоголізм | 05D0:1119 |
| restaurant | stranger | странный тип | дивний тип | 05D0:0209 |
| restaurant | Color Music | Color Music | Color Music | 05D0:01F4 |
| restaurant | jubilee | юбилем | ювілей | 05D0:0BFE |
| races | racetrack | Ипподром | іподром | 0DB6:20CE |
| races | bet | ставка | ставка | 0DB6:20D7 |
| races | horse | лошадь | кінь | 0DB6:2163 |
| races | lap | Круг | коло | 0DB6:21E6 |
| races | to win | выиграли | виграти | 0DB6:223B |
| races | to lose | проиграли | програти | 0DB6:224D |
| taxes | tax inspectorate | Налоговая инспекция | податкова перевірка | 0000:01A3 |
| taxes | income tax | Подоходный налог | податок на доходи | 0000:11B3 |
| taxes | profit | прибыль | прибуток | 0000:1136 |
| bankruptcy | bankrupt | Банкрот | банкрут | 0DB6:45D2 |
| bankruptcy | bailiff | Судебный исполнитель | судовий виконавець | 0DB6:455B |
| bankruptcy | assets | имущества | майно | 0DB6:4658 |
| bankruptcy | remaining debt | Остаток Долга | залишок боргу | 0DB6:4742 |
| bankruptcy | collapse | краха | крах | 0DB6:4570 |
| high scores | best businessmen | Лучшие коммерсанты | найкращі комерсанти | 0DB6:3FB2 |
| high scores | score | ИТОГО | разом | 0DB6:3FCC |
| high scores | scoring rule | подсчета очков | підрахунок очок | 0DB6:405F |
| high scores | name | ИМЯ | ім'я | 0DB6:3FCC |
| high scores | time | ВРЕМЯ | час | 0DB6:3FCC |
| high scores | date | ДАТА | дата | 0DB6:3FCC |
| intro/credits | game title | Коммерсантъ | Комерсант | 0000:1A55 |
| intro/credits | copyright line | (c) 1991, Rada Ltd. | (c) 1991, Rada Ltd. | 0000:5A14 |
| intro/credits | player | Игрок | гравець | 0AB6:1BCB |
| intro/credits | number of players | Количество игроков | кількість гравців | 0AB6:1B88 |
| intro/credits | to register | зарегистрироваться | зареєструватися | 0AB6:1BD2 |
| intro/credits | bureaucrat | Бюрократ | бюрократ | 0AB6:1BC2 |
| intro/credits | non-commercial program | не коммерческой программой | некомерційна програма | 0AB6:1A7A |
| intro/credits | business | БИЗНЕС | бізнес | 0AB6:1B33 |
| intro/credits | welcome | ДОБРО ПОЖАЛОВАТЬ | ласкаво просимо | 0AB6:1B59 |
| casino | casino | Казино | казино | 0DB6:3204 |
| casino | slot machine | Однорукий Джо | Однорукий Джо | 0DB6:325B |
| casino | roulette | Рулетка | рулетка | 0DB6:3321 |
| casino | croupier | Крупье | круп'є | 0DB6:348C |
| casino | bouncer | Вышибала | вишибайло | 0DB6:2D55 |
| casino | secretary | Секретарь | секретар | 0DB6:2D81 |
| casino | odd | Нечет | непарне | 0DB6:3458 |
| casino | even | Чет | парне | 0DB6:3352 |
| casino | black | Черный | чорний | 0DB6:3445 |
| casino | red | Красный | червоний | 0DB6:3329 |
| casino | winnings | ВЫИГРЫШ | виграш | 0DB6:3312 |
| casino | colour | Цвет | колір | 0DB6:3329 |
| casino | number | Число | число | 0DB6:345F |
| turn/calendar | day | 1-го числа | день | 0000:1E29 |
| turn/calendar | weekday | Воскресенье | день тижня | 0000:1E50 |
| turn/calendar | quit | выйти | вийти | 0000:5A66 |
| bank | maturity | вернуть деньги | день повернення | 0000:5182 |
| bank | fee | Мои услуги | плата | 05D0:0CE1 |
| mafia | detective | Частный детектив | детектив | DS:05DC |
| mafia | detective fee | Мои услуги | плата детективу | 05D0:0CE1 |
| taxes | heating oil | отопление дома | нафта для опалення | 0000:510B |
| events | hospital bill | Cчет за лечение | рахунок за лікування | 0000:10BF |
| estate | house bill | Счет за дом | рахунок за будинок | 0000:01DD |
| estate | land bill | Счет за землю | рахунок за землю | 0000:01F4 |

## Notes

- A Russian cell is a substring of the cited string, so a search of `re/asm` finds it; inflected forms
  (`счету`, `денег`, `аварию`) stay as printed. The Ukrainian cell is the dictionary form or a phrase.
- `grobl` is the game's money unit («Гроблей», a joke on «гроб»). The Ukrainian is «гривня» (гривня / гривні /
  гривень), the owner's choice (R68).
- The game title is «Комерсант» in Ukrainian (the Russian hard sign has no Ukrainian counterpart). The
  copyright line `(c) 1991, Rada Ltd.` is never altered (`standards` S6).
- `account` and `bill` are both «рахунок» in Ukrainian, as both are «счет» in the original; the English terms
  keep them apart. `room` is the «N-комнатный» size of a house; `turn` is the player's turn.
- `income tax` is «податок на доходи» and the mafia's `share of income` is «відсоток від доходу»: both follow
  the original's «доход»; `profit` («прибыль») is a different concept.
- Rows for verbs (`to borrow`, `to lend`, `to win`, `to lose`, `to register`, `to get poisoned`) use the
  infinitive in Ukrainian. The other terms are nouns or short labels.
- Terms are labels, so the ти/Ви choice of `standards` S6 does not arise here; it applies to the
  sentences in the catalogue.
- «Должок» (mafia) is the diminutive of «долг»; the owner chose plain «борг» in Ukrainian (KOM-144).
- «Процент под долг» (0000:119F) is interest on money the player LENDS (DS:468A), the lending side, which `re/globals.tsv` names `lent_*` (DS:3FFA `lent_total`, a[1] at DS:4000); the borrowing side is `credit_*` (DS:4018 `credit_total`, a[1] at DS:401E). «Вы должны» (0000:1116) labels the player's own borrowing (credit_total); «Вам должны» (0000:1126) labels the money owed to the player (lent_total). Ukrainian wording is TR2's (KOM-22).
- Casino rows: terms from TR3 (KOM-23); «Однорукий Джо» is the slot machine's nickname and stays.
- Spec terms with no printed word, English only and not shown to the player (no row, the check needs a printed Russian cell): `tick` (the real-time day step of `MAIN.CalendarTick`), `round` (all players have played; `round_wrapped`), `price divisor` (the 2 or 3 of the bailiff's price cut), `report` (one of the detective's ten messages, `detective_report` at `DS:11AC`; the game prints the messages but never a word for them, KOM-176).
- Remake-only labels with no Russian (no row, the awk check needs a Russian cell): the main screen's hint line (`rmk_hint_line`, R42, R44, R49 Q6, R52, R54) prints «Швидкість» for the speed toggle (Tab or Home, 0000:5BD0), «Звук» for the sound toggle (Del or ⌫, 0000:5BBA), «Рекорди» for the F8 high-score table (its title is «Найкращі комерсанти») and «Пауза» for the pause (the `pause` row above, 0 or F10). The catalogue lint's glossary match reads `ru`, so it never checks these (KOM-221 F3).
- Prose uses `money` for the player's cash (`player_money`; the row `money`, and `account` for the screen line), `credit` for what the player borrows (`credit_*`) and `money lent` for what the player lends (`lent_*`); the words cash, loan and deposit are not to be used in new text (leftovers: see the follow-up).
- `detective` and `detective fee`: the title «Частный детектив» exists only as a DS string (`DS:05DC`), cited in the R13 `DS:XXXX` form, which the check accepts since KOM-71; the fee is the detective's offer «Мои услуги» (`05D0:0CE1`). `hospital bill` keeps the original's Latin C in «Cчет» (a fault of the original, R18, `turn-calendar.md`).
- `house bill` and `land bill` are `bill` with the object, as `house insurance` is.
- `insurance premium` (market rule 8, the `premium` of `remake/domain/src/market.rs`) has no row: the original prints no word for it, only the sum that follows the offer's question (`str_0000_2916` at 0000:2916, `str_0000_2967` at 0000:2967), whose rows are `car insurance` and `house insurance` (KOM-78 r1 QUAL 25, r2 QUAL 9–11; KOM-250). The percent byte of the same offer is the policy's `payout percent` (`spec/car.md`, `spec/estate.md`); `to pay out` is its row.
