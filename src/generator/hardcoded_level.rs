use crate::items::Item;
use crate::map::difficulty::Difficulty;
use crate::map::grid::Position;
use crate::map::level::Level;
use crate::map::ore::Ore;
use crate::map::{Map, Tile, TileKind};

/// The hardcoded 8 × 4 level with an empty reference solution.
pub fn hardcoded_level(seed: &str, difficulty: Difficulty) -> Level {
    let map_tiles = vec![
        Tile {
            kind: TileKind::Ore(Ore::Iron),
            pos: Position { x: 0, y: 0 },
        },
        Tile {
            kind: TileKind::Ore(Ore::Iron),
            pos: Position { x: 1, y: 0 },
        },
        Tile {
            kind: TileKind::Ore(Ore::Iron),
            pos: Position { x: 0, y: 1 },
        },
        Tile {
            kind: TileKind::Ore(Ore::Iron),
            pos: Position { x: 1, y: 1 },
        },
        Tile {
            kind: TileKind::Rock,
            pos: Position { x: 4, y: 0 },
        },
        Tile {
            kind: TileKind::Rock,
            pos: Position { x: 3, y: 1 },
        },
        Tile {
            kind: TileKind::Rock,
            pos: Position { x: 5, y: 2 },
        },
        Tile {
            kind: TileKind::Rock,
            pos: Position { x: 1, y: 3 },
        },
        Tile {
            kind: TileKind::DeliveryPoint,
            pos: Position { x: 6, y: 1 },
        },
        Tile {
            kind: TileKind::DeliveryPoint,
            pos: Position { x: 7, y: 1 },
        },
        Tile {
            kind: TileKind::DeliveryPoint,
            pos: Position { x: 6, y: 2 },
        },
        Tile {
            kind: TileKind::DeliveryPoint,
            pos: Position { x: 7, y: 2 },
        },
    ];
    Level {
        map: Map::new(seed.to_string(), difficulty, 8, 4, map_tiles)
            .expect("hardcoded map is valid"),
        reference: vec![],
        target_item: Item::IronPlate,
        target_per_minute: 10,
    }
}
