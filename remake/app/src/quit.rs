//! UC9: Esc to quit (`spec/turn-calendar.md` rule 19; `spec/intro-credits.md` rules 17 and 18). The box is a
//! `View::MessageBox` and ends with the key it reads; the last player's confirm leads to `normal_end`.
use crate::advert::show_toolkit_advert;
use crate::bankruptcy::{message_box, next_player_box, screen_wipe, Ports};
use crate::high_scores::show_year_results;
use crate::main_screen::{GameError, GameState};
use crate::ports::{HighScoreRepository, Key, Line};
use domain::calendar::{first_of_january, leave_game, year_step};

/// `set_5a90` (0000:5A90): the answers that confirm, `'1'` (31h) and `'Y'` (59h).
const CONFIRM: [Key; 2] = [Key::Char('1'), Key::Char('Y')];

/// How the quit box ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuitEnd {
    /// Declined, or confirmed while another player is still in.
    PlayOn,
    /// The last player still in confirmed: the main loop ends (0000:5CC7), and MAIN shows every year's table (0000:5CD1).
    GameOver,
}

/// The main loop's Esc arm (0000:5C1C-5CC7) for the current player.
pub fn quit(g: &mut GameState, p: &mut Ports) -> QuitEnd {
    g.turns.quit_flag = true; // orig: 0000:5C1C
    let name = &g.names[usize::from(g.turns.current) - 1];
    let key = message_box(p, Line::msg("str_0000_5a5a"), Line::named(name, "str_0000_5a66")); // orig: 0000:5C2B-5C57
    g.turns.quit_flag = CONFIRM.contains(&key); // orig: 0000:5C5C-5C75
    if g.turns.quit_flag {
        let old = g.turns.current;
        first_of_january(&mut g.calendar.date); // orig: 0000:5C8B-5C91
        let turn = leave_game(&mut g.turns, &g.start.players); // orig: 0000:5C86, 0000:5C9D
        next_player_box(p, turn, &g.names, g.turns.current); // orig: 0DB6:1577, inside NextPlayer
        year_step(&mut g.calendar.date, &g.turns, old); // orig: 0000:5CA5-5CAB
    }
    if g.turns.quit_flag {
        QuitEnd::GameOver // orig: 0000:5CC7
    } else {
        QuitEnd::PlayOn
    }
}

/// MAIN after the main loop ends on a quit (0000:5CD1-5CDE): every year's table, the wipe, the toolkit advert and the wipe
/// again. Each wipe sounds whatever `sound_on` is (`spec/intro-credits.md` fault 3). The program then exits (0000:5CE3-5CED).
pub fn normal_end(p: &mut Ports, g: &mut GameState, scores: &dyn HighScoreRepository) -> Result<(), GameError> {
    show_year_results(p, g, scores)?; // orig: 0000:5CD1
    screen_wipe(p); // orig: 0000:5CD4
    show_toolkit_advert(p); // orig: 0000:5CD9
    screen_wipe(p); // orig: 0000:5CDE
    Ok(())
}
