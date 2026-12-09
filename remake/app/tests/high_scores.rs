mod support;
use app::bankruptcy::Ports;
use app::high_scores::{insert_high_score, show_high_scores, show_last_years_table, show_year_results};
use app::main_screen::{handle_key, Action, GameError, GameState, HighScores};
use app::ports::*;
use domain::bank::Accounts;
use domain::calendar::{Calendar, Turns};
use domain::high_scores::{ScoreRow, ScoreTable, ShippedPlayer};
use domain::market::Market;
use domain::money::format_money;
use domain::real48::Real48;
use domain::start::{Player, PriceHistory, Rates, StartState, MAX_PLAYERS};
use support::*;

const TODAY: Timestamp = Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 };

fn game() -> GameState {
    let zero = Real48::ZERO;
    let mut players = [Player::default(); MAX_PLAYERS];
    players[0] = Player { money: Real48::from_i32(1000), land: Real48::from_i32(5), oil: Real48::from_i32(7), ..Player::default() };
    let start = StartState {
        player_count: 1,
        players,
        rates: Rates { house_fee: zero, land_fee: zero, income_tax: zero, credit_percent: 9, lent_percent: 7, car_insurance_percent: 50, house_insurance_percent: 50 },
        market: Market::default(),
        history: PriceHistory { land: [zero; 12], oil: [zero; 12] },
        oil_usage: zero,
        game_speed_divisor: 2,
    };
    let mut calendar = Calendar::at_start();
    calendar.year_number = 3;
    calendar.play_seconds[0] = 900;
    let names = vec!["Віктор".to_string()];
    GameState { start, turns: Turns::at_start(1), calendar, accounts: [Accounts::default(); MAX_PLAYERS], names, score: 0, sound_on: false, borrow_count: 0, events: domain::events::EventState::default(), music: None, high_scores: Default::default(), exchange: Default::default() }
}

struct Shown {
    key: Key,
    views: Vec<View>,
    tones: Vec<Tone>,
    slept: Vec<u32>,
}

fn show(g: &mut GameState, n: u8, keys: Vec<Key>) -> Shown {
    run(g, keys, |p, g| show_high_scores(p, g, n))
}

fn f8(g: &mut GameState, keys: Vec<Key>) -> Shown {
    f8_with(g, &FakeScores::new(vec![]), keys)
}

fn f8_with(g: &mut GameState, scores: &FakeScores, keys: Vec<Key>) -> Shown {
    let r = run(g, keys, |p, g| show_last_years_table(p, g, scores));
    scores.assert_done();
    r
}

fn run(g: &mut GameState, keys: Vec<Key>, use_case: impl FnOnce(&mut Ports, &mut GameState) -> Result<Key, GameError>) -> Shown {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(keys.into_iter().map(Entry::Key).collect());
    let mut clock = FakeClock::new(TODAY);
    let mut random = ScriptedRandom::new(&[]);
    let mut speaker = FakeSpeaker::default();
    let key = use_case(&mut Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog }, g).unwrap();
    input.assert_done();
    Shown { key, views: presenter.views, tones: speaker.tones(), slept: clock.slept }
}

fn table(views: &[View]) -> (u16, Option<u8>) {
    match &views[1] {
        View::HighScores { year, highlight, .. } => (*year, *highlight),
        v => panic!("not the table: {v:?}"),
    }
}

fn rows(views: &[View]) -> &[ScoreLine] {
    match &views[1] {
        View::HighScores { rows, .. } => rows,
        v => panic!("not the table: {v:?}"),
    }
}

#[test]
fn the_row_goes_into_the_table_in_memory() {
    let mut g = game();
    insert_high_score(&mut g, 0, TODAY).unwrap();
    let row = &g.high_scores.table.rows[0];
    assert_eq!(g.high_scores.rank, 1);
    assert_eq!((row.name.as_str(), row.grobl, row.land, row.oil), ("Віктор", Real48::from_i32(1000), Real48::from_i32(5), Real48::from_i32(7)));
    assert_eq!((row.time, row.score, row.date.as_str()), (900, g.score, "27-09-91"));
    assert!(g.score > 0);
    assert_eq!(g.high_scores.table.rows[1], ScoreTable::zeroed().rows[1]);
}

