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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Day,
    Game,
}

type Check = fn(&mut GameState, &mut Ports) -> Result<ControlFlow<Stop>, GameError>;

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

const LABELS: [&str; 35] = [
    "E4", "E5", "E6", "E7", "E8/M2", "E8/M3", "E8/M4", "E8/M5", "E8/M6", "E9", "E10", "E11", "E12", "E13", "E14", "E15", "E16", "E17",
    "E18", "E19", "E20", "E21", "E22", "E23", "E24", "E25", "E26", "E27", "E28", "E29", "E30", "E31", "E32", "E33", "E34",
];

const RELATIVES: [MessageId; 6] =
    [MessageId("ds_14d8"), MessageId("ds_14e6"), MessageId("ds_14f4"), MessageId("ds_1502"), MessageId("ds_1510"), MessageId("ds_151e")];
const OFFICIAL_ACTS: [MessageId; 3] = [MessageId("ds_1ba8"), MessageId("ds_1bc9"), MessageId("ds_1bea")];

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
const GREETINGS: [MessageId; 6] =
    [MessageId("ds_1054"), MessageId("ds_1060"), MessageId("ds_106c"), MessageId("ds_1078"), MessageId("ds_1084"), MessageId("ds_1090")];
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

pub fn detective_name(pick: u8) -> MessageId {
    DETECTIVES[usize::from(pick) - 1]
}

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
const OIL_NEWS: [MessageId; 5] = [MessageId("ds_1a78"), MessageId("ds_1ab1"), MessageId("ds_1aea"), MessageId("ds_1b23"), MessageId("ds_1b5c")];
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

const DISEASES: [MessageId; 6] =
    [MessageId("ds_18ee"), MessageId("ds_1903"), MessageId("ds_1918"), MessageId("ds_192d"), MessageId("ds_1942"), MessageId("ds_1957")];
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
            return Ok(ControlFlow::Break(stop));
        }
    }
    Ok(ControlFlow::Continue(()))
}

pub fn is_yes(key: Key) -> bool {
    matches!(key, Key::Char('1' | 'Y'))
}

fn birthday(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let day = g.start.players[current(g)].birthday;
    if day.month != g.calendar.date.month || day.day != g.calendar.date.day_of_month {
        return Ok(ControlFlow::Continue(()));
    }
    g.calendar.party_pending = true;
    message_box(p, Line::msg("str_05d0_0bd1"), Line::msg("str_05d0_0bdb"));
    restaurant_visit(g, p)
}

fn jubilee(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let odds = Real48::from_regs(0x717A, 0x0A3D, 0x23D7);
    if !g.calendar.anniversary_on || p.random.random_real().cmp(odds) != Ordering::Less {
        return Ok(ControlFlow::Continue(()));
    }
    let years = Param::Text(format!("{:3}", g.calendar.year_number));
    message_box(p, Line::msg("str_05d0_0bf7"), Line::with("str_05d0_0bfe", vec![years]).then(Line::msg("str_05d0_0c16")));
    wait_seconds(g, p, 1);
    restaurant_visit(g, p)
}

fn fire_roll_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    fire_roll(g.start.players[i].house_rooms, &mut g.events.house_fire_pending[i], p.random)?;
    Ok(ControlFlow::Continue(()))
}

fn countdowns(g: &mut GameState, _: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    count_down(&mut g.events.stolen_oil_timer[i]);
    count_down(&mut g.events.court_timer[i]);
    Ok(ControlFlow::Continue(()))
}

fn house_fire_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let percent = g.start.rates.house_insurance_percent;
    let loss = house_fire(&mut g.events, i, &mut g.start.players[i], &mut g.start.market, percent)?;
    let flow = condolences(p, loss, "str_05d0_0de5", percent, "str_05d0_0e1a");
    if flow.is_break() {
        g.start.market.house_insured = false;
    }
    Ok(flow)
}

fn car_accident_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let percent = g.start.rates.car_insurance_percent;
    let loss = car_accident(&mut g.events, i, &mut g.start.players[i], &mut g.start.market, percent, p.random)?;
    Ok(condolences(p, loss, "str_05d0_0e2b", percent, "str_05d0_0e47"))
}

