use crate::buildings::Building;
use crate::items::Item;
use crate::map::Map;
use crate::map::difficulty::Difficulty;

/// Generator output. Immutable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Level {
    map: Map,
    /// Buildings of the reference solution, placed on `map`.
    reference_solution: Vec<Building>,
    seed: String,
    difficulty: Difficulty,
    target_item: Item,
    target_per_minute: u16,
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

    pub fn map(&self) -> &Map {
        &self.map
    }

    pub fn reference_solution(&self) -> &[Building] {
        &self.reference_solution
    }

    pub fn seed(&self) -> &str {
        &self.seed
    }

    pub fn difficulty(&self) -> Difficulty {
        self.difficulty
    }

    pub fn target_item(&self) -> Item {
        self.target_item
    }

    pub fn target_per_minute(&self) -> u16 {
        self.target_per_minute
    }
}
