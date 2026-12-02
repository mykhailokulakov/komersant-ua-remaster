//! HS2 (KOM-165) with the port fakes: `insert_high_score` and `show_high_scores` (`spec/high-scores.md` rules 13, 14, 17 to 21,
//! faults 2 and 4), and F8 on the main screen. Expected notes are equal temperament from C1 = 32.7032 Hz, rounded, not
//! `note_hz`; the date is worked out by hand from the clock.
mod support;
use app::bankruptcy::Ports;
use app::high_scores::{insert_high_score, show_high_scores, show_last_years_table, show_year_results};
use app::main_screen::{handle_key, Action, GameError, GameState, HighScores};
use app::ports::*;
use domain::bank::Accounts;
use domain::calendar::{Calendar, Turns};
use domain::high_scores::{ScoreRow, ScoreTable};
use domain::market::Market;
use domain::money::format_money;
use domain::real48::Real48;
use domain::start::{Player, PriceHistory, Rates, StartState, MAX_PLAYERS};
use support::*;

const TODAY: Timestamp = Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 };

/// One player, "Віктор", in year 3 (2002) with 1000 in money, 5 acres, 7 barrels and 900 s of play, the table zero bytes.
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

/// `show_high_scores(n)` with `keys`, every key used.
fn show(g: &GameState, n: u8, keys: Vec<Key>) -> Shown {
    run(g, keys, |p, g| show_high_scores(p, g, n))
}

/// F8 on the main screen with `keys`.
fn f8(g: &GameState, keys: Vec<Key>) -> Shown {
    run(g, keys, show_last_years_table)
}

fn run(g: &GameState, keys: Vec<Key>, use_case: impl FnOnce(&mut Ports, &GameState) -> Result<Key, GameError>) -> Shown {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(keys.into_iter().map(Entry::Key).collect());
    let mut clock = FakeClock::new(TODAY);
    let mut random = ScriptedRandom::new(&[]);
    let mut speaker = FakeSpeaker::default();
    let key = use_case(&mut Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog }, g).unwrap();
    input.assert_done();
    Shown { key, views: presenter.views, tones: speaker.tones(), slept: clock.slept }
}

/// The table view of a run: its year and highlighted row.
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

/// Rule 13 through the use case: the zero-bytes table takes the row at rank 1 with the name, the amounts, the floored play time,
/// the score just computed and the clock's date.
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

/// KOM-165 case 3 (rule 20): the screen is saved, the table drawn, a key read and the screen put back; that key is returned.
#[test]
fn a_key_closes_the_table() {
    let r = show(&game(), 2, vec![Key::Enter]);
    assert_eq!(r.key, Key::Enter);
    assert!(matches!(r.views[..], [View::SaveScreen, View::HighScores { .. }, View::HighScoresClose]), "{:?}", r.views);
}

/// KOM-165 case 3 (rule 20): Space shows the scoring rule's box first, and its key is the one left (0DB6:43CC).
#[test]
fn space_shows_the_scoring_rule() {
    let r = show(&game(), 2, vec![Key::Char(' '), Key::Esc]);
    assert_eq!(r.key, Key::Esc);
    let rule = View::MessageBox { title: Line::msg("str_0db6_405f"), text: Line::msg("str_0db6_4083") };
    assert_eq!((&r.views[0], &r.views[2], &r.views[3]), (&View::SaveScreen, &rule, &View::HighScoresClose));
    assert_eq!(r.views.len(), 4);
}

/// KOM-165 case 4 (rule 21): F8, and 8 (R36), ask for the table, and `show_last_years_table` shows `year_number - 1`'s, here
/// 2002, with the last insertion's row highlighted (rule 18).
#[test]
fn f8_shows_last_years_table() {
    let mut g = game();
    assert_eq!(handle_key(Key::F(8), &mut g), Action::HighScores);
    assert_eq!(handle_key(Key::Char('8'), &mut g), Action::HighScores);
    g.high_scores = HighScores { table: table_with(5), rank: 4 };
    assert_eq!(table(&f8(&g, vec![Key::Enter]).views), (2002, Some(4)));
}

/// Fault 2: F8 before the first tick passes `0 - 1`, the Byte 255: the title year is 2255 over the zero-bytes table, and no row
/// is highlighted. R40 item 2: its 15 blank rows are no entries, so none is shown.
#[test]
fn f8_before_the_first_tick_shows_2255() {
    let mut g = game();
    g.calendar.year_number = 0;
    g.high_scores.rank = 1;
    let r = f8(&g, vec![Key::Enter]);
    assert_eq!(table(&r.views), (2255, None));
    assert_eq!(rows(&r.views).len(), 0, "{:?}", rows(&r.views));
}

