use crate::bankruptcy::{message_box, Ports};
use crate::main_screen::{current, GameError, GameState};
use crate::ports::{Line, MessageId};
use alloc::vec::Vec;
use domain::calendar::holiday_greeting;
use domain::car::{car_breakdown, car_trouble, is_broken};

const HOLIDAYS: [MessageId; 3] = [MessageId("ds_0002"), MessageId("ds_001e"), MessageId("ds_003a")];

pub fn treatment_blocks(g: &GameState, p: &mut Ports) -> bool {
    let blocks = g.calendar.hospital_days_left[current(g)] > 0;
    if blocks {
        message_box(p, Line::msg("str_0000_1cce"), Line::msg("str_0000_1cd5"));
    }
    blocks
}

pub fn holiday_blocks(g: &GameState, p: &mut Ports) -> bool {
    let Some(h) = holiday_greeting(&g.calendar.date) else {
        return false;
    };
    let greeting = Line::msg("str_0000_004f").then(Line::of(HOLIDAYS[usize::from(h) - 1], Vec::new()));
    message_box(p, Line::msg("str_0000_0041"), greeting);
    true
}

pub fn no_car_blocks(g: &GameState, place: &'static str, p: &mut Ports) -> bool {
    let blocks = g.start.players[current(g)].car == 0;
    if blocks {
        let text = Line::msg("str_0000_1c48").then(Line::msg(place)).then(Line::msg("str_0000_1c69"));
        message_box(p, Line::msg("str_0000_1c3e"), text);
    }
    blocks
}

pub fn car_trouble_blocks(g: &mut GameState, p: &mut Ports) -> Result<bool, GameError> {
    let blocks = car_trouble(g.start.players[current(g)].car, &g.start.market, p.random)?;
    if blocks {
        break_down(g, p)?;
    }
    Ok(blocks)
}

fn break_down(g: &mut GameState, p: &mut Ports) -> Result<(), GameError> {
    let i = current(g);
    let suffix = if is_broken(g.start.players[i].car, &g.start.market)? { "ds_00df" } else { "ds_00da" };
    let text = Line::msg("str_0000_1aec").then(Line::msg(suffix)).then(Line::msg("str_0000_1af8"));
    message_box(p, Line::msg("str_0000_1ae4"), text);
    if car_breakdown(&mut g.start.players[i], &mut g.start.market, p.random)? {
        message_box(p, Line::msg("str_0000_1ae4"), Line::msg("str_0000_1b00"));
    }
    Ok(())
}
