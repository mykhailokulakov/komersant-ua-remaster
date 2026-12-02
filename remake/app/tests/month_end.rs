//! UC7 use case with the port fakes: KOM-107 test cases 1 to 6 through `MonthEnd::run` and `new_year_screen`
//! (`spec/turn-calendar.md` rules 14 to 17; `bank.md` 13 to 15; `exchange.md` 26 to 30; `intro-credits.md` 12; `high-scores.md`
//! 9, 12, 13, 15, 16.2). Expected Real48 bytes and the score come from the original routines run by
//! `remake/domain/tests/gen/rtl_emu.py`'s interpreter; the BC 842e60a58b72 of S = 118232 is also the stand's (expect.tsv, DS:44DA).
mod support;
use app::bankruptcy::Ports;
use app::main_screen::{GameState, MonthEndOutcome, MonthEndStep};
use app::month_end::{new_year_screen, ChartScale, MonthEnd};
use app::ports::*;
use domain::bank::Accounts;
use domain::calendar::{Calendar, Date, Turns};
use domain::high_scores::ScoreTable;
use domain::market::Market;
use domain::money::format_money;
use domain::real48::{Real48, Real48Error};
use domain::start::{Player, PriceHistory, Rates, StartState, MAX_PLAYERS};
use support::*;

const BC: [u8; 6] = [0x84, 0x2e, 0x60, 0xa5, 0x8b, 0x72];

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

fn real(seed: u32) -> Draw {
    Draw::Real(random_real_of(seed))
}

/// The rate draws of rule 14 (seed 12345678h draws 77 to 80: lent 7, credit 9), then the 0.7 and 0.75 rolls, neither firing.
fn rule_17_draws() -> Vec<Draw> {
    vec![real(0x3361_5B7D), real(0xF7FB_3D72), real(0xDF26_FB3B), real(0x2725_5428), real(0xFFFF_FFFF), real(0xFFFF_FFFF)]
}

/// Twelve different prices, so the charts can be drawn.
fn history() -> PriceHistory {
    let oil = [23, 31, 17, 44, 52, 38, 29, 16, 57, 35, 41, 26].map(int);
    PriceHistory { land: oil.map(|x| x.mul(int(10)).unwrap()), oil }
}

/// One player on 32 December 1999 as setup leaves him: the first month end of a game.
fn first_month_end() -> GameState {
    let mut players = [Player::default(); MAX_PLAYERS];
    players[0] = Player { money: int(43375), land: int(84), oil: int(177), rating: Real48::from_bytes(BC), car: 5, house_rooms: 1, ..Player::default() };
    let start = StartState {
        player_count: 1,
        players,
        rates: Rates { house_fee: int(8).div(int(100)).unwrap(), land_fee: int(4).div(int(100)).unwrap(), income_tax: int(3), credit_percent: 8, lent_percent: 16, car_insurance_percent: 50, house_insurance_percent: 50 },
        market: Market { car_value: int(46029), house_value: int(6676), land_price: int(230), oil_price: int(16), ..Market::default() },
        history: history(),
        oil_usage: int(5),
        game_speed_divisor: 2,
    };
    let mut calendar = Calendar::at_start();
    calendar.date.day_of_month = 32;
    calendar.play_seconds[0] = 800;
    GameState { start, turns: Turns::at_start(1), calendar, accounts: [Accounts::default(); MAX_PLAYERS], names: vec!["a".into()], score: 206, sound_on: false, borrow_count: 9, events: domain::events::EventState::default(), music: None, high_scores: Default::default(), exchange: Default::default() }
}

fn noon(minute: u8) -> Timestamp {
    Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute, second: 0, hundredths: 0 }
}

struct Run {
    result: Result<MonthEndOutcome, app::main_screen::GameError>,
    views: Vec<View>,
    table: ScoreTable,
    slept: Vec<u32>,
    tones: Vec<Tone>,
}

/// The scripted clock, with each sleep recorded.
struct SleepLog {
    clock: ScriptedClock,
    slept: Vec<u32>,
}
impl Clock for SleepLog {
    fn now(&self) -> Timestamp {
        self.clock.now()
    }
    fn sleep(&mut self, ms: u32) {
        self.slept.push(ms);
        self.clock.sleep(ms);
    }
}

