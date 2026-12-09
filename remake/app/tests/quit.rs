mod support;
use app::bankruptcy::Ports;
use app::high_scores::{show_last_years_table, show_year_results};
use app::main_screen::{GameState, HighScores};
use app::ports::*;
use app::property::property_visit;
use app::quit::{normal_end, quit, QuitEnd};
use domain::high_scores::ScoreTable;
use domain::bank::Accounts;
use domain::calendar::{Calendar, Date, Turns};
use domain::market::{buy_car, Held, Market, Purchase};
use domain::real48::Real48;
use domain::start::{Player, PriceHistory, Rates, StartState, MAX_PLAYERS};
use support::*;

const NAMES: [&str; 3] = ["a", "b", "c"];
const MARCH_9: Date = Date { day_of_month: 9, month: 3, year: 2000 };

fn game(count: u8, current: u8) -> GameState {
    let zero = Real48::ZERO;
    let mut players = [Player::default(); MAX_PLAYERS];
    players.iter_mut().zip(1..).for_each(|(pl, p)| pl.money = Real48::from_i32(100 * p));
    let start = StartState {
        player_count: count,
        players,
        rates: Rates { house_fee: zero, land_fee: zero, income_tax: zero, credit_percent: 9, lent_percent: 7, car_insurance_percent: 50, house_insurance_percent: 50 },
        market: Market::default(),
        history: PriceHistory { land: [zero; 12], oil: [zero; 12] },
        oil_usage: zero,
        game_speed_divisor: 2,
    };
    let turns = Turns { current, round_wrapped: false, ..Turns::at_start(count) };
    let mut calendar = Calendar::at_start();
    calendar.date = MARCH_9;
    let names = NAMES[..usize::from(count)].iter().map(|n| n.to_string()).collect();
    GameState { start, turns, calendar, accounts: [Accounts::default(); MAX_PLAYERS], names, score: 0, sound_on: false, borrow_count: 0, events: domain::events::EventState::default(), music: None, high_scores: Default::default(), exchange: Default::default() }
}

fn run(g: &mut GameState, keys: &[Key]) -> (QuitEnd, Vec<View>) {
    run_with(g, keys, 0)
}

const REBUILD: usize = 24;
fn run_with(g: &mut GameState, keys: &[Key], draws: usize) -> (QuitEnd, Vec<View>) {
    let mut input = FakeInput::new(keys.iter().map(|&k| Entry::Key(k)).collect());
    let mut presenter = FakePresenter::default();
    let mut clock = ScriptedClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    let mut random = ScriptedRandom::new(&vec![Draw::Real(Real48::ZERO); draws]);
    let end = {
        let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut FakeSpeaker::default(), log: &mut app::ports::NoLog };
        quit(g, &mut p).unwrap()
    };
    input.assert_done();
    (end, presenter.views)
}

fn ids(views: &[View]) -> Vec<&str> {
    flat_ids(views)
}

#[test]
fn the_box_carries_the_name() {
    let (_, views) = run(&mut game(2, 2), &[Key::Enter]);
    assert_eq!(views, [View::MessageBox { title: Line::msg("str_0000_5a5a"), text: Line::named("b", "str_0000_5a66") }]);
}

#[test]
fn one_and_capital_y_end_the_game() {
    for key in [Key::Char('1'), Key::Char('Y')] {
        let mut g = game(1, 1);
        let (end, views) = run(&mut g, &[key]);
        assert_eq!(end, QuitEnd::GameOver, "{key:?}");
        assert_eq!(ids(&views), ["str_0000_5a5a", "str_0000_5a66"], "{key:?}: no other box");
        assert_eq!((g.turns.out[0], g.turns.current, g.turns.quit_flag), (true, 1, true), "{key:?}");
        assert_eq!(g.calendar.date, Date { day_of_month: 1, month: 1, year: 2000 }, "{key:?}");
    }
}

