//! The daily events, `DailyEvents` (`05D0:19CE`, `spec/events.md`), which the tick runs at step 4.8. The chain runs its checks in
//! listing order; a check that ends the chain jumps to the epilogue `05D0:4E59` and no later check runs that day (E2). E4, E5
//! and E25 call the restaurant visit (`app::restaurant`), and so does the bride (`mafia.md` M6). E8 and E33 are `mafia.md` M2 to M10.
use crate::bankruptcy::{message_box, money, Ports};
use crate::casino::{casino, Gambler};
use crate::main_screen::{current, GameError, GameState};
use crate::ports::{CheckEnd, Key, Line, MessageId, Note, Param};
use crate::phone::phone_call_check;
use crate::racetrack::racetrack;
use crate::restaurant::{restaurant_visit, wait_seconds};
use alloc::format;
use alloc::vec;
use core::cmp::Ordering;
use core::ops::ControlFlow;
use domain::events::{
    advert, alcoholism, bank_failure, banknote_decree, banknote_exchange, bomber, breakdown, burn_oil, car_accident,
    car_confiscated, confiscate_car, count_down, court_answer, court_costs, court_verdict, earthquake, end_seizure, estate,
    failed_bank_refund, fire_roll, food_poisoning, homeless_illness, house_fire, house_requisitioned, house_trouble, lose_land,
    lottery, oil_fire, oil_shock, open_case, parcel, parcel_bomb, parcel_gift, parking_fine, relative_dies, repay_failed_bank,
    requisition_house, shop_bill, stolen_oil_found, wounded, Damage, Estate, Found, Loss, Trouble,
};
use domain::casino::casino_opens;
use domain::mafia::{answer_ransom, bride, demand, extort, free, freedom, hire, offer, pay_ransom, ransom, report, Report};
use domain::races::racetrack_opens;
use domain::real48::Real48;
use domain::real48_text::str_real;
use domain::rolls::range1;
use domain::taxes::{tax_rate_event, TaxRate};

/// Why the chain stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// A check ended the chain: the jump to the epilogue 05D0:4E59.
    Day,
    /// A bankruptcy inside the chain ended the game (`Bankruptcy` halts, 0DB6:540F-5436).
    Game,
}

/// One check of the chain: `Continue` falls through to the next, `Break` stops it.
type Check = fn(&mut GameState, &mut Ports) -> Result<ControlFlow<Stop>, GameError>;

/// E2: the checks built so far, in listing order.
const CHAIN: [Check; 35] = [
    birthday,
    jubilee,
    fire_roll_check,
    countdowns,
    mafia_demand,
    detective_offer,
    detective_report,
    freedom_check,
    bride_check,
    house_fire_check,
    car_accident_check,
    relative_dies_check,
    tax_rate_check,
    bank_failure_check,
    car_confiscated_check,
    house_requisitioned_check,
    banknote_decree_check,
    oil_shock_check,
    homeless_illness_check,
    food_poisoning_check,
    alcoholism_check,
    house_trouble_check,
    shop_bill_check,
    parking_fine_check,
    lottery_check,
    invitation,
    stolen_oil_check,
    court_check,
    oil_fire_check,
    earthquake_check,
    bomber_check,
    parcel_check,
    phone_call_check,
    ransom_check,
    racetrack_or_casino_check,
];

/// The debug log's name of each check of `CHAIN`: its `spec/events.md` number, E8's five by their `spec/mafia.md` rule (KOM-263).
const LABELS: [&str; 35] = [
    "E4", "E5", "E6", "E7", "E8/M2", "E8/M3", "E8/M4", "E8/M5", "E8/M6", "E9", "E10", "E11", "E12", "E13", "E14", "E15", "E16", "E17",
    "E18", "E19", "E20", "E21", "E22", "E23", "E24", "E25", "E26", "E27", "E28", "E29", "E30", "E31", "E32", "E33", "E34",
];

/// `relative[1..6]` (DS:14D8, 14 bytes apart), printed after «… у Вас умер».
const RELATIVES: [MessageId; 6] =
    [MessageId("ds_14d8"), MessageId("ds_14e6"), MessageId("ds_14f4"), MessageId("ds_1502"), MessageId("ds_1510"), MessageId("ds_151e")];
/// `official_act[1..3]` (DS:1BA8, 33 bytes apart), the title of the new tax rate's box.
const OFFICIAL_ACTS: [MessageId; 3] = [MessageId("ds_1ba8"), MessageId("ds_1bc9"), MessageId("ds_1bea")];

/// `detective_name[1..11]` (DS:0598, 17 bytes apart).
const DETECTIVES: [MessageId; 11] = [
    MessageId("ds_0598"),
    MessageId("ds_05a9"),
    MessageId("ds_05ba"),
    MessageId("ds_05cb"),
    MessageId("ds_05dc"),
    MessageId("ds_05ed"),
    MessageId("ds_05fe"),
    MessageId("ds_060f"),
    MessageId("ds_0620"),
    MessageId("ds_0631"),
    MessageId("ds_0642"),
];
/// `greeting_word[1..6]` (DS:1054, 12 bytes apart), the title of the detective's first box.
const GREETINGS: [MessageId; 6] =
    [MessageId("ds_1054"), MessageId("ds_1060"), MessageId("ds_106c"), MessageId("ds_1078"), MessageId("ds_1084"), MessageId("ds_1090")];
/// `detective_report[1..10]` (DS:11AC, 62 bytes apart).
const REPORTS: [MessageId; 10] = [
    MessageId("ds_11ac"),
    MessageId("ds_11ea"),
    MessageId("ds_1228"),
    MessageId("ds_1266"),
    MessageId("ds_12a4"),
    MessageId("ds_12e2"),
    MessageId("ds_1320"),
    MessageId("ds_135e"),
    MessageId("ds_139c"),
    MessageId("ds_13da"),
];
const MAFIA: &str = "str_05d0_0c25";

