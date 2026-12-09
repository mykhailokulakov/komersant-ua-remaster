use crate::advert::show_toolkit_advert;
use crate::bankruptcy::{finish_next_player, message_box, screen_wipe, Ports};
use crate::high_scores::show_year_results;
use crate::main_screen::{GameError, GameState};
use crate::ports::{HighScoreRepository, Key, Line};
use domain::calendar::{first_of_january, leave_game, year_step};

pub(crate) const QUIT_TITLE: &str = "str_0000_5a5a";

pub(crate) const CONFIRM: [Key; 2] = [Key::Char('1'), Key::Char('Y')];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuitEnd {
    PlayOn,
    GameOver,
}

pub fn quit(g: &mut GameState, p: &mut Ports) -> Result<QuitEnd, GameError> {
    g.turns.quit_flag = true;
    let name = &g.names[usize::from(g.turns.current) - 1];
    let key = message_box(p, Line::msg(QUIT_TITLE), Line::named(name, "str_0000_5a66"));
    g.turns.quit_flag = CONFIRM.contains(&key);
    if g.turns.quit_flag {
        let old = g.turns.current;
        first_of_january(&mut g.calendar.date);
        let turn = leave_game(&mut g.turns);
        finish_next_player(p, turn, &g.names, &mut g.turns, &g.start.players, &mut g.start.market, old)?;
        g.high_scores.stale |= year_step(&mut g.calendar.date, &mut g.calendar.year_number, &g.turns, old);
    }
    Ok(if g.turns.quit_flag {
        QuitEnd::GameOver
    } else {
        QuitEnd::PlayOn
    })
}

pub fn normal_end(p: &mut Ports, g: &mut GameState, scores: &dyn HighScoreRepository) -> Result<(), GameError> {
    show_year_results(p, g, scores)?;
    farewell(p);
    Ok(())
}

pub fn farewell(p: &mut Ports) {
    screen_wipe(p);
    show_toolkit_advert(p);
    screen_wipe(p);
}
