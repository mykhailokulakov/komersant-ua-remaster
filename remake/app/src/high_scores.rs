use crate::bankruptcy::{message_box, Ports};
use crate::main_screen::{GameError, GameState, HighScores};
use crate::ports::{wait_for_key, HighScoreRepository, Key, Line, ScoreLine, Timestamp, View};
use crate::sound::{play_tune, Step};
use alloc::vec::Vec;
use domain::high_scores::{compute_score, format_hms, highlighted, title_year, today_string, ScoreRow, ScoreTable, ShippedPlayer, DATE_MAX, NAME_MAX};
use domain::money::format_money;
use domain::real48::Real48Error;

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

pub fn insert_high_score(g: &mut GameState, i: usize, today: Timestamp) -> Result<(), GameError> {
    let c = &mut g.calendar;
    g.score = compute_score(&mut g.start.players[i], &g.accounts[i], &g.start.market, &mut c.play_seconds[i], c.year_number)?;
    let player = &g.start.players[i];
    let row = ScoreRow {
        name: g.names[i].chars().take(NAME_MAX).collect(),
        grobl: player.money,
        land: player.land,
        oil: player.oil,
        time: c.play_seconds[i],
        score: g.score,
        date: today_string(today.year, today.month, today.day).chars().take(DATE_MAX).collect(),
        shipped: None,
    };
    g.high_scores.rank = g.high_scores.table.insert(row);
    g.high_scores.rank_table = c.year_number.wrapping_sub(1);
    Ok(())
}

pub fn show_high_scores(p: &mut Ports, g: &GameState, n: u8) -> Result<Key, GameError> {
    Ok(show_table(p, &g.high_scores, g.calendar.year_number, g.sound_on, n)?)
}

pub fn show_table(p: &mut Ports, scores: &HighScores, year_number: u8, sound_on: bool, n: u8) -> Result<Key, Real48Error> {
    p.presenter.show(View::SaveScreen);
    let shown: Vec<(u8, &ScoreRow)> = (1..).zip(&scores.table.rows).filter(|(_, r)| r.is_entry()).collect();
    let rows = shown.iter().map(|(_, r)| score_line(r)).collect::<Result<Vec<_>, _>>()?;
    let highlight = (1..).zip(&shown).find(|(_, (row, _))| highlighted(scores.rank, scores.rank_table, *row, n, year_number)).map(|(place, _)| place);
    p.presenter.show(View::HighScores { year: title_year(n), rows, highlight });
    if sound_on {
        play_tune(p, &JINGLE);
    }
    let mut key = wait_for_key(p.input);
    if key == Key::Char(' ') {
        key = message_box(p, Line::msg("str_0db6_405f"), Line::msg("str_0db6_4083"));
    }
    p.presenter.show(View::HighScoresClose);
    Ok(key)
}

pub fn save_table(scores: &dyn HighScoreRepository, g: &GameState) {
    let _ = scores.save(g.calendar.year_number.wrapping_sub(1), &g.high_scores.table);
}

pub fn show_year_results(p: &mut Ports, g: &mut GameState, scores: &dyn HighScoreRepository) -> Result<(), GameError> {
    for i in 0..g.calendar.year_number {
        g.high_scores.table = scores.load(i).unwrap_or_else(|_| ScoreTable::empty());
        if show_table(p, &g.high_scores, i + 1, g.sound_on, i)? == Key::Esc {
            break;
        }
    }
    Ok(())
}

pub fn show_last_years_table(p: &mut Ports, g: &mut GameState, scores: &dyn HighScoreRepository) -> Result<Key, GameError> {
    load_if_stale(g, scores);
    show_high_scores(p, g, g.calendar.year_number.wrapping_sub(1))
}

pub fn load_if_stale(g: &mut GameState, scores: &dyn HighScoreRepository) {
    if g.high_scores.stale {
        g.high_scores.table = scores.load(g.calendar.year_number.wrapping_sub(1)).unwrap_or_else(|_| ScoreTable::empty());
        g.high_scores.stale = false;
    }
}

fn score_line(r: &ScoreRow) -> Result<ScoreLine, Real48Error> {
    Ok(ScoreLine {
        name: shown_name(r),
        grobl: format_money(r.grobl, false)?,
        land: format_money(r.land, false)?,
        oil: format_money(r.oil, false)?,
        time: format_hms(r.time),
        date: r.date.clone(),
        score: r.score,
    })
}

fn shown_name(r: &ScoreRow) -> Line {
    match r.shipped {
        Some(ShippedPlayer::Roman) => Line::msg("rmk_score_roman"),
        Some(ShippedPlayer::Viktor) => Line::msg("rmk_score_viktor"),
        Some(ShippedPlayer::Boris) => Line::msg("rmk_score_boris"),
        Some(ShippedPlayer::Vitalii) => Line::msg("rmk_score_vitalii"),
        None => Line::name(&r.name),
    }
}
