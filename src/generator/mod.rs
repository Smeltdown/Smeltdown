pub mod hardcoded_level;

use crate::buildings::Building;
use crate::items::ore::Ore;
use crate::map::blueprint::Blueprint;
use crate::map::difficulty::Difficulty;
use crate::map::grid::{Direction, Position};
use crate::map::level::Level;
use crate::map::{Map, TileKind};
use hardcoded_level::hardcoded_level;

/// Stub: only records `seed` and `difficulty`, always returns the same 8 × 4 map
/// and its hardcoded reference solution.
pub fn generate_level(seed: &str, difficulty: Difficulty) -> Level {
    hardcoded_level(seed, difficulty)
}

/// Prints the tiles of a map into cli
pub fn print_map(map: &Map) {
    println!("{:─^40}", " Map ");
    print_grid(map.width, map.height, 1, |position| {
        match map.tiles.iter().find(|t| t.pos == position) {
            None => ".",
            Some(t) => match t.kind {
                TileKind::Rock => "R",
                TileKind::DeliveryPoint => "D",
                TileKind::Ore(Ore::Iron) => "I",
                TileKind::Ore(Ore::Copper) => "C",
                TileKind::Ore(Ore::Coal) => "L",
                TileKind::Ore(Ore::Stone) => "S",
            },
        }
        .to_string()
    });
    println!("\nLegend: I=iron;  C=copper;  L=coal;  S=stone;  R=rock;  D=delivery;  .=empty");
    println!("{:─^40}", "");
}

/// Prints only the buildings of a blueprint into cli
pub fn print_blueprint(blueprint: &Blueprint) {
    let arrow = |direction: Direction| match direction {
        Direction::North => "^",
        Direction::East => ">",
        Direction::South => "v",
        Direction::West => "<",
    };

    println!("{:─^40}", " Blueprint ");
    print_grid(blueprint.map.width, blueprint.map.height, 2, |position| {
        blueprint
            .buildings
            .iter()
            .find_map(|building| match building {
                Building::Miner(miner) if miner.position == position => {
                    Some(format!("M{}", arrow(miner.direction)))
                }
                Building::Belt(belt) if belt.position == position => {
                    Some(format!("B{}", arrow(belt.direction)))
                }
                _ => None,
            })
            .unwrap_or(". ".to_string())
    });
    println!("\nLegend: M=miner;  B=belt;  ^>v<=direction;  .=empty");
    println!("{:─^40}", "");
}

/// Prints a framed grid, `symbol_at` gives the symbol of each position and every symbol is
/// `symbol_width` characters wide
fn print_grid(
    width: u16,
    height: u16,
    symbol_width: usize,
    symbol_at: impl Fn(Position) -> String,
) {
    let border = "─".repeat(width as usize * (symbol_width + 1) + 1);
    println!("┌{border}┐");
    for y in 0..height {
        let row = (0..width)
            .map(|x| symbol_at(Position { x, y }))
            .collect::<Vec<_>>()
            .join(" ");
        println!("│ {row} │");
    }
    println!("└{border}┘");
}
