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
use domain::real48::Real48;
use domain::start::{Player, PriceHistory, Rates, StartState, MAX_PLAYERS};
use support::*;

const BC: [u8; 6] = [0x84, 0x2e, 0x60, 0xa5, 0x8b, 0x72];

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

fn real(seed: u32) -> Draw {
    Draw::Real(random_real_of(seed))
}

fn rule_17_draws() -> Vec<Draw> {
    vec![real(0x3361_5B7D), real(0xF7FB_3D72), real(0xDF26_FB3B), real(0x2725_5428), real(0xFFFF_FFFF), real(0xFFFF_FFFF)]
}

fn history() -> PriceHistory {
    let oil = [23, 31, 17, 44, 52, 38, 29, 16, 57, 35, 41, 26].map(int);
    PriceHistory { land: oil.map(|x| x.mul(int(10)).unwrap()), oil }
}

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

const CHART_VIEWS: usize = 2 + 7 + 1 + 12;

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

#[test]
fn the_month_end_clears_the_exchange_flag() {
    let mut g = first_month_end();
    g.exchange = domain::exchange::Exchange { closed: true, closing_reason: 4, ..Default::default() };
    let scores = FakeScores::new(vec![(0, Ok(ScoreTable::empty()))]);
    run(&mut g, 3, &rule_17_draws(), &scores, noon(0)).result.unwrap();
    assert_eq!(g.exchange, domain::exchange::Exchange { closed: false, closing_reason: 4, ..Default::default() });
}

#[test]
fn year_number_0_skips_the_score_steps() {
    let mut g = first_month_end();
    g.start.players[0].rating = int(1);
    let scores = FakeScores::new(vec![(0, Ok(ScoreTable::empty()))]);
    run(&mut g, 3, &rule_17_draws(), &scores, noon(0)).result.unwrap();
    assert_eq!((g.calendar.play_seconds[0], g.score, g.start.players[0].rating), (800, 206, int(1)));
}

fn second_players_year_end() -> GameState {
    let mut g = first_month_end();
    g.high_scores = app::main_screen::HighScores { table: ScoreTable::empty(), rank: 0, rank_table: 0, stale: false };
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
    g.start.players[1] = Player { money: int(69371), land: Real48::ZERO, rating: int(1), ..g.start.players[0] };
    g.turns.money_snapshot = int(69371);
    g.start.players[0].rating = int(370);
    g
}

#[test]
fn a_later_year_end_inserts_and_shows_the_score() {
    let mut g = second_players_year_end();
    let zero = Draw::Real(Real48::ZERO);
    let draws = [vec![real(0x8000_0000)], vec![zero; 4], vec![real(0xFFFF_FFFF); 2]].concat();
    let scores = FakeScores::new(vec![(1, Ok(ScoreTable::empty()))]);
    let r = run(&mut g, 5, &with_rebuild(draws), &scores, noon(10));
    assert_eq!(r.result, Ok(MonthEndOutcome::PlayOn));
    assert_eq!(g.high_scores.rank, 1);
    assert_eq!((g.calendar.play_seconds[1], g.score), (1603, 202));
    assert_eq!((g.start.players[1].rating.to_bytes(), g.start.players[0].rating), (BC, int(370)));
    assert_eq!((g.start.rates.lent_percent, g.start.rates.credit_percent), (40, 40));
    let greeting = Line::with("str_0ab6_190b", vec![Param::Text("2001".into())]).then(Line::msg("str_0ab6_1914"));
    let after_charts = [
        View::MessageBox { title: Line::msg("str_0ab6_1902"), text: greeting },
        View::MainScreenRestore,
    ];
    assert_eq!(r.views[2 * CHART_VIEWS..2 * CHART_VIEWS + 2], after_charts);
    let View::HighScores { year, rows, highlight } = &r.views[2 * CHART_VIEWS + 3] else { panic!("{:?}", r.views) };
    assert_eq!((*year, *highlight), (2000, Some(1)));
    assert_eq!((&rows[0].name, rows[0].score, rows[0].time.as_str(), rows[0].date.as_str()), (&Line::name("b"), 202, "00:26:43", "27-09-91"));
    assert_eq!(rows.len(), 1, "the empty table's placeholder rows are not shown");
    let turn_box = View::MessageBox { title: Line::msg("str_0db6_1469"), text: Line::named("a", "str_0db6_1475") };
    assert_eq!(r.views[2 * CHART_VIEWS + 2..], [View::SaveScreen, r.views[2 * CHART_VIEWS + 3].clone(), View::HighScoresClose, turn_box]);
    assert_eq!((g.turns.current, g.calendar.date.year, g.calendar.year_number, g.calendar.play_time_origin), (1, 2001, 2, 43803));
}