/// Fault 4 (the one-player bankruptcy passes `year_number`, wired in HS3): the title is a year ahead and nothing is highlighted.
#[test]
fn table_year_number_is_a_year_ahead_and_unlit() {
    let mut g = game();
    g.high_scores.rank = 4;
    assert_eq!(table(&show(&g, g.calendar.year_number, vec![Key::Enter]).views), (2003, None));
}

/// Rule 17: each row's amounts are `FormatMoney(x, 0)`, its time `FormatHMS`, its date and score as stored.
#[test]
fn a_row_shows_its_fields() {
    let mut g = game();
    insert_high_score(&mut g, 0, TODAY).unwrap();
    let row = rows(&show(&g, 2, vec![Key::Enter]).views)[0].clone();
    let m = |n| format_money(Real48::from_i32(n), false).unwrap();
    assert_eq!(row, ScoreLine { name: "Віктор".into(), grobl: m(1000), land: m(5), oil: m(7), time: "00:15:00".into(), date: "27-09-91".into(), score: g.score });
}

/// The table with `n` entries in rows 1 to `n`, names `p1`, `p2` …, scores 100, 99 …; the other rows the placeholder.
fn table_with(n: u8) -> ScoreTable {
    let mut table = ScoreTable::empty();
    for k in 0..n {
        table.rows[usize::from(k)] = ScoreRow { name: format!("p{}", k + 1), score: 100 - u16::from(k), date: "1-01-01".into(), ..ScoreRow::placeholder() };
    }
    table
}

fn shown_names(views: &[View]) -> Vec<String> {
    rows(views).iter().map(|row| row.name.clone()).collect()
}

/// R40 item 2: the empty table shows its window with no rows.
#[test]
fn the_empty_table_shows_no_rows() {
    let mut g = game();
    g.high_scores.table = ScoreTable::empty();
    let r = show(&g, 2, vec![Key::Enter]);
    assert_eq!(table(&r.views), (2002, None));
    assert!(rows(&r.views).is_empty(), "{:?}", rows(&r.views));
}

/// R40 item 2: a table with 3 entries shows those 3 rows, in table order.
#[test]
fn a_table_of_3_entries_shows_3_rows_in_order() {
    let mut g = game();
    g.high_scores.table = table_with(3);
    assert_eq!(shown_names(&show(&g, 2, vec![Key::Enter]).views), ["p1", "p2", "p3"]);
}

/// R40 item 2: a full table shows all 15 rows.
#[test]
fn a_full_table_shows_15_rows() {
    let mut g = game();
    g.high_scores.table = table_with(15);
    let expected: Vec<String> = (1..=15).map(|k| format!("p{k}")).collect();
    assert_eq!(shown_names(&show(&g, 2, vec![Key::Enter]).views), expected);
}

/// R40 item 2: a placeholder row between entries (a file may hold one) is not shown, and the lit row (rank 3, rule 18) is
/// highlighted at its place among the rows shown, 2. A lit placeholder row lights nothing.
#[test]
fn a_placeholder_between_entries_is_hidden_and_the_highlight_follows() {
    let mut g = game();
    g.high_scores.table = table_with(3);
    g.high_scores.table.rows[1] = ScoreRow::placeholder();
    g.high_scores.rank = 3;
    let r = show(&g, 2, vec![Key::Enter]);
    assert_eq!((shown_names(&r.views), table(&r.views)), (vec!["p1".to_string(), "p3".to_string()], (2002, Some(2))));
    g.high_scores.rank = 2;
    assert_eq!(table(&show(&g, 2, vec![Key::Enter]).views), (2002, None));
}

/// R40 item 2: a blank row (empty name and date, all zeros, as the zero-bytes table holds) among entries is not shown either; a
/// row with an empty name but a result is.
#[test]
fn a_blank_row_is_hidden_and_a_nameless_result_is_shown() {
    let mut g = game();
    g.high_scores.table = table_with(3);
    g.high_scores.table.rows[1] = ScoreRow::blank();
    g.high_scores.table.rows[2].name = String::new();
    assert_eq!(shown_names(&show(&g, 2, vec![Key::Enter]).views), ["p1", ""]);
}

/// R40 item 2: after the year end's insert into the empty table, only the inserted row shows, with its own date.
#[test]
fn the_insert_into_the_empty_table_shows_one_row() {
    let mut g = game();
    g.high_scores.table = ScoreTable::empty();
    insert_high_score(&mut g, 0, TODAY).unwrap();
    let r = show(&g, 2, vec![Key::Enter]);
    let dates: Vec<&str> = rows(&r.views).iter().map(|row| row.date.as_str()).collect();
    assert_eq!(dates, ["27-09-91"]);
}

