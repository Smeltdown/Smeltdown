use crate::items::Item;

#[derive(Clone, PartialEq, Eq, Hash)]
/// State of the simulation at the end of each tick
pub struct FlowState {
    pub machines: Vec<MachineState>,
    pub belts: Vec<BeltState>,
}

#[derive(Clone, PartialEq, Eq, Hash)]
// DeliveryPoint counts as a machine
pub struct MachineState {
    pub production_cycle_ticks: u16,
    pub output_buffer: OutputBuffer,
    pub input_buffer: Vec<InputBuffer>,
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct InputBuffer {
    pub stored_amount: u8,
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct OutputBuffer {
    pub stored_amount: u8,
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct BeltState {
    /// Holds the explicit state of each belt position
    pub belt_positions: Box<[Option<Item>]>,
}
