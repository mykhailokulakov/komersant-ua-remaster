//! UC4: bankruptcy (`spec/bankruptcy.md`) and the poor-player tip (`spec/turn-calendar.md` rule 13). A box is a
//! `View::MessageBox` and ends with the key it reads (`MessageBox`, 0DB6:0909).
use crate::high_scores::show_table;
use crate::main_screen::HighScores;
use crate::ports::{wait_for_key, Clock, GameLog, Key, Line, MessageId, Param, PlayerInput, Presenter, RandomSource, Speaker, View};
use crate::sound::{play_tune, Step};
use alloc::string::String;
use alloc::vec;
use domain::bankruptcy::{sale_ratio, sell_assets, SaleLine, LENT_SLOTS};
use domain::calendar::{first_of_january, leave_game, year_step, Date, NextTurn, Turns};
use domain::market::Market;
use domain::money::format_money;
use domain::real48::{Real48, Real48Error};
use domain::real48_text::str_real;
use domain::start::{Player, MAX_PLAYERS};

/// `car_name[1..11]` (DS:1705, 13 bytes apart). Car 0 is the empty name at DS:16F8 (rule 4).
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
/// `money_wish[1..3]` (DS:0056, 44 bytes apart).
const WISHES: [MessageId; 3] = [MessageId("ds_0056"), MessageId("ds_0082"), MessageId("ds_00ae")];
/// `WaitSeconds(2)` after each asset line (rule 13).
const WAIT_SECONDS: i32 = 2;
/// `MessageBox`'s click: `Sound(1000)`, `Delay(2)`, `NoSound` (0DB6:0AB2-0AC4).
const CLICK_HZ: u16 = 1000;
const CLICK_MS: u32 = 2;
/// `ScreenWipeOut`'s closing tone: `Sound(2000)`, `Delay(3)`, `NoSound` (0DB6:4540-4552).
const WIPE_HZ: u16 = 2000;
const WIPE_MS: u32 = 3;
/// Rule 10's farewell tune (0DB6:52C8-53BF): each `PlayNote` and the `Delay` after it.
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

/// The state `Bankruptcy` reads and writes for the current player `turns.current`.
pub struct Debtor<'a> {
    pub players: &'a mut [Player; MAX_PLAYERS],
    /// `player_name[1..5]` (DS:4831), index `p - 1`
    pub names: &'a [String],
    pub market: &'a mut Market,
    pub turns: &'a mut Turns,
    pub date: &'a mut Date,
    /// `lent_total[p]` (DS:4000) and `lent_balance[1..12, p]` (DS:4042) of the current player
    pub lent_total: &'a mut Real48,
    pub lent_balance: &'a mut [Real48; LENT_SLOTS],
    /// `play_time_origin` (DS:4552), seconds
    pub play_time_origin: &'a mut i32,
    /// DS:469E
    pub sound_on: bool,
    /// The score table in memory, which a one-player bankruptcy shows (rule 11)
    pub high_scores: &'a HighScores,
    /// `year_number` DS:03A3
    pub year_number: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Collapse avoided (rule 9): play goes on with the same player.
    Avoided,
    /// The player left (rule 12); the turn moved.
    PlayerOut,
    /// The game ends (rule 11, and rule 18.1 when every player is out).
    GameOver,
}

pub(crate) fn money(x: Real48, unit: bool) -> Result<Param, Real48Error> {
    Ok(Param::Money(format_money(x, unit)?))
}

fn text(x: Real48, width: i16, decimals: i16) -> Result<Param, Real48Error> {
    Ok(Param::Text(str_real(x, width, decimals, 80)?))
}

/// `MessageBox(title, text)` (0DB6:0909): drops the keys typed before it (0DB6:0940-0950), shows the box, waits for a key
/// (0DB6:0A13-0A17), then clicks whatever `sound_on` is (0DB6:0AB2-0AC4). Returns the key.
pub(crate) fn message_box(p: &mut Ports, title: Line, text: Line) -> Key {
    show_box(p.presenter, p.input, p.clock, p.speaker, title, text)
}

/// `message_box` from the ports it uses, so a caller can lend `random` elsewhere meanwhile, and the box cannot draw (KOM-257).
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

