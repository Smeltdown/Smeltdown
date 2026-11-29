use crate::map::grid::{Direction, Position};
use crate::map::ore::Ore;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MinerConfig {
    position: Position,
    direction: Direction,
    produce: Ore, //needs to be replaced with Tile
    production_interval: u32,
}