fn condolences(p: &mut Ports, loss: Option<Loss>, what: &'static str, percent: u8, tail: &'static str) -> ControlFlow<Stop> {
    let Some(loss) = loss else {
        return ControlFlow::Continue(());
    };
    message_box(p, Line::msg("str_05d0_0dce"), Line::msg(what));
    if loss.insurer_box {
        let text = Line::with("str_05d0_0e0d", vec![Param::Int(i64::from(percent))]).then(Line::msg(tail));
        message_box(p, Line::msg("str_05d0_0dfa"), text);
    }
    ControlFlow::Break(Stop::Day)
}

fn invitation(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let odds = Real48::from_regs(0x7179, 0x0A3D, 0x23D7);
    if p.random.random_real().cmp(odds) != Ordering::Less || g.events.stolen_oil_flag[i] || g.events.court_case_pending[i] {
        return Ok(ControlFlow::Continue(()));
    }
    if !is_yes(message_box(p, Line::msg("str_05d0_0bd1"), Line::msg("str_05d0_12b8"))) {
        return Ok(ControlFlow::Break(Stop::Day));
    }
    restaurant_visit(g, p)
}

fn relative_dies_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let Some(k) = relative_dies(p.random) else {
        return Ok(ControlFlow::Continue(()));
    };
    let text = Line::msg("str_05d0_0e68").then(Line::of(RELATIVES[usize::from(k) - 1], vec![]));
    message_box(p, Line::msg("str_05d0_0e5b"), text);
    let i = current(g);
    let (id, amount) = match estate(&mut g.start.players[i], g.accounts[i].lent_total, p.random)? {
        Estate::Legacy(x) => ("str_05d0_0e99", x),
        Estate::Debts(x) => ("str_05d0_0eb1", x),
    };
    message_box(p, Line::msg("str_05d0_0e8f"), Line::with(id, vec![money(amount, true)?]));
    Ok(ControlFlow::Break(Stop::Day))
}

fn tax_rate_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let rating = g.start.players[current(g)].rating;
    match tax_rate_event(rating, g.calendar.month_number, &mut g.start.rates.income_tax, p.random)? {
        None => Ok(ControlFlow::Continue(())),
        Some(TaxRate::Unchanged) => Ok(ControlFlow::Break(Stop::Day)),
        Some(TaxRate::New) => {
            let rate = Param::Text(str_real(g.start.rates.income_tax, 2, 0, 80)?);
            let title = OFFICIAL_ACTS[usize::from(range1(p.random, 3)) - 1];
            let text = Line::with("str_05d0_0ed8", vec![rate]).then(Line::msg("str_05d0_0eff"));
            message_box(p, Line::of(title, vec![]), text);
            Ok(ControlFlow::Break(Stop::Day))
        }
    }
}

fn bank_failure_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    if !bank_failure(&g.accounts[i], g.start.players[i].rating, p.random)? {
        return Ok(ControlFlow::Continue(()));
    }
    message_box(p, Line::msg("str_05d0_0f01"), Line::msg("str_05d0_0f12"));
    let refund = failed_bank_refund(&mut g.accounts[i], p.random)?;
    message_box(p, Line::msg("str_05d0_0f31"), Line::with("str_05d0_0f43", vec![money(refund, true)?]));
    repay_failed_bank(&mut g.accounts[i], &mut g.start.players[i].money)?;
    Ok(ControlFlow::Break(Stop::Day))
}

fn car_confiscated_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    if car_confiscated(g.start.players[i].rating, p.random)? {
        message_box(p, Line::msg("str_05d0_0f5b"), Line::msg("str_05d0_0f60"));
        confiscate_car(&mut g.start.players[i], &mut g.start.market);
    }
    Ok(ControlFlow::Continue(()))
}

fn house_requisitioned_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    if house_requisitioned(g.start.players[i].rating, p.random)? {
        message_box(p, Line::msg("str_05d0_0f93"), Line::msg("str_05d0_0f9c"));
        requisition_house(&mut g.start.players[i], &mut g.start.market);
    }
    Ok(ControlFlow::Continue(()))
}

