use super::flow_graph::FlowGraph;
use super::flow_state::FlowState;
use crate::items::Item;
use crate::map::grid::{Position, Side};

/// UI-facing view of a `FlowState`. Everything is precomputed, so the UI doesn't need to
/// interpret simulation internals.
#[readonly::make]
#[derive(Clone, Debug)]
pub struct FlowView {
    pub machines: Vec<MachineView>,
    pub lanes: Vec<LaneView>,
}

impl FlowView {
    /// `state` must come from `graph`
    pub fn new(graph: &FlowGraph, state: &FlowState) -> Self {
        let mut machines = Vec::new();
        for (machine, machine_state) in graph.machines.iter().zip(&state.machines) {
            // The modulo maps an idle machine (0 remaining ticks) to 0 instead of a full production
            let elapsed_ticks = (machine.production_ticks
                - machine_state.remaining_production_ticks)
                % machine.production_ticks;
            let progress = (elapsed_ticks as u32 * 100 / machine.production_ticks as u32) as u8;

            let mut input_fullness = None;
            if let Some(inputs) = &machine.input_items {
                let mut fullness = Vec::new();
                for (input, buffer) in inputs.iter().zip(&machine_state.input_buffer) {
                    fullness
                        .push((buffer.stored_amount as u32 * 100 / input.buffer_size as u32) as u8);
                }
                input_fullness = Some(fullness);
            }

            let mut output_fullness = None;
            if let Some(output) = &machine.output_item {
                let stored_amount = machine_state.output_buffer.stored_amount;
                output_fullness =
                    Some((stored_amount as u32 * 100 / output.buffer_size as u32) as u8);
            }

            machines.push(MachineView {
                position: machine.position,
                progress,
                input_fullness,
                output_fullness,
            });
        }

        let mut lanes = Vec::new();
        for (lane, lane_state) in graph.lanes.iter().zip(&state.lanes) {
            lanes.push(LaneView {
                positions: lane.positions.clone(),
                side: lane.side,
                slots: lane_state.lane_slots.clone(),
            });
        }

        Self { machines, lanes }
    }
}

/// Prints a FlowView to cli
pub fn print_flow_view(view: &FlowView, tick: u32) {
    println!("{:─^81}", format!(" FlowView: Tick {tick:>5} "));
    for (id, lane) in view.lanes.iter().enumerate() {
        // Every slot is 2 characters wide, "--" is an empty slot
        let slots = lane
            .slots
            .iter()
            .map(|slot| slot.map_or("--", |item| item.short_name()))
            .collect::<Vec<_>>()
            .join(" ");
        let tiles = lane
            .positions
            .iter()
            .map(|position| format!("({},{})", position.x, position.y))
            .collect::<Vec<_>>()
            .join(" ");
        println!("lane {id}");
        println!("  tiles:    {tiles}");
        println!("  slots:    {slots}");
    }
    for (id, machine) in view.machines.iter().enumerate() {
        let inputs = machine
            .input_fullness
            .as_ref()
            .map_or("-".to_string(), |inputs| {
                inputs
                    .iter()
                    .map(|fullness| format!("{fullness:>3}%"))
                    .collect::<Vec<_>>()
                    .join(" ")
            });
        let output = machine
            .output_fullness
            .map_or("-".to_string(), |fullness| format!("{fullness:>3}%"));
        println!("machine {id}");
        println!(
            "  position: ({},{})",
            machine.position.x, machine.position.y
        );
        println!("  progress: {:>3}%", machine.progress);
        println!("  inputs:   {inputs}");
        println!("  output:   {output}");
    }
    println!("{:─^81}", "");
}

#[readonly::make]
#[derive(Clone, Debug)]
pub struct MachineView {
    pub position: Position,
    /// Progress of the current production in percent, 0 while idle
    pub progress: u8,
    /// How full each input buffer is in percent, `None` if the machine has no inputs
    pub input_fullness: Option<Vec<u8>>,
    /// How full the output buffer is in percent, `None` if the machine has no output
    pub output_fullness: Option<u8>,
}

#[readonly::make]
#[derive(Clone, Debug)]
pub struct LaneView {
    /// Position of each belt tile on this lane in travel order. Slot `s` is on `positions[s / 4]`.
    pub positions: Vec<Position>,
    pub slots: Box<[Option<Item>]>,
    pub side: Side,
}
