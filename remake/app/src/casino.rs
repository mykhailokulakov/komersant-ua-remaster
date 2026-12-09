use crate::bankruptcy::{message_box, money, Ports};
use crate::daily_events::is_yes;
use crate::line_read::{read_amount_from, read_int_in_range};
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

pub struct Gambler<'a> {
    pub money: &'a mut Real48,
    pub play_time_origin: &'a mut i32,
    pub sound_on: bool,
}

pub fn casino(g: &mut Gambler, p: &mut Ports) -> Result<Visit, GameError> {
    p.presenter.show(View::Casino);
    let mut visit = Visit::enter(p.random);
    loop {
        let key = loop {
            let key = command_key(wait_for_key(p.input));
            if let Key::Esc | Key::F(1 | 2) = key {
                break key;
            }
        };
        p.presenter.show(View::CasinoFill);
        let mut last_key = key;
        if key == Key::F(1) {
            match slot_machine(g, &mut visit, p)? {
                ControlFlow::Break(()) => return Ok(visit),
                ControlFlow::Continue(k) => last_key = k,
            }
        }
        if command_key(last_key) == Key::F(2) && roulette(g, &mut visit, p)?.is_break() {
            return Ok(visit);
        }
        if is_yes(message_box(p, Line::msg("str_0db6_348c"), Line::msg("str_0db6_3493"))) {
            return Ok(visit);
        }
    }
}

fn slot_machine(g: &mut Gambler, visit: &mut Visit, p: &mut Ports) -> Result<ControlFlow<(), Key>, GameError> {
    let mut last_key = Key::F(1);
    let mut lamp = 1;
    p.presenter.show(View::SlotMachine);
    let mut reels = Reels::draw(p.random);
    p.presenter.show(View::Reels(reels.0));
    if show_balance(g, p)? {
        last_key = Key::Esc;
    }
    loop {
        let Some(bet) = ask_bet(g, visit, &mut last_key, p)? else {
            return Ok(ControlFlow::Break(()));
        };
        if bet.cmp(Real48::ZERO) != Ordering::Greater {
            return Ok(ControlFlow::Continue(last_key));
        }
        spin(g, &mut reels, &mut lamp, p)?;
        last_key = result(g, reels, bet, p)?;
        if show_balance(g, p)? {
            last_key = Key::Esc;
        }
    }
}

fn roulette(g: &mut Gambler, visit: &mut Visit, p: &mut Ports) -> Result<ControlFlow<()>, GameError> {
    p.presenter.show(View::RouletteBoard);
    let mut leave = false;
    let mut ball = 35;
    loop {
        p.presenter.show(View::TextBackground(1));
        leave |= show_balance(g, p)?;
        p.presenter.show(View::RouletteAsk);
        match ask_bet_kind(p) {
            Some(kind) if !leave => {
                let Some(bet) = ask_bet(g, visit, &mut Key::Esc, p)? else {
                    return Ok(ControlFlow::Break(()));
                };
                if bet.cmp(Real48::ZERO) == Ordering::Greater {
                    spin_the_ball(g, kind, bet, &mut ball, p)?;
                }
            }
            Some(_) => {}
            None => leave = true,
        }
        leave |= show_balance(g, p)?;
        if leave {
            return Ok(ControlFlow::Continue(()));
        }
    }
}

fn ask_bet_kind(p: &mut Ports) -> Option<RouletteBet> {
    loop {
        match command_key(wait_for_key(p.input)) {
            Key::Esc => return None,
            Key::F(1) => {
                p.presenter.show(View::RouletteEcho(COLOUR_ECHO));
                let c = ask_answer(p)?;
                p.presenter.show(View::RouletteColour { black: c == 1 });
                return Some(RouletteBet::Colour(c));
            }
            Key::F(2) => {
                p.presenter.show(View::RouletteEcho(PARITY_ECHO));
                let c = ask_answer(p)?;
                p.presenter.show(View::RouletteEcho(if c == 0 { EVEN } else { ODD }));
                return Some(RouletteBet::Parity(c));
            }
            Key::F(3) => {
                p.presenter.show(View::RouletteNumberPrompt);
                return Some(RouletteBet::Number(read_int_in_range(0, 35, p) as u8));
            }
            _ => {}
        }
    }
}

fn ask_answer(p: &mut Ports) -> Option<u8> {
    loop {
        match wait_for_key(p.input) {
            Key::Esc => return None,
            Key::Char(c @ ('0' | '1')) => return Some(c as u8 - b'0'),
            _ => {}
        }
    }
}

