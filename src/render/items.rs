use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Mesh, Rect};
use ggez::{Context, GameResult};

use super::{ITEM_SIZE, TILE_SIZE};
use crate::items::Item;
use crate::items::ore::Ore;
use crate::map::grid::{Direction, Position, Side};
use crate::render::colors::ORE_COLOR;
use std::collections::HashMap;

/// Draws an item as a small colored square centered on `center` (in pixels).
/// The color depends on the item type, unknown items fall back to red.
pub fn draw_item(
    ctx: &mut Context,
    canvas: &mut Canvas,
    item: Item,
    center: [f32; 2],
) -> GameResult {
    let color = match item {
        // TODO: Implement proper item-to-color mappings, either in a separate file or directly in src/items.
        Item::Ore(Ore::Iron) => ORE_COLOR,
        _ => Color::RED,
    };

    let rect = Mesh::new_rectangle(
        ctx,
        DrawMode::fill(),
        Rect::new(
            center[0] - ITEM_SIZE / 2.0,
            center[1] - ITEM_SIZE / 2.0,
            ITEM_SIZE,
            ITEM_SIZE,
        ),
        color,
    )?;
    canvas.draw(&rect, DrawParam::default());

    Ok(())
}

#[derive(Copy, Clone, Debug)]
pub struct BeltPath {
    pub entry: Direction,
    pub exit: Direction,
}

/// Returns direction to go from a to b
fn to_dir(a: Position, b: Position) -> Option<Direction> {
    match (b.x as i32 - a.x as i32, b.y as i32 - a.y as i32) {
        (0, -1) => Some(Direction::North),
        (1, 0) => Some(Direction::East),
        (0, 1) => Some(Direction::South),
        (-1, 0) => Some(Direction::West),
        _ => None,
    }
}

/// Entry & exit of tiles along a lane
pub fn lane_paths(positions: &[Position], dirs: &HashMap<Position, Direction>) -> Vec<BeltPath> {
    let pos = positions;

    (0..pos.len())
        .map(|i| {
            let exit = *dirs
                .get(&pos[i])
                .unwrap_or_else(|| panic!("mismatch between lane and blueprint belts"));
            let prev = if i > 0 { Some(pos[i - 1]) } else { None };
            let entry = prev
                .and_then(|p| to_dir(pos[i], p))
                // default to straight path
                .unwrap_or(exit.opposite());
            BeltPath { entry, exit }
        })
        .collect()
    // TODO: case for loop?
}

/// Helps determine an item's path and position along a belt.
pub fn item_pos(position: Position, s: usize, side: Side, path: BeltPath) -> [f32; 2] {
    let t = ((s as f32 + 0.5) / 4.0).clamp(0.0, 1.0);

    let tile_edge = |d: Direction| {
        let (dx, dy) = d.to_step();
        [0.5 + dx * 0.5, 0.5 + dy * 0.5]
    };

    // startpoint, center, endpoint of the tile
    let (p0, p1, p2) = (tile_edge(path.entry), [0.5, 0.5], tile_edge(path.exit));

    let u = 1.0 - t;

    // current travel point on bezier
    let qx = u * u * p0[0] + 2.0 * u * t * p1[0] + t * t * p2[0];
    let qy = u * u * p0[1] + 2.0 * u * t * p1[1] + t * t * p2[1];

    // offset for the two lane sides
    let offset = match side {
        Side::Left => -0.25,
        Side::Right => 0.25,
    };

    // tangent to bezier at t, current direction of the travel point
    let tan = [
        2.0 * u * (p1[0] - p0[0]) + 2.0 * t * (p2[0] - p1[0]),
        2.0 * u * (p1[1] - p0[1]) + 2.0 * t * (p2[1] - p1[1]),
    ];

    // Gets unit normal to tangent
    // Makes sure the offset distance from the centre line stays the same when turning
    let len = (tan[0] * tan[0] + tan[1] * tan[1]).sqrt().max(f32::EPSILON);
    let normal = [-tan[1] / len, tan[0] / len];

    [
        (position.x as f32 + qx + normal[0] * offset) * TILE_SIZE,
        (position.y as f32 + qy + normal[1] * offset) * TILE_SIZE,
    ]
}
