use crate::bankruptcy::{message_box, money, Ports};
use crate::daily_events::is_yes;
use crate::line_read::read_amount;
use crate::main_screen::{current, GameError, GameState};
use crate::ports::presenter::CAR_NAMES;
use crate::ports::{wait_for_key, Key, Line, MessageId, Param, View};
use crate::trip_gates::{car_trouble_blocks, holiday_blocks, no_car_blocks, treatment_blocks};
use alloc::vec;
use alloc::vec::Vec;
use domain::exchange::{affordable, broker_refuses, buy, calmed_price, panic_factor, panic_price, panics, random_closing, refusal_line, Commodity};
use domain::real48::{Real48, Real48Error};
use domain::real48_text::str_real;

const CLOSING_REASONS: [MessageId; 10] = [
    MessageId("ds_152c"),
    MessageId("ds_155a"),
    MessageId("ds_1588"),
    MessageId("ds_15b6"),
    MessageId("ds_15e4"),
    MessageId("ds_1612"),
    MessageId("ds_1640"),
    MessageId("ds_166e"),
    MessageId("ds_169c"),
    MessageId("ds_16ca"),
];
const REFUSAL_LINES: [MessageId; 5] =
    [MessageId("ds_018e"), MessageId("ds_01be"), MessageId("ds_01ee"), MessageId("ds_021e"), MessageId("ds_024e")];
const CAR_LINE: u8 = 3;

const BROKER: &str = "str_0000_32de";

pub fn exchange_visit(g: &mut GameState, p: &mut Ports) -> Result<(), GameError> {
    p.presenter.show(window(g)?);
    if !passes_gates(g, p)? {
        return Ok(());
    }
    loop {
        p.presenter.show(View::Text(Line::msg("str_0000_3287")));
        match choose(p) {
            Some(c) if !buy_on_exchange(g, p, c)? => p.presenter.show(window(g)?),
            _ => return Ok(()),
        }
    }
}

fn buy_on_exchange(g: &mut GameState, p: &mut Ports, c: Commodity) -> Result<bool, GameError> {
    let prompt = match c {
        Commodity::Land => "str_0000_32cf",
        Commodity::Oil => "str_0000_3374",
    };
    p.presenter.show(View::Text(Line::msg(prompt)));
    let Some(amount) = read_amount(c.max_amount(), p) else { return Ok(false) };
    let i = current(g);
    let (cash, price) = (g.start.players[i].money, *c.price(&mut g.start.market));
    if !affordable(cash, price, amount)? {
        not_enough_money(p);
        return Ok(true);
    }
    if panics(c, cash, price, amount, p.random)? && !accepts_panic_price(g, p, c, amount)? {
        return Ok(true);
    }
    let price = *c.price(&mut g.start.market);
    buy(c, &mut g.start.players[i], &mut g.exchange.totals[i], amount, price)?;
    Ok(true)
}

fn accepts_panic_price(g: &mut GameState, p: &mut Ports, c: Commodity, amount: Real48) -> Result<bool, GameError> {
    message_box(p, Line::msg(BROKER), Line::msg("str_0000_32e5"));
    let f = panic_factor(c, p.random)?;
    let factor = Param::Text(str_real(f, 1, 2, 80)?);
    let price = panic_price(*c.price(&mut g.start.market), f)?;
    set_price(g, c, price);
    let rose = match c {
        Commodity::Land => "str_0000_3314",
        Commodity::Oil => "str_0000_3386",
    };
    let text = Line::with(rose, vec![factor]).then(Line::with("str_0000_3330", vec![money(price, true)?]));
    message_box(p, Line::msg(BROKER), text);
    let key = if affordable(g.start.players[current(g)].money, price, amount)? {
        message_box(p, Line::msg(BROKER), Line::msg("str_0000_333a"))
    } else {
        not_enough_money(p);
        Key::Char('0')
    };
    if is_yes(key) {
        return Ok(true);
    }
    broker_calm_panic(g, p);
    set_price(g, c, calmed_price(price)?);
    Ok(false)
}

pub(crate) fn set_price(g: &mut GameState, c: Commodity, price: Real48) {
    *c.price(&mut g.start.market) = price;
    c.history(&mut g.start.history)[usize::from(g.calendar.date.month) - 1] = price;
}

pub(crate) fn broker_calm_panic(g: &mut GameState, p: &mut Ports) {
    message_box(p, Line::msg("str_0000_3198"), Line::msg("str_0000_319f"));
    g.exchange.closed = true;
    g.exchange.closing_reason = 0;
}

fn not_enough_money(p: &mut Ports) {
    message_box(p, Line::msg("str_0000_0000"), Line::msg("str_0000_0009"));
}

fn window(g: &GameState) -> Result<View, Real48Error> {
    let months = usize::from(g.calendar.date.month);
    let round = |xs: &[Real48]| xs[..months].iter().map(|x| x.round()).collect::<Result<Vec<i32>, _>>();
    let (h, m) = (&g.start.history, &g.start.market);
    Ok(View::Exchange { land: round(&h.land)?, oil: round(&h.oil)?, land_price: m.land_price.round()?, oil_price: m.oil_price.round()? })
}

fn passes_gates(g: &mut GameState, p: &mut Ports) -> Result<bool, GameError> {
    if treatment_blocks(g, p) {
        return Ok(false);
    }
    if g.calendar.weekday == 7 {
        message_box(p, Line::msg("str_0000_324c"), Line::msg("str_0000_3255"));
        return Ok(false);
    }
    if holiday_blocks(g, p) {
        return Ok(false);
    }
    let player = &g.start.players[current(g)];
    if broker_refuses(player.rating, player.car)? {
        broker_refusal(player.car, p);
        return Ok(false);
    }
    if let Some(reason) = random_closing(g.exchange.closed, p.random) {
        g.exchange.closing_reason = reason;
        message_box(p, Line::msg("str_0000_3271"), msg_text(reason));
        g.exchange.closed = true;
        return Ok(false);
    }
    if no_car_blocks(g, "str_0000_3281", p) {
        return Ok(false);
    }
    Ok(!car_trouble_blocks(g, p)?)
}

pub(crate) fn msg_text(reason: u8) -> Line {
    match usize::from(reason).checked_sub(1) {
        Some(i) => Line::msg("str_0000_326a").then(Line::of(CLOSING_REASONS[i], Vec::new())),
        None => Line(Vec::new()),
    }
}

pub(crate) fn broker_refusal(car: u8, p: &mut Ports) {
    let k = refusal_line(p.random);
    let mut text = Line::of(REFUSAL_LINES[usize::from(k) - 1], Vec::new());
    if k == CAR_LINE {
        if let Some(&name) = usize::from(car).checked_sub(1).and_then(|i| CAR_NAMES.get(i)) {
            text = text.then(Line::of(name, Vec::new()));
        }
    }
    message_box(p, Line::msg("str_0db6_15a7"), text);
    message_box(p, Line::msg("str_0db6_15ac"), Line::msg("str_0db6_15b2"));
}

fn choose(p: &mut Ports) -> Option<Commodity> {
    loop {
        match wait_for_key(p.input) {
            Key::Esc => return None,
            Key::Char('Z' | 'z' | 'Я' | 'я') => return Some(Commodity::Land),
            Key::Char('N' | 'n' | 'Т' | 'т') => return Some(Commodity::Oil),
            _ => {}
        }
    }
}
