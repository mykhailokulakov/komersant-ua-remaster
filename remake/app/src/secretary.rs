use crate::bankruptcy::{money, Ports};
use crate::main_screen::{current, GameError, GameState};
use crate::ports::{wait_for_key, Line, MessageId, Param, View};
use alloc::vec;
use alloc::vec::Vec;
use domain::real48::{Real48, Real48Error};
use domain::real48_text::str_real;

const TEXT_MAX: u8 = 80;

pub fn secretary_report(g: &GameState, p: &mut Ports) -> Result<(), GameError> {
    let t = &g.exchange.totals[current(g)];
    let oil = trade_row([t.oil_bought, t.oil_sold, t.oil_result])?;
    let land = trade_row([t.land_bought, t.land_sold, t.land_result])?;
    let view = View::Secretary { reminders: reminders(g)?, oil, land };
    p.presenter.show(view);
    wait_for_key(p.input);
    Ok(())
}

fn reminders(g: &GameState) -> Result<Vec<Line>, Real48Error> {
    let i = current(g);
    let month = g.calendar.date.month;
    let slot = usize::from(month) - 1;
    let mut heating = Line::msg("str_0000_50e7");
    if matches!(month, 1..=3 | 10..=12) {
        heating = heating.then(Line::msg("str_0000_510b"));
    }
    let oil_text = Param::Text(str_real(g.start.oil_usage, 3, 0, TEXT_MAX)?);
    let mut lines = vec![
        heating.then(Line::msg("str_0000_511d")),
        Line::with("str_0000_5144", vec![oil_text]).then(Line::msg("str_0000_5151")),
    ];
    let accounts = &g.accounts[i];
    for (day, id) in [(accounts.lent_due_day[slot], "str_0000_515f"), (accounts.credit_due_day[slot], "str_0000_5182")] {
        if day > 0 {
            lines.push(Line::with(id, vec![Param::Int(i64::from(day))]).then(Line::msg("str_0000_517a")));
        }
    }
    if g.events.court_case_pending[i] {
        lines.push(Line::msg("str_0000_519c"));
    }
    let birthday = g.start.players[i].birthday;
    let date = Param::Text(alloc::format!("{}-{}", birthday.day, birthday.month));
    lines.push(Line::with("str_0000_51c7", vec![date]));
    let days = g.calendar.hospital_days_left[i];
    if days > 0 {
        let mut sick = Line::with("str_0000_51da", vec![Param::Int(i64::from(days))]);
        if let Some(form) = day_form(days) {
            sick = sick.then(Line::of(form, vec![]));
        }
        lines.push(sick);
    }
    Ok(lines)
}

fn day_form(days: u8) -> Option<MessageId> {
    match days {
        1 | 21 | 31 => Some(MessageId("str_0000_5206")),
        2..=4 | 22..=24 => Some(MessageId("str_0000_520e")),
        5..=20 | 25..=30 => Some(MessageId("str_0000_5217")),
        _ => None,
    }
}

fn trade_row([bought, sold, result]: [Real48; 3]) -> Result<[Param; 3], Real48Error> {
    Ok([money(bought, false)?, money(sold, false)?, money(result, true)?])
}
