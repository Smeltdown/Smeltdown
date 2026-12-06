use crate::buildings::Building;
use crate::map::blueprint::Blueprint;
use crate::map::grid::Position;
use crate::simulation::flow_graph::{Belt, BeltId, BeltSlot};
use std::collections::HashMap;

/// Chains the blueprint's belt tiles into belts. Also returns the first slot of each belt tile
/// on its belt.
pub(super) fn compress_belts(blueprint: &Blueprint) -> (Vec<Belt>, HashMap<Position, BeltSlot>) {
    let belt_tiles: Vec<_> = blueprint
        .buildings
        .iter()
        .filter_map(|building| match building {
            Building::Belt(belt_tile) => Some(belt_tile),
            _ => None,
        })
        .collect();
    let belt_tile_at: HashMap<Position, _> = belt_tiles
        .iter()
        .map(|&belt_tile| (belt_tile.position, belt_tile))
        .collect();

    // For each position: how many belt tiles move their items onto it
    let mut feeder_count: HashMap<Position, u8> = HashMap::new();
    for belt_tile in &belt_tiles {
        // The tile in front of this belt tile (None if it would leave the u16 range)
        if let Some(target) = belt_tile.position.step(belt_tile.direction, 1) {
            // Counts start at 0 for positions seen for the first time
            let count = feeder_count.entry(target).or_insert(0);
            *count += 1;
        }
    }

    let mut compiled_belts = Vec::new();
    let mut belt_slot_by_tile = HashMap::new();
    // Real chain starts first; the second pass picks up loops and head-on pairs, which have
    // no start. A tile with exactly one feeder usually continues that feeder's chain, so it is
    // no start.
    let starts = belt_tiles
        .iter()
        .filter(|belt_tile| feeder_count.get(&belt_tile.position) != Some(&1))
        .chain(&belt_tiles);
    // `tile` is the start of a chain, then moves along it
    for &(mut tile) in starts {
        // Skip if already part of an earlier chain
        if belt_slot_by_tile.contains_key(&tile.position) {
            continue;
        }
        // Slots assigned so far; every tile adds 4
        let mut slot_count = 0;
        // Walk the chain tile by tile in the belt direction
        loop {
            belt_slot_by_tile.insert(
                tile.position,
                BeltSlot {
                    belt: BeltId(compiled_belts.len() as u16),
                    slot_on_belt: slot_count,
                },
            );
            slot_count += 4;

            // The belt tile in front, if the chain continues into it
            let next_tile = tile
                .position
                .step(tile.direction, 1)
                .and_then(|position| belt_tile_at.get(&position).copied())
                .filter(|next_tile| {
                    // Nothing else feeds it (no merging)
                    feeder_count[&next_tile.position] == 1
                        // Not visited yet (closes loops)
                        && !belt_slot_by_tile.contains_key(&next_tile.position)
                        // Doesn't face back at this tile (no head-on belts)
                        && next_tile.position.step(next_tile.direction, 1) != Some(tile.position)
                });
            if next_tile.is_none() {
                break;
            }

            tile = next_tile.unwrap();
        }

        // The chain is done, so slot_count is its total number of slots
        compiled_belts.push(Belt { length: slot_count });
    }
    (compiled_belts, belt_slot_by_tile)
}
