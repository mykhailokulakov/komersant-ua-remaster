//! The casino (`U0DB6.Casino` 0DB6:34CC, `spec/casino.md`), which E34 calls: the window, the menu (C1, C2), the slot machine with
//! its bet and balance (C3 to C8), the roulette (C9 to C12) and leaving (C13).
use crate::bankruptcy::{message_box, money, Ports};
use crate::daily_events::is_yes;
use crate::line_read::{read_int_in_range, read_real_in_range};
use crate::main_screen::GameError;
use crate::ports::presenter::{BALANCE, COLOUR_ECHO, EVEN, ODD, PARITY_ECHO, SLOT_WIN};
use crate::ports::{command_key, wait_for_key, Key, Line, View};
use alloc::vec;
use core::cmp::Ordering;
use core::ops::ControlFlow;
use domain::casino::{
    bet_max, may_bet, next_ball, pay, payout, roulette_mult, roulette_seconds, roulette_steps, spin_seconds, Reels, RouletteBet, SpinPlan,
    Visit,
};
use domain::real48::Real48;

/// The state of the current player `p` that the casino reads and writes.
pub struct Gambler<'a> {
    /// `player_money[p]` (DS:44F8)
    pub money: &'a mut Real48,
    /// `play_time_origin` (DS:4552), seconds
    pub play_time_origin: &'a mut i32,
    /// DS:469E
    pub sound_on: bool,
}

/// C1, C2, C9 and C13. The window and menu are drawn and the tries drawn once. The menu reads keys through `command_key` (R36, so
/// `1` and `2` are F1 and F2) until Esc, F1 or F2 (set 0DB6:323B), then fills the window with `▓`. F1 opens the slot machine.
/// The roulette opens when `last_key` is F2 (0DB6:3A06): the menu's F2, or the raw key the slot machine left there, tested through
/// `command_key` so that `2` is F2 (R36). Otherwise, and after the roulette, the croupier asks «Вы уже уходите? [1 - Да]»: yes (`{'1','Y'}`, set 0DB6:34AC) leaves with the visit as it stands; any other key
/// goes back to the menu's key read (0DB6:3516), with no new window, menu or draw, so the `▓` stays. When the tries are spent,
/// the bouncer's box ends the visit at once, with no question (C3).
pub fn casino(g: &mut Gambler, p: &mut Ports) -> Result<Visit, GameError> {
    p.presenter.show(View::Casino); // orig: 0DB6:34DB-34FC
    let mut visit = Visit::enter(p.random);
    loop {
        let key = loop {
            let key = command_key(wait_for_key(p.input));
            if let Key::Esc | Key::F(1 | 2) = key {
                break key; // orig: 0DB6:351A-352F
            }
        };
        p.presenter.show(View::CasinoFill); // orig: 0DB6:3531-3535
        let mut last_key = key;
        if key == Key::F(1) {
            match slot_machine(g, &mut visit, p)? {
                ControlFlow::Break(()) => return Ok(visit), // orig: 0DB6:365E-3664
                ControlFlow::Continue(k) => last_key = k,
            }
        }
        if command_key(last_key) == Key::F(2) && roulette(g, &mut visit, p)?.is_break() {
            return Ok(visit); // orig: 0DB6:3A06, 0DB6:3CCE
        }
        if is_yes(message_box(p, Line::msg("str_0db6_348c"), Line::msg("str_0db6_3493"))) {
            return Ok(visit); // orig: 0DB6:3F8A-3FAE
        }
    }
}

/// C5: the window, the reels drawn, the balance, then bets until one of 0 (0DB6:39EB-3A01). The loop does not read `leave`, so
/// `ShowBalance`'s zero box does not end it (C4). `Break` when the tries ran out; else `Continue` with `last_key` (DS:1D0F) as
/// the slot machine leaves it, the raw key (C9): F1 from the menu, a result's key (0DB6:397C), a refused bet's box key
/// (0DB6:2E5B) or Esc after the zero box (0DB6:2FD0).
fn slot_machine(g: &mut Gambler, visit: &mut Visit, p: &mut Ports) -> Result<ControlFlow<(), Key>, GameError> {
    let mut last_key = Key::F(1);
    let mut lamp = 1; // orig: 0DB6:3542
    p.presenter.show(View::SlotMachine); // orig: 0DB6:3546-364F
    let mut reels = Reels::draw(p.random);
    p.presenter.show(View::Reels(reels.0)); // orig: 0DB6:3653
    if show_balance(g, p)? {
        last_key = Key::Esc; // orig: 0DB6:3657, 0DB6:2FD0
    }
    loop {
        let Some(bet) = ask_bet(g, visit, &mut last_key, p)? else {
            return Ok(ControlFlow::Break(())); // orig: 0DB6:365B-3664
        };
        if bet.cmp(Real48::ZERO) != Ordering::Greater {
            return Ok(ControlFlow::Continue(last_key)); // orig: 0DB6:3678-367F, 0DB6:39EB-3A01
        }
        spin(g, &mut reels, &mut lamp, p)?;
        last_key = result(g, reels, bet, p)?;
        if show_balance(g, p)? {
            last_key = Key::Esc; // orig: 0DB6:39E8, 0DB6:2FD0
        }
    }
}

