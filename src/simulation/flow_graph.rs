use crate::items::Item;

pub struct FlowGraph {
    pub(super) machines: Vec<Machine>,
    pub(super) belts: Vec<Belt>,
}

// DeliveryPoint counts as a machine
/// Every machine has an input and an output side.
/// `synthesize` will automatically set the side the machine doesn't use to a no-op.
/// E.g. a `Miner` will have a no-op input.
pub struct Machine {
    /// How long it takes the machine to produce Output
    pub production_ticks: u16,
    /// Pointer to belt position onto which this machine outputs items
    pub output_target: BeltPosition,
    pub output_item: OutputItem,
    pub input_items: Vec<InputItem>,
    /// Pointer to belt position from which this machine picks up items
    pub input_source: BeltPosition,
}

pub struct InputItem {
    pub item: Item,
    pub required_amount: u8,
    pub buffer_size: u8,
}

pub struct OutputItem {
    pub item: Item,
    pub produced_amount: u8,
    pub buffer_size: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct BeltId(pub u16);

pub struct Belt {
    pub length: u16,
}

// A single belt tile has 4 positions, the items move 1 position per tick
pub struct BeltPosition {
    /// BeltId is asigned by the synthesize function so that BeltState knows on which belt/lane it has to put the item
    pub belt: BeltId,
    pub position_on_belt: u16,
}
