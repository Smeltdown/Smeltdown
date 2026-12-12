use crate::items::Item;
use crate::simulation::ticks::lane_ticks::tick_lane;
use crate::simulation::ticks::machine_ticks::tick_machine;
use crate::simulation::{FlowGraph, flow_state::FlowState};

mod lane_ticks;
mod machine_ticks;

/// Ticks lanes then machines
/// Lanes are ticked first because we want the items to move 1 slot per tick if machines ticks first
/// and belt moves second the item will "skip" slot 0 and be at slot 1 at the start of the next tick

pub(super) fn tick(graph: &FlowGraph, state: &mut FlowState, delivered: &mut Vec<Item>) {
    for lane in state.lanes.iter_mut() {
        tick_lane(lane);
    }

    for (machine, machine_state) in graph.machines.iter().zip(state.machines.iter_mut()) {
        tick_machine(machine, machine_state, &mut state.lanes, delivered);
    }
}
