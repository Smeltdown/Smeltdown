/// Ore types. A level contains at most four, and only those its target needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ore {
    Iron,
    Copper,
    Coal,
    Stone,
}

impl Ore {
    /// 2-letter name for compact cli output
    pub fn short_name(&self) -> &'static str {
        match self {
            Ore::Iron => "Fe",
            Ore::Copper => "Cu",
            Ore::Coal => "Cl",
            Ore::Stone => "St",
        }
    }

    /// Legend entry, e.g. "Fe=iron"
    pub fn legend(&self) -> String {
        let name = match self {
            Ore::Iron => "iron",
            Ore::Copper => "copper",
            Ore::Coal => "coal",
            Ore::Stone => "stone",
        };
        format!("{}={name}", self.short_name())
    }
}
