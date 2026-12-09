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

enum Choice {
    Leave,
    House,
    Car,
    Trade(Commodity),
}

const BROKER: &str = "str_0000_42c5";

pub fn property_visit(g: &mut GameState, p: &mut Ports) -> Result<(), GameError> {
    let i = current(g);
    loop {
        p.presenter.show(window(g)?);
        match choose(p) {
            Choice::Leave => {}
            Choice::House => sell_house(&mut g.start.players[i], &mut g.start.market)?,
            Choice::Car => sell_car(&mut g.start.players[i], &mut g.start.market)?,
            Choice::Trade(c) if passes_gates(g, p)? && !sell_on_exchange(g, p, c)? => continue,
            Choice::Trade(_) => {}
        }
        return Ok(());
    }
}

fn sell_on_exchange(g: &mut GameState, p: &mut Ports, c: Commodity) -> Result<bool, GameError> {
    let (prompt, short) = match c {
        Commodity::Land => ("str_0000_4295", "str_0000_42ad"),
        Commodity::Oil => ("str_0000_4358", "str_0000_436a"),
    };
    p.presenter.show(View::Text(Line::msg(prompt)));
    let Some(amount) = read_amount(c.max_amount(), p) else { return Ok(false) };
    let i = current(g);
    if !holds(c, &mut g.start.players[i], amount)? {
        message_box(p, Line::msg("str_0000_42a4"), Line::msg(short));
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

fn accepts_sale_panic_price(g: &mut GameState, p: &mut Ports, c: Commodity) -> Result<bool, GameError> {
    message_box(p, Line::msg(BROKER), Line::msg("str_0000_42cc"));
    let f = sale_factor(p.random)?;
    let factor = Param::Text(str_real(f, 1, 2, 80)?);
    let price = sale_panic_price(*c.price(&mut g.start.market), f)?;
    set_price(g, c, price);
    let fell = match c {
        Commodity::Land => "str_0000_42fb",
        Commodity::Oil => "str_0000_4382",
    };
    let text = Line::with(fell, vec![factor]).then(Line::with("str_0000_4312", vec![money(price, true)?]));
    message_box(p, Line::msg(BROKER), text);
    let key = message_box(p, Line::msg(BROKER), Line::msg("str_0000_431c"));
    if is_yes(key) {
        return Ok(true);
    }
    broker_calm_panic(g, p);
    set_price(g, c, sale_calmed_price(price)?);
    Ok(false)
}

fn window(g: &GameState) -> Result<View, Real48Error> {
    let (pl, m) = (&g.start.players[current(g)], &g.start.market);
    let shown = |count: u8, value: Real48| -> Result<Option<(u8, Param)>, Real48Error> {
        Ok((count != 0 && value.cmp(Real48::ZERO) != Ordering::Equal).then_some((count, Param::Money(format_money(value, true)?))))
    };
    Ok(View::Property {
        house: shown(pl.house_rooms, m.house_value)?,
        car: shown(pl.car, m.car_value)?,
        land: Param::Money(format_money(pl.land, false)?),
        oil: Param::Money(format_money(pl.oil, false)?),
    })
}

fn choose(p: &mut Ports) -> Choice {
    loop {
        match wait_for_key(p.input) {
            Key::Esc => return Choice::Leave,
            Key::Char('D' | 'd' | 'В' | 'в') => return Choice::House,
            Key::Char('A' | 'a' | 'Ф' | 'ф') => return Choice::Car,
            Key::Char('Z' | 'z' | 'Я' | 'я') => return Choice::Trade(Commodity::Land),
            Key::Char('N' | 'n' | 'Т' | 'т') => return Choice::Trade(Commodity::Oil),
            _ => {}
        }
    }
}

fn passes_gates(g: &mut GameState, p: &mut Ports) -> Result<bool, GameError> {
    if treatment_blocks(g, p) {
        return Ok(false);
    }
    if g.exchange.closed {
        let text = Line::msg("str_0000_4262").then(msg_text(g.exchange.closing_reason));
        message_box(p, Line::msg("str_0000_425c"), text);
        return Ok(false);
    }
    if g.calendar.weekday == 7 {
        message_box(p, Line::msg("str_0000_425c"), Line::msg("str_0000_427b"));
        return Ok(false);
    }
    if no_car_blocks(g, "str_0000_428f", p) {
        return Ok(false);
    }
    if car_trouble_blocks(g, p)? {
        return Ok(false);
    }
    let player = &g.start.players[current(g)];
    if broker_refuses(player.rating, player.car)? {
        broker_refusal(player.car, p);
        return Ok(false);
    }
    Ok(true)
}