/// One `MonthEnd::run` with every script used up.
fn run(g: &mut GameState, keys: usize, draws: &[Draw], scores: &FakeScores, clock_at: Timestamp) -> Run {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new((0..keys).map(|_| Entry::Key(Key::Enter)).collect());
    let mut clock = SleepLog { clock: ScriptedClock::new(clock_at), slept: vec![] };
    let mut random = ScriptedRandom::new(draws);
    let mut month_end = MonthEnd::new(scores);
    let mut speaker = FakeSpeaker::default();
    let result = {
        let mut ports = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog };
        month_end.run(g, &mut ports)
    };
    input.assert_done();
    random.finish();
    scores.assert_done();
    Run { result, views: presenter.views, table: g.high_scores.table.clone(), slept: clock.slept, tones: speaker.tones() }
}

fn ids(views: &[View]) -> Vec<&'static str> {
    flat_ids(views)
}

/// Views of one chart: its title, its heading line, 7 labels, the month names and 12 bars.
const CHART_VIEWS: usize = 2 + 7 + 1 + 12;

/// KOM-107 case 1 and S3.3 (rules 14, 15, 16): the first month end skips the charges (no draw, no box, money and oil as they
/// were); the year end shows both charts and «Вперед», passes the turn from N = 1 to 1, steps to 2000, loads table 0; rule 17
/// draws only the rates and the two rolls.
#[test]
fn the_first_call_skips_the_charges() {
    let mut g = first_month_end();
    let scores = FakeScores::new(vec![(0, Ok(ScoreTable::empty()))]);
    let r = run(&mut g, 3, &rule_17_draws(), &scores, noon(0));
    assert_eq!(r.result, Ok(MonthEndOutcome::PlayOn));
    assert_eq!((g.start.players[0].money, g.start.players[0].oil, g.start.oil_usage), (int(43375), int(177), int(5)));
    assert_eq!(ids(&r.views[2 * CHART_VIEWS..]), ["str_0ab6_18df", "str_0ab6_18e6"]);
    assert_eq!((g.calendar.date, g.calendar.year_number, g.calendar.month_number), (Date { day_of_month: 1, month: 1, year: 2000 }, 1, 13));
    assert_eq!((g.turns.current, g.start.rates.lent_percent, g.start.rates.credit_percent, g.borrow_count), (1, 7, 9, 4));
    assert_eq!(g.calendar.play_time_origin, 43203, "16.3 overwrites the 1999 box's +2; the 24 chart pauses took 3.12 s");
}

/// `turn-calendar.md` rule 15, `exchange.md` rule 20 (KOM-244): the month end clears the exchange's closed flag (0000:0939) and
/// keeps the closing reason, which the sell screen shows stale (F-2).
#[test]
fn the_month_end_clears_the_exchange_flag() {
    let mut g = first_month_end();
    g.exchange = domain::exchange::Exchange { closed: true, closing_reason: 4, ..Default::default() };
    let scores = FakeScores::new(vec![(0, Ok(ScoreTable::empty()))]);
    run(&mut g, 3, &rule_17_draws(), &scores, noon(0)).result.unwrap();
    assert_eq!(g.exchange, domain::exchange::Exchange { closed: false, closing_reason: 4, ..Default::default() });
}

/// KOM-107 case 3 (rule 16.2, `high-scores.md` 15): with `year_number = 0` there is no play time and no `ComputeScore`.
#[test]
fn year_number_0_skips_the_score_steps() {
    let mut g = first_month_end();
    g.start.players[0].rating = int(1);
    let scores = FakeScores::new(vec![(0, Ok(ScoreTable::empty()))]);
    run(&mut g, 3, &rule_17_draws(), &scores, noon(0)).result.unwrap();
    assert_eq!((g.calendar.play_seconds[0], g.score, g.start.players[0].rating), (800, 206, int(1)));
}

/// Two players; player 2 ends year 1 (2000) at 12:10:00 with the origin at 12:00:00. No bill: no profit, no house value, no land.
fn second_players_year_end() -> GameState {
    let mut g = first_month_end();
    g.high_scores = app::main_screen::HighScores { table: ScoreTable::empty(), rank: 0 }; // no file for 2000
    g.start.player_count = 2;
    g.names.push("b".into());
    g.turns = Turns::at_start(2);
    g.calendar.date = Date { day_of_month: 32, month: 12, year: 2000 };
    g.calendar.year_number = 1;
    g.calendar.month_number = 23;
    g.calendar.play_time_origin = 43200;
    g.calendar.play_seconds = [800, 1000, 0, 0, 0];
    g.start.market.house_value = Real48::ZERO;
    g.start.oil_usage = Real48::ZERO;
    // S = 69371 + 46029 (car) + 177 * 16 (oil) = 118232, the S of the stand's BC
    g.start.players[1] = Player { money: int(69371), land: Real48::ZERO, rating: int(1), ..g.start.players[0] };
    g.turns.money_snapshot = int(69371);
    g.start.players[0].rating = int(370); // the offers from this BC are 40 and 40 with zero draws
    g
}

