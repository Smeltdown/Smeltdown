pub mod ore;

use ore::Ore;

/// Anything that can travel on a belt or be delivered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Item {
    Ore(Ore),
    IronPlate,
    CopperPlate,
    Gear,
    Circuit,
}
