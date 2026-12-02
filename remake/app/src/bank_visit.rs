//! UC8: the bank visit, `BankVisit` (0000:1F4C), which the main loop calls on F1 (`spec/bank.md` rules 1 to 12; turn-calendar
//! rule 10; `car.md` C3, C4). A box is a `View::MessageBox` and ends with the key it reads. Amounts are read by
//! `line_read::read_real_in_range` (`ReadRealInRange`, 0DB6:02D8) and the term by `line_read::read_int_in_range`
//! (`ReadIntInRange`, 0DB6:00E9).
use crate::bankruptcy::{message_box, Ports};
use crate::line_read::{read_int_in_range, read_real_in_range};
use crate::main_screen::{GameError, GameState};
use crate::ports::{wait_for_key, Key, Line, View};
use crate::trip_gates::{car_trouble_blocks, holiday_blocks, no_car_blocks, treatment_blocks};
use alloc::string::String;
use alloc::vec::Vec;
use domain::bank::{fill_credit_slot, lend, may_borrow, may_lend, pay_out_credit, raise_credit_rate, refuses_credit, term_end_month, Loan};
use domain::real48::{Real48, Real48Error};
use domain::real48_text::str_real;

/// The local string of `WriteReal`.
const TEXT_MAX: u8 = 80;

enum Choice {
    Borrow,
    Lend,
    Leave,
}

/// `BankVisit` for the current player. It takes no game time; the main loop goes on with the tick.
pub fn bank_visit(g: &mut GameState, p: &mut Ports) -> Result<(), GameError> {
    show_table(g, p)?;
    if wait_for_key(p.input) == Key::Esc {
        return Ok(()); // orig: 0000:21E2-21F1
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

/// Rule 2: the window with the months 1 to 6 as its header, the `+` rows (money lent) and the `-` rows (credit) for months 1 to 6
/// and 7 to 12, each balance as `Write(x:10:0)`, then the underline (0000:1F5A-21DD).
fn show_table(g: &GameState, p: &mut Ports) -> Result<(), Real48Error> {
    let a = &g.accounts[current(g)];
    let text = |balances: &[Real48]| balances.iter().map(|&x| str_real(x, 10, 0, TEXT_MAX)).collect::<Result<Vec<String>, _>>();
    p.presenter.show(View::BankTable { lent: text(&a.lent_balance)?, credit: text(&a.credit_balance)? });
    Ok(())
}

/// Rule 3: the gates in the listing's order; each that applies shows its box and ends the visit.
fn passes_gates(g: &mut GameState, p: &mut Ports) -> Result<bool, GameError> {
    if treatment_blocks(g, p) {
        return Ok(false); // orig: 0000:21F4-2205
    }
    let (date, weekday) = (g.calendar.date, g.calendar.weekday);
    let closed = if date.day_of_month == 1 {
        Some("str_0000_1e29") // orig: 0000:2208-2221
    } else if weekday == 7 {
        Some("str_0000_1e50") // orig: 0000:2224-223D
    } else {
        None
    };
    if let Some(text) = closed {
        message_box(p, Line::msg("str_0000_1e20"), Line::msg(text));
        return Ok(false);
    }
    if holiday_blocks(g, p) {
        return Ok(false); // orig: 0000:2240-2247
    }
    if no_car_blocks(g, "str_0000_1e65", p) {
        return Ok(false); // orig: 0000:224A-2260
    }
    Ok(!car_trouble_blocks(g, p)?) // orig: 0000:2263-22C4
}

/// Rule 4: the box repeats until its key is Esc, `1` or `0`; uppercase `Y` counts as `1` and uppercase `N` as `0`.
fn choose(p: &mut Ports) -> Choice {
    loop {
        match message_box(p, Line::msg("str_0000_1e6b"), Line::msg("str_0000_1e75")) {
            Key::Esc => return Choice::Leave,                // orig: 0000:2304-230B
            Key::Char('1' | 'Y') => return Choice::Borrow,   // orig: 0000:22DC-22E3, 230E-2313
            Key::Char('0' | 'N') => return Choice::Lend,     // orig: 0000:22E8-22EF, 2623-2625
            _ => {}                                          // orig: 0000:22F4-2302
        }
    }
}

/// Rules 5 to 10.
fn take_credit(g: &mut GameState, p: &mut Ports) -> Result<(), GameError> {
    let i = current(g);
    let player = &g.start.players[i];
    if refuses_credit(player.rating, player.land, player.money) {
        message_box(p, Line::msg("str_0000_1ec1"), Line::msg("str_0000_1eca")); // orig: 0000:2385-2397
        return Ok(());
    }
    let amount = loop {
        let amount = read_amount("str_0000_1efe", p); // orig: 0000:239A-23E8
        if may_borrow(g.start.players[i].money, amount)? {
            break amount;
        }
        p.presenter.show(View::Text(Line::msg("str_0000_1f1e"))); // orig: 0000:2435-244C
    };
    pay_out_credit(&mut g.accounts[i], &mut g.start.players[i].money, amount)?; // orig: 0000:245A-24F0
    let loan = Loan { amount, term_end: read_term(g.calendar.date.month, p), day_of_month: g.calendar.date.day_of_month };
    let rates = &mut g.start.rates;
    fill_credit_slot(&mut g.accounts[i], loan, rates.credit_percent)?; // orig: 0000:24F8-25D9
    raise_credit_rate(&mut rates.credit_percent, &mut g.borrow_count, p.random); // orig: 0000:25DD-261C
    Ok(())
}

/// Rules 11 and 12.
fn lend_money(g: &mut GameState, p: &mut Ports) -> Result<(), GameError> {
    let i = current(g);
    let amount = loop {
        let amount = read_amount("str_0000_1f2d", p); // orig: 0000:262A-2678
        if may_lend(g.start.players[i].money, amount) {
            break amount;
        }
        message_box(p, Line::msg("str_0000_0000"), Line::msg("str_0000_0009")); // NotEnoughMoney, orig: 0000:26B9
    };
    let loan = Loan { amount, term_end: read_term(g.calendar.date.month, p), day_of_month: g.calendar.date.day_of_month };
    lend(&mut g.accounts[i], &mut g.start.players[i].money, loan, g.start.rates.lent_percent)?; // orig: 0000:26C9-2844
    Ok(())
}

/// The prompt, then `ReadRealInRange(1.0, 1.0E29)` (`read_real_in_range`).
fn read_amount(prompt: &'static str, p: &mut Ports) -> Real48 {
    p.presenter.show(View::Text(Line::msg(prompt)));
    let (min, max) = (Real48::from_regs(0x81, 0, 0), Real48::from_regs(0x37E1, 0x07D7, 0x218F)); // 1.0, 1.0E29
    read_real_in_range(min, max, p)
}

/// Rule 8, `AskLoanTerm`: the prompt, then `ReadIntInRange(1, 11)` (`read_int_in_range`; `65537` is a term of 1 month, R18).
fn read_term(month: u16, p: &mut Ports) -> u16 {
    p.presenter.show(View::Text(Line::msg("str_0000_1d2d"))); // orig: 0000:1D55-1D7C
    term_end_month(month, read_int_in_range(1, 11, p) as u16) // orig: 0000:1D8E-1DBD
}
