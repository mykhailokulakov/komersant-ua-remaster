use crate::high_scores::show_table;
use crate::main_screen::HighScores;
use crate::ports::{wait_for_key, Clock, GameLog, Key, Line, MessageId, Param, PlayerInput, Presenter, RandomSource, Speaker, View};
use crate::sound::{play_tune, Step};
use alloc::string::String;
use alloc::vec;
use domain::bankruptcy::{sale_ratio, sell_assets, SaleLine, LENT_SLOTS};
use domain::calendar::{first_of_january, leave_game, take_money_snapshot, year_step, Date, NextTurn, Turns};
use domain::market::{hand_over, Market, MarketError};
use domain::money::format_money;
use domain::real48::{Real48, Real48Error};
use domain::real48_text::str_real;
use domain::start::{Player, MAX_PLAYERS};

const CAR_NAMES: [MessageId; 11] = [
    MessageId("ds_1705"),
    MessageId("ds_1712"),
    MessageId("ds_171f"),
    MessageId("ds_172c"),
    MessageId("ds_1739"),
    MessageId("ds_1746"),
    MessageId("ds_1753"),
    MessageId("ds_1760"),
    MessageId("ds_176d"),
    MessageId("ds_177a"),
    MessageId("ds_1787"),
];
const WISHES: [MessageId; 3] = [MessageId("ds_0056"), MessageId("ds_0082"), MessageId("ds_00ae")];
const WAIT_SECONDS: i32 = 2;
const CLICK_HZ: u16 = 1000;
const CLICK_MS: u32 = 2;
const WIPE_HZ: u16 = 2000;
const WIPE_MS: u32 = 3;
const FAREWELL: [Step; 22] = [
    Step::Note(1, 5, 10),
    Step::Pause(100),
    Step::Note(1, 5, 10),
    Step::Pause(50),
    Step::Note(1, 5, 3),
    Step::Pause(50),
    Step::Note(1, 5, 7),
    Step::Pause(200),
    Step::Note(1, 8, 10),
    Step::Pause(200),
    Step::Note(1, 7, 3),
    Step::Pause(50),
    Step::Note(1, 7, 7),
    Step::Pause(100),
    Step::Note(1, 5, 3),
    Step::Pause(50),
    Step::Note(1, 5, 7),
    Step::Pause(100),
    Step::Note(1, 5, 3),
    Step::Pause(50),
    Step::Note(1, 5, 7),
    Step::Pause(800),
];

pub struct Ports<'a> {
    pub presenter: &'a mut dyn Presenter,
    pub input: &'a mut dyn PlayerInput,
    pub clock: &'a mut dyn Clock,
    pub random: &'a mut dyn RandomSource,
    pub speaker: &'a mut dyn Speaker,
    pub log: &'a mut dyn GameLog,
}

pub struct Debtor<'a> {
    pub players: &'a mut [Player; MAX_PLAYERS],
    pub names: &'a [String],
    pub market: &'a mut Market,
    pub turns: &'a mut Turns,
    pub date: &'a mut Date,
    pub lent_total: &'a mut Real48,
    pub lent_balance: &'a mut [Real48; LENT_SLOTS],
    pub play_time_origin: &'a mut i32,
    pub sound_on: bool,
    pub high_scores: &'a mut HighScores,
    pub year_number: &'a mut u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Avoided,
    PlayerOut,
    GameOver,
}

pub(crate) fn money(x: Real48, unit: bool) -> Result<Param, Real48Error> {
    Ok(Param::Money(format_money(x, unit)?))
}

fn text(x: Real48, width: i16, decimals: i16) -> Result<Param, Real48Error> {
    Ok(Param::Text(str_real(x, width, decimals, 80)?))
}

pub(crate) fn message_box(p: &mut Ports, title: Line, text: Line) -> Key {
    show_box(p.presenter, p.input, p.clock, p.speaker, title, text)
}

pub(crate) fn show_box(
    presenter: &mut dyn Presenter,
    input: &mut dyn PlayerInput,
    clock: &mut dyn Clock,
    speaker: &mut dyn Speaker,
    title: Line,
    text: Line,
) -> Key {
    input.flush();
    presenter.show(View::MessageBox { title, text });
    let key = wait_for_key(input);
    speaker.sound(CLICK_HZ);
    clock.sleep(CLICK_MS);
    speaker.no_sound();
    key
}

