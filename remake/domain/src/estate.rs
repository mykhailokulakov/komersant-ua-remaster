//! The estate's own rule (`spec/estate.md` E2): selling the house on the property screen (0000:4399). Buying a house is the
//! market's (`market.md` rules 6, 7).
use crate::market::Market;
use crate::real48::{Real48, Real48Error};
use crate::start::Player;

/// E2: `player_money += house_value; house_value := 0; house_rooms := 0`, with no check: without a house it adds whatever the
/// cell holds (0.0, or a stale value, `market.md` F-3) and clears the room count.
pub fn sell_house(player: &mut Player, market: &mut Market) -> Result<(), Real48Error> {
    player.money = player.money.add(market.house_value)?; // orig: 0000:47D0-4819
    market.house_value = Real48::ZERO; // orig: 0000:481D
    player.house_rooms = 0; // orig: 0000:4836
    Ok(())
}