/// Review r1 QUAL 4 (rule 13): the name is cut to 10 characters (0DB6:1FE5) and the date to 8 (0DB6:20A5); in 2100
/// `TodayString` gives `31-12-100`.
#[test]
fn the_row_cuts_the_name_to_10_and_the_date_to_8() {
    let mut g = game();
    g.names[0] = "Віктор Петренко".into();
    insert_high_score(&mut g, 0, Timestamp { year: 2100, month: 12, day: 31, ..TODAY }).unwrap();
    let row = &g.high_scores.table.rows[0];
    assert_eq!((row.name.as_str(), row.date.as_str()), ("Віктор Пет", "31-12-10"));
}

/// Review r1 QUAL 3: the view lists the magnitude rows its amounts print, « млн» for 2500000, and no others.
#[test]
fn the_table_lists_the_magnitude_rows_it_prints() {
    let mut g = game();
    g.high_scores.table.rows[0].grobl = Real48::from_i32(2_500_000);
    let ids = flat_ids(&show(&g, 2, vec![Key::Enter]).views);
    assert!(ids.contains(&"str_0db6_0b0b"), "{ids:?}");
    assert!(!ids.contains(&"str_0db6_0b10") && !ids.contains(&"str_0db6_0b16"), "{ids:?}");
}

/// KOM-165 case 5 (rule 19): with `sound_on` the jingle C2 D2 E2, a 200 ms pause, C3 E3 D3 C3, a 200 ms pause, C2, each note
/// `Sound`, its length × 100 ms, `NoSound` (0DB6:194F); without it, no tone and no wait.
#[test]
fn the_jingle_plays_only_with_sound_on() {
    let mut g = game();
    g.sound_on = true;
    let r = show(&g, 2, vec![Key::Enter]);
    let hz = [65, 73, 82, 131, 165, 147, 131, 65];
    let tones: Vec<Tone> = hz.iter().flat_map(|&h| [Tone::Sound(h), Tone::NoSound]).collect();
    assert_eq!(r.tones, tones);
    assert_eq!(r.slept, [200, 200, 400, 200, 800, 200, 200, 400, 200, 800]);
    g.sound_on = false;
    let r = show(&g, 2, vec![Key::Enter]);
    assert_eq!((r.tones, r.slept), (vec![], vec![]));
}

/// `show_year_results` with `keys` over `scores`, every key and table used.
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

/// The year of each table view.
fn years(views: &[View]) -> Vec<u16> {
    views.iter().filter_map(|v| if let View::HighScores { year, .. } = v { Some(*year) } else { None }).collect()
}

/// KOM-175 test case 5 (fault 3, 0000:5748-5781): a game that ends in the first year (`year_number = 0`) loads and shows tables
/// 0 to 255, the years 2000 to 2255, one key each.
#[test]
fn game_end_in_the_first_year_shows_the_256_tables() {
    let mut g = game();
    g.calendar.year_number = 0;
    let scores = FakeScores::new((0..=255).map(|n| (n, Ok(ScoreTable::empty()))).collect());
    let views = year_results(&mut g, &scores, vec![Key::Enter; 256]);
    assert_eq!(years(&views), (2000..=2255).collect::<Vec<_>>());
}

/// Rule 21: in year 3 the tables 0 to 2, each loaded before it is shown; a
/// refused file is the empty table, and the rank is left (fault 1), so table 2 lights row 1.
#[test]
fn game_end_shows_each_years_table_as_loaded() {
    let mut g = game();
    g.high_scores = HighScores { table: ScoreTable::empty(), rank: 1 };
    let mut file = ScoreTable::empty();
    file.rows[0].name = "roma".into();
    file.rows[0].score = 7;
    let scores = FakeScores::new(vec![(0, Ok(file.clone())), (1, Err(ScoreProblem::NotAFile)), (2, Ok(file.clone()))]);
    let views = year_results(&mut g, &scores, vec![Key::Enter; 3]);
    assert_eq!(years(&views), [2000, 2001, 2002]);
    let lit: Vec<_> = views.iter().filter_map(|v| if let View::HighScores { highlight, .. } = v { Some(*highlight) } else { None }).collect();
    assert_eq!(lit, [None, None, Some(1)]);
    let names: Vec<_> = views.iter().filter_map(|v| if let View::HighScores { rows, .. } = v { Some(rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>()) } else { None }).collect();
    assert_eq!(names, [vec!["roma"], vec![], vec!["roma"]], "R40 item 2: placeholder rows are not shown");
    assert_eq!((g.high_scores.table.clone(), g.high_scores.rank), (file, 1));
}

/// Rule 21 (0000:5781): Esc on a table stops the loop; the tables after it are not loaded (`FakeScores` has none).
#[test]
fn esc_stops_the_game_end_tables() {
    let mut g = game();
    g.calendar.year_number = 0;
    let scores = FakeScores::new(vec![(0, Ok(ScoreTable::empty())), (1, Ok(ScoreTable::empty()))]);
    let views = year_results(&mut g, &scores, vec![Key::Enter, Key::Esc]);
    assert_eq!(years(&views), [2000, 2001]);
}