/// The hired detective's name, `hired_detective_name[p]` (DS:4890), from the pick 1..11 it was copied from.
pub fn detective_name(pick: u8) -> MessageId {
    DETECTIVES[usize::from(pick) - 1]
}

/// `newspaper[1..10]` (DS:181C, 21 bytes apart), after «Газета ».
const NEWSPAPERS: [MessageId; 10] = [
    MessageId("ds_181c"),
    MessageId("ds_1831"),
    MessageId("ds_1846"),
    MessageId("ds_185b"),
    MessageId("ds_1870"),
    MessageId("ds_1885"),
    MessageId("ds_189a"),
    MessageId("ds_18af"),
    MessageId("ds_18c4"),
    MessageId("ds_18d9"),
];
/// `oil_news[1..5]` (DS:1A78, 57 bytes apart).
const OIL_NEWS: [MessageId; 5] = [MessageId("ds_1a78"), MessageId("ds_1ab1"), MessageId("ds_1aea"), MessageId("ds_1b23"), MessageId("ds_1b5c")];
/// `city[1..10]` (DS:196C, 12 bytes apart), after `oil_news[4]`.
pub(crate) const CITIES: [MessageId; 10] = [
    MessageId("ds_196c"),
    MessageId("ds_1978"),
    MessageId("ds_1984"),
    MessageId("ds_1990"),
    MessageId("ds_199c"),
    MessageId("ds_19a8"),
    MessageId("ds_19b4"),
    MessageId("ds_19c0"),
    MessageId("ds_19cc"),
    MessageId("ds_19d8"),
];
/// `shop_genitive[1..8]` (DS:1418, 24 bytes apart), after «Счет из ».
const SHOPS: [MessageId; 8] = [
    MessageId("ds_1418"),
    MessageId("ds_1430"),
    MessageId("ds_1448"),
    MessageId("ds_1460"),
    MessageId("ds_1478"),
    MessageId("ds_1490"),
    MessageId("ds_14a8"),
    MessageId("ds_14c0"),
];

/// `disease[1..6]` (DS:18EE, 21 bytes apart), after «… вы заболели ».
const DISEASES: [MessageId; 6] =
    [MessageId("ds_18ee"), MessageId("ds_1903"), MessageId("ds_1918"), MessageId("ds_192d"), MessageId("ds_1942"), MessageId("ds_1957")];
/// `dish[1..10]` (DS:0654, 256 bytes apart), after «… вы отравились ».
const DISHES: [MessageId; 10] = [
    MessageId("ds_0654"),
    MessageId("ds_0754"),
    MessageId("ds_0854"),
    MessageId("ds_0954"),
    MessageId("ds_0a54"),
    MessageId("ds_0b54"),
    MessageId("ds_0c54"),
    MessageId("ds_0d54"),
    MessageId("ds_0e54"),
    MessageId("ds_0f54"),
];
const HOSPITAL: &str = "str_05d0_10c3";
const COURT: &str = "str_05d0_1382";

/// Runs the chain for the current player, read again by each check: `Break` with the check that stopped it, or `Continue` when
/// every check fell through.
pub fn daily_events(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    for (check, label) in CHAIN.iter().zip(LABELS) {
        let flow = check(g, p)?;
        let end = match flow {
            ControlFlow::Continue(()) => CheckEnd::Fell,
            ControlFlow::Break(Stop::Day) => CheckEnd::Ended,
            ControlFlow::Break(Stop::Game) => CheckEnd::GameOver,
        };
        p.log.note(Note::Check { label, end });
        if let ControlFlow::Break(stop) = flow {
            return Ok(ControlFlow::Break(stop)); // orig: 05D0:4E59
        }
    }
    Ok(ControlFlow::Continue(()))
}

/// E3: a yes/no answer is yes for the digit one or a Latin `Y` only (set 05D0:0CF7); a Cyrillic «Д» is no.
pub fn is_yes(key: Key) -> bool {
    matches!(key, Key::Char('1' | 'Y'))
}

/// E4, the birthday: on the player's day and month, `party_pending := 1`, «Секретарь» / «Поздравляю с днем рождения!» and the
/// restaurant visit. No draw of its own. Falls through.
fn birthday(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let day = g.start.players[current(g)].birthday;
    if day.month != g.calendar.date.month || day.day != g.calendar.date.day_of_month {
        return Ok(ControlFlow::Continue(())); // orig: 05D0:19DD-1A01
    }
    g.calendar.party_pending = true; // orig: 05D0:1A03
    message_box(p, Line::msg("str_05d0_0bd1"), Line::msg("str_05d0_0bdb")); // orig: 05D0:1A08-1A17
    restaurant_visit(g, p) // orig: 05D0:1A1B
}

/// E5, the jubilee: with `anniversary_on`, `U < 0.01` (drawn only then): «Друзья» / «Поздравляем с юбилем - » +
/// `Str(year_number:3)` + « лет в Бизнесе», `WaitSeconds(1)` and the visit, without `party_pending`. Falls through.
fn jubilee(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let odds = Real48::from_regs(0x717A, 0x0A3D, 0x23D7); // 0.01
    if !g.calendar.anniversary_on || p.random.random_real().cmp(odds) != Ordering::Less {
        return Ok(ControlFlow::Continue(())); // orig: 05D0:1A1E-1A38
    }
    let years = Param::Text(format!("{:3}", g.calendar.year_number)); // orig: 05D0:1A3A-1A50
    message_box(p, Line::msg("str_05d0_0bf7"), Line::with("str_05d0_0bfe", vec![years]).then(Line::msg("str_05d0_0c16")));
    wait_seconds(g, p, 1); // orig: 05D0:1A86-1A89
    restaurant_visit(g, p) // orig: 05D0:1A8F
}

/// E6, the fire roll. Falls through.
fn fire_roll_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    fire_roll(g.start.players[i].house_rooms, &mut g.events.house_fire_pending[i], p.random)?; // orig: 05D0:1A92-1AFA
    Ok(ControlFlow::Continue(()))
}

