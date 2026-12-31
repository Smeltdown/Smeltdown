use crate::buildings::{Building, BuildingKind};
use crate::map::blueprint::Blueprint;
use crate::map::grid::{Position, Side};
use crate::simulation::flow_graph::{Lane, LaneId, LaneSlot};
use std::collections::HashMap;

/// Result of `compress_belts`
pub(super) struct CompressedBelts<'a> {
    /// Two lanes per belt chain, `Left` then `Right`, with consecutive ids
    pub lanes: Vec<Lane>,
    /// First slot of each belt tile on each of its two lanes
    pub lane_slot_by_tile: HashMap<(Position, Side), LaneSlot>,
    /// The belt buildings by position, borrowed from the blueprint
    pub belt_tile_at: HashMap<Position, &'a Building>,
}

/// Chains the belt tiles into lanes and connects them (see `simulation.md`, "Synthesis").
pub(super) fn compress_belts(blueprint: &Blueprint) -> CompressedBelts<'_> {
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
            && is_head_on(front, belt_tile)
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
    // First pass: tiles without a main feeder.
    // Second pass: loops, where every tile has a main feeder.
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
        // id of the Left lane, Right lane is base + 1, see Side::ALL
        let base = u16::try_from(compiled_lanes.len()).expect("Too many lanes");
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
                    // tile is the main feeder of next_tile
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
        // front's main feeder is this tile, which only happens in closed loops; otherwise a side-load onto the nearest lane at slot offset 2
        let (side, offset) = if main_feeder.get(&front.position) == Some(&last.position) {
            (lane.side, 0)
        } else {
            let Some(near) = Side::near_side(front.direction, last.direction) else {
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

    CompressedBelts {
        lanes: compiled_lanes,
        lane_slot_by_tile,
        belt_tile_at,
    }
}

/// Whether two belts point in opposite directions
fn is_head_on(a: &Building, b: &Building) -> bool {
    a.direction == b.direction.opposite()
}

/// Returns the lane ids in tick order, target lanes first (see `tick.md`, "Lane order").
pub(super) fn downstream_first(lanes: &[Lane]) -> Vec<u16> {
    let mut order = Vec::with_capacity(lanes.len());
    let mut done = vec![false; lanes.len()];

    while order.len() < lanes.len() {
        let before = order.len();

        for (i, lane) in lanes.iter().enumerate() {
            if done[i] {
                continue;
            }

            let target_done = lane.feeds_into.is_none_or(|target| {
                let target = usize::from(target.lane.0);
                target == i || done[target]
            });

            if target_done {
                done[i] = true;
                order.push(u16::try_from(i).expect("Too many lanes"));
            }
        }

        // If no progress was made, pick a lane inside the cycle.
        if order.len() == before {
            let mut i = done.iter().position(|&d| !d).unwrap();

            for _ in 0..lanes.len() {
                let target = lanes[i]
                    .feeds_into
                    .expect("Unresolved lane without a target");

                i = usize::from(target.lane.0);
            }

            done[i] = true;
            order.push(u16::try_from(i).expect("Too many lanes"));
        }
    }
    order
}