#[test]
fn after_a_quits_wrap_the_year_end_uses_that_years_table() {
    let mut g = second_players_year_end();
    g.start.players[0] = Player { rating: Real48::ZERO, ..g.start.players[1] };
    g.calendar.play_seconds[0] = 1000;
    g.calendar.date = Date { day_of_month: 9, month: 3, year: 2000 };
    g.high_scores.table = named_table("old");
    let mut input = FakeInput::new(vec![Entry::Key(Key::Char('1')), Entry::Key(Key::Enter)]);
    let (mut presenter, mut clock) = (FakePresenter::default(), ScriptedClock::new(noon(0)));
    let mut random = ScriptedRandom::new(&[Draw::Real(Real48::ZERO); 24]);
    let mut ports = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut FakeSpeaker::default(), log: &mut app::ports::NoLog };
    app::quit::quit(&mut g, &mut ports).unwrap();
    input.assert_done();
    random.finish();
    assert_eq!((g.turns.current, g.calendar.date.year, g.calendar.year_number), (1, 2001, 2));
    g.calendar.date = Date { day_of_month: 32, month: 12, year: 2001 };
    let scores = FakeScores::new(vec![(1, Ok(named_table("z"))), (2, Ok(ScoreTable::empty()))]);
    let r = run(&mut g, 5, &year_end_draws(), &scores, noon(10));
    assert_eq!(r.result, Ok(MonthEndOutcome::PlayOn));
    let saves = scores.saves.borrow();
    assert_eq!(saves.iter().map(|(n, _)| *n).collect::<Vec<_>>(), [1]);
    let mut names: Vec<_> = saves[0].1.rows.iter().filter(|r| r.is_entry()).map(|r| r.name.as_str()).collect();
    names.sort();
    assert_eq!(names, ["a", "z"]);
    let View::HighScores { year, highlight, .. } = r.views.iter().find(|v| matches!(v, View::HighScores { .. })).unwrap() else { unreachable!() };
    assert_eq!((*year, *highlight, g.high_scores.rank, g.high_scores.rank_table), (2001, Some(1), 1, 1), "«a» above «z»'s score 1");
    assert_eq!((g.calendar.date.year, g.calendar.year_number, g.high_scores.table.clone()), (2002, 3, ScoreTable::empty()));
}

fn named_table(name: &str) -> ScoreTable {
    let mut t = ScoreTable::empty();
    t.rows[0].name = name.into();
    t.rows[0].score = 1;
    t
}

fn year_end_draws() -> Vec<Draw> {
    [vec![real(0x8000_0000)], vec![Draw::Real(Real48::ZERO); 4], vec![real(0xFFFF_FFFF); 2]].concat()
}

fn with_rebuild(draws: Vec<Draw>) -> Vec<Draw> {
    [&draws[..1], &[Draw::Real(Real48::ZERO); 48], &draws[1..]].concat()
}

#[test]
fn the_year_end_writes_table_year_number_minus_1() {
    let mut g = second_players_year_end();
    let scores = FakeScores::new(vec![(1, Ok(ScoreTable::empty()))]);
    run(&mut g, 5, &with_rebuild(year_end_draws()), &scores, noon(10)).result.unwrap();
    let saves = scores.saves.borrow();
    assert_eq!(saves.iter().map(|(n, _)| *n).collect::<Vec<_>>(), [0]);
    assert_eq!((saves[0].1.rows[0].name.as_str(), saves[0].1.rows[0].score), ("b", 202));
    assert_eq!(saves[0].1.rows[1..], ScoreTable::empty().rows[1..]);
}

#[test]
fn a_two_player_year_end_keeps_the_first_players_row() {
    let mut g = second_players_year_end();
    g.turns.current = 1;
    g.start.players.swap(0, 1);
    g.start.players[1].rating = int(370);
    let scores = FakeScores::new(vec![]);
    run(&mut g, 5, &with_rebuild(year_end_draws()), &scores, noon(10)).result.unwrap();
    assert_eq!((g.turns.current, g.calendar.date.year, g.calendar.year_number), (2, 2000, 1), "no wrap");
    assert_eq!(g.high_scores.table, scores.saves.borrow()[0].1, "table 0 read back as written");
    assert_eq!(g.high_scores.table.rows[0].name, "a");
}

#[test]
fn a_failed_write_does_not_stop_the_year_end() {
    let mut g = second_players_year_end();
    let scores = FakeScores::new(vec![(1, Ok(ScoreTable::empty()))]).failing_saves(vec![SaveProblem::Unwritable]);
    assert_eq!(run(&mut g, 5, &with_rebuild(year_end_draws()), &scores, noon(10)).result, Ok(MonthEndOutcome::PlayOn));
    assert_eq!((scores.saves.borrow().len(), g.turns.current, g.calendar.year_number), (1, 1, 2));
}