/// E7, the stolen-oil and court countdowns. Falls through.
fn countdowns(g: &mut GameState, _: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    count_down(&mut g.events.stolen_oil_timer[i]); // orig: 05D0:1AFE-1B1B
    count_down(&mut g.events.court_timer[i]); // orig: 05D0:1B1B-1B34
    Ok(ControlFlow::Continue(()))
}

/// E9, the house fire. Ends the chain when the house burns.
fn house_fire_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let percent = g.start.rates.house_insurance_percent;
    let loss = house_fire(&mut g.events, i, &mut g.start.players[i], &mut g.start.market, percent)?; // orig: 05D0:20D6-219E
    Ok(condolences(g, p, loss, "str_05d0_0de5", percent, "str_05d0_0e1a")) // orig: 05D0:21A3-21ED
}

/// E10, the car accident. Ends the chain when the car is lost. The insurer's box names the car policy's percent.
fn car_accident_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let percent = g.start.rates.car_insurance_percent;
    let loss = car_accident(&mut g.events, i, &mut g.start.players[i], &mut g.start.market, percent, p.random)?; // orig: 05D0:21F5-2340
    Ok(condolences(g, p, loss, "str_05d0_0e2b", percent, "str_05d0_0e47")) // orig: 05D0:232E-2378
}

/// The boxes of a loss: «Примите соболезнования» with `what`, then, when the insurer's box shows, «Страховое агенство» /
/// «Мы выплатим » + `Str(percent)` + `tail`, then `house_insured := 0` (KOM-257). A loss ends the chain; no loss falls through.
fn condolences(g: &mut GameState, p: &mut Ports, loss: Option<Loss>, what: &'static str, percent: u8, tail: &'static str) -> ControlFlow<Stop> {
    let Some(loss) = loss else {
        return ControlFlow::Continue(());
    };
    message_box(p, Line::msg("str_05d0_0dce"), Line::msg(what));
    if loss.insurer_box {
        let text = Line::with("str_05d0_0e0d", vec![Param::Int(i64::from(percent))]).then(Line::msg(tail));
        message_box(p, Line::msg("str_05d0_0dfa"), text);
    }
    g.start.market.house_insured = false; // orig: 05D0:21ED, 05D0:2378
    ControlFlow::Break(Stop::Day)
}

/// E25, the invitation: `U < 0.005` (always drawn), then no stolen oil and no court case pending: «Секретарь» / «Не хотите ли
/// расслабиться, сходить в ресторан [1 - да]». "No" ends the chain; "yes" runs the visit and falls through to E26.
fn invitation(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let odds = Real48::from_regs(0x7179, 0x0A3D, 0x23D7); // 0.005
    if p.random.random_real().cmp(odds) != Ordering::Less || g.events.stolen_oil_flag[i] || g.events.court_case_pending[i] {
        return Ok(ControlFlow::Continue(())); // orig: 05D0:344F-347E
    }
    if !is_yes(message_box(p, Line::msg("str_05d0_0bd1"), Line::msg("str_05d0_12b8"))) {
        return Ok(ControlFlow::Break(Stop::Day)); // orig: 05D0:34A2
    }
    restaurant_visit(g, p) // orig: 05D0:34A8
}

/// E11, a relative dies: «Инюрколлегия» / «… у Вас умер» + `relative[Roll(6)]`, then the estate's «Завещание» box with
/// `FormatMoney(amount, 1)`, an inheritance or the creditors' bill. Ends the chain.
fn relative_dies_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let Some(k) = relative_dies(p.random) else {
        return Ok(ControlFlow::Continue(())); // orig: 05D0:2380-2395
    };
    let text = Line::msg("str_05d0_0e68").then(Line::of(RELATIVES[usize::from(k) - 1], vec![]));
    message_box(p, Line::msg("str_05d0_0e5b"), text); // orig: 05D0:23A3-23D4
    let i = current(g);
    let (id, amount) = match estate(&mut g.start.players[i], g.accounts[i].lent_total, p.random)? {
        Estate::Legacy(x) => ("str_05d0_0e99", x), // orig: 05D0:243F-2473
        Estate::Debts(x) => ("str_05d0_0eb1", x),  // orig: 05D0:251C-2550
    };
    message_box(p, Line::msg("str_05d0_0e8f"), Line::with(id, vec![money(amount, true)?]));
    Ok(ControlFlow::Break(Stop::Day))
}

/// E12, a new income tax rate (`taxes.md` rule 11): an unchanged rate ends the chain with no box; a new one shows
/// `official_act[Roll(3)]` / «Установить подоходный налог в размере » + `Str(rate:2:0)` + «%». Ends the chain when it fires.
fn tax_rate_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let rating = g.start.players[current(g)].rating;
    match tax_rate_event(rating, g.calendar.month_number, &mut g.start.rates.income_tax, p.random)? {
        None => Ok(ControlFlow::Continue(())),
        Some(TaxRate::Unchanged) => Ok(ControlFlow::Break(Stop::Day)), // orig: 05D0:25E8
        Some(TaxRate::New) => {
            let rate = Param::Text(str_real(g.start.rates.income_tax, 2, 0, 80)?); // orig: 05D0:2604-2620
            let title = OFFICIAL_ACTS[usize::from(range1(p.random, 3)) - 1]; // orig: 05D0:2625-2636
            let text = Line::with("str_05d0_0ed8", vec![rate]).then(Line::msg("str_05d0_0eff"));
            message_box(p, Line::of(title, vec![]), text); // orig: 05D0:2660
            Ok(ControlFlow::Break(Stop::Day))
        }
    }
}

