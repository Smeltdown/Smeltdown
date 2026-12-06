use super::flow_graph::FlowGraph;
use crate::items::Item;

#[derive(Clone, PartialEq, Eq, Hash)]
/// State of the simulation at the end of each tick
pub struct FlowState {
    pub machines: Vec<MachineState>,
    pub belts: Vec<BeltState>,
}

impl FlowState {
    /// takes the machines and belts and initializes their States
    pub fn new(graph: &FlowGraph) -> Self {
        // Takes machines from Graph and creats a State for each one, in the same order
        let machines = graph
            .machines
            .iter()
            .map(|machine| MachineState {
                production_cycle_ticks: 0,
                output_buffer: OutputBuffer { stored_amount: 0 },
                input_buffer: machine
                    .input_items
                    .as_deref()
                    .unwrap_or(&[])
                    .iter()
                    .map(|_| InputBuffer { stored_amount: 0 })
                    .collect(),
            })
            .collect();

        // Takes belts from Graph and creates their slots according to belt length and assigns storage to them
        let belts = graph
            .belts
            .iter()
            .map(|belt| BeltState {
                belt_slots: vec![None; belt.length as usize].into_boxed_slice(),
            })
            .collect();

        Self { machines, belts }
    }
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
    /// Holds the explicit state of each belt slot
    pub belt_slots: Box<[Option<Item>]>,
}
