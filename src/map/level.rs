use crate::buildings::Building;
use crate::items::Item;
use crate::map::Map;

/// Generator output. Immutable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Level {
    map: Map,
    /// Buildings of the reference solution, placed on `map`.
    reference: Vec<Building>,
    target_item: Item,
    target_per_minute: u16,
}

impl Level {
    pub fn new(
        map: Map,
        reference: Vec<Building>,
        target_item: Item,
        target_per_minute: u16,
    ) -> Self {
        Self {
            map,
            reference,
            target_item,
            target_per_minute,
        }
    }

    pub fn map(&self) -> &Map {
        &self.map
    }

    pub fn reference(&self) -> &[Building] {
        &self.reference
    }

    pub fn target_item(&self) -> Item {
        self.target_item
    }

    pub fn target_per_minute(&self) -> u16 {
        self.target_per_minute
    }
}
