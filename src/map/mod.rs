pub mod blueprint;
pub mod difficulty;
pub mod grid;
pub mod level;

use crate::items::ore::Ore;
use grid::Position;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileKind {
    Rock,
    /// All delivery tiles together form the one delivery point.
    DeliveryPoint,
    Ore(Ore),
}

impl TileKind {
    /// 2-letter name for compact cli output
    pub fn short_name(&self) -> &'static str {
        match self {
            TileKind::Rock => "Rk",
            TileKind::DeliveryPoint => "Dp",
            TileKind::Ore(ore) => ore.short_name(),
        }
    }

    /// The ore of an ore tile
    pub fn ore(self) -> Option<Ore> {
        match self {
            TileKind::Ore(ore) => Some(ore),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tile {
    pub kind: TileKind,
    pub pos: Position,
}

/// Generator output. Never changes during play. Positions without a tile are empty.
#[readonly::make]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Map {
    pub width: u16,
    pub height: u16,
    pub tiles: Vec<Tile>,
}

impl Map {
    /// Fails if a tile is out of bounds, two tiles share a position or there is no delivery tile.
    pub fn new(width: u16, height: u16, tiles: Vec<Tile>) -> Result<Self, String> {
        let mut seen = HashSet::new();
        for t in &tiles {
            if t.pos.x >= width || t.pos.y >= height {
                return Err(format!("{:?} is out of bounds", t.pos));
            }
            if !seen.insert(t.pos) {
                return Err(format!("{:?} is covered twice", t.pos));
            }
        }
        if !tiles.iter().any(|t| t.kind == TileKind::DeliveryPoint) {
            return Err("no delivery tile".to_string());
        }
        Ok(Self {
            width,
            height,
            tiles,
        })
    }

    /// The tiles in the `width` x `height` area at `top_left`. Positions without a tile are
    /// skipped.
    pub fn tiles_at(&self, top_left: Position, width: u16, height: u16) -> Vec<&Tile> {
        self.tiles
            .iter()
            .filter(|tile| {
                (top_left.x..top_left.x + width).contains(&tile.pos.x)
                    && (top_left.y..top_left.y + height).contains(&tile.pos.y)
            })
            .collect()
    }
}