#[test]
fn a_key_closes_the_table() {
    let r = show(&mut game(), 2, vec![Key::Enter]);
    assert_eq!(r.key, Key::Enter);
    assert!(matches!(r.views[..], [View::SaveScreen, View::HighScores { .. }, View::HighScoresClose]), "{:?}", r.views);
}

#[test]
fn space_shows_the_scoring_rule() {
    let r = show(&mut game(), 2, vec![Key::Char(' '), Key::Esc]);
    assert_eq!(r.key, Key::Esc);
    let rule = View::MessageBox { title: Line::msg("str_0db6_405f"), text: Line::msg("str_0db6_4083") };
    assert_eq!((&r.views[0], &r.views[2], &r.views[3]), (&View::SaveScreen, &rule, &View::HighScoresClose));
    assert_eq!(r.views.len(), 4);
}

#[test]
fn f8_shows_last_years_table() {
    let mut g = game();
    assert_eq!(handle_key(Key::F(8), &mut g), Action::HighScores);
    assert_eq!(handle_key(Key::Char('8'), &mut g), Action::HighScores);
    g.high_scores = HighScores { table: table_with(5), rank: 4, rank_table: 2, stale: false };
    assert_eq!(table(&f8(&mut g, vec![Key::Enter]).views), (2002, Some(4)));
}

#[test]
fn f8_before_the_first_tick_shows_1999() {
    let mut g = game();
    g.calendar.year_number = 0;
    g.high_scores.rank = 1;
    g.high_scores.rank_table = 255;
    let r = f8(&mut g, vec![Key::Enter]);
    assert_eq!(table(&r.views), (1999, None));
    assert_eq!(rows(&r.views).len(), 0, "{:?}", rows(&r.views));
}

#[test]
fn f8_after_a_year_change_lights_no_stale_row() {
    let mut g = game();
    g.high_scores.table = table_with(5);
    insert_high_score(&mut g, 0, TODAY).unwrap();
    let rank = g.high_scores.rank;
    assert!(rank > 0, "the row is placed");
    assert_eq!(table(&f8(&mut g, vec![Key::Enter]).views), (2002, Some(rank)), "its own table, the same year");
    g.calendar.year_number = 4;
    g.high_scores.table = table_with(15);
    assert_eq!(table(&f8(&mut g, vec![Key::Enter]).views), (2003, None), "the next year's table");
}

#[test]
fn a_row_shows_its_fields() {
    let mut g = game();
    insert_high_score(&mut g, 0, TODAY).unwrap();
    let row = rows(&show(&mut g, 2, vec![Key::Enter]).views)[0].clone();
    let m = |n| format_money(Real48::from_i32(n), false).unwrap();
    assert_eq!(row, ScoreLine { name: Line::name("Віктор"), grobl: m(1000), land: m(5), oil: m(7), time: "00:15:00".into(), date: "27-09-91".into(), score: g.score });
}

fn table_with(n: u8) -> ScoreTable {
    let mut table = ScoreTable::empty();
    for k in 0..n {
        table.rows[usize::from(k)] = ScoreRow { name: format!("p{}", k + 1), score: 100 - u16::from(k), date: "1-01-01".into(), ..ScoreRow::placeholder() };
    }
    table
}

fn shown_names(views: &[View]) -> Vec<String> {
    rows(views)
        .iter()
        .map(|row| match &row.name.0[..] {
            [Piece::Name(name)] => name.clone(),
            [Piece::Msg(id, params)] if params.is_empty() => id.0.to_string(),
            other => panic!("a name of {other:?}"),
        })
        .collect()
}

#[test]
fn the_empty_table_shows_no_rows() {
    let mut g = game();
    g.high_scores.table = ScoreTable::empty();
    let r = show(&mut g, 2, vec![Key::Enter]);
    assert_eq!(table(&r.views), (2002, None));
    assert!(rows(&r.views).is_empty(), "{:?}", rows(&r.views));
}

