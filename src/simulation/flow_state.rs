use crate::items::Item;

pub struct FlowState {
    machines: Vec<MachineState>,
    belts: Vec<BeltState>,
}

// DeliveryPoint counts as a machine
pub struct MachineState {
    production_cycle_ticks: u16,
    output_buffer: OutputBuffer,
    input_buffer: Vec<InputBuffer>,
}

pub struct InputBuffer {
    item: Item,
    stored_amount: u8,
}

pub struct OutputBuffer {
    item: Item,
    stored_amount: u8,
}

pub struct BeltState {
    belt_positions: Box<[Option<Item>]>,
}
