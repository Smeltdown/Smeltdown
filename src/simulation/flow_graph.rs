use crate::items::Item;

pub struct FlowGraph {
    pub(super) machines: Vec<Machine>,
    pub(super) belts: Vec<Belt>,
}

// DeliveryPoint counts as a machine
pub struct Machine {
    /// How long it takes the machine to produce Output
    pub production_ticks: u16,
    /// Output target
    pub target: BeltPosition,
    pub output_item: OutputItem,
    pub input_items: Vec<InputItem>,
}

pub struct InputItem {
    pub item: Item,
    pub amount: u8,
    pub buffer: u8,
}

pub struct OutputItem {
    pub item: Item,
    pub amount: u8,
    pub buffer: u8,
}

pub struct Belt {
    pub length: u16,
}

// A single belt tile has 4 positions, the items move 1 position per tick
pub struct BeltPosition {
    pub belt: Belt,
    pub position_on_belt: u16,
}