/// C10 to C12: the board, then rounds until `leave` (0DB6:3F81). Each round shows the balance, reads the bet kind and its answer,
/// and unless leaving takes a bet and spins. Esc at the kind or an answer prompt sets `leave`, and so does the zero box, which
/// is shown at both balances of a round; a round whose `leave` was set by the box still reads a bet kind. A bet of 0 spins
/// nothing and the rounds go on. `Break` when `AskBet` found no tries left: the casino is left with no question (0DB6:3CCE).
fn roulette(g: &mut Gambler, visit: &mut Visit, p: &mut Ports) -> Result<ControlFlow<()>, GameError> {
    p.presenter.show(View::RouletteBoard); // orig: 0DB6:3A10-3AE5
    let mut leave = false; // orig: 0DB6:3A4F
    let mut ball = 35; // orig: 0DB6:3AEA
    loop {
        p.presenter.show(View::TextBackground(1)); // orig: 0DB6:3AEE-3AF1
        leave |= show_balance(g, p)?; // orig: 0DB6:3AF7
        p.presenter.show(View::RouletteAsk); // orig: 0DB6:3B0A-3B25
        match ask_bet_kind(p) {
            Some(kind) if !leave => {
                // the roulette ends in C13, whose box sets `last_key` again, so a refused bet's key is not kept
                let Some(bet) = ask_bet(g, visit, &mut Key::Esc, p)? else {
                    return Ok(ControlFlow::Break(())); // orig: 0DB6:3CCB-3CD4
                };
                if bet.cmp(Real48::ZERO) == Ordering::Greater {
                    spin_the_ball(g, kind, bet, &mut ball, p)?; // orig: 0DB6:3CD7-3CED
                }
            }
            Some(_) => {}
            None => leave = true,
        }
        leave |= show_balance(g, p)?; // orig: 0DB6:3F7D
        if leave {
            return Ok(ControlFlow::Continue(())); // orig: 0DB6:3F81-3F85
        }
    }
}

/// C11: the bet kind read through `command_key` (R36: `1`, `2`, `3` are F1 to F3) until Esc, F1, F2 or F3 (set 0DB6:33F4), then
/// its answer. `None` for Esc at the kind or at an answer.
fn ask_bet_kind(p: &mut Ports) -> Option<RouletteBet> {
    loop {
        match command_key(wait_for_key(p.input)) {
            Key::Esc => return None, // orig: 0DB6:3CB9-3CBD
            Key::F(1) => {
                p.presenter.show(View::RouletteEcho(COLOUR_ECHO)); // orig: 0DB6:3B49-3B60
                let c = ask_answer(p)?;
                p.presenter.show(View::RouletteColour { black: c == 1 }); // orig: 0DB6:3B7F-3BCC
                return Some(RouletteBet::Colour(c));
            }
            Key::F(2) => {
                p.presenter.show(View::RouletteEcho(PARITY_ECHO)); // orig: 0DB6:3BF4-3C0B
                let c = ask_answer(p)?;
                p.presenter.show(View::RouletteEcho(if c == 0 { EVEN } else { ODD })); // orig: 0DB6:3C36-3C76
                return Some(RouletteBet::Parity(c));
            }
            Key::F(3) => {
                p.presenter.show(View::RouletteNumberPrompt); // orig: 0DB6:3C8B-3CA0
                return Some(RouletteBet::Number(read_int_in_range(0, 35, p) as u8)); // orig: 0DB6:3CA5-3CB0
            }
            _ => {} // orig: 0DB6:3B28-3B3D
        }
    }
}

