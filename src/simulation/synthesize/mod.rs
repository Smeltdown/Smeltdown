mod convert_belts;
mod convert_to_machine;

use super::flow_graph::FlowGraph;
use crate::buildings::Building;
use crate::map::TileKind;
use crate::map::blueprint::Blueprint;
use crate::map::grid::{Direction, Position};
use convert_belts::compress_belts;
use convert_to_machine::{delivery_point_to_machine, miner_to_machine};
use std::collections::HashMap;

/// Compiles a Blueprint down to a FlowGraph
pub fn synthesize(blueprint: &Blueprint) -> FlowGraph {
    // belts: list of all compiled belts
    // belt_slot_by_tile: used below by machines, not part of the final FlowGraph
    let (belts, belt_slot_by_tile) = compress_belts(blueprint);

    // Every miner building that is connected to a belt becomes a machine
    let miner_machines = blueprint
        .buildings
        .iter()
        .filter_map(|building| match building {
            Building::Miner(miner) => miner_to_machine(miner, &belt_slot_by_tile),
            _ => None,
        });

    // TODO: Convert assemblers once implemented

    let belt_tile_at: HashMap<Position, _> = blueprint
        .buildings
        .iter()
        .filter_map(|building| match building {
            Building::Belt(belt_tile) => Some((belt_tile.position, belt_tile)),
            _ => None,
        })
        .collect();

    // Every belt that points at a delivery point gives one machine. Delivery points without a
    // belt pointing at them are skipped.
    let mut delivery_machines = Vec::new();
    for map_tile in &blueprint.map.tiles {
        if map_tile.kind != TileKind::DeliveryPoint {
            continue;
        }

        for direction in Direction::ALL {
            let machine = delivery_point_to_machine(
                map_tile.pos,
                direction,
                &belt_tile_at,
                &belt_slot_by_tile,
            );
            if machine.is_some() {
                delivery_machines.push(machine.unwrap());
            }
        }
    }

    let machines = miner_machines.chain(delivery_machines).collect();

    FlowGraph { machines, belts }
}
