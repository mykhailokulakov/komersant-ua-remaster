//! The property screen (0000:4399), which the main loop calls on F4 (`spec/exchange.md` rules 14 to 16 and 22, F-2, F-3;
//! `estate.md` E2; `car.md` C5): the window, the key loop, the sale of the house and of the car with no check, and the exchange's
//! gates for land and oil, and selling land and oil with the sale panic (rules 17 to 20).
use crate::bankruptcy::{message_box, money, Ports};
use crate::daily_events::is_yes;
use crate::exchange::{broker_calm_panic, broker_refusal, msg_text, set_price};
use crate::line_read::read_amount;
use crate::main_screen::{current, GameError, GameState};
use crate::ports::{wait_for_key, Key, Line, Param, View};
use alloc::vec;
use crate::trip_gates::{car_trouble_blocks, no_car_blocks, treatment_blocks};
use domain::car::sell_car;
use domain::estate::sell_house;
use domain::exchange::{broker_refuses, holds, sale_calmed_price, sale_factor, sale_panic_price, sale_panics, sell, Commodity};
use domain::money::format_money;
use core::cmp::Ordering;
use domain::real48::{Real48, Real48Error};
use domain::real48_text::str_real;

/// What a key of the loop asks for (`set_421c`, 0000:460F-4625).
enum Choice {
    Leave,
    House,
    Car,
    Trade(Commodity),
}

/// The broker's title in the sale's panic boxes (0000:42C5).
const BROKER: &str = "str_0000_42c5";

/// The property screen for the current player. It takes no game time.
pub fn property_visit(g: &mut GameState, p: &mut Ports) -> Result<(), GameError> {
    let i = current(g);
    loop {
        p.presenter.show(window(g)?); // orig: 0000:43A8-460A
        match choose(p) {
            Choice::Leave => {} // orig: 0000:4627-462E
            Choice::House => sell_house(&mut g.start.players[i], &mut g.start.market)?, // orig: 0000:47C5-483B
            Choice::Car => sell_car(&mut g.start.players[i], &mut g.start.market)?, // orig: 0000:483E-48B1
            // R69: a cancelled amount shows the window again and goes back to the key loop
            Choice::Trade(c) if passes_gates(g, p)? && !sell_on_exchange(g, p, c)? => continue,
            Choice::Trade(_) => {} // each branch ends the visit at 0000:50D9
        }
        return Ok(());
    }
}

/// Rules 17 to 19: the amount, the holding check, the sale panic and the sale. False when the amount is cancelled (R69).
fn sell_on_exchange(g: &mut GameState, p: &mut Ports, c: Commodity) -> Result<bool, GameError> {
    let (prompt, short) = match c {
        Commodity::Land => ("str_0000_4295", "str_0000_42ad"), // orig: 0000:48BF-48D6, 0000:4934
        Commodity::Oil => ("str_0000_4358", "str_0000_436a"),  // orig: 0000:4CD3-4CEA, 0000:4D48
    };
    p.presenter.show(View::Text(Line::msg(prompt)));
    let Some(amount) = read_amount(c.max_amount(), p) else { return Ok(false) }; // orig: 0000:48F1, 0000:4D05
    let i = current(g);
    if !holds(c, &mut g.start.players[i], amount)? {
        message_box(p, Line::msg("str_0000_42a4"), Line::msg(short)); // orig: 0000:492F-4941, 0000:4D43-4D55
        return Ok(true);
    }
    let holding = match c {
        Commodity::Land => g.start.players[i].land,
        Commodity::Oil => g.start.players[i].oil,
    };
    if sale_panics(c, holding, amount, p.random)? && !accepts_sale_panic_price(g, p, c)? {
        return Ok(true);
    }
    let price = *c.price(&mut g.start.market);
    sell(c, &mut g.start.players[i], &mut g.exchange.totals[i], amount, price)?;
    Ok(true)
}

