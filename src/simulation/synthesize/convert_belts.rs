use super::convert_to_machine::near_side;
use crate::buildings::{Building, BuildingKind};
use crate::map::blueprint::Blueprint;
use crate::map::grid::{Position, Side};
use crate::simulation::flow_graph::{Lane, LaneId, LaneSlot};
use std::collections::HashMap;

/// Chains the blueprint's belt tiles into lanes. Also returns the first slot of each belt tile
/// on its lane.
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

    // Groups belt tiles by the position they feed into.
    let mut feeders: HashMap<Position, Vec<&Building>> = HashMap::new();
    for belt_tile in &belt_tiles {
        // The tile in front of this belt tile (None if it would leave the u16 range)
        let Some(target) = belt_tile.output_tile() else {
            continue;
        };
        // head-on belt is not a feeder
        if let Some(front) = belt_tile_at.get(&target)
            && front.direction == belt_tile.direction.opposite()
        {
            continue;
        }
        // Adds belt_tile to the list of feeders for target, creating an empty list first if no entry exists.
        feeders.entry(target).or_default().push(belt_tile);
    }
    // Maps each belt tile to the position of the belt that continues its chain.
    let mut main_feeder: HashMap<Position, Position> = HashMap::new();
    for belt_tile in &belt_tiles {
        let Some(list) = feeders.get(&belt_tile.position) else {
            continue;
        };
        // Select the feeder that continues
        let main = match list.as_slice() {
            [only] => Some(*only),
            // multiple feeders: only the straight one continues
            _ => list
                .iter()
                .copied()
                .find(|feeder| feeder.direction == belt_tile.direction),
        };
        // Store main feeder
        if let Some(main) = main {
            main_feeder.insert(belt_tile.position, main.position);
        }
    }

    let mut compiled_lanes = Vec::new();
    let mut lane_slot_by_tile = HashMap::new();
    // First pass: tiles that don't continue a chain (0 or 2+ feeders). Second pass: loops,
    // where every tile has exactly one feeder.
    let starts = belt_tiles
        .iter()
        .filter(|belt_tile| !main_feeder.contains_key(&belt_tile.position))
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
                    // Nothing else feeds it (no merging)
                    main_feeder.get(&next_tile.position) == Some(&tile.position)
                        // Not visited yet (closes loops)
                        && !lane_slot_by_tile.contains_key(&(next_tile.position, Side::Left))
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
                feeds_into: None,
            });
        }
    }

    for lane in &mut compiled_lanes {
        let Some(last_position) = lane.positions.last() else {
            continue;
        };
        let last = belt_tile_at[last_position];
        let Some(front) = last
            .output_tile()
            .and_then(|position| belt_tile_at.get(&position).copied())
        else {
            continue;
        };
        if front.direction == last.direction.opposite() {
            continue;
        }
        let (side, offset) = if main_feeder.get(&front.position) == Some(&last.position) {
            (lane.side, 0)
        } else {
            let Some(near) = near_side(front.direction, last.direction) else {
                continue;
            };
            (near, 2)
        };
        let target = lane_slot_by_tile[&(front.position, side)];
        lane.feeds_into = Some(LaneSlot {
            slot_on_lane: target.slot_on_lane + offset,
            ..target
        });
    }
    // Cut sdie-loads that lead back into their own chain (P shapes and rings of chains).
    // The two lanes of chains `c` are at indices 2c and 2c + 1.
    let chain_count = compiled_lanes.len() / 2;
    for chain in 0..chain_count {
        let Some(target) = compiled_lanes[chain * 2].feeds_into else {
            continue;
        };
        // A closed loop enters at slot 0 of a tile, a side-load at slot 2
        if target.slot_on_lane % 4 != 2 {
            continue;
        }
        // Follow the belts downstream and see if we come back
        let mut current = target.lane.0 as usize / 2;
        for _ in 0..chain_count {
            if current == chain {
                compiled_lanes[chain * 2].feeds_into = None;
                compiled_lanes[chain * 2 + 1].feeds_into = None;
                break;
            }
            let Some(next) = compiled_lanes[chain * 2].feeds_into else {
                break;
            };
            current = next.lane.0 as usize / 2;
        }
    }
    (compiled_lanes, lane_slot_by_tile)
}
