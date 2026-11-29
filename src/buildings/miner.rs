use crate::items::ore::Ore;
use crate::map::grid::{Direction, Position};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MinerConfig {
    position: Position,
    direction: Direction,
    produce: Ore, //needs to be replaced with Tile
    production_interval: u32,
}