/// E13, the bank failure: «Программа 120+30» / «Обанкротился банк Ivanov & Co.», then «Банк Ivanov & Co.» / «Мы сможем вернуть
/// лишь » + `FormatMoney(refund, 1)`. Ends the chain when it fires.
fn bank_failure_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    if !bank_failure(&g.accounts[i], g.start.players[i].rating, p.random)? {
        return Ok(ControlFlow::Continue(()));
    }
    message_box(p, Line::msg("str_05d0_0f01"), Line::msg("str_05d0_0f12")); // orig: 05D0:26D4-26E3
    let refund = failed_bank_refund(&mut g.accounts[i], p.random)?; // orig: 05D0:26E6-27B1, after the box
    message_box(p, Line::msg("str_05d0_0f31"), Line::with("str_05d0_0f43", vec![money(refund, true)?])); // orig: 05D0:27B5-27FD
    repay_failed_bank(&mut g.accounts[i], &mut g.start.players[i].money)?; // orig: 05D0:2800-28C2
    Ok(ControlFlow::Break(Stop::Day))
}

/// E14, the car confiscated: «ОМОН» / «Мы тут ревизию провели у Вас и изъяли Вашу машину.». Falls through.
fn car_confiscated_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    if car_confiscated(g.start.players[i].rating, p.random)? {
        message_box(p, Line::msg("str_05d0_0f5b"), Line::msg("str_05d0_0f60")); // orig: 05D0:2902-2911
        confiscate_car(&mut g.start.players[i], &mut g.start.market); // orig: 05D0:291B-292C
    }
    Ok(ControlFlow::Continue(()))
}

/// E15, the house requisitioned: «Горсовет» / «Мы решили передать Ваш дом ветеранам перестройки.». Falls through.
fn house_requisitioned_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    if house_requisitioned(g.start.players[i].rating, p.random)? {
        message_box(p, Line::msg("str_05d0_0f93"), Line::msg("str_05d0_0f9c")); // orig: 05D0:296D-297C
        requisition_house(&mut g.start.players[i], &mut g.start.market); // orig: 05D0:2986-2997
    }
    Ok(ControlFlow::Continue(()))
}

/// M2, the mafia demand: «Мафия» / «Ты помнишь как ты не пожалел своей жены?», then «Мафия» / «Теперь ежемесячно ты будешь платить
/// нам » + `Str(percent:2)` + «% от дохода!». Ends the chain when it fires.
fn mafia_demand(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some(share) = demand(&g.events.mafia, i, g.start.players[i].rating, p.random)? else {
        return Ok(ControlFlow::Continue(()));
    };
    message_box(p, Line::msg(MAFIA), Line::msg("str_05d0_0c2b")); // orig: 05D0:1B98-1BA7
    extort(&mut g.events.mafia, i, share, &mut g.start.players[i].mafia_share_percent); // orig: 05D0:1BB1-1BCC
    let percent = Param::Text(format!("{:2}", g.start.players[i].mafia_share_percent)); // orig: 05D0:1BD0-1BEE
    message_box(p, Line::msg(MAFIA), Line::with("str_05d0_0c54", vec![percent]).then(Line::msg("str_05d0_0c7d"))); // orig: 05D0:1C1C
    Ok(ControlFlow::Break(Stop::Day)) // orig: 05D0:1C24
}

/// M3, the detective's offer: `greeting_word[Roll(6)]` / «Я » + name + «. Я могу помочь Вам», then name / «Мои услуги » +
/// («бесплатны, у меня свои счеты с Мафией» or «будут стоить Вам в Месяц » + `FormatMoney(fee, 1)`) + « [1 - Да]». Falls through.
fn detective_offer(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let s = &mut g.events.mafia;
    if !offer(s, i, g.start.players[i].rating, p.random)? {
        return Ok(ControlFlow::Continue(()));
    }
    let name = detective_name(s.hired_detective[i]);
    let greeting = GREETINGS[usize::from(range1(p.random, 6)) - 1]; // orig: 05D0:1D6E-1D76
    let text = Line::msg("str_05d0_0c8a").then(Line::of(name, vec![])).then(Line::msg("str_05d0_0c8d"));
    message_box(p, Line::of(greeting, vec![]), text); // orig: 05D0:1DB6
    let fee = s.detective_fee_due[i];
    let terms = if fee.cmp(Real48::ZERO) == Ordering::Equal {
        Line::msg("str_05d0_0ca1") // orig: 05D0:1DE6-1DF4
    } else {
        Line::with("str_05d0_0cc7", vec![money(fee, true)?]) // orig: 05D0:1DFB-1E42
    };
    let key = message_box(p, Line::of(name, vec![]), Line::msg("str_05d0_0ce1").then(terms).then(Line::msg("str_05d0_0ced"))); // orig: 05D0:1E7D
    hire(&mut g.events.mafia, i, is_yes(key));
    Ok(ControlFlow::Continue(()))
}

/// M4, the detective's report: name / `detective_report[k]`. A report already shown ends the chain with no box; a new one falls through.
fn detective_report(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    match report(&mut g.events.mafia, i, p.random) {
        None => Ok(ControlFlow::Continue(())),
        Some(Report::Repeated) => Ok(ControlFlow::Break(Stop::Day)), // orig: 05D0:1F11
        Some(Report::New(k)) => {
            let name = detective_name(g.events.mafia.hired_detective[i]);
            message_box(p, Line::of(name, vec![]), Line::of(REPORTS[usize::from(k) - 1], vec![])); // orig: 05D0:1F6E-1F92
            Ok(ControlFlow::Continue(()))
        }
    }
}

/// M5, freedom: «Радио Россия» / «Разоблачена крупная мафиозная группировка!», then «Полиция» / «Теперь Вы свободны от выплат!».
/// Falls through.
fn freedom_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    if freedom(&g.events.mafia, i, g.start.players[i].rating, p.random)? {
        message_box(p, Line::msg("str_05d0_0d17"), Line::msg("str_05d0_0d24")); // orig: 05D0:1FFD-200C
        message_box(p, Line::msg("str_05d0_0d4f"), Line::msg("str_05d0_0d57")); // orig: 05D0:200F-201E
        free(&mut g.events.mafia, i, &mut g.start.players[i].mafia_share_percent); // orig: 05D0:2028-2084
    }
    Ok(ControlFlow::Continue(()))
}

