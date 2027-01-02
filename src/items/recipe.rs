use super::Item;
use super::ore::Ore;

/// What an assembler crafts. Every craft takes `ticks` and turns all `inputs` into the single
/// `output`.
/// There can be up to 4 input ingredient types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Recipe {
    /// A `&'static` slice is a list of any length that is stored in the program itself and never
    /// freed, so recipes can be `const`s and `Recipe` stays `Copy` (unlike a `Vec`)
    pub inputs: &'static [RecipeItem],
    pub output: RecipeItem,
    pub ticks: u16,
}

/// An amount of one item in a recipe
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecipeItem {
    pub item: Item,
    pub amount: u8,
}

impl Recipe {
    pub const IRON_PLATE: Self = Self {
        inputs: &[RecipeItem {
            item: Item::Ore(Ore::Iron),
            amount: 1,
        }],
        output: RecipeItem {
            item: Item::IronPlate,
            amount: 1,
        },
        ticks: 20,
    };

    pub const COPPER_PLATE: Self = Self {
        inputs: &[RecipeItem {
            item: Item::Ore(Ore::Copper),
            amount: 1,
        }],
        output: RecipeItem {
            item: Item::CopperPlate,
            amount: 1,
        },
        ticks: 20,
    };

    pub const GEAR: Self = Self {
        inputs: &[RecipeItem {
            item: Item::IronPlate,
            amount: 2,
        }],
        output: RecipeItem {
            item: Item::Gear,
            amount: 1,
        },
        ticks: 30,
    };

    pub const CIRCUIT: Self = Self {
        inputs: &[
            RecipeItem {
                item: Item::IronPlate,
                amount: 1,
            },
            RecipeItem {
                item: Item::CopperPlate,
                amount: 2,
            },
        ],
        output: RecipeItem {
            item: Item::Circuit,
            amount: 1,
        },
        ticks: 40,
    };
}
