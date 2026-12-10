use crate::items::Item;
use crate::simulation::ticks::lane_ticks::lane_tick;
use crate::simulation::ticks::machine_ticks::machine_tick;
use crate::simulation::{FlowGraph, flow_state::FlowState};

mod lane_ticks;
mod machine_ticks;

/// first ticks lanes then machines
pub(super) fn tick(graph: &FlowGraph, state: &mut FlowState, delivered: &mut Vec<Item>) {
    debug_assert_eq!(graph.machines.len(), state.machines.len());
    debug_assert_eq!(graph.lanes.len(), state.lanes.len());

    for lane in state.lanes.iter_mut() {
        lane_tick(lane);
    }

    for (machine, machine_state) in graph.machines.iter().zip(state.machines.iter_mut()) {
        machine_tick(machine, machine_state, &mut state.lanes, delivered);
    }
}
