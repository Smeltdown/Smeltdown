use crate::buildings::Building;
use crate::items::Item;
use crate::map::Map;

/// Generator output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Level {
    pub map: Map,
    pub reference: Vec<Building>,
    pub target_item: Item,
    pub target_per_minute: u16,
}
