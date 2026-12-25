use crate::items::ore::Ore;
use crate::map::grid::{Direction, Position};

/// A building on the map. `position` is its top-left tile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Building {
    pub position: Position,
    pub direction: Direction,
    pub kind: BuildingKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildingKind {
    Miner {
        output_ore: Ore,
        production_ticks: u16,
    },
    Belt,
    // TODO: Assemblers
}

impl Building {
    /// Side length of the square footprint in tiles
    pub fn size(&self) -> u16 {
        match self.kind {
            BuildingKind::Belt => 1,
            // Miner size will be 2 in future versions
            BuildingKind::Miner { .. } => 1,
        }
    }
    /// The tile this building passes its items to (None if it would leave the u16 range)
    pub fn output_tile(&self) -> Option<Position> {
        self.position.step(self.direction, 1)
    }
    /// All tiles covered by this building
    pub fn occupied_tiles(&self) -> Vec<Position> {
        let size = self.size();
        let mut occupied = Vec::new();

        for y in 0..size {
            for x in 0..size {
                occupied.push(Position {
                    x: self.position.x + x,
                    y: self.position.y + y,
                });
            }
        }
        occupied
    }
}
