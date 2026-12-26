use crate::buildings::belt::BeltConfig;
use crate::buildings::miner::MinerConfig;
use crate::items::Item;
use crate::map::grid::{Direction, Position, Side};
use crate::simulation::flow_graph::{
    InputItem, ItemFilter, LaneSlot, Machine, MachineParts, OutputItem,
};
use std::collections::HashMap;

/// How many belts out an input can reach
const MAX_INPUT_REACH: u16 = 2;

/// Defines which side of the belt is farther from the machine
/// None if the belt chain is not next to the machine or faces against the item flow or along item flow
fn near_side(belt: Direction, facing: Direction) -> Option<Side> {
    use Direction::*;
    match (belt, facing) {
        // machine stands on the left side of the belt, so far_side is the left one
        (East, South) | (North, East) | (West, North) | (South, West) => Some(Side::Left),
        // machine stands on the right side of the belt, so far_side is the right one
        (East, North) | (North, West) | (West, South) | (South, East) => Some(Side::Right),
        _ => None,
    }
}

/// How many lanes are accessible to the input capped by MAX_INPUT_REACH
/// slot_offset picks a slot within each belt tile
fn input_sources(
    position: Position,
    direction: Direction,
    reach: u16,
    lane_slot_by_tile: &HashMap<(Position, Side), LaneSlot>,
) -> Vec<LaneSlot> {
    let reach = reach.min(MAX_INPUT_REACH);

    let mut sources = Vec::new();
    for distance in 1..=reach {
        let Some(tile) = position.step(direction, distance) else {
            break;
        };
        for side in Side::ALL {
            if let Some(slot) = lane_slot_by_tile.get(&(tile, side)) {
                // all 4 slots of this tile, the one furthest along first
                for offset in (0..4).rev() {
                    sources.push(LaneSlot {
                        slot_on_lane: slot.slot_on_lane + offset,
                        ..*slot
                    });
                }
            }
        }
    }
    sources
}

/// Processes a miner into a machine. A miner without a belt in front of it can't deliver
/// anything, so it gets no machine. Always outputs onto the far lane.
pub(super) fn miner_to_machine(
    miner: &MinerConfig,
    belt_tile_at: &HashMap<Position, &BeltConfig>,
    lane_slot_by_tile: &HashMap<(Position, Side), LaneSlot>,
) -> Option<Machine> {
    let front = miner.position.step(miner.direction, 1)?;
    let belt = belt_tile_at.get(&front)?;

    let side = if belt.direction == miner.direction {
        // Right Side for same direction output
        Side::Right
    } else if belt.direction == miner.direction.opposite() {
        // No output for opposite directions
        return None;
    } else {
        // For parallel belts use near_side
        near_side(belt.direction, miner.direction)?
    };
    let output_target = lane_slot_by_tile[&(front, side)];

    let machine = Machine::new(MachineParts {
        position: miner.position,
        production_ticks: miner.production_ticks,
        output_target: Some(output_target),
        output_item: Some(OutputItem {
            item: Item::Ore(miner.produce),
            produced_amount: 1,
            buffer_size: 2,
        }),
        ..Default::default()
    });
    Some(machine.unwrap())
}

/// Processes the belt on one direction of a delivery point into a machine that takes any item from
/// the end of that belt (either side/ lane) and outputs nothing. Without a belt pointing at the delivery point from
/// that side, it gets no machine.
pub(super) fn delivery_point_to_machine(
    delivery_position: Position,
    direction: Direction,
    belt_tile_at: &HashMap<Position, &BeltConfig>,
    lane_slot_by_tile: &HashMap<(Position, Side), LaneSlot>,
) -> Option<Machine> {
    // Get neighbor position
    let neighbour_position = delivery_position.step(direction, 1)?;

    // Make sure it's a belt
    let belt_tile = belt_tile_at.get(&neighbour_position)?;

    // Make sure it points to the delivery tile position
    if belt_tile.position.step(belt_tile.direction, 1) != Some(delivery_position) {
        return None;
    }

    let machine = Machine::new(MachineParts {
        position: delivery_position,
        production_ticks: 1,
        input_items: Some(vec![InputItem {
            item: ItemFilter::Any,
            required_amount: 1,
            buffer_size: 2,
        }]),
        // reach is 1 because we only want the belt right in front of it and Slot 3 because its the last one
        input_sources: Some(
            input_sources(delivery_position, direction, 1, lane_slot_by_tile)
                .into_iter()
                .filter(|source| source.slot_on_lane % 4 == 3)
                .collect(),
        ),
        ..Default::default()
    });
    Some(machine.unwrap())
}