fn sale_line(line: &SaleLine) -> Result<Line, Real48Error> {
    Ok(match *line {
        SaleLine::Car { car, value } => {
            let mut l = Line::msg("str_0db6_4671");
            if let Some(id) = usize::from(car).checked_sub(1).and_then(|k| CAR_NAMES.get(k)) {
                l = l.then(Line::of(*id, vec![]));
            }
            l.then(Line::with("str_0db6_4680", vec![money(value, true)?]))
        }
        SaleLine::House { rooms, value } => Line::with("str_0db6_4692", vec![Param::Int(i64::from(rooms))])
            .then(Line::with("str_0db6_469a", vec![money(value, true)?])),
        SaleLine::Oil { barrels, unit, proceeds } => Line::with("str_0db6_46be", vec![money(barrels, false)?])
            .then(Line::with("str_0db6_46ca", vec![money(unit, true)?]))
            .then(Line::with("str_0db6_46d6", vec![money(proceeds, true)?])),
        SaleLine::Land { acres, unit, proceeds } => Line::with("str_0db6_46e0", vec![money(acres, false)?])
            .then(Line::with("str_0db6_46ec", vec![money(unit, true)?]))
            .then(Line::with("str_0db6_46d6", vec![money(proceeds, true)?])),
        SaleLine::Lent { percent, amount } => Line::with("str_0db6_46f6", vec![text(percent, 2, 0)?])
            .then(Line::with("str_0db6_4703", vec![money(amount, true)?])),
    })
}

pub fn bankruptcy(d: Debtor, p: &mut Ports) -> Result<Outcome, MarketError> {
    let i = usize::from(d.turns.current) - 1;
    let owed = money(d.players[i].money, true)?;
    message_box(p, Line::msg("str_0db6_45d2"), Line::with("str_0db6_45db", vec![owed]));
    let ratio = sale_ratio(p.random);
    let ratio_text = Line::with("str_0db6_4616", vec![text(ratio, 1, 2)?]).then(Line::msg("str_0db6_4641"));
    message_box(p, Line::msg("str_0db6_4601"), ratio_text);
    let sale = sell_assets(&mut d.players[i], d.market, d.lent_total, d.lent_balance, ratio, p.random)?;
    p.presenter.show(View::SaveScreen);
    p.presenter.show(View::Text(Line::msg("str_0db6_4658")));
    for line in &sale.lines {
        p.presenter.show(View::Text(sale_line(line)?));
        if line.waits() {
            p.clock.sleep(1000 * WAIT_SECONDS as u32);
            *d.play_time_origin += WAIT_SECONDS;
        }
    }
    if sale.avoided {
        message_box(p, Line::msg("str_0db6_455b"), Line::msg("str_0db6_4570"));
        p.presenter.show(View::RestoreScreenCells);
        return Ok(Outcome::Avoided);
    }
    let mut left = d.players[i].money.to_bytes();
    left[5] &= 0x7F;
    p.presenter.show(View::Text(Line::msg("str_0db6_4711")));
    p.presenter.show(View::Text(Line::with("str_0db6_4742", vec![money(Real48::from_bytes(left), true)?])));
    if d.sound_on {
        play_tune(p, &FAREWELL);
    }
    let farewell = Line::msg("str_0db6_4757").then(Line::name(&d.names[i]));
    message_box(p, farewell, Line::msg("str_0db6_4761"));
    p.presenter.show(View::RestoreScreenCells);
    if d.turns.player_count == 1 {
        show_table(p, d.high_scores, *d.year_number, d.sound_on, d.year_number.wrapping_sub(1))?;
        screen_wipe(p);
        return Ok(Outcome::GameOver);
    }
    let old = d.turns.current;
    let turn = leave_game(d.turns);
    finish_next_player(p, turn, d.names, d.turns, d.players, d.market, old)?;
    if turn == NextTurn::GameOver {
        return Ok(Outcome::GameOver);
    }
    first_of_january(d.date);
    d.high_scores.stale |= year_step(d.date, d.year_number, d.turns, old);
    Ok(Outcome::PlayerOut)
}

pub fn screen_wipe(p: &mut Ports) {
    p.speaker.sound(WIPE_HZ);
    p.clock.sleep(WIPE_MS);
    p.speaker.no_sound();
}

pub(crate) fn finish_next_player(p: &mut Ports, turn: NextTurn, names: &[String], turns: &mut Turns, players: &[Player; MAX_PLAYERS], market: &mut Market, old: u8) -> Result<(), MarketError> {
    let current = turns.current;
    match turn {
        NextTurn::GameOver => {
            message_box(p, Line::msg("str_0db6_143d"), Line::msg("str_0db6_1448"));
            screen_wipe(p);
        }
        NextTurn::Moved { announce: true } => {
            let next = &names[usize::from(current) - 1];
            message_box(p, Line::msg("str_0db6_1469"), Line::named(next, "str_0db6_1475"));
        }
        NextTurn::Moved { announce: false } | NextTurn::Unchanged => {}
    }
    if let NextTurn::Moved { .. } = turn {
        take_money_snapshot(turns, players);
        if current != old {
            let to = usize::from(current) - 1;
            hand_over(market, usize::from(old) - 1, to, &players[to], p.random)?;
        }
    }
    Ok(())
}

pub fn poor_player_tip(wish: u16, name: &str, p: &mut Ports) {
    let title = Line::msg("str_0000_00ec").then(Line::name(name)).then(Line::msg("str_0000_00f5"));
    let text = Line::msg("str_0000_00f7").then(Line::of(WISHES[usize::from(wish) - 1], vec![]));
    message_box(p, title, text);
}

