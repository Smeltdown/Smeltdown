use crate::items::Item;
use crate::simulation::flow_graph::Lane;
use crate::simulation::flow_state::LaneState;

/// Moves every lane by one slot, target lanes before the lanes feeding them
pub(super) fn tick_lanes(lanes: &[Lane], order: &[u16], states: &mut [LaneState]) {
    for &lane_id in order {
        let i = usize::from(lane_id);

        let Some(last) = states[i].lane_slots.len().checked_sub(1) else {
            continue;
        };

        match lanes[i].feeds_into {
            Some(target) if usize::from(target.lane.0) == i && target.slot_on_lane == 0 => {
                let carried = states[i].lane_slots[last].take();
                move_items(&mut states[i].lane_slots);
                states[i].lane_slots[0] = carried;
            }
            Some(target) => {
                let target_lane = usize::from(target.lane.0);
                let slot = usize::from(target.slot_on_lane);

                if states[target_lane].lane_slots[slot].is_none() {
                    states[target_lane].lane_slots[slot] = states[i].lane_slots[last].take();
                }

                move_items(&mut states[i].lane_slots);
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