/// `Bankruptcy` (0DB6:4796) for the current player, rules 2 to 13. It reads one key per box and no more: the key the main
/// loop reads after it (0000:5B6C, turn-calendar rule 6) is the caller's, and a call inside the daily events has none.
pub fn bankruptcy(d: Debtor, p: &mut Ports) -> Result<Outcome, Real48Error> {
    let i = usize::from(d.turns.current) - 1;
    let owed = money(d.players[i].money, true)?;
    message_box(p, Line::msg("str_0db6_45d2"), Line::with("str_0db6_45db", vec![owed])); // orig: 0DB6:47A5-47E8
    let ratio = sale_ratio(p.random);
    let ratio_text = Line::with("str_0db6_4616", vec![text(ratio, 1, 2)?]).then(Line::msg("str_0db6_4641")); // orig: 0DB6:4813-4824
    message_box(p, Line::msg("str_0db6_4601"), ratio_text);
    let sale = sell_assets(&mut d.players[i], d.market, d.lent_total, d.lent_balance, ratio, p.random)?; // orig: 0DB6:488E
    p.presenter.show(View::Text(Line::msg("str_0db6_4658"))); // orig: 0DB6:4871-4886
    for line in &sale.lines {
        p.presenter.show(View::Text(sale_line(line)?));
        if line.waits() {
            p.clock.sleep(1000 * WAIT_SECONDS as u32); // orig: WaitSeconds 0DB6:1919
            *d.play_time_origin += WAIT_SECONDS;
        }
    }
    if sale.avoided {
        message_box(p, Line::msg("str_0db6_455b"), Line::msg("str_0db6_4570")); // orig: 0DB6:4599
        return Ok(Outcome::Avoided);
    }
    let mut left = d.players[i].money.to_bytes();
    left[5] &= 0x7F; // orig: 0DB6:52A9
    p.presenter.show(View::Text(Line::msg("str_0db6_4711")));
    p.presenter.show(View::Text(Line::with("str_0db6_4742", vec![money(Real48::from_bytes(left), true)?])));
    if d.sound_on {
        play_tune(p, &FAREWELL); // orig: 0DB6:52C8-53BF
    }
    let farewell = Line::msg("str_0db6_4757").then(Line::name(&d.names[i]));
    message_box(p, farewell, Line::msg("str_0db6_4761")); // orig: 0DB6:53C4-53F1
    if d.turns.player_count == 1 {
        // fault 4 of `high-scores.md`: `year_number`, not `year_number - 1`, so a year ahead and no row lit
        show_table(p, d.high_scores, d.year_number, d.sound_on, d.year_number)?; // orig: 0DB6:5416-541B
        screen_wipe(p); // orig: 0DB6:5430
        return Ok(Outcome::GameOver); // orig: 0DB6:5433-5436, Halt(1)
    }
    let old = d.turns.current;
    let turn = leave_game(d.turns, d.players); // orig: 0DB6:5444-5450
    next_player_box(p, turn, d.names, d.turns.current); // orig: 0DB6:1577 (0DB6:14E8-14F6 at a halt), inside NextPlayer
    if turn == NextTurn::GameOver {
        return Ok(Outcome::GameOver);
    }
    first_of_january(d.date); // orig: 0DB6:5453-5459
    year_step(d.date, d.turns, old); // orig: 0DB6:545F-5468
    Ok(Outcome::PlayerOut)
}

/// `ScreenWipeOut` (0DB6:4454) as the remake has it: only its closing tone, whatever `sound_on` is (0DB6:4540-4552). The wipe of
/// the screen back to the DOS backdrop is the terminal's restore at exit (`spec/departures.md`, Screen wipe).
pub fn screen_wipe(p: &mut Ports) {
    p.speaker.sound(WIPE_HZ);
    p.clock.sleep(WIPE_MS);
    p.speaker.no_sound();
}

/// The box `NextPlayer` (0DB6:148B, turn-calendar rule 18) shows for `turn`, and its key: «Увы, Вы обанкротились, прощайте!» when it
/// halts (0DB6:14E8-14F6), «<name>, теперь Ваша очередь» for the player now `current` when it announces him (0DB6:1543-157A).
pub(crate) fn next_player_box(p: &mut Ports, turn: NextTurn, names: &[String], current: u8) {
    match turn {
        NextTurn::GameOver => {
            message_box(p, Line::msg("str_0db6_143d"), Line::msg("str_0db6_1448"));
            screen_wipe(p); // orig: 0DB6:14FA
        }
        NextTurn::Moved { announce: true } => {
            let next = &names[usize::from(current) - 1];
            message_box(p, Line::msg("str_0db6_1469"), Line::named(next, "str_0db6_1475"));
        }
        NextTurn::Moved { announce: false } | NextTurn::Unchanged => {}
    }
}

/// `PoorPlayerTip` (0000:0111): the box «Дорогой <name>!» / «На эти деньги Вы сможете » + `money_wish[wish]`, and its key.
/// `wish` is the `RandomRange1(3)` of `domain::bankruptcy::check_money`.
pub fn poor_player_tip(wish: u16, name: &str, p: &mut Ports) {
    let title = Line::msg("str_0000_00ec").then(Line::name(name)).then(Line::msg("str_0000_00f5"));
    let text = Line::msg("str_0000_00f7").then(Line::of(WISHES[usize::from(wish) - 1], vec![]));
    message_box(p, title, text);
}

