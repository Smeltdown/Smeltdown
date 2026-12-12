use crate::simulation::flow_state::LaneState;

/// Lane tick moves all the items in a lane forward by one slot if the slot is free
/// Only works for single lanes as in v0.0.1 so no merged lanes
pub(super) fn tick_lane(lane: &mut LaneState) {
    let slots = &mut lane.lane_slots;

    let slots_length = slots.len();

    // when slots_length == 0 then slots_length - 1 would usize underflow saturating_sub(1) returns 0 instead of panicking
    for i in (0..slots_length.saturating_sub(1)).rev() {
        if slots[i].is_some() && slots[i + 1].is_none() {
            slots.swap(i, i + 1);
        }
    }
}
