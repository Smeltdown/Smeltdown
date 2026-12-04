use crate::items::Item;

/// State of the simulation at the end of each tick
pub struct FlowState {
    pub machines: Vec<MachineState>,
    pub belts: Vec<BeltState>,
}

// DeliveryPoint counts as a machine
pub struct MachineState {
    pub production_cycle_ticks: u16,
    pub output_buffer: OutputBuffer,
    pub input_buffer: Vec<InputBuffer>,
}

pub struct InputBuffer {
    pub item: Item,
    pub stored_amount: u8,
}

pub struct OutputBuffer {
    pub item: Item,
    pub stored_amount: u8,
}

pub struct BeltState {
    /// Holds the explicit state of each belt position
    pub belt_positions: Box<[Option<Item>]>,
}
