mod convert_belts;
mod convert_to_machine;

use super::flow_graph::{FlowGraph, Lane};
use crate::buildings::BuildingKind;
use crate::map::TileKind;
use crate::map::blueprint::Blueprint;
use crate::map::grid::{Direction, Position};
use convert_belts::compress_belts;
use convert_to_machine::{delivery_point_to_machine, miner_to_machine};
use std::collections::HashMap;

/// Compiles a Blueprint down to a FlowGraph
pub fn synthesize(blueprint: &Blueprint) -> FlowGraph {
    // lanes: list of all compiled lanes
    // lane_slot_by_tile: used below by machines, not part of the final FlowGraph
    let (lanes, lane_slot_by_tile) = compress_belts(blueprint);

    let belt_tile_at: HashMap<Position, _> = blueprint
        .buildings
        .iter()
        .filter(|building| building.kind == BuildingKind::Belt)
        .map(|building| (building.position, building))
        .collect();

    // Every miner building that is connected to a belt becomes a machine
    let miner_machines = blueprint
        .buildings
        .iter()
        .filter_map(|building| miner_to_machine(building, &belt_tile_at, &lane_slot_by_tile));

    // TODO: Convert assemblers once implemented

    // Every belt that points at a delivery point gives one machine. Delivery points without a
    // belt pointing at them are skipped.
    let mut delivery_machines = Vec::new();
    for map_tile in &blueprint.map.tiles {
        if map_tile.kind != TileKind::DeliveryPoint {
            continue;
        }

        for direction in Direction::ALL {
            delivery_machines.extend(delivery_point_to_machine(
                map_tile.pos,
                direction,
                &belt_tile_at,
                &lane_slot_by_tile,
            ));
        }
    }
    fn downstream_first(lanes: &[Lane]) -> Vec<usize> {
        let mut order = Vec::with_capacity(lanes.len());
        let mut done = vec![false; lanes.len()];
        while order.len() < done.len() {
            let before = order.len();
            for (i, lane) in lanes.iter().enumerate() {
                let target_done = lane.feeds_into.is_none_or(|target| {
                    let target = target.lane.0 as usize;
                    target == i || done[target]
                });
                if !done[i] && target_done {
                    done[i] = true;
                    order.push(i);
                }
                if order.len() == before {
                    order.extend((0..lanes.len()).filter(|&i| !done[i]));
                    break;
                }
            }
        }
        order
    }

    let machines = miner_machines.chain(delivery_machines).collect();
    let lane_order = downstream_first(&lanes);
    FlowGraph {
        machines,
        lanes,
        lane_order,
    }
}