fn mafia_demand(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some(share) = demand(&g.events.mafia, i, g.start.players[i].rating, p.random)? else {
        return Ok(ControlFlow::Continue(()));
    };
    message_box(p, Line::msg(MAFIA), Line::msg("str_05d0_0c2b"));
    extort(&mut g.events.mafia, i, share, &mut g.start.players[i].mafia_share_percent);
    let percent = Param::Text(format!("{:2}", g.start.players[i].mafia_share_percent));
    message_box(p, Line::msg(MAFIA), Line::with("str_05d0_0c54", vec![percent]).then(Line::msg("str_05d0_0c7d")));
    Ok(ControlFlow::Break(Stop::Day))
}

fn detective_offer(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let s = &mut g.events.mafia;
    if !offer(s, i, g.start.players[i].rating, p.random)? {
        return Ok(ControlFlow::Continue(()));
    }
    let name = detective_name(s.hired_detective[i]);
    let greeting = GREETINGS[usize::from(range1(p.random, 6)) - 1];
    let text = Line::msg("str_05d0_0c8a").then(Line::of(name, vec![])).then(Line::msg("str_05d0_0c8d"));
    message_box(p, Line::of(greeting, vec![]), text);
    let fee = s.detective_fee_due[i];
    let terms = if fee.cmp(Real48::ZERO) == Ordering::Equal {
        Line::msg("str_05d0_0ca1")
    } else {
        Line::with("str_05d0_0cc7", vec![money(fee, true)?])
    };
    let key = message_box(p, Line::of(name, vec![]), Line::msg("str_05d0_0ce1").then(terms).then(Line::msg("str_05d0_0ced")));
    hire(&mut g.events.mafia, i, is_yes(key));
    Ok(ControlFlow::Continue(()))
}

fn detective_report(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    match report(&mut g.events.mafia, i, p.random) {
        None => Ok(ControlFlow::Continue(())),
        Some(Report::Repeated) => Ok(ControlFlow::Break(Stop::Day)),
        Some(Report::New(k)) => {
            let name = detective_name(g.events.mafia.hired_detective[i]);
            message_box(p, Line::of(name, vec![]), Line::of(REPORTS[usize::from(k) - 1], vec![]));
            Ok(ControlFlow::Continue(()))
        }
    }
}

fn freedom_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    if freedom(&g.events.mafia, i, g.start.players[i].rating, p.random)? {
        message_box(p, Line::msg("str_05d0_0d17"), Line::msg("str_05d0_0d24"));
        message_box(p, Line::msg("str_05d0_0d4f"), Line::msg("str_05d0_0d57"));
        free(&mut g.events.mafia, i, &mut g.start.players[i].mafia_share_percent);
    }
    Ok(ControlFlow::Continue(()))
}

fn bride_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    if !bride(&mut g.events.mafia, i, p.random) {
        return Ok(ControlFlow::Continue(()));
    }
    message_box(p, Line::msg("str_05d0_0d95"), Line::msg("str_05d0_0d9c"));
    g.calendar.party_pending = true;
    match restaurant_visit(g, p)? {
        ControlFlow::Break(stop) => Ok(ControlFlow::Break(stop)),
        ControlFlow::Continue(()) => Ok(ControlFlow::Break(Stop::Day)),
    }
}

fn ransom_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let player = &g.start.players[i];
    let Some(amount) = ransom(&g.events.mafia, i, player.rating, g.accounts[i].lent_total, player.money, p.random)? else {
        return Ok(ControlFlow::Continue(()));
    };
    message_box(p, Line::msg("str_05d0_18f8"), Line::msg("str_05d0_1902"));
    message_box(p, Line::msg("str_05d0_191d"), Line::with("str_05d0_1924", vec![money(amount, true)?]));
    let yes = is_yes(message_box(p, Line::msg("str_05d0_1948"), Line::msg("str_05d0_1961")));
    answer_ransom(&mut g.events.mafia, i, yes);
    if yes {
        message_box(p, Line::msg("str_05d0_199e"), Line::msg("str_05d0_19a7"));
        pay_ransom(amount, &mut g.start.players[i].money)?;
    }
    Ok(ControlFlow::Break(Stop::Day))
}

fn racetrack_or_casino_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    if racetrack_opens(p.random) {
        racetrack(&mut gambler(g), p)?;
        return Ok(ControlFlow::Break(Stop::Day));
    }
    if !casino_opens(g.calendar.weekday, g.start.players[current(g)].rating, p.random)? {
        return Ok(ControlFlow::Continue(()));
    }
    casino(&mut gambler(g), p)?;
    Ok(ControlFlow::Break(Stop::Day))
}

