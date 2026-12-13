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

    /// Legend entry, e.g. "Pf=iron plate"
    pub fn legend(&self) -> String {
        let name = match self {
            Item::Ore(ore) => return ore.legend(),
            Item::IronPlate => "iron plate",
            Item::CopperPlate => "copper plate",
            Item::Gear => "gear",
            Item::Circuit => "circuit",
        };
        format!("{}={name}", self.short_name())
    }
}
