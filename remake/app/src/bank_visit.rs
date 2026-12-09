use crate::bankruptcy::{message_box, Ports};
use crate::line_read::{read_amount_from, read_int_in_range};
use crate::main_screen::{GameError, GameState};
use crate::ports::{wait_for_key, Key, Line, View};
use crate::trip_gates::{car_trouble_blocks, holiday_blocks, no_car_blocks, treatment_blocks};
use alloc::string::String;
use alloc::vec::Vec;
use domain::bank::{fill_credit_slot, lend, may_borrow, may_lend, pay_out_credit, raise_credit_rate, refuses_credit, term_end_month, Loan};
use domain::real48::{Real48, Real48Error};
use domain::real48_text::str_real;

const TEXT_MAX: u8 = 80;

enum Choice {
    Borrow,
    Lend,
    Leave,
}

pub fn bank_visit(g: &mut GameState, p: &mut Ports) -> Result<(), GameError> {
    show_table(g, p)?;
    if wait_for_key(p.input) == Key::Esc {
        return Ok(());
    }
    if !passes_gates(g, p)? {
        return Ok(());
    }
    match choose(p) {
        Choice::Borrow => take_credit(g, p)?,
        Choice::Lend => lend_money(g, p)?,
        Choice::Leave => {}
    }
    Ok(())
}

fn current(g: &GameState) -> usize {
    usize::from(g.turns.current) - 1
}

fn show_table(g: &GameState, p: &mut Ports) -> Result<(), Real48Error> {
    let a = &g.accounts[current(g)];
    let text = |balances: &[Real48]| balances.iter().map(|&x| str_real(x, 10, 0, TEXT_MAX)).collect::<Result<Vec<String>, _>>();
    p.presenter.show(View::BankTable { lent: text(&a.lent_balance)?, credit: text(&a.credit_balance)? });
    Ok(())
}

fn passes_gates(g: &mut GameState, p: &mut Ports) -> Result<bool, GameError> {
    if treatment_blocks(g, p) {
        return Ok(false);
    }
    let (date, weekday) = (g.calendar.date, g.calendar.weekday);
    let closed = if date.day_of_month == 1 {
        Some("str_0000_1e29")
    } else if weekday == 7 {
        Some("str_0000_1e50")
    } else {
        None
    };
    if let Some(text) = closed {
        message_box(p, Line::msg("str_0000_1e20"), Line::msg(text));
        return Ok(false);
    }
    if holiday_blocks(g, p) {
        return Ok(false);
    }
    if no_car_blocks(g, "str_0000_1e65", p) {
        return Ok(false);
    }
    Ok(!car_trouble_blocks(g, p)?)
}

fn choose(p: &mut Ports) -> Choice {
    loop {
        match message_box(p, Line::msg("str_0000_1e6b"), Line::msg("str_0000_1e75")) {
            Key::Esc => return Choice::Leave,
            Key::Char('1' | 'Y') => return Choice::Borrow,
            Key::Char('0' | 'N') => return Choice::Lend,
            _ => {}
        }
    }
}

fn take_credit(g: &mut GameState, p: &mut Ports) -> Result<(), GameError> {
    let i = current(g);
    let player = &g.start.players[i];
    if refuses_credit(player.rating, player.land, player.money) {
        message_box(p, Line::msg("str_0000_1ec1"), Line::msg("str_0000_1eca"));
        return Ok(());
    }
    let amount = loop {
        let Some(amount) = read_amount("str_0000_1efe", p) else { return Ok(()) };
        if may_borrow(g.start.players[i].money, amount)? {
            break amount;
        }
        p.presenter.show(View::Text(Line::msg("str_0000_1f1e")));
    };
    pay_out_credit(&mut g.accounts[i], &mut g.start.players[i].money, amount)?;
    let loan = Loan { amount, term_end: read_term(g.calendar.date.month, p), day_of_month: g.calendar.date.day_of_month };
    let rates = &mut g.start.rates;
    fill_credit_slot(&mut g.accounts[i], loan, rates.credit_percent)?;
    raise_credit_rate(&mut rates.credit_percent, &mut g.borrow_count, p.random);
    Ok(())
}

fn lend_money(g: &mut GameState, p: &mut Ports) -> Result<(), GameError> {
    let i = current(g);
    let amount = loop {
        let Some(amount) = read_amount("str_0000_1f2d", p) else { return Ok(()) };
        if may_lend(g.start.players[i].money, amount) {
            break amount;
        }
        message_box(p, Line::msg("str_0000_0000"), Line::msg("str_0000_0009"));
    };
    let loan = Loan { amount, term_end: read_term(g.calendar.date.month, p), day_of_month: g.calendar.date.day_of_month };
    lend(&mut g.accounts[i], &mut g.start.players[i].money, loan, g.start.rates.lent_percent)?;
    Ok(())
}

fn read_amount(prompt: &'static str, p: &mut Ports) -> Option<Real48> {
    p.presenter.show(View::Text(Line::msg(prompt)));
    let (min, max) = (Real48::from_regs(0x81, 0, 0), Real48::from_regs(0x37E1, 0x07D7, 0x218F));
    read_amount_from(min, max, p)
}

fn read_term(month: u16, p: &mut Ports) -> u16 {
    p.presenter.show(View::Text(Line::msg("str_0000_1d2d")));
    term_end_month(month, read_int_in_range(1, 11, p) as u16)
}