#[test]
fn a_table_of_3_entries_shows_3_rows_in_order() {
    let mut g = game();
    g.high_scores.table = table_with(3);
    assert_eq!(shown_names(&show(&mut g, 2, vec![Key::Enter]).views), ["p1", "p2", "p3"]);
}

#[test]
fn a_shipped_row_shows_the_full_name_and_a_typed_row_its_name() {
    let mut g = game();
    g.high_scores.table = table_with(6);
    let players = [ShippedPlayer::Roman, ShippedPlayer::Viktor, ShippedPlayer::Boris, ShippedPlayer::Vitalii];
    for (row, player) in g.high_scores.table.rows.iter_mut().zip(players) {
        row.shipped = Some(player);
    }
    g.high_scores.table.rows[4].name = "roma".into();
    let views = show(&mut g, 2, vec![Key::Enter]).views;
    assert_eq!(shown_names(&views), ["rmk_score_roman", "rmk_score_viktor", "rmk_score_boris", "rmk_score_vitalii", "roma", "p6"]);
    let table = views.iter().find(|v| matches!(v, View::HighScores { .. })).unwrap();
    let names: Vec<_> = table.ids()[4..].iter().map(|id| id.0).collect();
    assert_eq!(names, ["rmk_score_roman", "rmk_score_viktor", "rmk_score_boris", "rmk_score_vitalii"], "View::ids names them");
}

#[test]
fn a_full_table_shows_15_rows() {
    let mut g = game();
    g.high_scores.table = table_with(15);
    let expected: Vec<String> = (1..=15).map(|k| format!("p{k}")).collect();
    assert_eq!(shown_names(&show(&mut g, 2, vec![Key::Enter]).views), expected);
}

#[test]
fn a_placeholder_between_entries_is_hidden_and_the_highlight_follows() {
    let mut g = game();
    g.high_scores.table = table_with(3);
    g.high_scores.table.rows[1] = ScoreRow::placeholder();
    g.high_scores.rank = 3;
    g.high_scores.rank_table = 2;
    let r = show(&mut g, 2, vec![Key::Enter]);
    assert_eq!((shown_names(&r.views), table(&r.views)), (vec!["p1".to_string(), "p3".to_string()], (2002, Some(2))));
    g.high_scores.rank = 2;
    assert_eq!(table(&show(&mut g, 2, vec![Key::Enter]).views), (2002, None));
}

#[test]
fn a_blank_row_is_hidden_and_a_nameless_result_is_shown() {
    let mut g = game();
    g.high_scores.table = table_with(3);
    g.high_scores.table.rows[1] = ScoreRow::blank();
    g.high_scores.table.rows[2].name = String::new();
    assert_eq!(shown_names(&show(&mut g, 2, vec![Key::Enter]).views), ["p1", ""]);
}

#[test]
fn the_insert_into_the_empty_table_shows_one_row() {
    let mut g = game();
    g.high_scores.table = ScoreTable::empty();
    insert_high_score(&mut g, 0, TODAY).unwrap();
    let r = show(&mut g, 2, vec![Key::Enter]);
    let dates: Vec<&str> = rows(&r.views).iter().map(|row| row.date.as_str()).collect();
    assert_eq!(dates, ["27-09-91"]);
}

#[test]
fn the_row_cuts_the_name_to_10_and_the_date_to_8() {
    let mut g = game();
    g.names[0] = "Віктор Петренко".into();
    insert_high_score(&mut g, 0, Timestamp { year: 2100, month: 12, day: 31, ..TODAY }).unwrap();
    let row = &g.high_scores.table.rows[0];
    assert_eq!((row.name.as_str(), row.date.as_str()), ("Віктор Пет", "31-12-10"));
}

#[test]
fn the_table_lists_the_magnitude_rows_it_prints() {
    let mut g = game();
    g.high_scores.table.rows[0].grobl = Real48::from_i32(2_500_000);
    let ids = flat_ids(&show(&mut g, 2, vec![Key::Enter]).views);
    assert!(ids.contains(&"str_0db6_0b0b"), "{ids:?}");
    assert!(!ids.contains(&"str_0db6_0b10") && !ids.contains(&"str_0db6_0b16"), "{ids:?}");
}

