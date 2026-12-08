use crate::items::Item;
use crate::simulation::flow_graph::Machine;
use crate::simulation::flow_state::{LaneState, MachineState};

pub fn machine_tick(
    machine: &Machine,
    state: &mut MachineState,
    belts: &mut [LaneState],
    delivered: &mut Vec<Item>,
) {
    todo!()
}