/// M6, the new bride: «Соседи» / «У Вас невеста? Поздравляем! Приглашай на свадьбу!», `party_pending := 1` and the restaurant
/// visit. Ends the chain when it fires.
fn bride_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    if !bride(&mut g.events.mafia, i, p.random) {
        return Ok(ControlFlow::Continue(()));
    }
    message_box(p, Line::msg("str_05d0_0d95"), Line::msg("str_05d0_0d9c")); // orig: 05D0:20B8-20C7
    g.calendar.party_pending = true; // orig: 05D0:20CA
    match restaurant_visit(g, p)? {
        ControlFlow::Break(stop) => Ok(ControlFlow::Break(stop)),
        ControlFlow::Continue(()) => Ok(ControlFlow::Break(Stop::Day)), // orig: 05D0:20D0-20D3
    }
}

/// E33, the ransom (M8 to M10): «Спокойно!» / «Ваша жена в надежном месте», «Выкуп!» / «Если хочешь увидеть ее живой, гони » +
/// `FormatMoney(ransom, 1)`, «Последнее предупреждение» / «Если согласен, нажми единицу, …». No ends the chain; yes shows «Молодец!» /
/// «Ты себя спас от больших неприятностей!», pays and ends the chain.
fn ransom_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let player = &g.start.players[i];
    let Some(amount) = ransom(&g.events.mafia, i, player.rating, g.accounts[i].lent_total, player.money, p.random)? else {
        return Ok(ControlFlow::Continue(()));
    };
    message_box(p, Line::msg("str_05d0_18f8"), Line::msg("str_05d0_1902")); // orig: 05D0:4C3A-4C49
    message_box(p, Line::msg("str_05d0_191d"), Line::with("str_05d0_1924", vec![money(amount, true)?])); // orig: 05D0:4CF5-4D2E
    let yes = is_yes(message_box(p, Line::msg("str_05d0_1948"), Line::msg("str_05d0_1961"))); // orig: 05D0:4D31-4D4C
    answer_ransom(&mut g.events.mafia, i, yes);
    if yes {
        message_box(p, Line::msg("str_05d0_199e"), Line::msg("str_05d0_19a7")); // orig: 05D0:4D8D-4D9C
        pay_ransom(amount, &mut g.start.players[i].money)?; // orig: 05D0:4DAE-4DE8
    }
    Ok(ControlFlow::Break(Stop::Day)) // orig: 05D0:4D8A, 05D0:4DEC
}

/// E34: `U < 0.002` (drawn on every day the chain reaches it) runs the racetrack and ends the chain; else, on Saturday or Sunday,
/// `U < 0.05 / BC` runs the casino. The procedure ends either way.
fn racetrack_or_casino_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    if racetrack_opens(p.random) {
        racetrack(&mut gambler(g), p)?; // orig: 05D0:4E03
        return Ok(ControlFlow::Break(Stop::Day)); // orig: 05D0:4E08
    }
    if !casino_opens(g.calendar.weekday, g.start.players[current(g)].rating, p.random)? {
        return Ok(ControlFlow::Continue(()));
    }
    casino(&mut gambler(g), p)?; // orig: 05D0:4E52
    Ok(ControlFlow::Break(Stop::Day)) // orig: 05D0:4E57
}

/// The current player's cash, the play time and the sound, which the racetrack and the casino read and write.
fn gambler(g: &mut GameState) -> Gambler<'_> {
    let i = current(g);
    Gambler { money: &mut g.start.players[i].money, play_time_origin: &mut g.calendar.play_time_origin, sound_on: g.sound_on }
}

/// E16, the banknote decree: «Указ ПРЕЗИДЕНТА» / «Изъять из обращения …», «ГосБанк» / «У Вас было таких купюр на сумму » and «Мы
/// можем обменять лишь » with `FormatMoney(amount, 1)`, «Газета » + `newspaper[paper]` / `speculator_remark[paper > 5]`, then on
/// `U < 0.2` «Реклама» / «Храните деньги в Банке Ivanov & Co.». Ends the chain when it fires.
fn banknote_decree_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some(paper) = banknote_decree(g.start.players[i].rating, p.random)? else {
        return Ok(ControlFlow::Continue(())); // orig: 05D0:29D8
    };
    message_box(p, Line::msg("str_05d0_0fce"), Line::msg("str_05d0_0fde")); // orig: 05D0:29E6-29F5
    let x = banknote_exchange(g.start.players[i].money, p.random)?;
    message_box(p, Line::msg("str_05d0_100f"), Line::with("str_05d0_1017", vec![money(x.lost, true)?])); // orig: 05D0:2A49-2A7D
    let cash = &mut g.start.players[i].money;
    *cash = cash.sub(x.lost)?; // orig: 05D0:2A85-2AD0
    message_box(p, Line::msg("str_05d0_100f"), Line::with("str_05d0_1038", vec![money(x.back, true)?])); // orig: 05D0:2B13-2B47
    let cash = &mut g.start.players[i].money;
    *cash = cash.add(x.back)?; // orig: 05D0:2B4F-2B98
    let remark = if paper > 5 { "ds_17d8" } else { "ds_1794" }; // orig: 05D0:2B9C-2BC0
    let title = Line::msg("str_05d0_1050").then(Line::of(NEWSPAPERS[usize::from(paper) - 1], vec![]));
    message_box(p, title, Line::msg(remark)); // orig: 05D0:2BCB-2BF1
    if advert(p.random) {
        message_box(p, Line::msg("str_05d0_1058"), Line::msg("str_05d0_1060")); // orig: 05D0:2C0E-2C18
    }
    Ok(ControlFlow::Break(Stop::Day))
}

