use crate::buildings::belt::BeltConfig;
use crate::buildings::miner::MinerConfig;
use crate::items::Item;
use crate::map::grid::{Direction, Position};
use crate::simulation::flow_graph::{
    BeltSlot, InputItem, ItemFilter, Machine, MachineParts, OutputItem,
};
use std::collections::HashMap;

/// Processes a miner into a machine. A miner without a belt in front of it can't deliver
/// anything, so it gets no machine.
pub(super) fn miner_to_machine(
    miner: &MinerConfig,
    belt_slot_by_tile: &HashMap<Position, BeltSlot>,
) -> Option<Machine> {
    let output_target = miner
        .position
        .step(miner.direction, 1)
        .and_then(|position| belt_slot_by_tile.get(&position).copied());
    if output_target.is_none() {
        return None;
    }

    let machine = Machine::new(MachineParts {
        production_ticks: miner.production_ticks,
        output_target,
        output_item: Some(OutputItem {
            item: Item::Ore(miner.produce),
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
    belt_tile_at: &HashMap<Position, &BeltConfig>,
    belt_slot_by_tile: &HashMap<Position, BeltSlot>,
) -> Option<Machine> {
    // Get neighbor position
    let neighbour_position = delivery_position.step(direction, 1);
    if neighbour_position.is_none() {
        return None;
    }

    // Make sure it's a belt
    let belt_tile = belt_tile_at.get(&neighbour_position.unwrap());
    if belt_tile.is_none() {
        return None;
    }
    let belt_tile = belt_tile.unwrap();

    // Make sure it points to the delivery tile position
    let belt_target = belt_tile.position.step(belt_tile.direction, 1);
    if belt_target != Some(delivery_position) {
        return None;
    }

    let end_tile_slot = belt_slot_by_tile[&belt_tile.position];
    let machine = Machine::new(MachineParts {
        production_ticks: 1,
        input_items: Some(vec![InputItem {
            item: ItemFilter::Any,
            required_amount: 1,
            buffer_size: 2,
        }]),
        input_source: Some(BeltSlot {
            // The last of the tile's 4 slots
            slot_on_belt: end_tile_slot.slot_on_belt + 3,
            ..end_tile_slot
        }),
        ..Default::default()
    });
    Some(machine.unwrap())
}
