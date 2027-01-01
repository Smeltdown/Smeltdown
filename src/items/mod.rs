pub mod ore;
pub mod recipe;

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

impl Item {
    /// 2-letter name for compact cli output
    pub fn short_name(&self) -> &'static str {
        match self {
            Item::Ore(ore) => ore.short_name(),
            Item::IronPlate => "Pf",
            Item::CopperPlate => "Pc",
            Item::Gear => "Ge",
            Item::Circuit => "Ci",
        }
    }
}