/// E17, the oil price shock: «Программа "Время"» / `oil_news[k]` (with `city[c]` after item 4), then «Super Channel» / «В
/// результате чего нефть» + « подорожала в » or « подешевшала в » + `Str(factor:1:2)` + « раза!». Ends the chain when it fires.
fn oil_shock_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let (oil, month) = (g.start.players[i].oil, g.calendar.date.month);
    let Some(shock) = oil_shock(oil, &mut g.start.market, p.random)? else {
        return Ok(ControlFlow::Continue(()));
    };
    let mut news = Line::of(OIL_NEWS[usize::from(shock.news) - 1], vec![]);
    if let Some(c) = shock.city {
        news = news.then(Line::of(CITIES[usize::from(c) - 1], vec![])); // orig: 05D0:2D4E-2D8C
    }
    message_box(p, Line::msg("str_05d0_1084"), news); // orig: 05D0:2D8C-2DAD
    let factor = Param::Text(str_real(shock.factor, 1, 2, 80)?); // orig: 05D0:2C99-2CAE
    let moved = if shock.fell { "ds_1a67" } else { "ds_1a56" }; // orig: 05D0:2DCA-2DDB
    let text = Line::msg("str_05d0_10a4").then(Line::with(moved, vec![factor])).then(Line::msg("str_05d0_10bc"));
    message_box(p, Line::msg("str_05d0_1096"), text); // orig: 05D0:2DB5-2DF4
    g.start.history.oil[usize::from(month) - 1] = g.start.market.oil_price; // orig: 05D0:2DFC-2E1B
    Ok(ControlFlow::Break(Stop::Day))
}

/// E22, the shop bill: «Счет из » + `shop_genitive[shop]`, with « магазина» only when `shop > 5`, / «Ваша » +
/// `debtor_relation[wife_lost]` + « должна нам » + `FormatMoney(amount, 1)`. Ends the chain when it fires.
fn shop_bill_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some((shop, amount)) = shop_bill(&mut g.start.players[i], p.random)? else {
        return Ok(ControlFlow::Continue(()));
    };
    let mut title = Line::msg("str_05d0_1247").then(Line::of(SHOPS[usize::from(shop) - 1], vec![]));
    if shop > 5 {
        title = title.then(Line::msg("str_05d0_123d")); // orig: 05D0:321A-3236
    }
    let relation = if g.events.mafia.wife_lost[i] { "ds_00f2" } else { "ds_00e8" }; // orig: 05D0:327C-3295
    let text = Line::msg("str_05d0_1250").then(Line::msg(relation)).then(Line::with("str_05d0_1256", vec![money(amount, true)?]));
    message_box(p, title, text); // orig: 05D0:3241-32C8
    Ok(ControlFlow::Break(Stop::Day))
}

/// E23, the parking fine: «Полиция» / «За стоянку в неположенном месте с Вас штраф » + `FormatMoney(amount, 1)`. Ends the chain
/// when it fires.
fn parking_fine_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some(fine) = parking_fine(&mut g.start.players[i], p.random)? else {
        return Ok(ControlFlow::Continue(()));
    };
    message_box(p, Line::msg("str_05d0_0d4f"), Line::with("str_05d0_1263", vec![money(fine, true)?])); // orig: 05D0:3362-339B
    Ok(ControlFlow::Break(Stop::Day))
}

/// E24, the lottery: «Банк Petrov & Co.» / «Вы выграли в лотерею » + `FormatMoney(amount, 1)`. Ends the chain when it fires.
fn lottery_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some(prize) = lottery(&mut g.start.players[i], g.calendar.month_number, p.random)? else {
        return Ok(ControlFlow::Continue(()));
    };
    message_box(p, Line::msg("str_05d0_1290"), Line::with("str_05d0_12a2", vec![money(prize, true)?])); // orig: 05D0:3410-3449
    Ok(ControlFlow::Break(Stop::Day))
}

/// «Больница» / `text` + `disease[k]`.
fn illness_box(p: &mut Ports, text: &'static str, k: u16) {
    message_box(p, Line::msg(HOSPITAL), Line::msg(text).then(Line::of(DISEASES[usize::from(k) - 1], vec![])));
}

/// E18, homeless illness: «Больница» / «Ночуя на улице вы заболели » + `disease[k]`. Ends the chain when it fires.
fn homeless_illness_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some((k, days)) = homeless_illness(g.start.players[i].house_rooms, p.random) else {
        return Ok(ControlFlow::Continue(()));
    };
    illness_box(p, "str_05d0_10cc", k); // orig: 05D0:2E45-2E76
    g.calendar.hospital_days_left[i] = days; // orig: 05D0:2E94
    Ok(ControlFlow::Break(Stop::Day)) // orig: 05D0:2E98
}

/// E19, food poisoning: «Больница» / «Будучи намедни в ресторане вы отравились » + `dish[k]`. Ends the chain when it fires.
fn food_poisoning_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some((k, days)) = food_poisoning(&mut g.events.restaurant_visits[i], p.random) else {
        return Ok(ControlFlow::Continue(()));
    };
    let text = Line::msg("str_05d0_10e8").then(Line::of(DISHES[usize::from(k) - 1], vec![]));
    message_box(p, Line::msg(HOSPITAL), text); // orig: 05D0:2EC9-2EF9
    g.calendar.hospital_days_left[i] = days; // orig: 05D0:2F17
    Ok(ControlFlow::Break(Stop::Day)) // orig: 05D0:2F1B
}

/// E20, alcoholism: «Доктор» / «Частые походы в ресторан обернулись алкоголизмом!», then «НаркДиспансер» / «Ничего, полежите у нас
/// месяцок, поправитесь!». Ends the chain when it fires.
fn alcoholism_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some(days) = alcoholism(&mut g.events.restaurant_visits[i], p.random) else {
        return Ok(ControlFlow::Continue(()));
    };
    message_box(p, Line::msg("str_05d0_1112"), Line::msg("str_05d0_1119")); // orig: 05D0:2F5F-2F69
    message_box(p, Line::msg("str_05d0_114b"), Line::msg("str_05d0_1159")); // orig: 05D0:2F71-2F7B
    g.calendar.hospital_days_left[i] = days; // orig: 05D0:2F99
    Ok(ControlFlow::Break(Stop::Day)) // orig: 05D0:2F9D
}

