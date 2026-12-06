use crate::buildings::Building;
use crate::buildings::belt::BeltConfig;
use crate::buildings::miner::MinerConfig;
use crate::items::Item;
use crate::items::ore::Ore;
use crate::map::difficulty::Difficulty;
use crate::map::grid::{Direction, Position};
use crate::map::level::Level;
use crate::map::{Map, Tile, TileKind};

/// The hardcoded 8 × 4 level. Its reference solution is one miner that feeds the delivery point
/// over a belt around the rocks.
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

    let buildings = vec![Building::Miner(MinerConfig {
        position: Position { x: 1, y: 1 },
        direction: Direction::South,
        produce: Ore::Iron,
        production_ticks: 60,
    })];
    // x, y and direction of each belt tile, from the miner to the delivery point
    let belts: Vec<Building> = [
        (1, 2, Direction::East),
        (2, 2, Direction::East),
        (3, 2, Direction::East),
        (4, 2, Direction::North),
        (4, 1, Direction::East),
        (5, 1, Direction::East),
    ]
    .into_iter()
    .map(|(x, y, direction)| {
        Building::Belt(BeltConfig {
            position: Position { x, y },
            direction,
        })
    })
    .collect();
    let reference_solution = [buildings, belts].concat();

    Level::new(
        Map::new(8, 4, map_tiles).expect("hardcoded map is valid"),
        reference_solution,
        seed.to_string(),
        difficulty,
        Item::IronPlate,
        10,
    )
}
