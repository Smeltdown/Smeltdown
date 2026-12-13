use super::flow_graph::FlowGraph;
use crate::items::Item;

#[derive(Clone, PartialEq, Eq, Hash)]
/// State of the simulation at the end of each tick
pub struct FlowState {
    pub machines: Vec<MachineState>,
    pub lanes: Vec<LaneState>,
}

impl FlowState {
    /// takes the machines and lanes and initializes their States
    pub fn new(graph: &FlowGraph) -> Self {
        // Takes machines from Graph and creates a State for each one, in the same order
        let machines = graph
            .machines
            .iter()
            .map(|machine| MachineState {
                remaining_production_ticks: 0,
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

        // Takes lanes from Graph and creates their slots according to lane length and assigns memory to them
        let lanes = graph
            .lanes
            .iter()
            .map(|lane| LaneState {
                lane_slots: vec![None; lane.length as usize].into_boxed_slice(),
            })
            .collect();

        Self { machines, lanes }
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
// DeliveryPoint counts as a machine
pub struct MachineState {
    /// remaining ticks until the production of the item is finished at 0 the machine is idle
    pub remaining_production_ticks: u16,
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
pub struct LaneState {
    /// Holds the explicit state of each lane slot
    pub lane_slots: Box<[Option<Item>]>,
}