#[test]
fn the_new_years_table_is_loaded_through_the_port() {
    let mut g = second_players_year_end();
    let zero = Draw::Real(Real48::ZERO);
    let draws = [vec![real(0x8000_0000)], vec![zero; 4], vec![real(0xFFFF_FFFF); 2]].concat();
    let mut table = ScoreTable::empty();
    table.rows[0].score = 999;
    let scores = FakeScores::new(vec![(1, Ok(table.clone()))]);
    assert_eq!(run(&mut g, 5, &with_rebuild(draws), &scores, noon(10)).table, table);
    assert_eq!(g.high_scores.rank, 1, "fault 1: the load keeps the rank of the row inserted into the year before");
}

#[test]
fn a_refused_table_is_the_empty_one() {
    let mut g = first_month_end();
    let scores = FakeScores::new(vec![(0, Err(ScoreProblem::NotAFile))]);
    assert_eq!(run(&mut g, 3, &rule_17_draws(), &scores, noon(0)).table, ScoreTable::empty());
}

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

#[test]
fn a_land_bill_shows_the_sum_the_cash_fell_by() {
    let mut g = first_month_end();
    g.calendar.date = Date { day_of_month: 32, month: 4, year: 2000 };
    g.calendar.year_number = 1;
    g.calendar.month_number = 16;
    g.turns.money_snapshot = int(43375);
    let scores = FakeScores::new(vec![]);
    let r = run(&mut g, 1, &[vec![real(0x8000_0000), Draw::Random { n: 7, value: 0 }], rule_17_draws()].concat(), &scores, noon(0));
    assert_eq!(r.result, Ok(MonthEndOutcome::PlayOn));
    assert_eq!(g.start.rates.land_fee, int(1).div(int(100)).unwrap());
    let fell_by = int(43375).sub(g.start.players[0].money).unwrap();
    let shown = Line::with("str_0000_01e9", vec![Param::Money(format_money(fell_by, true).unwrap())]);
    assert_eq!(r.views, [View::MessageBox { title: Line::msg("str_0000_01f4"), text: shown }]);
}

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
    new_year_of(g)
}

