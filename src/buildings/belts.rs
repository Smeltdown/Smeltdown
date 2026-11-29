use crate::map::grid::{Direction, Position};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeltConfig {
    position: Position,
    direction: Direction,
    capacity: usize,
    transit_ticks: u32,
}