fn gambler(g: &mut GameState) -> Gambler<'_> {
    let i = current(g);
    Gambler { money: &mut g.start.players[i].money, play_time_origin: &mut g.calendar.play_time_origin, sound_on: g.sound_on }
}

fn banknote_decree_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some(paper) = banknote_decree(g.start.players[i].rating, p.random)? else {
        return Ok(ControlFlow::Continue(()));
    };
    message_box(p, Line::msg("str_05d0_0fce"), Line::msg("str_05d0_0fde"));
    let x = banknote_exchange(g.start.players[i].money, p.random)?;
    message_box(p, Line::msg("str_05d0_100f"), Line::with("str_05d0_1017", vec![money(x.lost, true)?]));
    let cash = &mut g.start.players[i].money;
    *cash = cash.sub(x.lost)?;
    message_box(p, Line::msg("str_05d0_100f"), Line::with("str_05d0_1038", vec![money(x.back, true)?]));
    let cash = &mut g.start.players[i].money;
    *cash = cash.add(x.back)?;
    let remark = if paper > 5 { "ds_17d8" } else { "ds_1794" };
    let title = Line::msg("str_05d0_1050").then(Line::of(NEWSPAPERS[usize::from(paper) - 1], vec![]));
    message_box(p, title, Line::msg(remark));
    if advert(p.random) {
        message_box(p, Line::msg("str_05d0_1058"), Line::msg("str_05d0_1060"));
    }
    Ok(ControlFlow::Break(Stop::Day))
}

fn oil_shock_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let (oil, month) = (g.start.players[i].oil, g.calendar.date.month);
    let Some(shock) = oil_shock(oil, &mut g.start.market, p.random)? else {
        return Ok(ControlFlow::Continue(()));
    };
    let mut news = Line::of(OIL_NEWS[usize::from(shock.news) - 1], vec![]);
    if let Some(c) = shock.city {
        news = news.then(Line::of(CITIES[usize::from(c) - 1], vec![]));
    }
    message_box(p, Line::msg("str_05d0_1084"), news);
    let factor = Param::Text(str_real(shock.factor, 1, 2, 80)?);
    let moved = if shock.fell { "ds_1a67" } else { "ds_1a56" };
    let text = Line::msg("str_05d0_10a4").then(Line::with(moved, vec![factor])).then(Line::msg("str_05d0_10bc"));
    message_box(p, Line::msg("str_05d0_1096"), text);
    g.start.history.oil[usize::from(month) - 1] = g.start.market.oil_price;
    Ok(ControlFlow::Break(Stop::Day))
}

fn shop_bill_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some((shop, amount)) = shop_bill(&mut g.start.players[i], p.random)? else {
        return Ok(ControlFlow::Continue(()));
    };
    let mut title = Line::msg("str_05d0_1247").then(Line::of(SHOPS[usize::from(shop) - 1], vec![]));
    if shop > 5 {
        title = title.then(Line::msg("str_05d0_123d"));
    }
    let relation = if g.events.mafia.wife_lost[i] { "ds_00f2" } else { "ds_00e8" };
    let text = Line::msg("str_05d0_1250").then(Line::msg(relation)).then(Line::with("str_05d0_1256", vec![money(amount, true)?]));
    message_box(p, title, text);
    Ok(ControlFlow::Break(Stop::Day))
}

fn parking_fine_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some(fine) = parking_fine(&mut g.start.players[i], p.random)? else {
        return Ok(ControlFlow::Continue(()));
    };
    message_box(p, Line::msg("str_05d0_0d4f"), Line::with("str_05d0_1263", vec![money(fine, true)?]));
    Ok(ControlFlow::Break(Stop::Day))
}

fn lottery_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some(prize) = lottery(&mut g.start.players[i], g.calendar.month_number, p.random)? else {
        return Ok(ControlFlow::Continue(()));
    };
    message_box(p, Line::msg("str_05d0_1290"), Line::with("str_05d0_12a2", vec![money(prize, true)?]));
    Ok(ControlFlow::Break(Stop::Day))
}

