//! HS2: the year end's score row and the score table (`spec/high-scores.md` rules 13, 14, 17 to 21): `InsertHighScore`
//! (0DB6:1EF8) with `TodayString` (0DB6:1E2E) through `Clock`, and `ShowHighScores` (0DB6:40CB) with its jingle, Space box and key.
//! HS3: the year end's write (rule 16.2) and `ShowYearResults` (0000:5748, rule 21).
use crate::bankruptcy::{message_box, Ports};
use crate::main_screen::{GameError, GameState, HighScores};
use crate::ports::{wait_for_key, HighScoreRepository, Key, Line, ScoreLine, Timestamp, View};
use crate::sound::{play_tune, Step};
use alloc::vec::Vec;
use domain::high_scores::{compute_score, format_hms, highlighted, today_string, ScoreRow, ScoreTable, DATE_MAX, NAME_MAX};
use domain::money::format_money;
use domain::real48::Real48Error;

/// `ShowHighScores`' tune (0DB6:4336-43AD).
pub const JINGLE: [Step; 10] = [
    Step::Note(2, 1, 2),
    Step::Note(2, 3, 2),
    Step::Note(2, 5, 4),
    Step::Pause(200),
    Step::Note(3, 1, 8),
    Step::Note(3, 5, 2),
    Step::Note(3, 3, 2),
    Step::Note(3, 1, 4),
    Step::Pause(200),
    Step::Note(2, 1, 8),
];

/// `InsertHighScore` for player index `i` (rule 13): `ComputeScore` into `score` (rule 5), then the row of the name, money, land,
/// oil, play time, score and `TodayString` of `today` goes into the table in memory, and `high_score_rank` is its rank or 0. Where the table came from is kept.
pub fn insert_high_score(g: &mut GameState, i: usize, today: Timestamp) -> Result<(), GameError> {
    let c = &mut g.calendar;
    g.score = compute_score(&mut g.start.players[i], &g.accounts[i], &g.start.market, &mut c.play_seconds[i], c.year_number)?; // orig: 0DB6:1F38-1F3B
    let player = &g.start.players[i];
    let row = ScoreRow {
        name: g.names[i].chars().take(NAME_MAX).collect(), // orig: 0DB6:1FE5
        grobl: player.money, // orig: 0DB6:1FF9-2064
        land: player.land,
        oil: player.oil,
        time: c.play_seconds[i], // orig: 0DB6:2073
        score: g.score,          // orig: 0DB6:2084
        date: today_string(today.year, today.month, today.day).chars().take(DATE_MAX).collect(), // orig: 0DB6:2095-20A5
    };
    g.high_scores.rank = g.high_scores.table.insert(row); // orig: 0DB6:1F5F-1F71
    Ok(())
}

/// `ShowHighScores(n)` on the table in memory: the screen saved, the table, the jingle when `sound_on` (rule 19), a key, on Space
/// the scoring rule's box (rule 20), then the screen back. Returns the key left in `DS:1D0F`: the box's key after a Space.
pub fn show_high_scores(p: &mut Ports, g: &GameState, n: u8) -> Result<Key, GameError> {
    Ok(show_table(p, &g.high_scores, g.calendar.year_number, g.sound_on, n)?)
}

/// `show_high_scores` on the parts of the state it reads, for `Bankruptcy`, which holds no `GameState` (0DB6:5416-541B).
pub fn show_table(p: &mut Ports, scores: &HighScores, year_number: u8, sound_on: bool, n: u8) -> Result<Key, Real48Error> {
    p.presenter.show(View::SaveScreen); // orig: 0DB6:40DA-40ED
    // R40 item 2: only real entries are shown; the highlight is the lit table row's place among the rows shown
    let shown: Vec<(u8, &ScoreRow)> = (1..).zip(&scores.table.rows).filter(|(_, r)| r.is_entry()).collect();
    let rows = shown.iter().map(|(_, r)| score_line(r)).collect::<Result<Vec<_>, _>>()?;
    let highlight = (1..).zip(&shown).find(|(_, (row, _))| highlighted(scores.rank, *row, n, year_number)).map(|(place, _)| place);
    p.presenter.show(View::HighScores { year: 2000 + u16::from(n), rows, highlight }); // orig: 0DB6:40F7-4325
    if sound_on {
        play_tune(p, &JINGLE); // orig: 0DB6:4336-43AD
    }
    let mut key = wait_for_key(p.input); // orig: 0DB6:43B0
    if key == Key::Char(' ') {
        key = message_box(p, Line::msg("str_0db6_405f"), Line::msg("str_0db6_4083")); // orig: 0DB6:43BE-43CC
    }
    p.presenter.show(View::HighScoresClose); // orig: 0DB6:43CF-43EA
    Ok(key)
}

/// The year end's write of table `year_number - 1` (0000:09D9-0A54), in the remake's own file (rule 16.2). A failed write is
/// dropped and play goes on, where the original stops with a run-time error (`spec/departures.md`, Failed score write).
pub fn save_table(scores: &dyn HighScoreRepository, g: &GameState) {
    let _ = scores.save(g.calendar.year_number.wrapping_sub(1), &g.high_scores.table);
}

/// `ShowYearResults` (0000:5748, rule 21) after the last quit: for `i := 0` to `year_number - 1`, a Byte, so 0 to 255 in the
/// first year (fault 3), `LoadScoreTable(i)` then `ShowHighScores(i)`, until a key is Esc. A refused file is the empty table
/// (rule 16.1); `rank` is left as it is (fault 1).
pub fn show_year_results(p: &mut Ports, g: &mut GameState, scores: &dyn HighScoreRepository) -> Result<(), GameError> {
    for i in 0..=g.calendar.year_number.wrapping_sub(1) {
        g.high_scores.table = scores.load(i).unwrap_or_else(|_| ScoreTable::empty()); // orig: 0000:5773
        if show_high_scores(p, g, i)? == Key::Esc {
            break; // orig: 0000:577C-5781
        }
    }
    Ok(())
}

/// F8 (and 8) on the main screen: `ShowHighScores(year_number - 1)` (0000:5BA3-5BAA), the Word pushed and read as a Byte, so
/// 255 before the first tick (fault 2).
pub fn show_last_years_table(p: &mut Ports, g: &GameState) -> Result<Key, GameError> {
    show_high_scores(p, g, g.calendar.year_number.wrapping_sub(1))
}

/// A row's line.
fn score_line(r: &ScoreRow) -> Result<ScoreLine, Real48Error> {
    Ok(ScoreLine {
        name: r.name.clone(),
        grobl: format_money(r.grobl, false)?, // orig: 0DB6:4230
        land: format_money(r.land, false)?,   // orig: 0DB6:4255
        oil: format_money(r.oil, false)?,     // orig: 0DB6:427A
        time: format_hms(r.time),             // orig: 0DB6:42B5
        date: r.date.clone(),
        score: r.score,
    })
}