fn spin_the_ball(g: &mut Gambler, kind: RouletteBet, bet: Real48, ball: &mut u8, p: &mut Ports) -> Result<(), GameError> {
    let n = roulette_steps(p.random);
    for k in 1..=n {
        *ball = next_ball(*ball);
        p.presenter.show(View::RouletteCell(*ball));
        if g.sound_on {
            p.speaker.sound(100);
        }
        p.clock.sleep(2);
        p.speaker.no_sound();
        p.clock.sleep(u32::from(k / 2));
    }
    *g.play_time_origin += roulette_seconds(n)?;
    p.speaker.sound(2000);
    p.clock.sleep(1000);
    *g.play_time_origin += 1;
    p.speaker.no_sound();
    if let Some(mult) = roulette_mult(kind, *ball) {
        *g.money = pay(*g.money, bet, mult)?;
    }
    Ok(())
}

fn ask_bet(g: &mut Gambler, visit: &mut Visit, last_key: &mut Key, p: &mut Ports) -> Result<Option<Real48>, GameError> {
    if visit.tries_left == 0 {
        *last_key = message_box(p, Line::msg("str_0db6_2d55"), Line::msg("str_0db6_2d5e"));
        return Ok(None);
    }
    let bet = loop {
        p.presenter.show(View::BetPrompt);
        let Some(bet) = read_amount_from(Real48::ZERO, bet_max(), p) else {
            return Ok(Some(Real48::ZERO));
        };
        if may_bet(*g.money, bet) {
            break bet;
        }
        *last_key = message_box(p, Line::msg("str_0db6_2d81"), Line::msg("str_0db6_2d8b"));
    };
    visit.stake(g.money, bet)?;
    Ok(Some(bet))
}

fn show_balance(g: &Gambler, p: &mut Ports) -> Result<bool, GameError> {
    p.presenter.show(View::Balance(Line::of(BALANCE, vec![money(*g.money, true)?])));
    let broke = g.money.cmp(Real48::ZERO) == Ordering::Equal;
    if broke {
        message_box(p, Line::msg("str_0db6_2efa"), Line::msg("str_0db6_2f04"));
    }
    Ok(broke)
}

fn spin(g: &mut Gambler, reels: &mut Reels, lamp: &mut u8, p: &mut Ports) -> Result<(), GameError> {
    p.presenter.show(View::TextBackground(0));
    let plan = SpinPlan::draw(p.random);
    for k in 1..=plan.n {
        reels.step(k, plan);
        let previous = *lamp;
        *lamp = *lamp % 7 + 1;
        let mut sparkle = || (p.random.random(7) as u8, p.random.random(14) as u8 + 2);
        let sparkles = [sparkle(), sparkle(), sparkle()];
        p.presenter.show(View::SpinLamps { lamp: *lamp, previous, sparkles });
        p.presenter.show(View::Reels(reels.0));
        if g.sound_on {
            p.speaker.sound(plan.n + 40 - k);
        }
        p.clock.sleep(if k % 2 == 1 { 2 } else { 4 });
        p.speaker.no_sound();
        p.clock.sleep(u32::from(k / 10 + 8));
        if k == plan.a {
            p.clock.sleep(25);
        }
        if k == plan.b {
            p.clock.sleep(50);
        }
    }
    *g.play_time_origin += spin_seconds(plan.n)?;
    Ok(())
}

fn result(g: &mut Gambler, reels: Reels, bet: Real48, p: &mut Ports) -> Result<Key, GameError> {
    let mult = payout(reels);
    if mult.cmp(Real48::ZERO) == Ordering::Equal {
        p.presenter.show(View::SlotLoss);
        if g.sound_on {
            siren(p);
        }
    } else {
        p.presenter.show(View::SlotWin(Line::of(SLOT_WIN, vec![money(bet.mul(mult)?, true)?])));
        if g.sound_on {
            win_tune(p);
        }
    }
    let key = wait_for_key(p.input);
    p.speaker.no_sound();
    *g.money = pay(*g.money, bet, mult)?;
    Ok(key)
}

fn siren(p: &mut Ports) {
    loop {
        for hz in 500..=2500 {
            p.speaker.sound(hz);
        }
        p.clock.sleep(20);
        p.speaker.no_sound();
        p.clock.sleep(40);
        if p.input.key_pressed() {
            return;
        }
    }
}

fn win_tune(p: &mut Ports) {
    let mut n: u16 = 400;
    for k in 1..=6 {
        n += n / 12;
        p.speaker.sound(n);
        p.clock.sleep(200 - k * 10);
        p.speaker.no_sound();
        p.clock.sleep(40 - k * 2);
    }
    for hz in (400..=n).rev() {
        p.speaker.sound(hz);
        p.clock.sleep(1);
    }
    p.speaker.no_sound();
}
