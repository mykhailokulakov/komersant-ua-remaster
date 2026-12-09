use crate::bankruptcy::{message_box, money, Outcome, Ports};
use crate::daily_events::{is_yes, Stop};
use crate::main_screen::{current, go_bankrupt, GameError, GameState};
use crate::trip_gates::treatment_blocks;
use crate::ports::{wait_for_key, Key, Line, MarketColumn, MarketRow, View};
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::ops::ControlFlow;
use domain::market::{buy_car, buy_house, insurance_offer, Market, Purchase};
use domain::real48::{Real48, Real48Error};
use domain::real48_text::str_real;

const UP: u8 = 0xC8;
const DOWN: u8 = 0xD0;
const LEFT: u8 = 0xCB;
const RIGHT: u8 = 0xCD;
const TEXT_MAX: u8 = 80;

pub fn market_visit(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    p.presenter.show(View::Market { rows: rows(&g.start.market)? });
    if treatment_blocks(g, p) {
        return Ok(ControlFlow::Continue(()));
    }
    let Some((column, k)) = choose(g.start.market.catalogue_size, p) else {
        return Ok(ControlFlow::Continue(()));
    };
    let (player, market) = (&mut g.start.players[i], &mut g.start.market);
    let outcome = match column {
        MarketColumn::Cars => buy_car(market, player, k)?,
        MarketColumn::Houses => buy_house(market, player, k)?,
    };
    match outcome {
        Purchase::Broken => {
            message_box(p, Line::msg("str_0000_28e7"), Line::msg("str_0000_28ef"));
        }
        Purchase::NotEnoughMoney => {
            message_box(p, Line::msg("str_0000_0000"), Line::msg("str_0000_0009"));
        }
        Purchase::Bought => return insure(g, p, column),
    }
    Ok(ControlFlow::Continue(()))
}

fn insure(g: &mut GameState, p: &mut Ports, column: MarketColumn) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let (m, rates) = (&g.start.market, &mut g.start.rates);
    let (value, percent, question) = match column {
        MarketColumn::Cars => (m.car_value, &mut rates.car_insurance_percent, "str_0000_2916"),
        MarketColumn::Houses => (m.house_value, &mut rates.house_insurance_percent, "str_0000_2967"),
    };
    let (premium, byte) = insurance_offer(value, p.random)?;
    *percent = byte;
    let text = Line::with(question, alloc::vec![money(premium, true)?]).then(Line::msg("str_0000_293e"));
    let yes = is_yes(message_box(p, Line::msg("str_0000_2903"), text));
    let m = &mut g.start.market;
    match column {
        MarketColumn::Cars => m.car_insured = yes,
        MarketColumn::Houses => m.house_insured = yes,
    }
    if yes {
        let cash = &mut g.start.players[i].money;
        *cash = cash.sub(premium)?;
    }
    if g.start.players[i].money.cmp(Real48::ZERO) == Ordering::Less && go_bankrupt(g, p)? == Outcome::GameOver {
        return Ok(ControlFlow::Break(Stop::Game));
    }
    Ok(ControlFlow::Continue(()))
}

fn rows(m: &Market) -> Result<Vec<MarketRow>, Real48Error> {
    (0..usize::from(m.catalogue_size))
        .map(|i| Ok(MarketRow { car_price: str_real(m.car_price[i], 6, 0, TEXT_MAX)?, house_price: str_real(m.house_price[i], 7, 0, TEXT_MAX)? }))
        .collect()
}

fn choose(size: u8, p: &mut Ports) -> Option<(MarketColumn, u8)> {
    let (mut column, mut k) = (MarketColumn::Cars, 1u8);
    loop {
        p.presenter.show(View::MarketCell { column, item: k, lit: true });
        let (was_column, was_k) = (column, k);
        let key = wait_for_key(p.input);
        match key {
            Key::Other(UP) if k > 1 => k -= 1,
            Key::Other(DOWN) if k < size => k += 1,
            Key::Other(LEFT) => column = MarketColumn::Cars,
            Key::Other(RIGHT) => column = MarketColumn::Houses,
            Key::Esc => return None,
            _ => {}
        }
        if (column, k) != (was_column, was_k) {
            p.presenter.show(View::MarketCell { column: was_column, item: was_k, lit: false });
        }
        if key == Key::Enter {
            return Some((column, k));
        }
    }
}