fn illness_box(p: &mut Ports, text: &'static str, k: u16) {
    message_box(p, Line::msg(HOSPITAL), Line::msg(text).then(Line::of(DISEASES[usize::from(k) - 1], vec![])));
}

fn homeless_illness_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some((k, days)) = homeless_illness(g.start.players[i].house_rooms, p.random) else {
        return Ok(ControlFlow::Continue(()));
    };
    illness_box(p, "str_05d0_10cc", k);
    g.calendar.hospital_days_left[i] = days;
    Ok(ControlFlow::Break(Stop::Day))
}

fn food_poisoning_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some((k, days)) = food_poisoning(&mut g.events.restaurant_visits[i], p.random) else {
        return Ok(ControlFlow::Continue(()));
    };
    let text = Line::msg("str_05d0_10e8").then(Line::of(DISHES[usize::from(k) - 1], vec![]));
    message_box(p, Line::msg(HOSPITAL), text);
    g.calendar.hospital_days_left[i] = days;
    Ok(ControlFlow::Break(Stop::Day))
}

fn alcoholism_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some(days) = alcoholism(&mut g.events.restaurant_visits[i], p.random) else {
        return Ok(ControlFlow::Continue(()));
    };
    message_box(p, Line::msg("str_05d0_1112"), Line::msg("str_05d0_1119"));
    message_box(p, Line::msg("str_05d0_114b"), Line::msg("str_05d0_1159"));
    g.calendar.hospital_days_left[i] = days;
    Ok(ControlFlow::Break(Stop::Day))
}

fn house_trouble_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let pl = g.start.players[i];
    let Some(trouble) = house_trouble(pl.oil, pl.house_rooms, g.calendar.date.month, p.random) else {
        return Ok(ControlFlow::Continue(()));
    };
    match trouble {
        Trouble::Cold(k, days) => {
            illness_box(p, "str_05d0_11a6", k);
            g.calendar.hospital_days_left[i] = days;
        }
        Trouble::Breakdown => {
            message_box(p, Line::msg("str_05d0_0bd1"), Line::msg("str_05d0_11ce"));
            let (title, text, amount) = match breakdown(&mut g.start.players[i].money, g.start.market.house_value, p.random)? {
                Damage::Flood(x) => ("str_05d0_11f4", "str_05d0_1203", x),
                Damage::Burglary(x) => ("str_05d0_0d4f", "str_05d0_1218", x),
            };
            message_box(p, Line::msg(title), Line::with(text, vec![money(amount, true)?]));
        }
    }
    Ok(ControlFlow::Break(Stop::Day))
}

fn stolen_oil_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    match stolen_oil_found(&mut g.events, i, &mut g.start.players[i].oil)? {
        None => {}
        Some(Found::CaseOpened) => {
            message_box(p, Line::msg(COURT), Line::msg("str_05d0_1386"));
            open_case(&mut g.events, i, p.random);
        }
        Some(Found::Seized) => {
            let key = message_box(p, Line::msg("str_05d0_12ef"), Line::msg("str_05d0_1316"));
            let price = g.start.market.oil_price;
            let pl = &mut g.start.players[i];
            let fine = court_answer(&mut g.events, i, key == Key::Char('1'), pl.oil, &mut pl.money, price, p.random)?;
            if let Some(fine) = fine {
                message_box(p, Line::msg("str_05d0_0d4f"), Line::with("str_05d0_1353", vec![money(fine, true)?]));
            }
            end_seizure(&mut g.events, i, fine.is_some(), &mut g.start.players[i].oil, p.random);
        }
    }
    Ok(ControlFlow::Continue(()))
}

fn court_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some(v) = court_verdict(&mut g.events, i, p.random)? else {
        return Ok(ControlFlow::Continue(()));
    };
    let text = if v.won { "str_05d0_13ca" } else { "str_05d0_13a6" };
    message_box(p, Line::msg(COURT), Line::msg(text));
    let costs = court_costs(v, &mut g.events.oil_deal_cost, &mut g.start.players[i].money, p.random)?;
    message_box(p, Line::msg(COURT), Line::with("str_05d0_13f8", vec![money(costs, true)?]));
    let cash = &mut g.start.players[i].money;
    *cash = cash.sub(costs)?;
    Ok(ControlFlow::Continue(()))
}

