//! The market visit, `MarketBuyCarOrHouse` (0000:298C), which the main loop calls on F2 (`spec/market.md` rules 1 to 7, F-1,
//! F-4, F-5; `car.md` C4 for a player without a car), with the insurance offer and its charge after a purchase (rules 8 to 10,
//! F-2).
use crate::bankruptcy::{message_box, money, Outcome, Ports};
use crate::daily_events::{is_yes, Stop};
use crate::main_screen::{current, go_bankrupt, GameError, GameState};
use crate::trip_gates::treatment_blocks;
use crate::ports::{wait_for_key, Key, Line, MarketColumn, MarketRow, View};
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::ops::ControlFlow;
use domain::market::{buy_car, buy_house, charge_premium, insurance_offer, Market, Purchase};
use domain::real48::{Real48, Real48Error};
use domain::real48_text::str_real;

/// The bytes `ReadKeyExt` gives for the arrows (0000:2BAC-2BE7).
const UP: u8 = 0xC8;
const DOWN: u8 = 0xD0;
const LEFT: u8 = 0xCB;
const RIGHT: u8 = 0xCD;
/// The local string of `WriteReal`.
const TEXT_MAX: u8 = 80;

/// `MarketBuyCarOrHouse` for the current player. It takes no game time; a purchase draws the premium. `Break(Stop::Game)` when
/// the premium's bankruptcy ended the game; otherwise the main loop goes on.
pub fn market_visit(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    p.presenter.show(View::Market { rows: rows(&g.start.market)? }); // orig: 0000:299B-2B28
    if treatment_blocks(g, p) {
        return Ok(ControlFlow::Continue(())); // orig: 0000:2B2D-2B3E
    }
    let Some((column, k)) = choose(g.start.market.catalogue_size, p) else {
        return Ok(ControlFlow::Continue(())); // orig: 0000:2BFB
    };
    let (player, market) = (&mut g.start.players[i], &mut g.start.market);
    let outcome = match column {
        MarketColumn::Cars => buy_car(market, player, k)?,
        MarketColumn::Houses => buy_house(market, player, k)?,
    };
    match outcome {
        Purchase::Broken => {
            message_box(p, Line::msg("str_0000_28e7"), Line::msg("str_0000_28ef")); // orig: 0000:2C81-2C8B
        }
        Purchase::NotEnoughMoney => {
            message_box(p, Line::msg("str_0000_0000"), Line::msg("str_0000_0009")); // NotEnoughMoney, orig: 0000:2DCF, 0000:2F16
        }
        Purchase::Bought => return insure(g, p, column), // orig: 0000:2DD5, 0000:2F14
    }
    Ok(ControlFlow::Continue(()))
}

/// Rules 8 to 10 after a purchase in `column`: the offer, the answer stored in that kind's flag, the premium charged by either
/// flag (F-2), then `Bankruptcy` when the cash is below 0, whether charged or not (0000:3165-318D).
fn insure(g: &mut GameState, p: &mut Ports, column: MarketColumn) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    let (m, rates) = (&g.start.market, &mut g.start.rates);
    let (value, percent, question) = match column {
        MarketColumn::Cars => (m.car_value, &mut rates.car_insurance_percent, "str_0000_2916"),
        MarketColumn::Houses => (m.house_value, &mut rates.house_insurance_percent, "str_0000_2967"),
    };
    let (premium, byte) = insurance_offer(value, p.random)?; // orig: 0000:2F34-2FBB, 0000:3022-30A9
    *percent = byte; // orig: 0000:2FC0, 0000:30AE
    let text = Line::with(question, alloc::vec![money(premium, true)?]).then(Line::msg("str_0000_293e"));
    let yes = is_yes(message_box(p, Line::msg("str_0000_2903"), text)); // set_2947, orig: 0000:2FC3-3014, 0000:30B1-3102
    let m = &mut g.start.market;
    match column {
        MarketColumn::Cars => m.car_insured = yes,     // orig: 0000:301C
        MarketColumn::Houses => m.house_insured = yes, // orig: 0000:310A
    }
    charge_premium(m, &mut g.start.players[i].money, premium)?; // orig: 0000:310D-3161
    if g.start.players[i].money.cmp(Real48::ZERO) == Ordering::Less && go_bankrupt(g, p)? == Outcome::GameOver {
        return Ok(ControlFlow::Break(Stop::Game)); // orig: 0000:3165-318D
    }
    Ok(ControlFlow::Continue(()))
}

/// Rule 2's rows `1..catalogue_size`, `Write(car_price[k]:6:0)` and `Write(house_price[k]:7:0)` (0000:2A87-2AE0).
fn rows(m: &Market) -> Result<Vec<MarketRow>, Real48Error> {
    (0..usize::from(m.catalogue_size))
        .map(|i| Ok(MarketRow { car_price: str_real(m.car_price[i], 6, 0, TEXT_MAX)?, house_price: str_real(m.house_price[i], 7, 0, TEXT_MAX)? }))
        .collect()
}

/// Rule 4: the cursor starts on item 1 of the cars. Up and Down move it within `1..=catalogue_size` (rows 3 to
/// `catalogue_size + 2`), Left and Right switch the column; every key repaints the lit cell, and a move first unlights the cell
/// it left. Esc gives `None`; Enter the item under the cursor, which with 0 rows is the hidden item 1 (F-5).
fn choose(size: u8, p: &mut Ports) -> Option<(MarketColumn, u8)> {
    let (mut column, mut k) = (MarketColumn::Cars, 1u8); // orig: 0000:2B41-2B45
    loop {
        p.presenter.show(View::MarketCell { column, item: k, lit: true }); // orig: 0000:2B49-2B90
        let (was_column, was_k) = (column, k); // orig: 0000:2B95-2B9E
        let key = wait_for_key(p.input); // orig: 0000:2BA1
        match key {
            Key::Other(UP) if k > 1 => k -= 1,       // orig: 0000:2BAC-2BB6
            Key::Other(DOWN) if k < size => k += 1,  // orig: 0000:2BBB-2BD2
            Key::Other(LEFT) => column = MarketColumn::Cars, // orig: 0000:2BD7-2BE1
            Key::Other(RIGHT) => column = MarketColumn::Houses, // orig: 0000:2BE7-2BF1
            Key::Esc => return None,                 // orig: 0000:2BF7-2BFB
            _ => {}
        }
        if (column, k) != (was_column, was_k) {
            p.presenter.show(View::MarketCell { column: was_column, item: was_k, lit: false }); // orig: 0000:2BFE-2C58
        }
        if key == Key::Enter {
            return Some((column, k)); // orig: 0000:2C5D-2C6D
        }
    }
}
