use crate::buildings::Building;
use crate::buildings::BuildingKind;
use crate::items::Item;
use crate::map::grid::{Direction, Position};
use crate::simulation::flow_graph::{
    InputItem, ItemFilter, LaneSlot, Machine, MachineParts, OutputItem,
};
use std::collections::HashMap;

/// Processes a miner into a machine. Anything else, or a miner without a belt on its output tile
/// (it can't deliver anything), gets no machine.
pub(super) fn miner_to_machine(
    building: &Building,
    lane_slot_by_tile: &HashMap<Position, LaneSlot>,
) -> Option<Machine> {
    let BuildingKind::Miner {
        output_ore,
        production_ticks,
    } = &building.kind
    else {
        return None;
    };
    let output_target = building
        .output_tile()
        .and_then(|position| lane_slot_by_tile.get(&position).copied())?;

    let machine = Machine::new(MachineParts {
        position: building.position,
        production_ticks: *production_ticks,
        output_target: Some(output_target),
        output_item: Some(OutputItem {
            item: Item::Ore(*output_ore),
            produced_amount: 1,
            buffer_size: 2,
        }),
        ..Default::default()
    });
    Some(machine.unwrap())
}

/// Processes the belt on one side of a delivery point into a machine that takes any item from
/// the end of that belt and outputs nothing. Without a belt pointing at the delivery point from
/// that side, it gets no machine.
pub(super) fn delivery_point_to_machine(
    delivery_position: Position,
    direction: Direction,
    belt_tile_at: &HashMap<Position, &Building>,
    lane_slot_by_tile: &HashMap<Position, LaneSlot>,
) -> Option<Machine> {
    // Get neighbor position
    let neighbour_position = delivery_position.step(direction, 1)?;

    // Make sure it's a belt
    let belt_tile = belt_tile_at.get(&neighbour_position)?;

    // Make sure it points to the delivery tile position
    if belt_tile.output_tile() != Some(delivery_position) {
        return None;
    }

    let end_tile_slot = lane_slot_by_tile[&belt_tile.position];
    let machine = Machine::new(MachineParts {
        position: delivery_position,
        production_ticks: 1,
        input_items: Some(vec![InputItem {
            item: ItemFilter::Any,
            required_amount: 1,
            buffer_size: 2,
        }]),
        input_source: Some(LaneSlot {
            // The last of the tile's 4 slots
            slot_on_lane: end_tile_slot.slot_on_lane + 3,
            ..end_tile_slot
        }),
        ..Default::default()
    });
    Some(machine.unwrap())
}