/// KOM-107 case 4 (rule 16.2) and KOM-165 (`high-scores.md` 13, 15): the leaving player's play time grows by 603 s to 1603 (the 24
/// chart pauses of 130 ms run before `ElapsedPlaySeconds`), and `InsertHighScore`'s `ComputeScore` rewrites his BC to 842e60a58b72
/// and the score to 202 (`rtl_emu.py`: Q * 10 * (100 / (1603 / 2) + 1) + Ln(1) + Ln(178) + 25 + 1); player 1's BC is untouched,
/// and rule 14 uses it after the turn passes. The row goes in at rank 1 and table 0 (2000) is shown, with its key, after the
/// greeting and before `NextPlayer`'s box (0000:09BD, 0000:09C9). The port has no write (HS3).
#[test]
fn a_later_year_end_inserts_and_shows_the_score() {
    let mut g = second_players_year_end();
    let zero = Draw::Real(Real48::ZERO);
    let draws = [vec![real(0x8000_0000)], vec![zero; 4], vec![real(0xFFFF_FFFF); 2]].concat(); // oil usage, rates, rolls
    let scores = FakeScores::new(vec![(1, Ok(ScoreTable::empty()))]);
    let r = run(&mut g, 5, &draws, &scores, noon(10));
    assert_eq!(r.result, Ok(MonthEndOutcome::PlayOn));
    assert_eq!(g.high_scores.rank, 1);
    assert_eq!((g.calendar.play_seconds[1], g.score), (1603, 202));
    assert_eq!((g.start.players[1].rating.to_bytes(), g.start.players[0].rating), (BC, int(370)));
    assert_eq!((g.start.rates.lent_percent, g.start.rates.credit_percent), (40, 40));
    let greeting = Line::with("str_0ab6_190b", vec![Param::Text("2001".into())]).then(Line::msg("str_0ab6_1914"));
    // NewYearScreen puts the main screen back (0AB6:1A3C) before NextPlayer's box (0000:0AC7), so the box is never over a chart
    let after_charts = [
        View::MessageBox { title: Line::msg("str_0ab6_1902"), text: greeting },
        View::MainScreenRestore,
    ];
    assert_eq!(r.views[2 * CHART_VIEWS..2 * CHART_VIEWS + 2], after_charts);
    let View::HighScores { year, rows, highlight } = &r.views[2 * CHART_VIEWS + 3] else { panic!("{:?}", r.views) };
    assert_eq!((*year, *highlight), (2000, Some(1)));
    assert_eq!((rows[0].name.as_str(), rows[0].score, rows[0].time.as_str(), rows[0].date.as_str()), ("b", 202, "00:26:43", "27-09-91"));
    assert_eq!(rows.len(), 1, "R40 item 2: the empty table's placeholder rows are not shown");
    let turn_box = View::MessageBox { title: Line::msg("str_0db6_1469"), text: Line::named("a", "str_0db6_1475") };
    assert_eq!(r.views[2 * CHART_VIEWS + 2..], [View::SaveScreen, r.views[2 * CHART_VIEWS + 3].clone(), View::HighScoresClose, turn_box]);
    assert_eq!((g.turns.current, g.calendar.date.year, g.calendar.year_number, g.calendar.play_time_origin), (1, 2001, 2, 43803));
}

/// The draws of `second_players_year_end`: oil usage, the four rates, the two rolls.
fn year_end_draws() -> Vec<Draw> {
    [vec![real(0x8000_0000)], vec![Draw::Real(Real48::ZERO); 4], vec![real(0xFFFF_FFFF); 2]].concat()
}

/// KOM-175 test case 3 (`high-scores.md` 15, 16.2; 0000:09D9-0A54): the year end writes the table, with the inserted row, as
/// table `year_number - 1` = 0, after the table is shown and before the new year's table 1 is loaded.
#[test]
fn the_year_end_writes_table_year_number_minus_1() {
    let mut g = second_players_year_end();
    let scores = FakeScores::new(vec![(1, Ok(ScoreTable::empty()))]);
    run(&mut g, 5, &year_end_draws(), &scores, noon(10)).result.unwrap();
    let saves = scores.saves.borrow();
    assert_eq!(saves.iter().map(|(n, _)| *n).collect::<Vec<_>>(), [0]);
    assert_eq!((saves[0].1.rows[0].name.as_str(), saves[0].1.rows[0].score), ("b", 202));
    assert_eq!(saves[0].1.rows[1..], ScoreTable::empty().rows[1..]);
}