/// C11: the colour or parity answer, a raw key (the R36 addendum: these digits stay answers) until Esc, '0' or '1' (set
/// 0DB6:341D); `None` for Esc.
fn ask_answer(p: &mut Ports) -> Option<u8> {
    loop {
        match wait_for_key(p.input) {
            Key::Esc => return None,                                  // orig: 0DB6:3BD3-3BD7, 0DB6:3C7D-3C81
            Key::Char(c @ ('0' | '1')) => return Some(c as u8 - b'0'), // orig: 0DB6:3BDF-3BE7, 0DB6:3C2B-3C33
            _ => {}                                                   // orig: 0DB6:3B65-3B7A, 0DB6:3C10-3C25
        }
    }
}

/// C12: `Random(200) + 200` steps of the ball from where it stopped, each drawn with a tick (`Sound(100)` only if `sound_on`, then
/// `Delay(2)`, `NoSound`, `Delay(k div 2)`); the estimate taken off `play_time_origin` (CF1); the 2000 Hz tone for
/// `WaitSeconds(1)`, whatever `sound_on` is; then a win paid on top of the stake.
fn spin_the_ball(g: &mut Gambler, kind: RouletteBet, bet: Real48, ball: &mut u8, p: &mut Ports) -> Result<(), GameError> {
    let n = roulette_steps(p.random);
    for k in 1..=n {
        *ball = next_ball(*ball);
        p.presenter.show(View::RouletteCell(*ball)); // orig: 0DB6:3D3B
        if g.sound_on {
            p.speaker.sound(100); // orig: 0DB6:3D3E-3D49
        }
        p.clock.sleep(2); // orig: 0DB6:3D4E-3D52
        p.speaker.no_sound(); // orig: 0DB6:3D57
        p.clock.sleep(u32::from(k / 2)); // orig: 0DB6:3D5C-3D67
    }
    *g.play_time_origin -= roulette_seconds(n)?; // orig: 0DB6:3DD6 (CF1)
    p.speaker.sound(2000); // orig: 0DB6:3DE1-3DE5
    p.clock.sleep(1000); // orig: WaitSeconds(1) 0DB6:3DEA-3DEE
    *g.play_time_origin += 1;
    p.speaker.no_sound(); // orig: 0DB6:3DF1
    if let Some(mult) = roulette_mult(kind, *ball) {
        *g.money = pay(*g.money, bet, mult)?; // orig: 0DB6:3E17-3E5F, 0DB6:3E9E-3EE6, 0DB6:3F31-3F79
    }
    Ok(())
}

/// C3, `AskBet` (0DB6:2DA4): with no tries left the bouncer's box and `None`; else the prompt and the bet, read again after
/// «У Вас нет столько денег!» until `may_bet`; then the stake is taken and a try used. Each box's key goes to `last_key`.
fn ask_bet(g: &mut Gambler, visit: &mut Visit, last_key: &mut Key, p: &mut Ports) -> Result<Option<Real48>, GameError> {
    if visit.tries_left == 0 {
        *last_key = message_box(p, Line::msg("str_0db6_2d55"), Line::msg("str_0db6_2d5e")); // orig: 0DB6:2DB1-2DCC
        return Ok(None);
    }
    let bet = loop {
        p.presenter.show(View::BetPrompt); // orig: 0DB6:2DD7-2DF8
        let bet = read_real_in_range(Real48::ZERO, bet_max(), p); // orig: 0DB6:2E11
        if may_bet(*g.money, bet) {
            break bet; // orig: 0DB6:2E85-2E8A
        }
        *last_key = message_box(p, Line::msg("str_0db6_2d81"), Line::msg("str_0db6_2d8b")); // orig: 0DB6:2E46-2E5B
    };
    visit.stake(g.money, bet)?;
    Ok(Some(bet))
}

/// C4, `ShowBalance` (0DB6:2F29): the balance, and on exactly 0 the secretary's box. `true` when the box showed: the caller then
/// sets `last_key := Esc` and `leave := true` (0DB6:2FD0-2FD8); only the roulette reads `leave`, so the slot machine goes on.
fn show_balance(g: &Gambler, p: &mut Ports) -> Result<bool, GameError> {
    p.presenter.show(View::Balance(Line::of(BALANCE, vec![money(*g.money, true)?]))); // orig: 0DB6:2F3E-2F94
    let broke = g.money.cmp(Real48::ZERO) == Ordering::Equal;
    if broke {
        message_box(p, Line::msg("str_0db6_2efa"), Line::msg("str_0db6_2f04")); // orig: 0DB6:2FB8-2FCA
    }
    Ok(broke)
}

