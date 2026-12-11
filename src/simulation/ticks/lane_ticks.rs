use crate::simulation::flow_state::LaneState;

/// Lane tick moves all the items in a lane forward by one slot if the slot is free
///
/// The items move in direction of the next higher index
///
/// the pairs, see if in the for loop below, (i, i + 1) are visited from the highest index to the lowest,
/// so that the items free the slots they are at, so that the next item can move into the freed slot.
/// Also prevents items from traveling multiple slots per tick.
///
/// e.g. for a 10 length lane the range would be 0..9 then the i goes through them in reverse order so 8,7,6,...,0
/// that means swap will swap slots (8,9),(7,8),(6,7),...,(0,1)
///
/// Only works for single lanes as in v0.0.1 so no merged lanes
pub(super) fn lane_tick(lane: &mut LaneState) {
    let slots = &mut lane.lane_slots;

    let slots_length = slots.len();

    // when slots_length == 0 then slots_length - 1 would usize underflow saturating_sub(1) returns 0 instead of panicking
    for i in (0..slots_length.saturating_sub(1)).rev() {
        if slots[i].is_some() && slots[i + 1].is_none() {
            slots.swap(i, i + 1);
        }
    }
}