/// KOM-175 (PR-165 Known limits): in a two-player year, player a's year end does not move the year, so the load after it reads
/// table 0 again; the write before it keeps a's row there for player b's year end.
#[test]
fn a_two_player_year_end_keeps_the_first_players_row() {
    let mut g = second_players_year_end();
    g.turns.current = 1;
    g.start.players.swap(0, 1);
    g.start.players[1].rating = int(370);
    let scores = FakeScores::new(vec![]);
    run(&mut g, 5, &year_end_draws(), &scores, noon(10)).result.unwrap();
    assert_eq!((g.turns.current, g.calendar.date.year, g.calendar.year_number), (2, 2000, 1), "no wrap");
    assert_eq!(g.high_scores.table, scores.saves.borrow()[0].1, "table 0 read back as written");
    assert_eq!(g.high_scores.table.rows[0].name, "a");
}

/// KOM-175 test case 4 in the app (Q3): a write that fails is dropped, and the year end goes on as before.
#[test]
fn a_failed_write_does_not_stop_the_year_end() {
    let mut g = second_players_year_end();
    let scores = FakeScores::new(vec![(1, Ok(ScoreTable::empty()))]).failing_saves(vec![SaveProblem::Unwritable]);
    assert_eq!(run(&mut g, 5, &year_end_draws(), &scores, noon(10)).result, Ok(MonthEndOutcome::PlayOn));
    assert_eq!((scores.saves.borrow().len(), g.turns.current, g.calendar.year_number), (1, 1, 2));
}

/// KOM-107 case 6 (`high-scores.md` 12): `LoadScoreTable(year_number - 1)` goes through the port after the year step, and the
/// table is kept.
#[test]
fn the_new_years_table_is_loaded_through_the_port() {
    let mut g = second_players_year_end();
    let zero = Draw::Real(Real48::ZERO);
    let draws = [vec![real(0x8000_0000)], vec![zero; 4], vec![real(0xFFFF_FFFF); 2]].concat();
    let mut table = ScoreTable::empty();
    table.rows[0].score = 999;
    let scores = FakeScores::new(vec![(1, Ok(table.clone()))]);
    assert_eq!(run(&mut g, 5, &draws, &scores, noon(10)).table, table);
    assert_eq!(g.high_scores.rank, 1, "fault 1: the load keeps the rank of the row inserted into the year before");
}

/// `high-scores.md` 16.1 (KOM-134): a refused file is used as the empty table.
#[test]
fn a_refused_table_is_the_empty_one() {
    let mut g = first_month_end();
    let scores = FakeScores::new(vec![(0, Err(ScoreProblem::NotAFile))]);
    assert_eq!(run(&mut g, 3, &rule_17_draws(), &scores, noon(0)).table, ScoreTable::empty());
}

/// `taxes.md` rules 5 and 10 through the month end: profit 3375 at 3 percent is a tax of 101.25, shown in its box with its key,
/// then taken from money; May is not a house or land month. The month goes on to June with no year end.
#[test]
fn a_bill_is_shown_in_its_box() {
    let mut g = first_month_end();
    g.calendar.date = Date { day_of_month: 32, month: 5, year: 2000 };
    g.calendar.year_number = 1;
    g.calendar.month_number = 17;
    g.turns.money_snapshot = int(40000);
    let scores = FakeScores::new(vec![]);
    let r = run(&mut g, 1, &[vec![real(0x8000_0000)], rule_17_draws()].concat(), &scores, noon(0));
    assert_eq!(r.result, Ok(MonthEndOutcome::PlayOn));
    let tax = int(10125).div(int(100)).unwrap();
    let shown = Line::with("str_0000_01b7", vec![Param::Money(format_money(tax, true).unwrap())]);
    assert_eq!(r.views, [View::MessageBox { title: Line::msg("str_0000_01a3"), text: shown }]);
    assert_eq!((g.start.players[0].money, g.calendar.date, g.calendar.month_number), (int(43375).sub(tax).unwrap(), Date { day_of_month: 1, month: 6, year: 2000 }, 18));
}