#[test]
fn any_other_key_clears_quit_flag_and_play_goes_on() {
    for key in [Key::Char('y'), Key::Char('2'), Key::Char('N'), Key::Esc, Key::Enter, Key::F(1)] {
        let mut g = game(2, 1);
        let turns = g.turns;
        let (end, views) = run(&mut g, &[key]);
        assert_eq!(end, QuitEnd::PlayOn, "{key:?}");
        assert_eq!(views.len(), 1, "{key:?}: only the quit box");
        assert_eq!((g.turns, g.calendar.date), (Turns { quit_flag: false, ..turns }, MARCH_9), "{key:?}");
    }
}

#[test]
fn a_quit_passes_the_turn_with_its_box() {
    let mut g = game(2, 2);
    let (end, views) = run_with(&mut g, &[Key::Char('1'), Key::Enter], REBUILD);
    assert_eq!(end, QuitEnd::PlayOn);
    assert_eq!(views[1..], [View::MessageBox { title: Line::msg("str_0db6_1469"), text: Line::named("a", "str_0db6_1475") }]);
    assert_eq!((g.turns.out[1], g.turns.current, g.turns.quit_flag), (true, 1, false));
    assert_eq!(g.turns.money_snapshot, Real48::from_i32(100));
    assert_eq!(g.calendar.date, Date { day_of_month: 1, month: 1, year: 2001 });
}

#[test]
fn f8_after_a_quits_wrap_shows_the_loaded_table() {
    let mut g = game(2, 2);
    g.calendar.year_number = 1;
    g.high_scores = HighScores { table: table_of("old"), rank: 1, rank_table: 0, stale: false };
    run_with(&mut g, &[Key::Char('1'), Key::Enter], REBUILD);
    assert_eq!((g.calendar.date.year, g.calendar.year_number, g.high_scores.stale), (2001, 2, true));
    let scores = FakeScores::new(vec![(1, Ok(table_of("z")))]);
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(vec![Entry::Key(Key::Enter)]);
    let mut clock = ScriptedClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut ScriptedRandom::new(&[]), speaker: &mut FakeSpeaker::default(), log: &mut app::ports::NoLog };
    show_last_years_table(&mut p, &mut g, &scores).unwrap();
    scores.assert_done();
    let View::HighScores { year, rows, highlight } = &presenter.views[1] else { panic!("{:?}", presenter.views) };
    assert_eq!((*year, rows.iter().map(|r| r.name.clone()).collect::<Vec<_>>(), *highlight), (2001, vec![Line::name("z")], None));
    assert_eq!((g.high_scores.table.clone(), g.high_scores.rank_table, g.high_scores.stale), (table_of("z"), 0, false));
}

#[test]
fn after_a_quits_wrap_the_game_end_lights_the_rank_in_its_own_table() {
    let mut g = game(2, 2);
    g.calendar.year_number = 1;
    g.high_scores = HighScores { table: table_of("old"), rank: 1, rank_table: 0, stale: false };
    run_with(&mut g, &[Key::Char('1'), Key::Enter], REBUILD);
    assert_eq!((g.turns.current, g.calendar.year_number), (1, 2));
    assert_eq!(run(&mut g, &[Key::Char('1')]).0, QuitEnd::GameOver);
    let scores = FakeScores::new(vec![(0, Ok(table_of("a"))), (1, Ok(table_of("z")))]);
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(vec![Entry::Key(Key::Enter); 2]);
    let mut clock = ScriptedClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut ScriptedRandom::new(&[]), speaker: &mut FakeSpeaker::default(), log: &mut app::ports::NoLog };
    show_year_results(&mut p, &mut g, &scores).unwrap();
    scores.assert_done();
    input.assert_done();
    let lit: Vec<_> = presenter.views.iter().filter_map(|v| if let View::HighScores { year, highlight, .. } = v { Some((*year, *highlight)) } else { None }).collect();
    assert_eq!(lit, [(2000, Some(1)), (2001, None)]);
}

