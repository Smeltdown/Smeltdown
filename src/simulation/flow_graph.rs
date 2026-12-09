use crate::items::Item;

pub struct FlowGraph {
    pub(super) machines: Vec<Machine>,
    pub(super) lanes: Vec<Lane>,
}

// DeliveryPoint counts as a machine
/// Every machine has an input and an output side.
/// A side the machine doesn't use or that isn't connected to a belt is `None`.
/// E.g. a `Miner` has no input source.
pub struct Machine {
    /// How long it takes the machine to produce Output
    pub production_ticks: u16,
    /// Pointer to belt slot onto which this machine outputs items
    pub output_target: Option<LaneSlot>,
    pub output_item: Option<OutputItem>,
    pub input_items: Option<Vec<InputItem>>,
    /// Pointer to belt slot from which this machine picks up items
    pub input_source: Option<LaneSlot>,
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
pub struct LaneId(pub u16);

pub struct Lane {
    pub length: u16,
}

// A single belt tile has 4 slots, the items move 1 slot per tick
#[derive(Clone, Copy)]
pub struct LaneSlot {
    /// BeltId is asigned by the synthesize function so that BeltState knows on which belt/lane it has to put the item
    pub lane: LaneId,
    pub slot_on_lane: u16,
}
