use crate::bankruptcy::{message_box, money, Ports};
use crate::casino::Gambler;
use crate::line_read::read_amount_from;
use crate::main_screen::GameError;
use crate::ports::presenter::{HORSE_MISHAPS, HORSE_NAMES};
use crate::ports::{wait_for_key, Key, Line, MessageId, RaceLane, View};
use alloc::vec;
use alloc::vec::Vec;
use domain::calendar::elapsed_play_seconds;
use domain::casino::bet_max;
use domain::races::{bet_min, check_bet, field, stake, winnings, BetCheck, Lane, Race, Tick};
use domain::real48::Real48;
use domain::real48_text::str_real;

pub fn racetrack(g: &mut Gambler, p: &mut Ports) -> Result<(), GameError> {
    let lanes = field(p.random)?;
    let mut shown = Vec::new();
    for lane in &lanes {
        let odds = str_real(lane.odds, 1, 1, 80)?;
        shown.push(RaceLane { horse: name(lane), odds });
    }
    p.presenter.show(View::Racetrack { lanes: shown });
    let chosen = loop {
        match wait_for_key(p.input) {
            Key::Esc | Key::Char('0') => return Ok(()),
            Key::Char(d @ '1'..='4') => break d as u8 - b'0',
            _ => {}
        }
    };
    p.presenter.show(View::RaceChoice { horse: name(&lanes[usize::from(chosen - 1)]) });
    let Some(bet) = read_bet(*g.money, p) else { return Ok(()) };
    *g.money = stake(*g.money, bet)?;
    p.presenter.show(View::RaceTrack);
    let winner = run(g, &lanes, p)?;
    result(g, &lanes, chosen, winner, bet, p)
}

fn name(lane: &Lane) -> MessageId {
    HORSE_NAMES[usize::from(lane.horse) - 1]
}

fn read_bet(cash: Real48, p: &mut Ports) -> Option<Real48> {
    loop {
        p.presenter.show(View::RaceBetPrompt);
        let bet = read_amount_from(bet_min(), bet_max(), p)?;
        match check_bet(cash, bet) {
            BetCheck::Taken => return Some(bet),
            BetCheck::Short => {
                message_box(p, Line::msg("str_0db6_2180"), Line::msg("str_0db6_218a"));
            }
        }
    }
}

fn run(g: &mut Gambler, lanes: &[Lane; 4], p: &mut Ports) -> Result<Option<u8>, GameError> {
    if g.sound_on {
        p.speaker.sound(400);
    }
    p.clock.sleep(2000);
    *g.play_time_origin += 2;
    p.speaker.no_sound();
    let t0 = elapsed(g, p);
    let mut race = Race::start(lanes);
    loop {
        for lane in 1..=4 {
            let tick = race.tick(lane, p.random)?;
            show_tick(g, lane, name(&lanes[usize::from(lane - 1)]), tick, p);
            lane_tone(g, lane, p);
        }
        if race.over() {
            break;
        }
        p.input.flush();
    }
    *g.play_time_origin += elapsed(g, p) - t0;
    Ok(race.finished.then_some(race.winner))
}

fn elapsed(g: &Gambler, p: &Ports) -> i32 {
    elapsed_play_seconds(p.clock.now().second_of_day() as i32, *g.play_time_origin)
}

fn show_tick(g: &Gambler, lane: u8, horse: MessageId, tick: Tick, p: &mut Ports) {
    match tick {
        Tick::Ran { col, lap } => {
            p.presenter.show(View::RaceMarker { lane, col: col as u8 });
            if let Some(lap) = lap {
                p.presenter.show(View::RaceLap { lane, lap });
                if g.sound_on {
                    p.speaker.sound(u16::from(lap).wrapping_mul(1000));
                }
                p.clock.sleep(400);
                p.speaker.no_sound();
                p.presenter.show(View::RaceNextLap { horse });
            }
        }
        Tick::Mishap(m) => p.presenter.show(View::RaceMishap { horse, mishap: HORSE_MISHAPS[usize::from(m) - 1] }),
        Tick::Idle => {}
    }
}

fn lane_tone(g: &Gambler, lane: u8, p: &mut Ports) {
    if g.sound_on {
        p.speaker.sound(u16::from(lane) * 20);
    }
    p.clock.sleep(u32::from(lane));
    p.speaker.no_sound();
    p.clock.sleep(u32::from(lane) * 10);
}

fn result(g: &mut Gambler, lanes: &[Lane; 4], chosen: u8, winner: Option<u8>, bet: Real48, p: &mut Ports) -> Result<(), GameError> {
    if let Some(winner) = winner {
        p.presenter.show(View::RaceWinner { horse: name(&lanes[usize::from(winner) - 1]) });
    }
    let Some(winner) = winner.filter(|w| *w == chosen) else {
        message_box(p, Line::msg("str_0db6_2248"), Line::msg("str_0db6_224d"));
        return Ok(());
    };
    let win = winnings(lanes[usize::from(winner) - 1].odds, bet)?;
    message_box(p, Line::msg("str_0db6_222f"), Line::with("str_0db6_223b", vec![money(win, true)?]));
    *g.money = g.money.add(win)?;
    Ok(())
}
