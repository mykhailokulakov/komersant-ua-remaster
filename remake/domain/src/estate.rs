use crate::market::Market;
use crate::real48::{Real48, Real48Error};
use crate::start::Player;

pub fn sell_house(player: &mut Player, market: &mut Market) -> Result<(), Real48Error> {
    player.money = player.money.add(market.house_value)?;
    market.house_value = Real48::ZERO;
    player.house_rooms = 0;
    Ok(())
}