/// KOM-176 case 7 (`taxes.md` rule 3, `mafia.md` M7): with a detective hired at a fee of 250, the month end shows the fee's box first,
/// titled with the hired detective's name (pick 6, «Штирлиц», `DS:05ED`), then the income tax; both are taken from money. A
/// detective whose fee survived freedom (hired false, OQ1) shows no box.
#[test]
fn a_month_end_with_a_hired_detective_shows_the_fee_box() {
    let tax = int(10125).div(int(100)).unwrap();
    for hired in [true, false] {
        let mut g = first_month_end();
        g.calendar.date = Date { day_of_month: 32, month: 5, year: 2000 };
        g.calendar.year_number = 1;
        g.calendar.month_number = 17;
        g.turns.money_snapshot = int(40000);
        g.events.mafia.detective_hired[0] = hired;
        g.events.mafia.detective_fee_due[0] = int(250);
        g.events.mafia.hired_detective[0] = 6;
        let scores = FakeScores::new(vec![]);
        let r = run(&mut g, 1 + usize::from(hired), &[vec![real(0x8000_0000)], rule_17_draws()].concat(), &scores, noon(0));
        assert_eq!(r.result, Ok(MonthEndOutcome::PlayOn));
        let money = |x| vec![Param::Money(format_money(x, true).unwrap())];
        let fee = View::MessageBox { title: Line::with("ds_05ed", vec![]), text: Line::with("str_0000_0189", money(int(250))) };
        let income = View::MessageBox { title: Line::msg("str_0000_01a3"), text: Line::with("str_0000_01b7", money(tax)) };
        let charged = if hired { int(250).add(tax).unwrap() } else { tax };
        assert_eq!(r.views, if hired { vec![fee, income] } else { vec![income] });
        assert_eq!(g.start.players[0].money, int(43375).sub(charged).unwrap());
    }
}

/// Rule 18.1 at a year end cannot happen in play (`month_end.rs`); if every player were out, the box is shown and the game ends,
/// with no load, no tones and no rule 17 after it.
#[test]
fn a_halt_at_the_year_end_ends_the_game() {
    let mut g = first_month_end();
    g.turns.out[0] = true;
    let scores = FakeScores::new(vec![]);
    let r = run(&mut g, 4, &[], &scores, noon(0));
    assert_eq!(r.result, Ok(MonthEndOutcome::GameOver));
    assert_eq!(ids(&r.views[2 * CHART_VIEWS + 1..]), ["str_0db6_143d", "str_0db6_1448"]);
}

fn new_year(year: u16) -> (GameState, Vec<View>) {
    let mut g = first_month_end();
    g.calendar.date.year = year;
    g.calendar.play_time_origin = 43000;
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(vec![Entry::Key(Key::Enter), Entry::Key(Key::Enter), Entry::Key(Key::Enter)]);
    let mut clock = ScriptedClock::new(noon(0));
    let mut random = ScriptedRandom::new(&[]);
    let mut ports = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut FakeSpeaker::default(), log: &mut app::ports::NoLog };
    new_year_screen(&mut g, &mut ports).unwrap();
    input.assert_done();
    (g, presenter.views)
}

/// KOM-107 case 5 (`intro-credits.md` 12, M2): in 1999 the box «Вперед» adds 2 to the play-time origin.
#[test]
fn the_1999_box_adds_2() {
    let (g, views) = new_year(1999);
    assert_eq!(ids(&views[2 * CHART_VIEWS..]), ["str_0ab6_18df", "str_0ab6_18e6"]);
    assert_eq!(g.calendar.play_time_origin, 43002);
}

/// `intro-credits.md` 12: other years get «С Новым <year + 1> Годом!» and no change to the origin.
#[test]
fn a_later_year_gets_the_greeting() {
    let (g, views) = new_year(2000);
    assert_eq!(ids(&views[2 * CHART_VIEWS..]), ["str_0ab6_1902", "str_0ab6_190b", "str_0ab6_1914"]);
    assert_eq!(params_of(&views, "str_0ab6_190b"), [vec![Param::Text("2001".into())]]);
    assert_eq!(g.calendar.play_time_origin, 43000);
}

