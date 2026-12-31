use crate::items::Item;
use crate::simulation::flow_graph::Lane;
use crate::simulation::flow_state::LaneState;

/// Moves every lane by one slot, target lanes before the lanes feeding them
pub(super) fn tick_lanes(lanes: &[Lane], order: &[usize], states: &mut [LaneState]) {
    for &i in order {
        let Some(last) = states[i].lane_slots.len().checked_sub(1) else {
            continue;
        };
        match lanes[i].feeds_into {
            // Closed loop: take the end item out, move the rest, put it at the start
            Some(target) if target.lane.0 as usize == i && target.slot_on_lane == 0 => {
                let carried = states[i].lane_slots[last].take();
                move_items(&mut states[i].lane_slots);
                states[i].lane_slots[0] = carried;
            }
            // Target lane, normally already moved this tick (not so for a P-shape or a cycle): hand over first, then move
            Some(target) => {
                let target_lane = target.lane.0 as usize;
                let slot = target.slot_on_lane as usize;
                if states[target_lane].lane_slots[slot].is_none() {
                    states[target_lane].lane_slots[slot] = states[i].lane_slots[last].take();
                }
                move_items(&mut states[i].lane_slots)
            }
            None => move_items(&mut states[i].lane_slots),
        }
    }
}

/// Moves items one slot forward, the furthest along first
fn move_items(slots: &mut [Option<Item>]) {
    for i in (0..slots.len().saturating_sub(1)).rev() {
        if slots[i].is_some() && slots[i + 1].is_none() {
            slots.swap(i, i + 1);
        }
    }
}
