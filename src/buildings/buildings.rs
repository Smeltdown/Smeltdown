use crate::map::grid::Direction;
use crate::map::grid::Position;
use crate::map::grid::{Direction, Position};
use crate::map::ore::Ore;
use crate::map::{Map, TileKind};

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
pub struct DeliveryPointConfig {
    position: Position,
    direction: Direction,
    target_item: Ore, //Vec<Items>
                      //target_per_minute: u32,
pub enum Building {
    Miner(MinerConfig),
    Belt(BeltConfig),
    // später Assambler() ...
}

#[derive(Debug, Clone)]
pub struct Layout {
    pub width: u32,
    pub height: u32,
    pub miners: Vec<MinerConfig>,
    pub belts: Vec<BeltConfig>,
    pub delivery_point: Vec<DeliveryPointConfig>,
}

pub enum Target {
    Belt(usize),
    DeliveryPoint(usize),
    None,
}

impl Layout {
    pub fn belt_at(&self, position: Position) -> Option<usize> {
        self.belts.iter().position(|belt| belt.position == position)
    }
    pub fn delivery_point_at(&self, position: Position) -> Option<usize> {
        self.delivery_point
            .iter()
            .position(|dp| dp.position == position)
    }
    pub fn next_to_belt(&self, belt_idx: usize) -> Target {
        let belt = &self.belts[belt_idx];
        let next_position = match &belt.direction {
            Direction::North => Position {
                x: belt.position.x,
                y: belt.position.y - 1,
            },
            Direction::East => Position {
                x: belt.position.x + 1,
                y: belt.position.y,
            },
            Direction::South => Position {
                x: belt.position.x,
                y: belt.position.y + 1,
            },
            Direction::West => Position {
                x: belt.position.x - 1,
                y: belt.position.y,
            },
        };
        if let Some(next_belt_idx) = self.belt_at(next_position) {
            Target::Belt(next_belt_idx)
        } else if let Some(next_dp_idx) = self.delivery_point_at(next_position) {
            Target::DeliveryPoint(next_dp_idx)
        } else {
            Target::None
        }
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