/// E21, house trouble: in winter «Больница» / «Ночуя в доме без отопления вы заболели » + `disease[k]`; otherwise «Секретарь» /
/// «Не работает энергетическая установка!», then «Cчет за ремонт» / «Дом затопило, с Вас » or «Полиция» / «Отказала сигнализация,
/// у Вас украли » with `FormatMoney(amount, 1)`. Ends the chain when it fires.
fn house_trouble_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let pl = g.start.players[i];
    let Some(trouble) = house_trouble(pl.oil, pl.house_rooms, g.calendar.date.month, p.random) else {
        return Ok(ControlFlow::Continue(()));
    };
    match trouble {
        Trouble::Cold(k, days) => {
            illness_box(p, "str_05d0_11a6", k); // orig: 05D0:3004-3035
            g.calendar.hospital_days_left[i] = days; // orig: 05D0:3053
        }
        Trouble::Breakdown => {
            message_box(p, Line::msg("str_05d0_0bd1"), Line::msg("str_05d0_11ce")); // orig: 05D0:305A-3064
            let (title, text, amount) = match breakdown(&mut g.start.players[i].money, g.start.market.house_value, p.random)? {
                Damage::Flood(x) => ("str_05d0_11f4", "str_05d0_1203", x), // orig: 05D0:30B2-30E6
                Damage::Burglary(x) => ("str_05d0_0d4f", "str_05d0_1218", x), // orig: 05D0:3136-316A
            };
            message_box(p, Line::msg(title), Line::with(text, vec![money(amount, true)?]));
        }
    }
    Ok(ControlFlow::Break(Stop::Day)) // orig: 05D0:3172
}

/// E26, stolen oil found: «Полиция: Вам продали ворованную нефть!» / «Мы вынуждены ее изъять. Не хотите ли обратиться в суд [1-Да]»
/// (only the digit `1` asks for the court), then for oil below 0 «Полиция» / «Кстати, за торговлю ворованной нефтью - штраф » +
/// `FormatMoney(fine, 1)`; or, with no stolen oil, «Суд» / «Мы приняли дело на рассмотрение». Falls through.
fn stolen_oil_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    match stolen_oil_found(&mut g.events, i, &mut g.start.players[i].oil)? {
        None => {}
        Some(Found::CaseOpened) => {
            message_box(p, Line::msg(COURT), Line::msg("str_05d0_1386")); // orig: 05D0:3699-36A8
            open_case(&mut g.events, i, p.random); // orig: 05D0:36AB-36D2
        }
        Some(Found::Seized) => {
            let key = message_box(p, Line::msg("str_05d0_12ef"), Line::msg("str_05d0_1316")); // orig: 05D0:3552-3561
            let price = g.start.market.oil_price;
            let pl = &mut g.start.players[i];
            let fine = court_answer(&mut g.events, i, key == Key::Char('1'), pl.oil, &mut pl.money, price, p.random)?;
            if let Some(fine) = fine {
                message_box(p, Line::msg("str_05d0_0d4f"), Line::with("str_05d0_1353", vec![money(fine, true)?])); // orig: 05D0:35F3-362C
            }
            end_seizure(&mut g.events, i, fine.is_some(), &mut g.start.players[i].oil, p.random); // orig: 05D0:362F-3693
        }
    }
    Ok(ControlFlow::Continue(()))
}

/// E27, the court verdict: «Суд» / «К сожалению, ничем не можем помочь!» or «Поздравляем, дело выграно, Вам вернут деньги!», then
/// «Суд» / «Судебные издержки составили » + `FormatMoney(costs, 1)`. Falls through.
fn court_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some(v) = court_verdict(&mut g.events, i, p.random)? else {
        return Ok(ControlFlow::Continue(()));
    };
    let text = if v.won { "str_05d0_13ca" } else { "str_05d0_13a6" };
    message_box(p, Line::msg(COURT), Line::msg(text)); // orig: 05D0:3750-375F, 05D0:37A4-37B3
    let costs = court_costs(v, &mut g.events.oil_deal_cost, &mut g.start.players[i].money, p.random)?;
    message_box(p, Line::msg(COURT), Line::with("str_05d0_13f8", vec![money(costs, true)?])); // orig: 05D0:3855-388E
    let cash = &mut g.start.players[i].money;
    *cash = cash.sub(costs)?; // orig: 05D0:3891-38DA
    Ok(ControlFlow::Continue(()))
}

/// «Сводка», the title of E28's to E30's second box.
const REPORT: &str = "str_05d0_143c";

/// E28, the oil depot fire: «Пожарная часть» / «На нефтехранилище пожар», then «Сводка» / «Сгорело » + `FormatMoney(burnt, 0)` +
/// « баррл. нефти». Ends the chain when it fires.
fn oil_fire_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    if !oil_fire(g.start.players[i].oil, p.random) {
        return Ok(ControlFlow::Continue(())); // orig: 05D0:3908, 05D0:3920
    }
    message_box(p, Line::msg("str_05d0_1415"), Line::msg("str_05d0_1424")); // orig: 05D0:3923-3932
    let burnt = burn_oil(g.start.players[i].oil, p.random)?;
    let text = Line::with("str_05d0_1443", vec![money(burnt, false)?]).then(Line::msg("str_05d0_144c"));
    message_box(p, Line::msg(REPORT), text); // orig: 05D0:39AA-39ED
    let oil = &mut g.start.players[i].oil;
    *oil = oil.sub(burnt)?; // orig: 05D0:39F0-3A39
    Ok(ControlFlow::Break(Stop::Day))
}

/// E29, the earthquake: «МетеоСлужба» / «Крупное землетрясение!», then the land lost. Ends the chain when it fires.
fn earthquake_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    if !earthquake(&g.start.players[i], p.random)? {
        return Ok(ControlFlow::Continue(()));
    }
    message_box(p, Line::msg("str_05d0_145a"), Line::msg("str_05d0_1466")); // orig: 05D0:3AAB-3ABA
    land_lost(g, p, Real48::from_regs(0x87, 0, 0x4800)) // 100.0
}

