//! The gates a trip from the main screen shares (`spec/bank.md` rule 3, `spec/exchange.md` rule 2, `spec/market.md` rule 3;
//! `car.md` C3, C4; turn-calendar rule 10). Each shows its box when it applies and returns `true`: the visit then ends.
use crate::bankruptcy::{message_box, Ports};
use crate::main_screen::{current, GameError, GameState};
use crate::ports::{Line, MessageId};
use alloc::vec::Vec;
use domain::calendar::holiday_greeting;
use domain::car::{car_breakdown, car_trouble, is_broken};

/// `holiday_greeting[1..3]` (DS:0002, 28 bytes apart).
const HOLIDAYS: [MessageId; 3] = [MessageId("ds_0002"), MessageId("ds_001e"), MessageId("ds_003a")];

/// `TreatmentBlocksVisit` (0000:1D0D): «Лікар» while the player is in hospital.
pub fn treatment_blocks(g: &GameState, p: &mut Ports) -> bool {
    let blocks = g.calendar.hospital_days_left[current(g)] > 0;
    if blocks {
        message_box(p, Line::msg("str_0000_1cce"), Line::msg("str_0000_1cd5")); // orig: 0000:1D0D
    }
    blocks
}

/// `HolidayGreeting` (0000:0052): «Зі святом!» on a holiday.
pub fn holiday_blocks(g: &GameState, p: &mut Ports) -> bool {
    let Some(h) = holiday_greeting(&g.calendar.date) else {
        return false;
    };
    let greeting = Line::msg("str_0000_004f").then(Line::of(HOLIDAYS[usize::from(h) - 1], Vec::new()));
    message_box(p, Line::msg("str_0000_0041"), greeting); // orig: 0000:0099-00D2
    true
}

/// `NoCarCannotWalkTo(place)` (0000:1C73): «Секретар» / «У Вас немає автомобіля, пішки до » + `place` + « не дійти».
pub fn no_car_blocks(g: &GameState, place: &'static str, p: &mut Ports) -> bool {
    let blocks = g.start.players[current(g)].car == 0;
    if blocks {
        let text = Line::msg("str_0000_1c48").then(Line::msg(place)).then(Line::msg("str_0000_1c69"));
        message_box(p, Line::msg("str_0000_1c3e"), text); // orig: 0000:1C73-1CC0
    }
    blocks
}

/// The car on the way: `RandomReal < 0.01 / (k*k + 1)` (always drawn, first) or a broken model, then `CarBreakdown`.
pub fn car_trouble_blocks(g: &mut GameState, p: &mut Ports) -> Result<bool, GameError> {
    let blocks = car_trouble(g.start.players[current(g)].car, &g.start.market, p.random)?;
    if blocks {
        break_down(g, p)?;
    }
    Ok(blocks)
}

/// `CarBreakdown` (0000:1B21, `car.md` C3): the mechanic's box, then, for a model not broken before, the second box.
fn break_down(g: &mut GameState, p: &mut Ports) -> Result<(), GameError> {
    let i = current(g);
    let suffix = if is_broken(g.start.players[i].car, &g.start.market)? { "ds_00df" } else { "ds_00da" };
    let text = Line::msg("str_0000_1aec").then(Line::msg(suffix)).then(Line::msg("str_0000_1af8"));
    message_box(p, Line::msg("str_0000_1ae4"), text); // orig: 0000:1B30-1B7A
    if car_breakdown(&mut g.start.players[i], &mut g.start.market, p.random)? {
        message_box(p, Line::msg("str_0000_1ae4"), Line::msg("str_0000_1b00")); // orig: 0000:1C28-1C37
    }
    Ok(())
}
