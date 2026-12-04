use crate::items::Item;

pub struct FlowGraph {
    machines: Vec<Machine>,
    belts: Vec<Belt>,
}

// Deliverypoint counts as a machine
pub struct Machine {
    /// How long it takes the machine to produce Output
    production_ticks: u16,
    /// Output target
    target: BeltPosition,
    output_item: OutputItem,
    input_items: Vec<InputItem>,
}

pub struct InputItem {
    item: Item,
    amount: u8,
    buffer: u8,
}

pub struct OutputItem {
    item: Item,
    amount: u8,
    buffer: u8,
}

pub struct Belt {
    length: u16,
}

pub struct BeltPosition {
    belt: Belt,
    position_on_belt: u16,
}
