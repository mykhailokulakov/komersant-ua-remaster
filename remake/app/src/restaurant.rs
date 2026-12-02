//! The restaurant (`spec/restaurant.md`): the visit `RestaurantVisit` (05D0:02E6, R2 to R7) and its music (R4), a block of
//! `COMCASE.CMR` notes with their Color Music spots, or `PlayJingle` when the file is not open. Its money rules are
//! `domain::restaurant`; its callers are the daily events E4, E5 and E25 (and the bride, `mafia.md` M6).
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

/// `apology_phrase[1..4]` (DS:1C0C, 18 bytes apart), the stranger's box titles.
const APOLOGIES: [&str; 4] = ["ds_1c0c", "ds_1c1e", "ds_1c30", "ds_1c42"];
const WAITER: &str = "str_05d0_0200";

/// `WaitSeconds(n)` (0DB6:1919, `turn-calendar.md` rule 22): `Delay(n * 1000)`, then `play_time_origin += n`.
pub(crate) fn wait_seconds(g: &mut GameState, p: &mut Ports, n: u8) {
    p.clock.sleep(1000 * u32::from(n));
    g.calendar.play_time_origin += i32::from(n);
}

/// `RestaurantVisit` for the current player (R2 to R7). `Break(Stop::Game)` when the bill's bankruptcy ended the game; otherwise
/// the caller goes on. A player who leaves in that bankruptcy leaves the chain to the next player, as `DS:4695` is read again.
pub fn restaurant_visit(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let i = current(g);
    g.events.restaurant_visits[i] = g.events.restaurant_visits[i].wrapping_add(1); // orig: 05D0:02FC
    if let Some(m) = g.music.as_mut() {
        m.colour_phase = 0; // orig: 05D0:0305
    }
    let bc = g.start.players[i].rating;
    if g.calendar.party_pending {
        let amount = gift(bc, g.calendar.year_number, &mut g.start.players[i].money, p.random)?; // orig: 05D0:030A-036C
        message_box(p, Line::msg("str_05d0_01a9"), Line::with("str_05d0_01b0", vec![money(amount, true)?])); // orig: 05D0:036F-03A3
        wait_seconds(g, p, 1); // orig: 05D0:03AB
        message_box(p, Line::msg("str_05d0_01c8"), Line::msg("str_05d0_01d3")); // orig: 05D0:03B3-03BD
    }
    if g.music.is_some() {
        p.presenter.show(View::ColorMusic); // orig: 05D0:03C5-03DD
    }
    let mut sum = block(g, p, 60, 3..=6); // orig: 05D0:03E2-043E
    let stranger = p.random.random_real().cmp(Real48::from_regs(0x9A7F, 0x9999, 0x1999)) == Ordering::Less; // 0.3, orig: 05D0:0440-0453
    if stranger && !g.events.stolen_oil_flag[i] {
        g.events.stolen_oil_timer[i] = 0; // orig: 05D0:0474
        g.events.court_timer[i] = 0; // orig: 05D0:0483
        message_box(p, Line::msg(WAITER), Line::msg("str_05d0_0209"));
        sum += block(g, p, 40, 2..=4); // orig: 05D0:0499-0500
        let o = offer(bc, g.start.market.oil_price, g.start.players[i].money, p.random)?; // orig: 05D0:0502-0747
        g.events.stolen_oil_flag[i] = o.stolen;
        g.events.oil_offer_price = o.price;
        g.events.oil_offer_barrels[i] = o.barrels;
        let title = APOLOGIES[usize::from(range1(p.random, 4)) - 1]; // orig: 05D0:074D-0762
        let text = Line::with("str_05d0_0241", vec![money(o.barrels, false)?]).then(Line::with("str_05d0_0255", vec![money(o.price, true)?]));
        message_box(p, Line::msg(title), text); // orig: 05D0:076A-07D0
        sum += block(g, p, 20, 1..=2); // orig: 05D0:07D3-083A
        if is_yes(message_box(p, Line::msg("str_05d0_0267"), Line::msg("str_05d0_0274"))) {
            // orig: 05D0:083C-085C
            let player = &mut g.start.players[i];
            g.events.oil_deal_cost = buy(&o, &mut g.events.stolen_oil_timer[i], &mut player.oil, &mut player.money, p.random)?; // orig: 05D0:0861-096D
        }
        sum += block(g, p, 20, 3..=3); // orig: 05D0:0971-09D8
        g.calendar.play_time_origin += shift(sum); // orig: 05D0:09DA-09F6
    }
    let festive = g.calendar.party_pending || g.calendar.anniversary_on; // orig: 05D0:0A85-0A91
    let amount = bill(bc, festive, &mut g.start.players[i].money, p.random)?; // orig: 05D0:09FA-0B33
    message_box(p, Line::msg(WAITER), Line::with("str_05d0_02ab", vec![money(amount, true)?])); // orig: 05D0:0B37-0B6B
    if g.music.is_some() {
        p.presenter.show(View::TextBackground(1)); // orig: 05D0:0B73-0B7D
    }
    let mut flow = ControlFlow::Continue(());
    if g.start.players[i].money.cmp(Real48::ZERO) == Ordering::Less {
        message_box(p, Line::msg(WAITER), Line::msg("str_05d0_02bd")); // orig: 05D0:0BAA-0BB9
        if go_bankrupt(g, p)? == Outcome::GameOver {
            flow = ControlFlow::Break(Stop::Game); // orig: 05D0:0BBC
        }
    }
    g.calendar.party_pending = false; // orig: 05D0:0BC1
    Ok(flow)
}

/// One music block of R4: `roll := Roll(3)`, then `roll * notes` notes, or the jingle for `octaves` with no file. Returns the roll.
fn block(g: &mut GameState, p: &mut Ports, notes: u8, octaves: RangeInclusive<u8>) -> u8 {
    let roll = range1(p.random, 3) as u8;
    music_block(p, g.music.as_mut(), g.sound_on, roll * notes, octaves);
    roll
}

/// `PlayJingle(o)` (05D0:0100-01A6): eight `PlayNote`s and two `Delay(100)`.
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

/// One block of R4: `notes` music steps in the restaurant (`DS:469C` is 1) when the file is open, otherwise `PlayJingle`
/// for each of `octaves`. `PlayNote` does not test `sound_on` (0DB6:194F), so the jingle sounds with the sound off (R18).
pub fn music_block(p: &mut Ports, music: Option<&mut Music>, sound_on: bool, notes: u8, octaves: RangeInclusive<u8>) {
    match music {
        Some(m) => (0..notes).for_each(|_| play_music_step(p, m, sound_on, true)), // orig: 05D0:03FA-0422
        None => octaves.for_each(|o| play_tune(p, &jingle(o))), // orig: 05D0:0426-043E
    }
}
