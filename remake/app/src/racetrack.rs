//! The racetrack (`U0DB6.Racetrack` 0DB6:225B, `spec/races.md`), which E34 calls: the field (RC1), the choice (RC2), the bet
//! (RC3), the race with its tones (RC4 to RC7) and the result (RC8).
use crate::bankruptcy::{message_box, money, Ports};
use crate::casino::Gambler;
use crate::line_read::read_real_in_range;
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

/// RC1 to RC8. The field is drawn, then keys other than Esc and `0` to `4` are ignored (set 0DB6:2123). Esc or `0` leaves at no
/// cost (set 0DB6:2143, `jmp 0DB6:2A85`); `1` to `4` picks a lane, and the bet, the race and the result follow.
pub fn racetrack(g: &mut Gambler, p: &mut Ports) -> Result<(), GameError> {
    let lanes = field(p.random)?;
    let mut shown = Vec::new();
    for lane in &lanes {
        let odds = str_real(lane.odds, 1, 1, 80)?; // orig: 0DB6:2404
        shown.push(RaceLane { horse: name(lane), odds });
    }
    p.presenter.show(View::Racetrack { lanes: shown });
    let chosen = loop {
        match wait_for_key(p.input) {
            Key::Esc | Key::Char('0') => return Ok(()), // orig: 0DB6:2474-249A
            Key::Char(d @ '1'..='4') => break d as u8 - b'0',
            _ => {}
        }
    };
    p.presenter.show(View::RaceChoice { horse: name(&lanes[usize::from(chosen - 1)]) }); // orig: 0DB6:24A2-24FF
    let bet = read_bet(*g.money, p);
    *g.money = stake(*g.money, bet)?; // orig: 0DB6:25DE
    p.presenter.show(View::RaceTrack); // orig: 0DB6:2604-2616
    let winner = run(g, &lanes, p)?;
    result(g, &lanes, chosen, winner, bet, p)
}

fn name(lane: &Lane) -> MessageId {
    HORSE_NAMES[usize::from(lane.horse) - 1]
}

/// RC3: the prompt and `ReadRealInRange(1.0, 1.7000000000007894e+37)` until the cash is above the bet. Below it, «Секретарь» /
/// «У Вас нет столько денег!»; the 12 blanks the original then writes at (40, 6) (0DB6:2577-2583) are left out, as they cut the
/// end of a long horse name (`spec/departures.md`); the prompt and the entry's `ClrEol` clear the row from column 45.
fn read_bet(cash: Real48, p: &mut Ports) -> Real48 {
    loop {
        p.presenter.show(View::RaceBetPrompt); // orig: 0DB6:2504-2510
        let bet = read_real_in_range(bet_min(), bet_max(), p); // orig: 0DB6:252A
        match check_bet(cash, bet) {
            BetCheck::Taken => return bet,
            BetCheck::Short => {
                message_box(p, Line::msg("str_0db6_2180"), Line::msg("str_0db6_218a")); // orig: 0DB6:2566-2571
            }
            BetCheck::Again => {}
        }
    }
}

/// RC4 to RC7: the start tone, `WaitSeconds(2)`, the sweeps until one ends with `finished` (F1: it may never end, so the keys typed
/// are flushed after each sweep that does not end it), then the race time added to `play_time_origin`. Returns the winning lane.
fn run(g: &mut Gambler, lanes: &[Lane; 4], p: &mut Ports) -> Result<u8, GameError> {
    if g.sound_on {
        p.speaker.sound(400); // orig: 0DB6:2620-262B
    }
    p.clock.sleep(2000); // WaitSeconds(2), orig: 0DB6:2634
    *g.play_time_origin += 2;
    p.speaker.no_sound(); // orig: 0DB6:2637
    let t0 = elapsed(g, p); // orig: 0DB6:2641
    let mut race = Race::start(lanes);
    loop {
        for lane in 1..=4 {
            let tick = race.tick(lane, p.random)?;
            show_tick(g, lane, name(&lanes[usize::from(lane - 1)]), tick, p);
            lane_tone(g, lane, p);
        }
        if race.finished {
            break; // orig: 0DB6:2941-2947
        }
        // F1: Ctrl-C ends the game in the flush (`spec/departures.md`); any other key is dropped, as the result box's flush would
        p.input.flush();
    }
    *g.play_time_origin += elapsed(g, p) - t0; // orig: 0DB6:294B-295F
    Ok(race.winner)
}

/// `ElapsedPlaySeconds` (0DB6:19E6).
fn elapsed(g: &Gambler, p: &Ports) -> i32 {
    elapsed_play_seconds(p.clock.now().second_of_day() as i32, *g.play_time_origin)
}

/// RC5: a running lane's marker, and on a lap its texts around the tone `lap * 1000` Hz (16-bit `imul`); only the `Sound` is
/// gated, `Delay(400)` and `NoSound` always run. A stopped lane tells its mishap once.
fn show_tick(g: &Gambler, lane: u8, horse: MessageId, tick: Tick, p: &mut Ports) {
    match tick {
        Tick::Ran { col, lap } => {
            p.presenter.show(View::RaceMarker { lane, col: col as u8 }); // orig: 0DB6:2665-26A4
            if let Some(lap) = lap {
                p.presenter.show(View::RaceLap { lane, lap }); // orig: 0DB6:279B-2809
                if g.sound_on {
                    p.speaker.sound(u16::from(lap).wrapping_mul(1000)); // orig: 0DB6:2813-282C
                }
                p.clock.sleep(400); // orig: 0DB6:2835
                p.speaker.no_sound(); // orig: 0DB6:283A
                p.presenter.show(View::RaceNextLap { horse }); // orig: 0DB6:283F-2874
            }
        }
        Tick::Mishap(m) => p.presenter.show(View::RaceMishap { horse, mishap: HORSE_MISHAPS[usize::from(m) - 1] }), // orig: 0DB6:28A2-28F2
        Tick::Idle => {}
    }
}

/// RC5, every lane: a tone of `lane * 20` Hz if `sound_on`, then `Delay(lane)`, `NoSound` and `Delay(lane * 10)`, which always run.
fn lane_tone(g: &Gambler, lane: u8, p: &mut Ports) {
    if g.sound_on {
        p.speaker.sound(u16::from(lane) * 20); // orig: 0DB6:2900-2912
    }
    p.clock.sleep(u32::from(lane)); // orig: 0DB6:291D
    p.speaker.no_sound(); // orig: 0DB6:2922
    p.clock.sleep(u32::from(lane) * 10); // orig: 0DB6:2932
}

/// RC8: the winner's line, then «Поздравляю!» / «Вы выиграли » + `FormatMoney(odds * bet, 1)` and the win added to the cash, or
/// «Увы!» / «Вы проиграли!».
fn result(g: &mut Gambler, lanes: &[Lane; 4], chosen: u8, winner: u8, bet: Real48, p: &mut Ports) -> Result<(), GameError> {
    p.presenter.show(View::RaceWinner { horse: name(&lanes[usize::from(winner) - 1]) }); // orig: 0DB6:2969-29A8
    if winner != chosen {
        message_box(p, Line::msg("str_0db6_2248"), Line::msg("str_0db6_224d")); // orig: 0DB6:2A74-2A7F
        return Ok(());
    }
    let win = winnings(lanes[usize::from(winner) - 1].odds, bet)?; // orig: 0DB6:29DB
    message_box(p, Line::msg("str_0db6_222f"), Line::with("str_0db6_223b", vec![money(win, true)?])); // orig: 0DB6:29EB-2A1F
    *g.money = g.money.add(win)?; // orig: 0DB6:2A4C
    Ok(())
}
