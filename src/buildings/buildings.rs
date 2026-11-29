use crate::map::grid::{Direction, Position};
use crate::map::ore::Ore;
use crate::map::{Map, TileKind};

use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct MinerConfig {
    position: Position,
    direction: Direction,
    produce: Ore, //needs to be replaced with Tile
    production_interval: u32,
}

#[derive(Debug, Clone)]
pub struct BeltConfig {
    position: Position,
    direction: Direction,
    capacity: usize,
    transit_ticks: u32,
}
#[derive(Debug, Clone)]
pub enum Building {
    Miner(MinerConfig),
    Belt(BeltConfig),
    // später Assambler() ...
}

#[derive(Debug, Clone)]
pub struct Layout {
    pub width: u16,
    pub height: u16,
    pub miners: Vec<MinerConfig>,
    pub belts: Vec<BeltConfig>,
    delivery_tiles: HashSet<Position>,
}

pub enum Target {
    Belt(usize),
    DeliveryPoint,
    None,
}

impl Layout {
    pub fn new(map: &Map, miners: Vec<MinerConfig>, belts: Vec<BeltConfig>) -> Self {
        let delivery_tiles = map
            .tiles()
            .iter()
            .filter(|t| t.kind == TileKind::DeliveryPoint)
            .map(|t| t.pos)
            .collect();

        Self {
            width: map.width(),
            height: map.height(),
            miners,
            belts,
            delivery_tiles,
        }
    }
    pub fn belt_at(&self, position: Position) -> Option<usize> {
        self.belts.iter().position(|belt| belt.position == position)
    }
    pub fn is_delivery_point(&self, position: Position) -> bool {
        self.delivery_tiles.contains(&position)
    }
    fn target_at(&self, position: Position) -> Target {
        if let Some(belt_idx) = self.belt_at(position) {
            Target::Belt(belt_idx)
        } else if self.is_delivery_point(position) {
            Target::DeliveryPoint
        } else {
            Target::None
        }
    }

    pub fn next_to_belt(&self, belt_idx: usize) -> Target {
        let belt = &self.belts[belt_idx];

        if let Some(next_position) = belt.position.step(belt.direction, 1) {
            if let Some(next_belt_idx) = self.belt_at(next_position) {
                return Target::Belt(next_belt_idx);
            }
            if self.is_delivery_point(next_position) {
                return Target::DeliveryPoint;
            }
        }
        Target::None
    }

    pub fn output_of_miner(&self, miner_idx: usize) -> Target {
        let miner = &self.miners[miner_idx];

        if let Some(next_position) = miner.position.step(Direction::East, 1) {
            if let Some(next_belt_idx) = self.belt_at(next_position) {
                return Target::Belt(next_belt_idx);
            }
        }
        Target::None
    }
    // After (V0.0.1)
    /*pub fn output_of_miner(&self, miner_idx: usize) -> Target {
        let miner = &self.miners[miner_idx];

        if let Some(next_position) = miner.position.step(miner.direction, 1) {
            if let Some(next_belt_idx) = self.belt_at(next_position) {
            return Target::Belt(next_belt_idx);
            }
        }
        Target::None
    } */
}
