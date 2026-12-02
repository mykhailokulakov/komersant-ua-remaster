//! The secretary's report, `SecretaryReport` (0000:5294), which the main loop calls on F9 (`spec/turn-calendar.md` rule 28). It
//! reads the current player's reminders and trade totals, draws no number and takes no game time.
use crate::bankruptcy::{money, Ports};
use crate::main_screen::{current, GameError, GameState};
use crate::ports::{wait_for_key, Line, MessageId, Param, View};
use alloc::vec;
use alloc::vec::Vec;
use domain::real48::{Real48, Real48Error};
use domain::real48_text::str_real;

/// The local string of `WriteReal`.
const TEXT_MAX: u8 = 80;

/// Rule 28: the window and its lines, then any key ends it; the main loop puts the screen back.
pub fn secretary_report(g: &GameState, p: &mut Ports) -> Result<(), GameError> {
    let t = &g.exchange.totals[current(g)];
    let oil = trade_row([t.oil_bought, t.oil_sold, t.oil_result])?; // DS:0410, DS:044C, DS:0488 + 6p
    let land = trade_row([t.land_bought, t.land_sold, t.land_result])?; // DS:03F2, DS:042E, DS:046A + 6p
    let view = View::Secretary { reminders: reminders(g)?, oil, land };
    p.presenter.show(view); // orig: 0000:52A3-5737
    wait_for_key(p.input); // orig: 0000:573C-5741
    Ok(())
}

/// Rule 28.2 (a) to (g): the lines in colour 3 before the rule line, each under its condition.
fn reminders(g: &GameState) -> Result<Vec<Line>, Real48Error> {
    let i = current(g);
    let month = g.calendar.date.month;
    let slot = usize::from(month) - 1;
    let mut heating = Line::msg("str_0000_50e7"); // orig: 0000:52C6-52DD
    if matches!(month, 1..=3 | 10..=12) {
        heating = heating.then(Line::msg("str_0000_510b")); // set 0000:50EB, orig: 0000:52E2-5309
    }
    let oil_text = Param::Text(str_real(g.start.oil_usage, 3, 0, TEXT_MAX)?);
    let mut lines = vec![
        heating.then(Line::msg("str_0000_511d")), // orig: 0000:530E-5325
        Line::with("str_0000_5144", vec![oil_text]).then(Line::msg("str_0000_5151")), // orig: 0000:532A-5366
    ];
    let accounts = &g.accounts[i];
    for (day, id) in [(accounts.lent_due_day[slot], "str_0000_515f"), (accounts.credit_due_day[slot], "str_0000_5182")] {
        if day > 0 {
            lines.push(Line::with(id, vec![Param::Int(i64::from(day))]).then(Line::msg("str_0000_517a"))); // orig: 0000:536B-543A
        }
    }
    if g.events.court_case_pending[i] {
        lines.push(Line::msg("str_0000_519c")); // orig: 0000:543F-5464
    }
    let birthday = g.start.players[i].birthday;
    let date = Param::Text(alloc::format!("{}-{}", birthday.day, birthday.month));
    lines.push(Line::with("str_0000_51c7", vec![date])); // orig: 0000:5469-54BD
    let days = g.calendar.hospital_days_left[i];
    if days > 0 {
        let mut sick = Line::with("str_0000_51da", vec![Param::Int(i64::from(days))]); // orig: 0000:54C2-5503
        if let Some(form) = day_form(days) {
            sick = sick.then(Line::of(form, vec![]));
        }
        lines.push(sick); // orig: 0000:557C-5593
    }
    Ok(lines)
}

/// The word after the sick days (0000:550F-5577). Any other count keeps `text_scratch` (DS:46A2), which is not modelled: no stay
/// is longer than 30 days (`events.md` E20), so that arm is never reached.
fn day_form(days: u8) -> Option<MessageId> {
    match days {
        1 | 21 | 31 => Some(MessageId("str_0000_5206")),
        2..=4 | 22..=24 => Some(MessageId("str_0000_520e")),
        5..=20 | 25..=30 => Some(MessageId("str_0000_5217")),
        _ => None,
    }
}

/// One row of the table: `FormatMoney` of the bought and sold amounts without the money word, the result with it (0000:55EA-567B).
fn trade_row([bought, sold, result]: [Real48; 3]) -> Result<[Param; 3], Real48Error> {
    Ok([money(bought, false)?, money(sold, false)?, money(result, true)?])
}
