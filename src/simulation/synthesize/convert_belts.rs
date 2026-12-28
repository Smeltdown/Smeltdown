use crate::buildings::BuildingKind;
use crate::map::blueprint::Blueprint;
use crate::map::grid::{Position, Side};
use crate::simulation::flow_graph::{Lane, LaneId, LaneSlot};
use std::collections::HashMap;

/// Chains the blueprint's belt tiles into lanes. Every Chain becomes two lanes (Left, Right)
/// with consecutive ids.
/// Also returns the first slot of each belt tile on its lane on each side.
pub(super) fn compress_belts(
    blueprint: &Blueprint,
) -> (Vec<Lane>, HashMap<(Position, Side), LaneSlot>) {
    let belt_tiles: Vec<_> = blueprint
        .buildings
        .iter()
        .filter(|building| building.kind == BuildingKind::Belt)
        .collect();
    let belt_tile_at: HashMap<Position, _> = belt_tiles
        .iter()
        .map(|&belt_tile| (belt_tile.position, belt_tile))
        .collect();

    // For each position: how many belt tiles move their items onto it
    let mut feeder_count: HashMap<Position, u8> = HashMap::new();
    for belt_tile in &belt_tiles {
        // The tile in front of this belt tile (None if it would leave the u16 range)
        if let Some(target) = belt_tile.output_tile() {
            // head-on belt is not a feeder
            if let Some(front) = belt_tile_at.get(&target)
                && front.direction == belt_tile.direction.opposite()
            {
                continue;
            }
            // Counts start at 0 for positions seen for the first time
            let count = feeder_count.entry(target).or_insert(0);
            *count += 1;
        }
    }
    let mut compiled_lanes = Vec::new();
    let mut lane_slot_by_tile = HashMap::new();
    // First pass: tiles that don't continue a chain (0 or 2+ feeders). Second pass: loops,
    // where every tile has exactly one feeder.
    let starts = belt_tiles
        .iter()
        .filter(|belt_tile| feeder_count.get(&belt_tile.position) != Some(&1))
        .chain(&belt_tiles);
    // `tile` is the start of a chain, then moves along it
    for &(mut tile) in starts {
        // Skip if already part of an earlier chain
        // Both Sides are always inserted together so just checking for Left is enough.
        if lane_slot_by_tile.contains_key(&(tile.position, Side::Left)) {
            continue;
        }
        // Slots assigned so far; every tile adds 4
        let mut slot_count = 0;
        let mut positions = Vec::new();
        // id of the Left lane, Right lane is base +1 check Side::ALL
        let base = compiled_lanes.len() as u16;
        // Walk the chain tile by tile in the lane direction
        loop {
            positions.push(tile.position);
            // one entry per side
            for side in Side::ALL {
                lane_slot_by_tile.insert(
                    (tile.position, side),
                    LaneSlot {
                        lane: LaneId(base + side as u16),
                        slot_on_lane: slot_count,
                    },
                );
            }
            slot_count += 4;

            // The belt tile in front, if the chain continues into it
            let Some(next_tile) = tile
                .output_tile()
                .and_then(|position| belt_tile_at.get(&position).copied())
                .filter(|next_tile| {
                    // Exactly one feeder, head-on belts not counted (no merging)
                    feeder_count.get(&next_tile.position) == Some(&1)
                        // Not visited yet (closes loops)
                        && !lane_slot_by_tile.contains_key(&(next_tile.position, Side::Left))
                        // Doesn't face back at this tile (no head-on belts)
                        && next_tile.output_tile() != Some(tile.position)
                })
            else {
                break;
            };

            tile = next_tile;
        }
        // two lanes per chain in Left, Right order
        for side in Side::ALL {
            // The chain is done, so slot_count is its total number of slots
            compiled_lanes.push(Lane {
                length: slot_count,
                positions: positions.clone(),
                side,
            });
        }
    }
    (compiled_lanes, lane_slot_by_tile)
}