#[test]
fn the_jingle_plays_only_with_sound_on() {
    let mut g = game();
    g.sound_on = true;
    let r = show(&mut g, 2, vec![Key::Enter]);
    let hz = [65, 73, 82, 131, 165, 147, 131, 65];
    let tones: Vec<Tone> = hz.iter().flat_map(|&h| [Tone::Sound(h), Tone::NoSound]).collect();
    assert_eq!(r.tones, tones);
    assert_eq!(r.slept, [200, 200, 400, 200, 800, 200, 200, 400, 200, 800]);
    g.sound_on = false;
    let r = show(&mut g, 2, vec![Key::Enter]);
    assert_eq!((r.tones, r.slept), (vec![], vec![]));
}

fn year_results(g: &mut GameState, scores: &FakeScores, keys: Vec<Key>) -> Vec<View> {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(keys.into_iter().map(Entry::Key).collect());
    let mut clock = FakeClock::new(TODAY);
    let mut random = ScriptedRandom::new(&[]);
    let mut speaker = FakeSpeaker::default();
    show_year_results(&mut Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog }, g, scores).unwrap();
    input.assert_done();
    scores.assert_done();
    presenter.views
}

fn years(views: &[View]) -> Vec<u16> {
    views.iter().filter_map(|v| if let View::HighScores { year, .. } = v { Some(*year) } else { None }).collect()
}

#[test]
fn game_end_in_the_first_year_shows_no_table() {
    let mut g = game();
    g.calendar.year_number = 0;
    let scores = FakeScores::new(vec![]);
    let views = year_results(&mut g, &scores, vec![]);
    assert_eq!(views, []);
}

#[test]
fn game_end_shows_each_years_table_as_loaded() {
    let mut g = game();
    g.high_scores = HighScores { table: ScoreTable::empty(), rank: 1, rank_table: 2, stale: false };
    let mut file = ScoreTable::empty();
    file.rows[0].name = "roma".into();
    file.rows[0].score = 7;
    let scores = FakeScores::new(vec![(0, Ok(file.clone())), (1, Err(ScoreProblem::NotAFile)), (2, Ok(file.clone()))]);
    let views = year_results(&mut g, &scores, vec![Key::Enter; 3]);
    assert_eq!(years(&views), [2000, 2001, 2002]);
    let lit: Vec<_> = views.iter().filter_map(|v| if let View::HighScores { highlight, .. } = v { Some(*highlight) } else { None }).collect();
    assert_eq!(lit, [None, None, Some(1)]);
    let names: Vec<_> = views.iter().filter_map(|v| if let View::HighScores { rows, .. } = v { Some(rows.iter().map(|r| r.name.clone()).collect::<Vec<_>>()) } else { None }).collect();
    assert_eq!(names, [vec![Line::name("roma")], vec![], vec![Line::name("roma")]], "placeholder rows are not shown");
    assert_eq!((g.high_scores.table.clone(), g.high_scores.rank), (file, 1));
}

#[test]
fn game_end_lights_the_rank_in_its_own_table_only() {
    let mut g = game();
    g.high_scores = HighScores { table: ScoreTable::empty(), rank: 1, rank_table: 1, stale: false };
    let mut file = ScoreTable::empty();
    file.rows[0].name = "roma".into();
    file.rows[0].score = 7;
    let scores = FakeScores::new((0..3).map(|n| (n, Ok(file.clone()))).collect());
    let views = year_results(&mut g, &scores, vec![Key::Enter; 3]);
    let lit: Vec<_> = views.iter().filter_map(|v| if let View::HighScores { highlight, .. } = v { Some(*highlight) } else { None }).collect();
    assert_eq!(lit, [None, Some(1), None]);
}

#[test]
fn esc_stops_the_game_end_tables() {
    let mut g = game();
    let scores = FakeScores::new(vec![(0, Ok(ScoreTable::empty())), (1, Ok(ScoreTable::empty()))]);
    let views = year_results(&mut g, &scores, vec![Key::Enter, Key::Esc]);
    assert_eq!(years(&views), [2000, 2001]);
}
