//! UC3: game start. Passes the player count and the generator to `InitRandomGameData` (`0AB6:0D4D`). `OpenMusicFile`
//! (`0AB6:0D5B`, no draw) is the composition root's.
use crate::ports::random::RandomSource;
use domain::start::{init_random_game_data, StartError, StartState};

pub fn start_game(player_count: u8, random: &mut dyn RandomSource) -> Result<StartState, StartError> {
    init_random_game_data(player_count, random)
}