/// Rules 18, 19 and 20: the panic box; `f` after it; the price falls by `f` before the box that tells it; then the question,
/// always (`str_0000_431c`, land 0000:4AF8-4B07, oil 0000:4F0C-4F1B); a refusal calms the panic and doubles the price. Returns
/// whether to sell.
fn accepts_sale_panic_price(g: &mut GameState, p: &mut Ports, c: Commodity) -> Result<bool, GameError> {
    message_box(p, Line::msg(BROKER), Line::msg("str_0000_42cc")); // orig: 0000:4A09-4A13, 0000:4E1D-4E27
    let f = sale_factor(p.random)?; // after the box, orig: 0000:4A1B, 0000:4E2F
    let factor = Param::Text(str_real(f, 1, 2, 80)?); // orig: 0000:4A42-4A5C, 0000:4E56-4E70
    let price = sale_panic_price(*c.price(&mut g.start.market), f)?;
    set_price(g, c, price); // before the box, orig: 0000:4A61-4AA4, 0000:4E75-4EB8
    let fell = match c {
        Commodity::Land => "str_0000_42fb",
        Commodity::Oil => "str_0000_4382",
    };
    let text = Line::with(fell, vec![factor]).then(Line::with("str_0000_4312", vec![money(price, true)?]));
    message_box(p, Line::msg(BROKER), text); // orig: 0000:4AA8-4AF0, 0000:4EBC-4F04
    let key = message_box(p, Line::msg(BROKER), Line::msg("str_0000_431c")); // orig: 0000:4AF8-4B07, 0000:4F0C-4F1B
    if is_yes(key) {
        return Ok(true); // set_4338, orig: 0000:4B0A-4B18, 0000:4F1E-4F2C
    }
    broker_calm_panic(g, p); // orig: 0000:4B1A, 0000:4F2E
    set_price(g, c, sale_calmed_price(price)?); // orig: 0000:4B1D-4B5E, 0000:4F31-4F72
    Ok(false)
}

/// Rule 14: the house row when `house_rooms[p] <> 0` and `house_value <> 0.0`, the car row when `player_car[p] <> 0` and
/// `car_value <> 0.0`, then land and oil.
fn window(g: &GameState) -> Result<View, Real48Error> {
    let (pl, m) = (&g.start.players[current(g)], &g.start.market);
    let shown = |count: u8, value: Real48| -> Result<Option<(u8, Param)>, Real48Error> {
        Ok((count != 0 && value.cmp(Real48::ZERO) != Ordering::Equal).then_some((count, Param::Money(format_money(value, true)?))))
    };
    Ok(View::Property {
        house: shown(pl.house_rooms, m.house_value)?, // orig: 0000:43FB-4422, 0000:4465-4474
        car: shown(pl.car, m.car_value)?,             // orig: 0000:4490-44B7, 0000:44F3-4502
        land: Param::Money(format_money(pl.land, false)?), // orig: 0000:4548-4557
        oil: Param::Money(format_money(pl.oil, false)?),   // orig: 0000:45A7-45B6
    })
}

/// Rule 15: Esc, `A`, `D`, `N`, `Z` in either case, and on a Ukrainian layout `Ф`, `В`, `Т`, `Я` at the same keys (R49 item 4);
/// any other key is read again.
fn choose(p: &mut Ports) -> Choice {
    loop {
        match wait_for_key(p.input) {
            Key::Esc => return Choice::Leave,
            Key::Char('D' | 'd' | 'В' | 'в') => return Choice::House, // orig: 0000:47C5-47CE
            Key::Char('A' | 'a' | 'Ф' | 'ф') => return Choice::Car,   // orig: 0000:483E-4844
            Key::Char('Z' | 'z' | 'Я' | 'я') => return Choice::Trade(Commodity::Land), // orig: 0000:48B4-48BA
            Key::Char('N' | 'n' | 'Т' | 'т') => return Choice::Trade(Commodity::Oil),  // orig: 0000:4CC8-4CCE
            _ => {}
        }
    }
}

/// Rule 16: the gates of N and Z in the listing's order; each that applies shows its box and ends the visit. No holiday gate and
/// no random closing here, and the wealth test comes last (F-3).
fn passes_gates(g: &mut GameState, p: &mut Ports) -> Result<bool, GameError> {
    if treatment_blocks(g, p) {
        return Ok(false); // orig: 0000:4644-4655
    }
    if g.exchange.closed {
        let text = Line::msg("str_0000_4262").then(msg_text(g.exchange.closing_reason)); // F-2
        message_box(p, Line::msg("str_0000_425c"), text); // orig: 0000:4658-467E
        return Ok(false);
    }
    if g.calendar.weekday == 7 {
        message_box(p, Line::msg("str_0000_425c"), Line::msg("str_0000_427b")); // orig: 0000:4689-469A
        return Ok(false);
    }
    if no_car_blocks(g, "str_0000_428f", p) {
        return Ok(false); // orig: 0000:46A5-46BB
    }
    if car_trouble_blocks(g, p)? {
        return Ok(false); // orig: 0000:46BE-4722
    }
    let player = &g.start.players[current(g)];
    if broker_refuses(player.rating, player.car)? {
        broker_refusal(player.car, p); // orig: 0000:4725-47C2
        return Ok(false);
    }
    Ok(true)
}
