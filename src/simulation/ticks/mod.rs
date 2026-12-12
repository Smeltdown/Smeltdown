use crate::items::Item;
use crate::simulation::ticks::lane_ticks::lane_tick;
use crate::simulation::ticks::machine_ticks::machine_tick;
use crate::simulation::{FlowGraph, flow_state::FlowState};

mod lane_ticks;
mod machine_ticks;

/// Ticks lanes then machines
/// Lanes are ticked first because we want the items to move 1 slot per tick if machines ticks first
/// and belt moves second the item will "skip" slot 0 and be at slot 1 at the start of the next tick

pub(super) fn tick(graph: &FlowGraph, state: &mut FlowState, delivered: &mut Vec<Item>) {
    for lane in state.lanes.iter_mut() {
        lane_tick(lane);
    }

    for (machine, machine_state) in graph.machines.iter().zip(state.machines.iter_mut()) {
        machine_tick(machine, machine_state, &mut state.lanes, delivered);
    }
}