#[test]
fn a_quit_without_a_step_keeps_an_earlier_wraps_mark() {
    let mut g = game(3, 1);
    g.turns.out[2] = true;
    g.calendar.year_number = 2;
    g.high_scores.stale = true;
    run_with(&mut g, &[Key::Char('1'), Key::Enter], REBUILD);
    assert_eq!((g.turns.current, g.calendar.year_number, g.high_scores.stale), (2, 2, true));
}

#[test]
fn a_quit_before_the_first_year_end_keeps_year_number_0() {
    let mut g = game(2, 2);
    g.calendar.date = Date::AT_START;
    run_with(&mut g, &[Key::Char('1'), Key::Enter], REBUILD);
    assert_eq!((g.turns.current, g.calendar.date.year, g.calendar.year_number, g.high_scores.stale), (1, 2000, 0, false));
}

fn table_of(name: &str) -> ScoreTable {
    let mut t = ScoreTable::empty();
    t.rows[0].name = name.into();
    t.rows[0].score = 7;
    t
}

#[test]
fn a_quit_without_a_wrap_keeps_the_year() {
    let mut g = game(2, 1);
    let (end, _) = run_with(&mut g, &[Key::Char('Y'), Key::Enter], REBUILD);
    assert_eq!((end, g.turns.current, g.calendar.date), (QuitEnd::PlayOn, 2, Date { day_of_month: 1, month: 1, year: 2000 }));
}

#[test]
fn the_last_player_in_quitting_ends_the_game() {
    let mut g = game(3, 2);
    g.turns.out[0] = true;
    g.turns.out[2] = true;
    g.calendar.year_number = 1;
    let (end, views) = run(&mut g, &[Key::Char('1')]);
    assert_eq!((end, views.len(), g.turns.current), (QuitEnd::GameOver, 1, 2), "only the quit box");
    assert_eq!(g.calendar.date, Date { day_of_month: 1, month: 1, year: 2000 });
    assert_eq!((g.calendar.year_number, g.high_scores.stale), (1, false), "no step, so the game end shows table 0 only");
}

struct Stamped {
    clock: ScriptedClock,
    views: Vec<(u32, View)>,
}
impl Presenter for Stamped {
    fn show(&mut self, view: View) {
        self.views.push((self.clock.ms(), view));
    }
}

struct Ended {
    views: Vec<(u32, View)>,
    tones: Vec<(u32, Tone)>,
    read_at: Vec<u32>,
    flushes: usize,
}

fn end_with(sound_on: bool, keys: Vec<Entry>) -> Ended {
    let clock = ScriptedClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    let start = clock.ms();
    let mut g = game(1, 1);
    g.sound_on = sound_on;
    g.calendar.year_number = 1;
    let scores = FakeScores::new(vec![(0, Ok(ScoreTable::empty()))]);
    let mut input = FakeInput::timed(keys, &clock);
    let mut presenter = Stamped { clock: clock.clone(), views: vec![] };
    let mut speaker = FakeSpeaker::timed(&clock);
    let mut random = ScriptedRandom::new(&[]);
    let mut c = clock.clone();
    {
        let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut c, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog };
        normal_end(&mut p, &mut g, &scores).unwrap();
    }
    input.assert_done();
    scores.assert_done();
    let since = |t: u32| t - start;
    Ended {
        views: presenter.views.into_iter().map(|(t, v)| (since(t), v)).collect(),
        tones: speaker.calls.iter().map(|&(t, tone)| (since(t), tone)).collect(),
        read_at: input.read_at.iter().map(|&t| since(t)).collect(),
        flushes: input.flushes,
    }
}

