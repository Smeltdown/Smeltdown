use crate::buildings::Building;
use crate::items::Item;
use crate::map::Map;
use crate::map::difficulty::Difficulty;

/// Generator output. Immutable.
#[readonly::make]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Level {
    pub map: Map,
    /// Buildings of the reference solution, placed on `map`.
    pub reference_solution: Vec<Building>,
    pub seed: String,
    pub difficulty: Difficulty,
    pub target_item: Item,
    pub target_per_minute: u16,
}

impl Level {
    pub fn new(
        map: Map,
        reference_solution: Vec<Building>,
        seed: String,
        difficulty: Difficulty,
        target_item: Item,
        target_per_minute: u16,
    ) -> Self {
        Self {
            map,
            reference_solution,
            seed,
            difficulty,
            target_item,
            target_per_minute,
        }
    }
}
