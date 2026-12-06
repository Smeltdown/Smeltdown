use crate::items::Item;

pub struct FlowGraph {
    pub(super) machines: Vec<Machine>,
    pub(super) belts: Vec<Belt>,
}

// DeliveryPoint counts as a machine
/// Every machine has an input and an output side.
/// A side the machine doesn't use or that isn't connected to a belt is `None`.
/// E.g. a `Miner` has no input source.
pub struct Machine {
    /// How long it takes the machine to produce Output
    pub production_ticks: u16,
    /// Pointer to belt slot onto which this machine outputs items
    pub output_target: Option<BeltSlot>,
    pub output_item: Option<OutputItem>,
    pub input_items: Option<Vec<InputItem>>,
    /// Pointer to belt slot from which this machine picks up items
    pub input_source: Option<BeltSlot>,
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

// A single belt tile has 4 slots, the items move 1 slot per tick
pub struct BeltSlot {
    /// BeltId is asigned by the synthesize function so that BeltState knows on which belt/lane it has to put the item
    pub belt: BeltId,
    pub slot_on_belt: u16,
}