/// `exchange.md` 26, 27: the oil chart first, then the land chart, each titled with its commodity and the year, each ending with
/// a key.
#[test]
fn the_oil_chart_comes_before_the_land_chart() {
    let (_, views) = new_year(2000);
    assert_eq!(ids(&views[..2]), ["str_0ab6_12e1", "str_0ab6_12f4", "str_0ab6_18d3", "str_0ab6_1306", "str_0ab6_130a"]);
    assert_eq!(ids(&views[CHART_VIEWS..CHART_VIEWS + 2]), ["str_0ab6_12e1", "str_0ab6_12f4", "str_0ab6_18d9", "str_0ab6_1306", "str_0ab6_130a"]);
    // KOM-336: the year is a piece of its own after « в », so the presenter can right-align the field before it in 40 columns
    let heading = |name| View::Text(Line::msg("str_0ab6_12f4").then(Line::msg(name)).then(Line::msg("str_0ab6_1306")).then(Line::param(Param::Int(2000))).then(Line::msg("str_0ab6_130a")));
    assert_eq!([&views[1], &views[CHART_VIEWS + 1]], [&heading("str_0ab6_18d3"), &heading("str_0ab6_18d9")]);
    // the row-15 label is each history's lowest price: oil 16, land 160
    let label_15 = |chart: usize| views[chart * CHART_VIEWS + 8].clone();
    assert_eq!(label_15(0), View::ChartLabel { row: 15, label: " 16".into() });
    assert_eq!(label_15(1), View::ChartLabel { row: 15, label: "160".into() });
}

fn bytes(hex: &str) -> [u8; 6] {
    let v: Vec<u8> = (0..6).map(|k| u8::from_str_radix(&hex[2 * k..2 * k + 2], 16).unwrap()).collect();
    v.try_into().unwrap()
}

/// `exchange.md` 28 on the oil prices of `history()` (min 16, max 57): `k = 13.0 / 41` and `step = 41 / 13.0`. 52 scales to
/// 84266a57a236, bar 12; `52 * k - 16 * k` gives 84276a57a236 and `(52 - 16) * 13.0 / 41` 84256a57a236. The labels of rows 3 and 9
/// are 866327766257 and 86b2133bb10b; `(15 - row) * 41 / 13.0 + 16` gives 866227766257 and 86b1133bb10b.
#[test]
fn the_chart_scale_follows_the_listing() {
    let s = ChartScale::of(&history().oil).unwrap();
    assert_eq!((s.min, s.k.to_bytes(), s.step.to_bytes()), (int(16), bytes("7f77256a5722"), bytes("82d9899dd849")));
    let scaled = s.scaled(int(52)).unwrap();
    assert_eq!((scaled.to_bytes(), scaled.round().unwrap() + 1), (bytes("84266a57a236"), 12));
    assert_eq!((s.label(3).unwrap().to_bytes(), s.label(9).unwrap().to_bytes(), s.label(15).unwrap()), (bytes("866327766257"), bytes("86b2133bb10b"), int(16)));
}

/// `exchange.md` 29: the bars of the lowest and the highest price are 1 and 14 rows, one bar per month column in order.
#[test]
fn bars_run_from_1_to_14_rows() {
    let (_, views) = new_year(2000);
    let bars: Vec<(u8, i32)> = views[..CHART_VIEWS].iter().filter_map(|v| if let View::ChartBar { month, height } = v { Some((*month, *height)) } else { None }).collect();
    assert_eq!((bars[7], bars[8], bars.len()), ((8, 1), (9, 14), 12));
    assert_eq!(bars.iter().map(|b| b.0).collect::<Vec<_>>(), (1..=12).collect::<Vec<_>>());
}

/// PR-110a SPEC 1: the labels (0AB6:1651-16D9), then all twelve month names (0AB6:16E4-171B), then the bars (0AB6:1723-18BB).
#[test]
fn the_month_names_come_after_the_labels_and_before_the_bars() {
    let (_, views) = new_year(2000);
    let kind = |v: &View| match v {
        View::ChartLabel { .. } => "label",
        View::ChartMonths => "months",
        View::ChartBar { .. } => "bar",
        _ => "text",
    };
    let order: Vec<&str> = views[..CHART_VIEWS].iter().map(kind).collect();
    let want = [vec!["text"; 2], vec!["label"; 7], vec!["months"], vec!["bar"; 12]].concat();
    assert_eq!(order, want);
    assert_eq!(flat_ids(&views[9..10]), MONTH_NAMES.map(|m| m.0));
}

/// `exchange.md` F-4: twelve equal prices divide by zero, the original's runtime error 200.
#[test]
fn equal_prices_are_a_division_by_zero() {
    assert_eq!(ChartScale::of(&[int(30); 12]), Err(Real48Error::DivZero));
}