#[test]
fn the_normal_end_runs_tables_wipe_advert_and_wipe_in_order() {
    let e = end_with(false, vec![Entry::KeyAfter(100, Key::Esc), Entry::KeyAfter(1000, Key::Enter), Entry::KeyAfter(2000, Key::Char('x'))]);
    let at: Vec<(u32, &str)> = e
        .views
        .iter()
        .map(|(t, v)| {
            let name = match v {
                View::SaveScreen => "save",
                View::HighScores { year: 2000, .. } => "table 2000",
                View::HighScoresClose => "close",
                View::ToolkitAdvert => "advert 1",
                View::ToolkitAdvertMore => "advert 2",
                other => panic!("unexpected view {other:?}"),
            };
            (*t, name)
        })
        .collect();
    assert_eq!(at, [(0, "save"), (0, "table 2000"), (100, "close"), (103, "advert 1"), (1103, "advert 2")]);
    assert_eq!(e.read_at, [0, 103, 1103], "the table's key, then one key per advert screen");
    let wipe = |t| [(t, Tone::Sound(2000)), (t + 3, Tone::NoSound)];
    assert_eq!(e.tones, [wipe(100), wipe(3103)].concat(), "the two wipes, no jingle");
    assert_eq!(e.flushes, 0, "no read is flushed first (0DB6:631D, 0DB6:63A8)");
}

#[test]
fn both_wipes_give_the_speaker_their_tone() {
    for sound_on in [false, true] {
        let e = end_with(sound_on, vec![Entry::KeyAfter(100, Key::Esc), Entry::KeyAfter(1000, Key::Enter), Entry::KeyAfter(2000, Key::Enter)]);
        let wipes = e.tones.iter().filter(|(_, t)| *t == Tone::Sound(2000)).count();
        assert_eq!(wipes, 2, "sound_on {sound_on}");
        assert_eq!(e.tones.last().map(|&(_, t)| t), Some(Tone::NoSound), "sound_on {sound_on}");
    }
}

#[test]
fn the_money_snapshot_waits_for_the_turn_box() {
    let mut g = game(2, 2);
    let turn_box = View::MessageBox { title: Line::msg("str_0db6_1469"), text: Line::named("a", "str_0db6_1475") };
    stop_at_box(&[], turn_box, |presenter, random| {
        let mut input = FakeInput::new(vec![Entry::Key(Key::Char('1'))]);
        let mut clock = ScriptedClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
        let mut p = Ports { presenter, input: &mut input, clock: &mut clock, random, speaker: &mut FakeSpeaker::default(), log: &mut app::ports::NoLog };
        quit(&mut g, &mut p).unwrap();
    });
    assert_eq!((g.turns.current, g.turns.money_snapshot), (1, Real48::ZERO));
}

#[test]
fn after_a_quit_b_has_his_own_values_and_insurance() {
    let mut g = game(2, 1);
    let a = Held { car_value: Real48::from_i32(22099), house_value: Real48::from_i32(30524), car_insured: true, house_insured: true };
    let m = &mut g.start.market;
    (m.car_value, m.house_value, m.car_insured, m.house_insured) = (a.car_value, a.house_value, true, true);
    g.start.players[1].money = Real48::from_i32(10000);
    let (end, _) = run_with(&mut g, &[Key::Char('1'), Key::Enter], REBUILD);
    assert_eq!((end, g.turns.current), (QuitEnd::PlayOn, 2));
    assert_eq!((g.start.market.car_insured, g.start.market.house_insured), (false, false), "b is not insured by a's answers");

    let (mut presenter, mut input, mut random) = (FakePresenter::default(), FakeInput::new(vec![Entry::Key(Key::Esc)]), ScriptedRandom::new(&[]));
    let mut clock = ScriptedClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    g.start.players[1].house_rooms = 7;
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut FakeSpeaker::default(), log: &mut app::ports::NoLog };
    property_visit(&mut g, &mut p).unwrap();
    assert!(matches!(&presenter.views[0], View::Property { house: None, car: None, .. }), "{:?}", presenter.views[0]);

    let (m, b) = (&mut g.start.market, &mut g.start.players[1]);
    assert_eq!(buy_car(m, b, 1), Ok(Purchase::Bought));
    assert_eq!(b.money, Real48::from_i32(3000), "credited b's own car value, not a's 22099");
    assert_eq!(m.held[0], a, "a's own cells are kept");
}
