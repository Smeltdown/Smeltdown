use crate::items::ore::Ore;
use crate::map::grid::{Direction, Position};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MinerConfig {
    pub position: Position,
    pub direction: Direction,
    pub produce: Ore, //needs to be replaced with Tile
    pub production_interval: u32,
}