/// Review r1 SPEC 1: each chart bar's `Delay(80)` and `Delay(50)` run whatever `sound_on` is (only `Crt.Sound` is gated,
/// 0AB6:172E-1733); with sound on the 1999 tune adds its four `PlayNote`s of 2, 2, 2 and 8 units of 100 ms (0DB6:194F) and its
/// three `Delay(50)` (0AB6:1991-19DF, KOM-143 Q5), and the year end eleven `Delay(100)` tones (0000:0B16-0B4A); the month-end
/// beep's `Delay(100)` is not gated (0000:109D-10B4). The «Вперед» box clicks with `Delay(2)` after its key, ungated too
/// (0DB6:0AB2-0AC4).
#[test]
fn the_month_end_delays_follow_the_listing() {
    let bars: Vec<u32> = [80, 50].repeat(24);
    for sound_on in [false, true] {
        let mut g = first_month_end();
        g.sound_on = sound_on;
        let scores = FakeScores::new(vec![(0, Ok(ScoreTable::empty()))]);
        let r = run(&mut g, 3, &rule_17_draws(), &scores, noon(0));
        let (tune, tones) = if sound_on { (vec![200, 50, 200, 50, 200, 50, 800], vec![100; 11]) } else { (vec![], vec![]) };
        assert_eq!(r.slept, [bars.clone(), tune, vec![2], tones, vec![100]].concat(), "sound_on = {sound_on}");
    }
}

/// The month-end beep's `Delay(100)` without a year end.
#[test]
fn a_plain_month_end_sleeps_only_the_beep() {
    let mut g = first_month_end();
    g.calendar.date = Date { day_of_month: 32, month: 5, year: 2000 };
    g.calendar.year_number = 1;
    g.calendar.month_number = 17;
    g.turns.money_snapshot = g.start.players[0].money;
    g.sound_on = true;
    let r = run(&mut g, 0, &[vec![real(0x8000_0000)], rule_17_draws()].concat(), &FakeScores::new(vec![]), noon(0));
    assert_eq!(r.slept, [100]);
}

/// Records the clock's milliseconds at each chart bar, and at the month names, when they are shown.
struct BarTimes {
    clock: ScriptedClock,
    at: Vec<u32>,
}
impl Presenter for BarTimes {
    fn show(&mut self, view: View) {
        if let View::ChartBar { .. } | View::ChartMonths = view {
            self.at.push(self.clock.ms());
        }
    }
    fn cue(&mut self, _: SoundCue) {}
}

/// KOM-136 r2 SPEC 21: each bar is drawn after its own `Delay(80)` and `Delay(50)` (0AB6:1782, 0AB6:1790, then the bar's `WriteAt`
/// up to 0AB6:18BB), so bar k of a chart shows 130 × k ms after the chart starts, not all at once.
#[test]
fn each_bar_follows_its_two_delays() {
    let mut g = first_month_end();
    g.calendar.date.year = 2000;
    let mut clock = ScriptedClock::new(noon(0));
    let mut presenter = BarTimes { clock: clock.clone(), at: vec![] };
    let mut input = FakeInput::new((0..3).map(|_| Entry::Key(Key::Enter)).collect());
    let mut random = ScriptedRandom::new(&[]);
    new_year_screen(&mut g, &mut Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut FakeSpeaker::default(), log: &mut app::ports::NoLog }).unwrap();
    input.assert_done();
    let start = 12 * 3600 * 1000;
    // the month names before the first delay, then each bar 130 ms after the one before
    let oil: Vec<u32> = (0..=12).map(|k| start + 130 * k).collect();
    assert_eq!(presenter.at[..13], oil[..]);
}

/// The bar heights of `history()`: `Round((p - 16) × 13 / 41) + 1` of its oil prices (minimum 16, maximum 57); the land
/// prices are ten times these, so the same heights.
const OIL_BARS: [i32; 12] = [3, 6, 1, 10, 12, 8, 5, 1, 14, 7, 9, 4];

