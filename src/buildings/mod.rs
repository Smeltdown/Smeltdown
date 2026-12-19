pub mod belt;
pub mod miner;
use crate::map::grid::{Direction, Position};
use belt::BeltConfig;
use miner::MinerConfig;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Building {
    Miner(MinerConfig),
    Belt(BeltConfig),
    // später Assembler() ...
}

impl Building {
    pub fn position(&self) -> Position {
        match self {
            Building::Belt(BeltConfig) => BeltConfig.position,
            Building::Miner(MinerConfig) => MinerConfig.position,
        }
    }
    pub fn direction(&self) -> Direction {
        match self {
            Building::Belt(BeltConfig) => BeltConfig.direction,
            Building::Miner(MinerConfig) => MinerConfig.direction,
        }
    }
    /// saves positions that have been occupied by a building in a vector
    pub fn occupied_positions(&self) -> Vec<Position> {
        let (pos, size) = match self {
            Building::Belt(BeltConfig) => (BeltConfig.position, 1),
            // Miner size will be 2 in future versions
            Building::Miner(MinerConfig) => (MinerConfig.position, 1),
        };
        let mut occupied = Vec::new();

        for y in 0..size {
            for x in 0..size {
                occupied.push(Position {
                    x: pos.x + x,
                    y: pos.y + y,
                });
            }
        }
        occupied
    }
}
