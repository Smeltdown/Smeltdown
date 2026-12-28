use crate::simulation::flow_graph::Lane;
use crate::simulation::flow_state::LaneState;

/// Lane tick moves all the items in a lane forward by one slot if the slot is free
/// TODO: only works for single lanes, add merged lanes
/// Moves every lane by one slot, then hands items over between connected lanes
pub(super) fn tick_lane(lanes: &[Lane], states: &mut [LaneState]) {
    // Remember who waits at the end before anything moves
    let ready: Vec<bool> = states
        .iter()
        .map(|state| state.lane_slots.last().is_some_and(|slot| slot.is_some()))
        .collect();

    // Move items forward, the one furthest along first
    for state in states.iter_mut() {
        let slots = &mut state.lane_slots;
        for i in (0..slots.len().saturating_sub(1)).rev() {
            if slots[i].is_some() && slots[i + 1].is_none() {
                slots.swap(i, i + 1);
            }
        }
    }

    // Hand over between lanes, after all of them have moved
    for (i, lane) in lanes.iter().enumerate() {
        let Some(target) = lane.feeds_into else {
            continue;
        };
        if !ready[i] {
            continue;
        }
        let source = states[i].lane_slots.len() - 1;
        let item = states[i].lane_slots[source];
        let target_lane = target.lane.0 as usize;
        let slot = &mut states[target_lane].lane_slots[target.slot_on_lane as usize];

        if slot.is_none() {
            *slot = item;
            states[i].lane_slots[source] = None;
        } else if target_lane == i && target.slot_on_lane == 0 {
            // A completely full loop: rotate it so it doesn't freeze
            states[i].lane_slots.rotate_right(1);
        }
    }
}
