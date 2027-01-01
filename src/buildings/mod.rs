use crate::items::ore::Ore;
use crate::items::recipe::Recipe;
use crate::map::Tile;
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
    Assembler {
        recipe: Recipe,
    },
}

impl Building {
    pub const MINER_SIZE: u16 = 2;
    pub const ASSEMBLER_SIZE: u16 = 2;

    pub fn belt(position: Position, direction: Direction) -> Self {
        Self {
            position,
            direction,
            kind: BuildingKind::Belt,
        }
    }

    pub fn assembler(position: Position, direction: Direction, recipe: Recipe) -> Self {
        Self {
            position,
            direction,
            kind: BuildingKind::Assembler { recipe },
        }
    }

    /// Fails if `tiles` hold no ore or more than one ore type.
    pub fn miner(
        position: Position,
        direction: Direction,
        tiles: &[&Tile],
    ) -> Result<Self, String> {
        let mut ores = tiles.iter().filter_map(|tile| tile.kind.ore());
        let output_ore = ores.next().ok_or("Need to place on ore")?;
        if ores.any(|ore| ore != output_ore) {
            return Err("Can't mix ores under one miner".to_string());
            // TODO: Allow mixed output
        }
        Ok(Self {
            position,
            direction,
            kind: BuildingKind::Miner {
                output_ore,
                // TODO: faster production ticks when placed on more ore tiles
                production_ticks: 60,
            },
        })
    }
    /// Side length of the square footprint in tiles
    pub fn size(&self) -> u16 {
        match self.kind {
            BuildingKind::Belt => 1,
            BuildingKind::Miner { .. } => Self::MINER_SIZE,
            BuildingKind::Assembler { .. } => Self::ASSEMBLER_SIZE,
        }
    }
    /// The tile this building passes its items to: in front of the right-hand tile of its front
    /// edge (None if it would leave the u16 range)
    pub fn output_tile(&self) -> Option<Position> {
        let far = self.size() - 1;
        let (x, y) = match self.direction {
            Direction::North => (far, 0),
            Direction::East => (far, far),
            Direction::South => (0, far),
            Direction::West => (0, 0),
        };
        Position {
            x: self.position.x + x,
            y: self.position.y + y,
        }
        .step(self.direction, 1)
    }
    /// The tile this building takes its items through: the left-hand tile of its back edge.
    /// Items come from behind it, so the tile itself is part of the building.
    pub fn input_tile(&self) -> Position {
        let far = self.size() - 1;
        let (x, y) = match self.direction {
            Direction::North => (0, far),
            Direction::East => (0, 0),
            Direction::South => (far, 0),
            Direction::West => (far, far),
        };
        Position {
            x: self.position.x + x,
            y: self.position.y + y,
        }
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