fn new_year_of(mut g: GameState) -> (GameState, Vec<View>) {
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

#[test]
fn the_1999_box_adds_2() {
    let (g, views) = new_year(1999);
    assert_eq!(ids(&views[2 * CHART_VIEWS..]), ["str_0ab6_18df", "str_0ab6_18e6"]);
    assert_eq!(g.calendar.play_time_origin, 43002);
}

#[test]
fn a_later_year_gets_the_greeting() {
    let (g, views) = new_year(2000);
    assert_eq!(ids(&views[2 * CHART_VIEWS..]), ["str_0ab6_1902", "str_0ab6_190b", "str_0ab6_1914"]);
    assert_eq!(params_of(&views, "str_0ab6_190b"), [vec![Param::Text("2001".into())]]);
    assert_eq!(g.calendar.play_time_origin, 43000);
}

#[test]
fn the_oil_chart_comes_before_the_land_chart() {
    let (_, views) = new_year(2000);
    assert_eq!(ids(&views[..2]), ["str_0ab6_12e1", "str_0ab6_12f4", "str_0ab6_18d3", "str_0ab6_1306", "str_0ab6_130a"]);
    assert_eq!(ids(&views[CHART_VIEWS..CHART_VIEWS + 2]), ["str_0ab6_12e1", "str_0ab6_12f4", "str_0ab6_18d9", "str_0ab6_1306", "str_0ab6_130a"]);
    let heading = |name| View::Text(Line::msg("str_0ab6_12f4").then(Line::msg(name)).then(Line::msg("str_0ab6_1306")).then(Line::param(Param::Int(2000))).then(Line::msg("str_0ab6_130a")));
    assert_eq!([&views[1], &views[CHART_VIEWS + 1]], [&heading("str_0ab6_18d3"), &heading("str_0ab6_18d9")]);
    let label_15 = |chart: usize| views[chart * CHART_VIEWS + 8].clone();
    assert_eq!(label_15(0), View::ChartLabel { row: 15, label: " 16".into() });
    assert_eq!(label_15(1), View::ChartLabel { row: 15, label: "160".into() });
}

fn bytes(hex: &str) -> [u8; 6] {
    let v: Vec<u8> = (0..6).map(|k| u8::from_str_radix(&hex[2 * k..2 * k + 2], 16).unwrap()).collect();
    v.try_into().unwrap()
}

#[test]
fn the_chart_scale_follows_the_listing() {
    let s = ChartScale::of(&history().oil).unwrap();
    assert_eq!((s.min, s.k.to_bytes(), s.step.to_bytes()), (int(16), bytes("7f77256a5722"), bytes("82d9899dd849")));
    let scaled = s.scaled(int(52)).unwrap();
    assert_eq!((scaled.to_bytes(), scaled.round().unwrap() + 1), (bytes("84266a57a236"), 12));
    assert_eq!((s.label(3).unwrap().to_bytes(), s.label(9).unwrap().to_bytes(), s.label(15).unwrap()), (bytes("866327766257"), bytes("86b2133bb10b"), int(16)));
}

#[test]
fn bars_run_from_1_to_14_rows() {
    let (_, views) = new_year(2000);
    let bars: Vec<(u8, i32)> = views[..CHART_VIEWS].iter().filter_map(|v| if let View::ChartBar { month, height } = v { Some((*month, *height)) } else { None }).collect();
    assert_eq!((bars[7], bars[8], bars.len()), ((8, 1), (9, 14), 12));
    assert_eq!(bars.iter().map(|b| b.0).collect::<Vec<_>>(), (1..=12).collect::<Vec<_>>());
}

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

#[test]
fn equal_prices_scale_by_zero() {
    let s = ChartScale::of(&[int(30); 12]).unwrap();
    assert_eq!(s, ChartScale { min: int(30), k: Real48::ZERO, step: Real48::ZERO });
    assert_eq!((s.scaled(int(30)).unwrap(), s.label(3).unwrap(), s.label(15).unwrap()), (Real48::ZERO, int(30), int(30)));
}

#[test]
fn a_flat_year_draws_flat_bars() {
    let mut g = first_month_end();
    g.calendar.date.year = 2000;
    g.start.history.oil = [int(30); 12];
    let (_, views) = new_year_of(g);
    let chart = &views[..CHART_VIEWS];
    let labels: Vec<&View> = chart.iter().filter(|v| matches!(v, View::ChartLabel { .. })).collect();
    assert_eq!(labels, (3..=15u8).step_by(2).map(|row| View::ChartLabel { row, label: " 30".into() }).collect::<Vec<_>>().iter().collect::<Vec<_>>());
    let bars: Vec<View> = (1..=12u8).map(|month| View::ChartBar { month, height: 1 }).collect();
    assert_eq!(chart.iter().filter(|v| matches!(v, View::ChartBar { .. })).cloned().collect::<Vec<_>>(), bars);
    assert_eq!(views[CHART_VIEWS + 8], View::ChartLabel { row: 15, label: "160".into() });
}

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
}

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
    let oil: Vec<u32> = (0..=12).map(|k| start + 130 * k).collect();
    assert_eq!(presenter.at[..13], oil[..]);
}

const OIL_BARS: [i32; 12] = [3, 6, 1, 10, 12, 8, 5, 1, 14, 7, 9, 4];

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

#[test]
fn the_month_end_changes_its_cells_between_the_boxes() {
    let money = |x| vec![Param::Money(format_money(x, true).unwrap())];
    let bill = |title: Line, text: &'static str, x| View::MessageBox { title, text: Line::with(text, money(x)) };
    let tax = int(10125).div(int(100)).unwrap();
    let fee = bill(Line::with("ds_05ed", vec![]), "str_0000_0189", int(250));
    let income = bill(Line::msg("str_0000_01a3"), "str_0000_01b7", tax);
    let share = bill(Line::msg("str_0000_01cf"), "str_0000_01d5", int(5).mul(int(3375)).unwrap().div(int(100)).unwrap());
    let house = bill(Line::msg("str_0000_01dd"), "str_0000_01e9", int(6676).mul(int(8).div(int(100)).unwrap()).unwrap());
    let usage = vec![real(0x8000_0000), Draw::Random { n: 15, value: 0 }];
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

#[test]
fn the_money_snapshot_waits_for_the_turn_box() {
    let mut g = second_players_year_end();
    let scores = FakeScores::new(vec![]);
    let turn_box = View::MessageBox { title: Line::msg("str_0db6_1469"), text: Line::named("a", "str_0db6_1475") };
    stop_at_box(&[real(0x8000_0000)], turn_box, |presenter, random| {
        let mut input = FakeInput::new((0..4).map(|_| Entry::Key(Key::Enter)).collect());
        let mut clock = ScriptedClock::new(noon(10));
        let mut speaker = FakeSpeaker::default();
        let mut ports = Ports { presenter, input: &mut input, clock: &mut clock, random, speaker: &mut speaker, log: &mut app::ports::NoLog };
        let _ = MonthEnd::new(&scores).run(&mut g, &mut ports);
    });
    assert_eq!((g.turns.current, g.turns.money_snapshot), (1, int(69371)));
}
