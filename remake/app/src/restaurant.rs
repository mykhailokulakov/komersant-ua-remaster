use crate::bankruptcy::{message_box, money, Outcome, Ports};
use crate::daily_events::{is_yes, Stop};
use crate::main_screen::{current, go_bankrupt, GameError, GameState};
use crate::ports::{Line, View};
use crate::sound::{play_music_step, play_tune, Music, Step};
use alloc::vec;
use core::cmp::Ordering;
use core::ops::{ControlFlow, RangeInclusive};
use domain::real48::Real48;
use domain::restaurant::{bill, buy, gift, offer, shift};
use domain::rolls::range1;

const APOLOGIES: [&str; 4] = ["ds_1c0c", "ds_1c1e", "ds_1c30", "ds_1c42"];
const WAITER: &str = "str_05d0_0200";

pub(crate) fn wait_seconds(g: &mut GameState, p: &mut Ports, n: u8) {
    p.clock.sleep(1000 * u32::from(n));
    g.calendar.play_time_origin += i32::from(n);
}

pub fn restaurant_visit(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    g.events.restaurant_visits[i] = g.events.restaurant_visits[i].wrapping_add(1);
    if let Some(m) = g.music.as_mut() {
        m.colour_phase = 0;
    }
    let bc = g.start.players[i].rating;
    if g.calendar.party_pending {
        let amount = gift(bc, g.calendar.year_number, &mut g.start.players[i].money, p.random)?;
        message_box(p, Line::msg("str_05d0_01a9"), Line::with("str_05d0_01b0", vec![money(amount, true)?]));
        wait_seconds(g, p, 1);
        message_box(p, Line::msg("str_05d0_01c8"), Line::msg("str_05d0_01d3"));
    }
    if g.music.is_some() {
        p.presenter.show(View::ColorMusic);
    }
    let mut sum = block(g, p, 60, 3..=6);
    let stranger = p.random.random_real().cmp(Real48::from_regs(0x9A7F, 0x9999, 0x1999)) == Ordering::Less;
    if stranger && !g.events.stolen_oil_flag[i] {
        g.events.stolen_oil_timer[i] = 0;
        g.events.court_timer[i] = 0;
        message_box(p, Line::msg(WAITER), Line::msg("str_05d0_0209"));
        sum += block(g, p, 40, 2..=4);
        let o = offer(bc, g.start.market.oil_price, g.start.players[i].money, p.random)?;
        g.events.stolen_oil_flag[i] = o.stolen;
        g.events.oil_offer_price = o.price;
        g.events.oil_offer_barrels[i] = o.barrels;
        let title = APOLOGIES[usize::from(range1(p.random, 4)) - 1];
        let text = Line::with("str_05d0_0241", vec![money(o.barrels, false)?]).then(Line::with("str_05d0_0255", vec![money(o.price, true)?]));
        message_box(p, Line::msg(title), text);
        sum += block(g, p, 20, 1..=2);
        if is_yes(message_box(p, Line::msg("str_05d0_0267"), Line::msg("str_05d0_0274"))) {
            let player = &mut g.start.players[i];
            g.events.oil_deal_cost = buy(&o, &mut g.events.stolen_oil_timer[i], &mut player.oil, &mut player.money, p.random)?;
        }
        sum += block(g, p, 20, 3..=3);
        g.calendar.play_time_origin += shift(sum);
    }
    let festive = g.calendar.party_pending || g.calendar.anniversary_on;
    let amount = bill(bc, festive, &mut g.start.players[i].money, p.random)?;
    message_box(p, Line::msg(WAITER), Line::with("str_05d0_02ab", vec![money(amount, true)?]));
    if g.music.is_some() {
        p.presenter.show(View::TextBackground(1));
    }
    let mut flow = ControlFlow::Continue(());
    if g.start.players[i].money.cmp(Real48::ZERO) == Ordering::Less {
        message_box(p, Line::msg(WAITER), Line::msg("str_05d0_02bd"));
        if go_bankrupt(g, p)? == Outcome::GameOver {
            flow = ControlFlow::Break(Stop::Game);
        }
    }
    g.calendar.party_pending = false;
    Ok(flow)
}

fn block(g: &mut GameState, p: &mut Ports, notes: u8, octaves: RangeInclusive<u8>) -> u8 {
    let roll = range1(p.random, 3) as u8;
    music_block(p, g.music.as_mut(), g.sound_on, roll * notes, octaves);
    roll
}

fn jingle(o: u8) -> [Step; 10] {
    [
        Step::Note(o, 1, 2),
        Step::Note(o, 5, 2),
        Step::Note(o, 8, 4),
        Step::Note(o + 1, 1, 8),
        Step::Pause(100),
        Step::Note(o + 1, 8, 2),
        Step::Note(o + 1, 5, 2),
        Step::Note(o + 1, 1, 4),
        Step::Pause(100),
        Step::Note(o + 1, 1, 8),
    ]
}

pub fn music_block(p: &mut Ports, music: Option<&mut Music>, sound_on: bool, notes: u8, octaves: RangeInclusive<u8>) {
    match music {
        Some(m) => (0..notes).for_each(|_| play_music_step(p, m, sound_on, true)),
        None => octaves.for_each(|o| play_tune(p, &jingle(o))),
    }
}
