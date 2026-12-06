use crate::map::grid::{Direction, Position};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeltConfig {
    pub position: Position,
    pub direction: Direction,
    pub capacity: usize,
    pub transit_ticks: u32,
}
