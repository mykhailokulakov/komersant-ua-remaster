//! The exchange visit, `ExchangeBuy` (0000:33A2), which the main loop calls on F3 (`spec/exchange.md` rules 1 to 5, 21, 25;
//! `car.md` C3, C4; turn-calendar rule 10): the window, the gates (a) to (g), the key loop, and buying land and oil with the
//! panic (rules 6 to 13, 20).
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

/// `closure_reason[1..10]` (DS:152C, stride 46), each after «У нас ».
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
/// `poor_car_insult[1..5]` (DS:018E, stride 48).
const REFUSAL_LINES: [MessageId; 5] =
    [MessageId("ds_018e"), MessageId("ds_01be"), MessageId("ds_01ee"), MessageId("ds_021e"), MessageId("ds_024e")];
/// The line that ends with the player's car name (0DB6:15FC).
const CAR_LINE: u8 = 3;

/// The broker's title in the panic boxes (0000:32DE).
const BROKER: &str = "str_0000_32de";

/// `ExchangeBuy` for the current player. It takes no game time.
pub fn exchange_visit(g: &mut GameState, p: &mut Ports) -> Result<(), GameError> {
    p.presenter.show(window(g)?); // orig: 0000:33B1-35D5
    if !passes_gates(g, p)? {
        return Ok(());
    }
    loop {
        p.presenter.show(View::Text(Line::msg("str_0000_3287"))); // orig: 0000:37A9-37C0
        match choose(p) {
            Some(c) if !buy_on_exchange(g, p, c)? => p.presenter.show(window(g)?), // R69: a cancelled amount, back to the key loop
            _ => return Ok(()), // each branch ends the visit at 0000:4129
        }
    }
}

/// Rules 6 to 13: the amount, the money check, the panic and the purchase. False when the amount is cancelled (R69).
fn buy_on_exchange(g: &mut GameState, p: &mut Ports, c: Commodity) -> Result<bool, GameError> {
    let prompt = match c {
        Commodity::Land => "str_0000_32cf", // orig: 0000:37F5-380C
        Commodity::Oil => "str_0000_3374",  // orig: 0000:3C84-3C9B
    };
    p.presenter.show(View::Text(Line::msg(prompt)));
    let Some(amount) = read_amount(c.max_amount(), p) else { return Ok(false) }; // orig: 0000:3827, 0000:3CB6
    let i = current(g);
    let (cash, price) = (g.start.players[i].money, *c.price(&mut g.start.market));
    if !affordable(cash, price, amount)? {
        not_enough_money(p); // orig: 0000:3887, 0000:3D16
        return Ok(true);
    }
    if panics(c, cash, price, amount, p.random)? && !accepts_panic_price(g, p, c, amount)? {
        return Ok(true);
    }
    let price = *c.price(&mut g.start.market);
    buy(c, &mut g.start.players[i], &mut g.exchange.totals[i], amount, price)?;
    Ok(true)
}

/// Rules 8, 12 and 20: the panic boxes; the price rises by `f` before the box that tells it; the question, or a forced `'0'`
/// when the money no longer buys the order; a refusal calms the panic and halves the price. Returns whether to buy.
fn accepts_panic_price(g: &mut GameState, p: &mut Ports, c: Commodity, amount: Real48) -> Result<bool, GameError> {
    message_box(p, Line::msg(BROKER), Line::msg("str_0000_32e5")); // orig: 0000:3970-397A, 0000:3E0B-3E15
    let f = panic_factor(c, p.random)?; // after the box, orig: 0000:3982, 0000:3E1D
    let factor = Param::Text(str_real(f, 1, 2, 80)?); // orig: 0000:39AC-39C9, 0000:3E46-3E63
    let price = panic_price(*c.price(&mut g.start.market), f)?;
    set_price(g, c, price); // before the box, orig: 0000:39CE-3A14, 0000:3E68-3EAE
    let rose = match c {
        Commodity::Land => "str_0000_3314",
        Commodity::Oil => "str_0000_3386",
    };
    let text = Line::with(rose, vec![factor]).then(Line::with("str_0000_3330", vec![money(price, true)?]));
    message_box(p, Line::msg(BROKER), text); // orig: 0000:3A18-3A60, 0000:3EB2-3EFA
    let key = if affordable(g.start.players[current(g)].money, price, amount)? {
        message_box(p, Line::msg(BROKER), Line::msg("str_0000_333a")) // orig: 0000:3AC2-3ACC, 0000:3F5C-3F66
    } else {
        not_enough_money(p);
        Key::Char('0') // orig: 0000:3AB8-3ABB, 0000:3F52-3F55
    };
    if is_yes(key) {
        return Ok(true); // set_3354, orig: 0000:3AD4-3AE2, 0000:3F6E-3F7C
    }
    broker_calm_panic(g, p); // orig: 0000:3AE4, 0000:3F7E
    set_price(g, c, calmed_price(price)?); // orig: 0000:3AE7-3B28, 0000:3F81-3FC2
    Ok(false)
}

/// The price and the current month's history entry, written together (rules 8, 12).
pub(crate) fn set_price(g: &mut GameState, c: Commodity, price: Real48) {
    *c.price(&mut g.start.market) = price;
    c.history(&mut g.start.history)[usize::from(g.calendar.date.month) - 1] = price; // DS:03A6
}

