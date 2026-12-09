use crate::ports::random::RandomSource;
use domain::start::{init_random_game_data, StartError, StartState};

pub fn start_game(player_count: u8, random: &mut dyn RandomSource) -> Result<StartState, StartError> {
    init_random_game_data(player_count, random)
}