/// C6: the plan drawn, then each step's reels, `SpinAnimation` with its three `Random(7)`, `Random(14)` pairs, `DrawReels`, the
/// tick and the delays; then the estimate is added to `play_time_origin`, so the spin is not play time.
fn spin(g: &mut Gambler, reels: &mut Reels, lamp: &mut u8, p: &mut Ports) -> Result<(), GameError> {
    // `TextColor(4)` (0DB6:368D) is overwritten by `SpinAnimation` before anything is written
    p.presenter.show(View::TextBackground(0)); // orig: 0DB6:3685
    let plan = SpinPlan::draw(p.random);
    for k in 1..=plan.n {
        reels.step(k, plan);
        let previous = *lamp;
        *lamp = *lamp % 7 + 1; // orig: 0DB6:2B64-2B81
        let mut sparkle = || (p.random.random(7) as u8, p.random.random(14) as u8 + 2); // orig: 0DB6:2BD9-2C05
        let sparkles = [sparkle(), sparkle(), sparkle()];
        p.presenter.show(View::SpinLamps { lamp: *lamp, previous, sparkles }); // orig: 0DB6:373B
        p.presenter.show(View::Reels(reels.0)); // orig: 0DB6:373F
        if g.sound_on {
            p.speaker.sound(plan.n + 40 - k); // orig: 0DB6:3742-3753
        }
        p.clock.sleep(if k % 2 == 1 { 2 } else { 4 }); // orig: 0DB6:3758-376E
        p.speaker.no_sound(); // orig: 0DB6:3773
        p.clock.sleep(u32::from(k / 10 + 8)); // orig: 0DB6:3778-3786
        if k == plan.a {
            p.clock.sleep(25); // orig: 0DB6:378E-3797
        }
        if k == plan.b {
            p.clock.sleep(50); // orig: 0DB6:379F-37A8
        }
    }
    *g.play_time_origin += spin_seconds(plan.n)?; // orig: 0DB6:37F6-381C
    Ok(())
}

/// C7 and C8: the payout, «ВЫ ПРОИГРАЛИ!» with the siren or «ВАШ ВЫИГРЫШ : » with the tune, a key, then the pay. The key, raw,
/// is the result.
fn result(g: &mut Gambler, reels: Reels, bet: Real48, p: &mut Ports) -> Result<Key, GameError> {
    let mult = payout(reels); // orig: 0DB6:3821
    if mult.cmp(Real48::ZERO) == Ordering::Equal {
        p.presenter.show(View::SlotLoss); // orig: 0DB6:3833-384E
        if g.sound_on {
            siren(p);
        }
    } else {
        p.presenter.show(View::SlotWin(Line::of(SLOT_WIN, vec![money(bet.mul(mult)?, true)?]))); // orig: 0DB6:3897-38E6
        if g.sound_on {
            win_tune(p);
        }
    }
    let key = wait_for_key(p.input); // orig: 0DB6:397C
    p.speaker.no_sound(); // orig: 0DB6:3982
    *g.money = pay(*g.money, bet, mult)?;
    Ok(key)
}

/// The loss siren (0DB6:3851-388F): a sweep from 500 to 2500 Hz with no delay, 20 ms, off, 40 ms, until a key is waiting.
fn siren(p: &mut Ports) {
    loop {
        for hz in 500..=2500 {
            p.speaker.sound(hz); // orig: 0DB6:385D-386F
        }
        p.clock.sleep(20); // orig: 0DB6:3875
        p.speaker.no_sound(); // orig: 0DB6:387A
        p.clock.sleep(40); // orig: 0DB6:3883
        if p.input.key_pressed() {
            return; // orig: 0DB6:3888-388F
        }
    }
}

/// The win tune (0DB6:38F0-3976): six notes, each `n := n + n div 12` from 400, then a sweep down from the last to 400 Hz.
fn win_tune(p: &mut Ports) {
    let mut n: u16 = 400;
    for k in 1..=6 {
        n += n / 12;
        p.speaker.sound(n); // orig: 0DB6:3917
        p.clock.sleep(200 - k * 10); // orig: 0DB6:392C
        p.speaker.no_sound(); // orig: 0DB6:3931
        p.clock.sleep(40 - k * 2); // orig: 0DB6:3943
    }
    // the `n >= 400` test (0DB6:3951) always holds, as `n` only grew from 400
    for hz in (400..=n).rev() {
        p.speaker.sound(hz); // orig: 0DB6:3961
        p.clock.sleep(1); // orig: 0DB6:396A
    }
    p.speaker.no_sound(); // orig: 0DB6:3976
}