/// `BrokerCalmPanic` (0000:31B5, rule 20): «Брокер» / «Паника немного утихла», then the exchange closes for the month.
pub(crate) fn broker_calm_panic(g: &mut GameState, p: &mut Ports) {
    message_box(p, Line::msg("str_0000_3198"), Line::msg("str_0000_319f")); // orig: 0000:31BF-31CE
    g.exchange.closed = true; // after the box, orig: 0000:31D1
}

/// `NotEnoughMoney` (0000:0021).
fn not_enough_money(p: &mut Ports) {
    message_box(p, Line::msg("str_0000_0000"), Line::msg("str_0000_0009"));
}

/// Rules 1 and 25: the price rows for months 1 to `month`, and the two prices, each `Round`ed.
fn window(g: &GameState) -> Result<View, Real48Error> {
    let months = usize::from(g.calendar.date.month); // DS:03A6, orig: 0000:343A, 0000:34BD
    let round = |xs: &[Real48]| xs[..months].iter().map(|x| x.round()).collect::<Result<Vec<i32>, _>>();
    let (h, m) = (&g.start.history, &g.start.market);
    Ok(View::Exchange { land: round(&h.land)?, oil: round(&h.oil)?, land_price: m.land_price.round()?, oil_price: m.oil_price.round()? })
}

/// Rule 2: gates (a) to (g) in the listing's order; each that applies shows its box and ends the visit.
fn passes_gates(g: &mut GameState, p: &mut Ports) -> Result<bool, GameError> {
    if treatment_blocks(g, p) {
        return Ok(false); // (a), orig: 0000:35DF-35F0
    }
    if g.calendar.weekday == 7 {
        message_box(p, Line::msg("str_0000_324c"), Line::msg("str_0000_3255")); // (b), orig: 0000:35F3-360C
        return Ok(false);
    }
    if holiday_blocks(g, p) {
        return Ok(false); // (c), orig: 0000:360F-3616
    }
    let player = &g.start.players[current(g)];
    if broker_refuses(player.rating, player.car)? {
        broker_refusal(player.car, p); // (d), orig: 0000:3619-36B6
        return Ok(false);
    }
    if let Some(reason) = random_closing(g.exchange.closed, p.random) {
        g.exchange.closing_reason = reason; // orig: 0000:3706, before the box
        message_box(p, Line::msg("str_0000_3271"), msg_text(reason)); // (e), orig: 0000:370F-3719
        g.exchange.closed = true; // orig: 0000:3721, after the box
        return Ok(false);
    }
    if no_car_blocks(g, "str_0000_3281", p) {
        return Ok(false); // (f), orig: 0000:3729-373F
    }
    Ok(!car_trouble_blocks(g, p)?) // (g), orig: 0000:3742-37A6
}

/// `msg_text` (DS:47EA) for a closing reason: «У нас » + `closure_reason[reason]` (0000:36D5-3706), empty for 0, the text at
/// the start of a game (F-2).
pub(crate) fn msg_text(reason: u8) -> Line {
    match usize::from(reason).checked_sub(1) {
        Some(i) => Line::msg("str_0000_326a").then(Line::of(CLOSING_REASONS[i], Vec::new())),
        None => Line(Vec::new()),
    }
}

/// `BrokerRefusal` (0DB6:15E3, rule 21): the line drawn first, line 3 with `car_name[car]` appended (blanks kept), then the
/// refusal of service.
pub(crate) fn broker_refusal(car: u8, p: &mut Ports) {
    let k = refusal_line(p.random); // orig: 0DB6:15F2
    let mut text = Line::of(REFUSAL_LINES[usize::from(k) - 1], Vec::new());
    if k == CAR_LINE {
        // car 0 appends `car_name[0]`, the empty string at DS:16F8 (`spec/bankruptcy.md` rule 4 reads it too)
        if let Some(&name) = usize::from(car).checked_sub(1).and_then(|i| CAR_NAMES.get(i)) {
            text = text.then(Line::of(name, Vec::new())); // orig: 0DB6:1602-1625
        }
    }
    message_box(p, Line::msg("str_0db6_15a7"), text); // orig: 0DB6:1631-165E
    message_box(p, Line::msg("str_0db6_15ac"), Line::msg("str_0db6_15b2")); // orig: 0DB6:1664-166F
}

/// Rule 5: Esc, `Z`, `z`, `N` and `n` (`set_32af`, 0000:37C5-37DB), and on a Ukrainian layout `Я`, `я`, `Т` and `т` at the
/// same keys (R49 item 4); any other key is read again. `None` is Esc.
fn choose(p: &mut Ports) -> Option<Commodity> {
    loop {
        match wait_for_key(p.input) {
            Key::Esc => return None, // orig: 0000:37DD-37E4
            Key::Char('Z' | 'z' | 'Я' | 'я') => return Some(Commodity::Land), // orig: 0000:37E7-37F0
            Key::Char('N' | 'n' | 'Т' | 'т') => return Some(Commodity::Oil), // orig: 0000:3C79-3C7F
            _ => {}
        }
    }
}
