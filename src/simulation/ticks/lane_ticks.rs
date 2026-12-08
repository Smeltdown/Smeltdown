use crate::simulation::flow_state::LaneState;

pub(super) fn lane_tick(lane: &mut LaneState) {
    let slots = &mut lane.lane_slots;

    let slots_length = slots.len();

    for i in (0..slots_length.saturating_sub(1)).rev() {
        if slots[i].is_some() && slots[i + 1].is_none() {
            slots.swap(i, i + 1);
        }
    }
}
