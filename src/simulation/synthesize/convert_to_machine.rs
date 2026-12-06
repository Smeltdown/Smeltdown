use crate::buildings::miner::MinerConfig;
use crate::items::Item;
use crate::map::grid::Position;
use crate::simulation::flow_graph::{BeltSlot, Machine, OutputItem};
use std::collections::HashMap;

/// Processes a miner into a machine
pub(super) fn miner_to_machine(
    miner: &MinerConfig,
    belt_slot_by_tile: &HashMap<Position, BeltSlot>,
) -> Machine {
    Machine {
        production_ticks: miner.production_ticks,
        output_target: miner
            .position
            .step(miner.direction, 1)
            .and_then(|position| belt_slot_by_tile.get(&position).copied()),
        output_item: Some(OutputItem {
            item: Item::Ore(miner.produce),
            produced_amount: 1,
            buffer_size: 2,
        }),
        input_items: None,
        input_source: None,
    }
}

/// Takes anything from the last tile of a belt, given by that tile's first slot, and outputs
/// nothing.
pub(super) fn delivery_point_to_machine(end_tile_slot: BeltSlot) -> Machine {
    Machine {
        production_ticks: 1,
        output_target: None,
        output_item: None,
        input_items: None,
        input_source: Some(BeltSlot {
            // The last of the tile's 4 slots
            slot_on_belt: end_tile_slot.slot_on_belt + 3,
            ..end_tile_slot
        }),
    }
}
