use super::flow_graph::FlowGraph;
use crate::items::Item;

#[derive(Clone, PartialEq, Eq, Hash)]
/// State of the simulation at the end of each tick
pub struct FlowState {
    pub machines: Vec<MachineState>,
    pub lanes: Vec<LaneState>,
}

impl FlowState {
    /// takes the machines and lanes and initializes their states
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

/// Prints a FlowState to cli
pub fn print_flow_state(state: &FlowState, tick: u32) {
    // Width of the longest lane line (14 prefix chars + 3 per slot - 1), at least a machine line (81)
    let width = state
        .lanes
        .iter()
        .map(|lane| lane.lane_slots.len() * 3 + 13)
        .max()
        .unwrap_or(0)
        .max(81);
    println!("{:─^width$}", format!(" FlowState: Tick {tick:>5} "));
    for (id, lane) in state.lanes.iter().enumerate() {
        // Every slot is 2 characters wide, "--" is an empty slot
        let slots = lane
            .lane_slots
            .iter()
            .map(|slot| slot.map_or("--", |item| item.short_name()))
            .collect::<Vec<_>>()
            .join(" ");
        println!("lane    {id:>3} | {slots}");
    }
    for (id, machine) in state.machines.iter().enumerate() {
        let inputs = machine
            .input_buffer
            .iter()
            .map(|buffer| format!("{:>3}", buffer.stored_amount))
            .collect::<Vec<_>>()
            .join(" ");
        println!(
            "machine {id:>3} | ticks_left: {:>5} | input_buffers: {inputs:<11} | output_buffer: {:>3}",
            machine.remaining_production_ticks, machine.output_buffer.stored_amount
        );
    }
    println!("{:─^width$}", "");
}

#[derive(Clone, PartialEq, Eq, Hash)]
// DeliveryPoint counts as a machine
pub struct MachineState {
    /// remaining ticks until the production of the item is finished;
    /// machine is idle at 0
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