const REPORT: &str = "str_05d0_143c";

fn oil_fire_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    if !oil_fire(g.start.players[i].oil, p.random) {
        return Ok(ControlFlow::Continue(()));
    }
    message_box(p, Line::msg("str_05d0_1415"), Line::msg("str_05d0_1424"));
    let burnt = burn_oil(g.start.players[i].oil, p.random)?;
    let text = Line::with("str_05d0_1443", vec![money(burnt, false)?]).then(Line::msg("str_05d0_144c"));
    message_box(p, Line::msg(REPORT), text);
    let oil = &mut g.start.players[i].oil;
    *oil = oil.sub(burnt)?;
    Ok(ControlFlow::Break(Stop::Day))
}

fn earthquake_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    if !earthquake(&g.start.players[i], p.random)? {
        return Ok(ControlFlow::Continue(()));
    }
    message_box(p, Line::msg("str_05d0_145a"), Line::msg("str_05d0_1466"));
    land_lost(g, p, Real48::from_regs(0x87, 0, 0x4800))
}

fn bomber_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    if !bomber(&g.start.players[i], p.random)? {
        return Ok(ControlFlow::Continue(()));
    }
    message_box(p, Line::msg("str_05d0_14a6"), Line::msg("str_05d0_14bb"));
    land_lost(g, p, Real48::from_regs(0x84, 0, 0x2000))
}

fn land_lost(g: &mut GameState, p: &mut Ports, divisor: Real48) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let lost = lose_land(g.start.players[i].land, divisor, p.random)?;
    let text = Line::param(money(lost, false)?).then(Line::msg("str_05d0_147d"));
    message_box(p, Line::msg(REPORT), text);
    let land = &mut g.start.players[i].land;
    *land = land.sub(lost)?;
    Ok(ControlFlow::Break(Stop::Day))
}

fn parcel_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let Some(fee) = parcel(&mut g.start.players[i], p.random)? else {
        return Ok(ControlFlow::Continue(()));
    };
    message_box(p, Line::msg("str_05d0_14f8"), Line::with("str_05d0_1502", vec![money(fee, true)?]));
    let land_price = g.start.market.land_price;
    let Some(acres) = parcel_gift(g.start.players[i].money, land_price, p.random)? else {
        return bomb(g, p);
    };
    let text = Line::with("str_05d0_1527", vec![money(acres, false)?]).then(Line::msg("str_05d0_1548"));
    message_box(p, Line::msg("str_05d0_151f"), text);
    let land = &mut g.start.players[i].land;
    *land = land.add(acres)?;
    Ok(ControlFlow::Break(Stop::Day))
}

fn bomb(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    message_box(p, Line::msg("str_05d0_1555"), Line::msg("str_05d0_1560"));
    if g.sound_on {
        ticks_and_siren(p);
    }
    wait_seconds(g, p, 1);
    p.speaker.no_sound();
    let i = current(g);
    parcel_bomb(&mut g.start.players[i], &mut g.start.market);
    message_box(p, Line::msg("str_05d0_1588"), Line::msg("str_05d0_158f"));
    if g.sound_on {
        explosion_sweep(p);
    }
    wait_seconds(g, p, 1);
    p.speaker.no_sound();
    message_box(p, Line::msg("str_05d0_0dfa"), Line::msg("str_05d0_15b8"));
    if let Some(days) = wounded(p.random) {
        message_box(p, Line::msg("str_05d0_1112"), Line::msg("str_05d0_15dd"));
        g.calendar.hospital_days_left[i] = days;
    }
    g.calendar.play_time_origin += 3;
    Ok(ControlFlow::Break(Stop::Day))
}

fn ticks_and_siren(p: &mut Ports) {
    for _ in 0..10 {
        for hz in [100, 200] {
            p.speaker.sound(hz);
            p.clock.sleep(2);
            p.speaker.no_sound();
            p.clock.sleep(200);
        }
    }
    for k in 1..=200u16 {
        p.speaker.sound(4040 - 20 * k);
        p.clock.sleep(5);
    }
}

fn explosion_sweep(p: &mut Ports) {
    for k in 1..=100u16 {
        p.speaker.sound(40 * k);
        p.clock.sleep(u32::from(k));
    }
}
