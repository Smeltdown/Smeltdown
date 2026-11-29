use crate::buildings::Building;
use crate::map::Map;

/// Generator output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Level {
    pub map: Map,
    pub reference: Vec<Building>,
}