/// E30, the atomic bomber: «Министерство Обороны» / «На Вашу землю случайно упал бомбардировщик с атомной бомбой!», then the land
/// lost. Ends the chain when it fires.
fn bomber_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    if !bomber(&g.start.players[i], p.random)? {
        return Ok(ControlFlow::Continue(()));
    }
    message_box(p, Line::msg("str_05d0_14a6"), Line::msg("str_05d0_14bb")); // orig: 05D0:3C20-3C2F
    land_lost(g, p, Real48::from_regs(0x84, 0, 0x2000)) // 10.0
}

/// E29's and E30's second box: «Сводка» / `FormatMoney(lost, 0)` + « акр. земли непригодно для использования». Ends the chain.
fn land_lost(g: &mut GameState, p: &mut Ports, divisor: Real48) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let lost = lose_land(g.start.players[i].land, divisor, p.random)?;
    let text = Line::param(money(lost, false)?).then(Line::msg("str_05d0_147d"));
    message_box(p, Line::msg(REPORT), text); // orig: 05D0:3B34-3B62, 05D0:3CA9-3CD7
    let land = &mut g.start.players[i].land;
    *land = land.sub(lost)?; // orig: 05D0:3B65-3BAE, 05D0:3CDA-3D23
    Ok(ControlFlow::Break(Stop::Day))
}

/// E31, the parcel: «Почтальон» / «Вам посылочка, за доставку -» + `FormatMoney(fee, 1)`; then the gift, «Дедушка» / «Внучек, шлю
/// тебе дарственную на » + `FormatMoney(acres, 0)` + « акр. земли.», or the bomb. Ends the chain when it fires.
fn parcel_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some(fee) = parcel(&mut g.start.players[i], p.random)? else {
        return Ok(ControlFlow::Continue(())); // orig: 05D0:3D3F
    };
    message_box(p, Line::msg("str_05d0_14f8"), Line::with("str_05d0_1502", vec![money(fee, true)?])); // orig: 05D0:3D87-3DBB
    let land_price = g.start.market.land_price;
    let Some(acres) = parcel_gift(g.start.players[i].money, land_price, p.random)? else {
        return bomb(g, p);
    };
    let text = Line::with("str_05d0_1527", vec![money(acres, false)?]).then(Line::msg("str_05d0_1548"));
    message_box(p, Line::msg("str_05d0_151f"), text); // orig: 05D0:3E3B-3E79
    let land = &mut g.start.players[i].land;
    *land = land.add(acres)?; // orig: 05D0:3E81-3ECA
    Ok(ControlFlow::Break(Stop::Day))
}

/// E31's bomb: «Берегитесь» / «В посылке БОМБА с часовым механизмом!!!», the ticks and the siren, the house and car gone,
/// «Саперы» / «Взрывом разнесло вдребезги дом и машину!», the explosion, «Страховое агенство» / «Ущербы от взрывов не по нашей
/// части!», then on `U < 0.1` «Доктор» / «Вас ранило осколками - срочно в больницу!» and the hospital. `play_time_origin` gains 3
/// on both paths (05D0:4060, `events.md` OQ1), besides the two seconds of the waits. Ends the chain.
fn bomb(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    message_box(p, Line::msg("str_05d0_1555"), Line::msg("str_05d0_1560")); // orig: 05D0:3ED1-3EE0
    if g.sound_on {
        ticks_and_siren(p); // gated at 05D0:3EE3
    }
    wait_seconds(g, p, 1); // orig: 05D0:3F71-3F74, not gated
    p.speaker.no_sound(); // orig: 05D0:3F79, not gated
    let i = current(g);
    parcel_bomb(&mut g.start.players[i], &mut g.start.market);
    message_box(p, Line::msg("str_05d0_1588"), Line::msg("str_05d0_158f")); // orig: 05D0:3FBA-3FC9
    if g.sound_on {
        explosion_sweep(p); // gated at 05D0:3FCC
    }
    wait_seconds(g, p, 1); // orig: 05D0:4000-4003, not gated
    p.speaker.no_sound(); // orig: 05D0:4008, not gated
    message_box(p, Line::msg("str_05d0_0dfa"), Line::msg("str_05d0_15b8")); // orig: 05D0:400D-401C
    if let Some(days) = wounded(p.random) {
        message_box(p, Line::msg("str_05d0_1112"), Line::msg("str_05d0_15dd")); // orig: 05D0:4034-4043
        g.calendar.hospital_days_left[i] = days; // orig: 05D0:405C
    }
    g.calendar.play_time_origin += 3; // orig: 05D0:4060-406F
    Ok(ControlFlow::Break(Stop::Day))
}

/// The bomb's clock: ten ticks of 100 then 200 Hz, 2 ms each and 200 ms apart, then the siren `4040 - 20i` Hz for i = 1..200,
/// 5 ms each, whose last 40 Hz sounds on until the caller's `NoSound`.
fn ticks_and_siren(p: &mut Ports) {
    for _ in 0..10 {
        for hz in [100, 200] {
            p.speaker.sound(hz); // orig: 05D0:3EF8-3F3D
            p.clock.sleep(2);
            p.speaker.no_sound();
            p.clock.sleep(200);
        }
    }
    for k in 1..=200u16 {
        p.speaker.sound(4040 - 20 * k); // orig: 05D0:3F4A-3F6F
        p.clock.sleep(5);
    }
}

/// The explosion: `40i` Hz with `Delay(i)` for i = 1..100; the last tone sounds on until the caller's `NoSound`.
fn explosion_sweep(p: &mut Ports) {
    for k in 1..=100u16 {
        p.speaker.sound(40 * k); // orig: 05D0:3FD3-3FFE
        p.clock.sleep(u32::from(k));
    }
}
