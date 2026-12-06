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

    // Every miner building becomes a machine
    let miner_machines = blueprint
        .buildings
        .iter()
        .filter_map(|building| match building {
            Building::Miner(miner) => Some(miner_to_machine(miner, &belt_slot_by_tile)),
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

    // Delivery points without a belt pointing at them are skipped. Every other delivery point is
    // converted to a machine that reads from the belt tile facing it.
    let mut delivery_machines = Vec::new();
    for map_tile in &blueprint.map.tiles {
        if map_tile.kind != TileKind::DeliveryPoint {
            continue;
        }

        for direction in Direction::ALL {
            // Make sure the position is valid
            let neighbour_position = map_tile.pos.step(direction, 1);
            if neighbour_position.is_none() {
                continue;
            }

            // Check if the tile is a belt tile
            let belt_tile = belt_tile_at.get(&neighbour_position.unwrap());
            if belt_tile.is_none() {
                continue;
            }
            let belt_tile = belt_tile.unwrap();

            // Make sure the belt is pointing at the delivery point
            let belt_target = belt_tile.position.step(belt_tile.direction, 1);
            if belt_target != Some(map_tile.pos) {
                continue;
            }

            delivery_machines.push(delivery_point_to_machine(
                belt_slot_by_tile[&belt_tile.position],
            ));
        }
    }

    let machines = miner_machines.chain(delivery_machines).collect();

    FlowGraph { machines, belts }
}