/// KOM-143: the month end's tones, with `sound_on` and without. Each bar sounds `Round(h / 12 × 261.6255653 + 1)` Hz only with
/// sound on, and `NoSound` follows its `Delay(80)` either way (0AB6:172E-178B). In 1999 the tune is E1 E1 E1 C1 (41.20 and
/// 32.70 Hz of equal temperament from C1 = 32.7032, rounded). The «Вперед» box clicks at 1000 Hz either way. With sound on
/// the year end runs 1200 down to 200 Hz with no `NoSound` between or after (0000:0B16-0B4A); the month-end beep of
/// `month × 100` Hz (here month 1: 100 Hz) then plays, `NoSound` after it, whatever `sound_on` is (0000:109D-10B4).
#[test]
fn the_month_end_tones_follow_the_listing() {
    for sound_on in [false, true] {
        let mut g = first_month_end();
        g.sound_on = sound_on;
        let scores = FakeScores::new(vec![(0, Ok(ScoreTable::empty()))]);
        let r = run(&mut g, 3, &rule_17_draws(), &scores, noon(0));
        let heights = |h: &[i32]| -> Vec<Tone> {
            h.iter().flat_map(|&h| if sound_on { vec![Tone::Sound((h as f64 / 12.0 * 261.6255653 + 1.0).round() as u16), Tone::NoSound] } else { vec![Tone::NoSound] }).collect()
        };
        let charts = [heights(&OIL_BARS), heights(&OIL_BARS)].concat();
        let tune: Vec<Tone> = if sound_on { [41, 41, 41, 33].iter().flat_map(|&hz| [Tone::Sound(hz), Tone::NoSound]).collect() } else { vec![] };
        let year: Vec<Tone> = if sound_on { (1..=11).map(|i| Tone::Sound((13 - i) * 100)).collect() } else { vec![] };
        let want = [charts, tune, vec![Tone::Sound(1000), Tone::NoSound], year, vec![Tone::Sound(100), Tone::NoSound]].concat();
        assert_eq!(r.tones, want, "sound_on = {sound_on}");
    }
}

/// KOM-257 (`taxes.md` rules 3 to 10, 0000:031A-08E9): each charge's cell changes where the original changes it between the boxes:
/// the snapshot after the fee's box, the heating oil after the share's box (0000:0478→04A3), the money only after the last box.
/// Each row stops at the box named, with exactly the draws made before it.
#[test]
fn the_month_end_changes_its_cells_between_the_boxes() {
    let money = |x| vec![Param::Money(format_money(x, true).unwrap())];
    let bill = |title: Line, text: &'static str, x| View::MessageBox { title, text: Line::with(text, money(x)) };
    let tax = int(10125).div(int(100)).unwrap();
    let fee = bill(Line::with("ds_05ed", vec![]), "str_0000_0189", int(250));
    let income = bill(Line::msg("str_0000_01a3"), "str_0000_01b7", tax);
    let share = bill(Line::msg("str_0000_01cf"), "str_0000_01d5", int(5).mul(int(3375)).unwrap().div(int(100)).unwrap());
    let house = bill(Line::msg("str_0000_01dd"), "str_0000_01e9", int(7).div(int(100)).unwrap().mul(int(6676)).unwrap());
    let usage = vec![real(0x8000_0000), Draw::Random { n: 15, value: 0 }];
    // (month, detective hired, mafia share, keys before the box that waits, that box, the draws before it, snapshot, oil)
    let rows = [
        (5, true, 0, 0, fee, vec![], 40000, 177),
        (5, true, 0, 1, income.clone(), vec![], 43375, 177),
        (5, false, 5, 1, share, vec![], 43375, 177),
        (6, false, 0, 1, house, usage, 43375, 172),
    ];
    for (month, hired, percent, keys, want, draws, snapshot, oil) in rows {
        let mut g = first_month_end();
        g.calendar.date = Date { day_of_month: 32, month, year: 2000 };
        g.calendar.year_number = 1;
        g.calendar.month_number = 17;
        g.turns.money_snapshot = int(40000);
        g.start.players[0].mafia_share_percent = percent;
        g.events.mafia.detective_hired[0] = hired;
        g.events.mafia.detective_fee_due[0] = int(250);
        g.events.mafia.hired_detective[0] = 6;
        let scores = FakeScores::new(vec![]);
        stop_at_box(&draws, want, |presenter, random| {
            let mut input = FakeInput::new((0..keys).map(|_| Entry::Key(Key::Enter)).collect());
            let mut clock = ScriptedClock::new(noon(0));
            let mut speaker = FakeSpeaker::default();
            let mut ports = Ports { presenter, input: &mut input, clock: &mut clock, random, speaker: &mut speaker, log: &mut app::ports::NoLog };
            let _ = MonthEnd::new(&scores).run(&mut g, &mut ports);
        });
        let pl = g.start.players[0];
        assert_eq!((g.turns.money_snapshot, pl.oil, pl.money), (int(snapshot), int(oil), int(43375)), "box {keys} in month {month}");
    }
}
