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

#[derive(Copy, Clone)]
pub struct BeltPath {
    pub entry: Direction,
    pub exit: Direction,
}

fn dir_between(a: Position, b: Position) -> Option<Direction> {
    match (b.x as i32 - a.x as i32, b.y as i32 - a.y as i32) {
        (0, -1) => Some(Direction::North),
        (1, 0) => Some(Direction::East),
        (0, 1) => Some(Direction::South),
        (-1, 0) => Some(Direction::West),
        _ => None,
    }
}

// gets entry & exit of tiles where items path goes through
pub fn lane_paths(positions: &[Position], dirs: &HashMap<Position, Direction>) -> Vec<BeltPath> {
    let pos = positions;

    (0..pos.len())
        .map(|i| {
            let exit = *dirs
                .get(&pos[i])
                .unwrap_or_else(|| panic!("mismatch between lane and blueprint belts"));
            let prev = if i > 0 { Some(pos[i - 1]) } else { None };
            let entry = prev
                .and_then(|p| dir_between(pos[i], p))
                //default to straight path
                .unwrap_or(exit.opposite());
            BeltPath { entry, exit }
        })
        .collect()
    //TODO: case for loop?
}

/// Helps determine an item's path and position along a belt.
pub fn slot_center(
    position: Position,
    direction: Direction,
    slot_in_belt: usize,
    side: Side,
    path: BeltPath,
) -> [f32; 2] {
    let t = (slot_in_belt as f32 + 0.5) / 4.0;
    let (x, y) = path.exit.to_step();
    let (rx, ry) = path.exit.rotate_cw().to_step();
    let offset = match side {
        Side::Left => 0.25,
        Side::Right => 0.75,
    };

    [
        (position.x as f32 + x * t + rx * offset) * TILE_SIZE,
        (position.y as f32 + y * t + ry * offset) * TILE_SIZE,
    ]
}
/*pub fn lane_pos(position: Position, s: f32, side: Side, path: BeltPath) -> [f32; 2] {
    let t = (s / 4.0).clamp(0.0, 1.0);
    //step in tile direction
    let (fx, fy) = path.exit.delta();
    //step to right of current tile
    let (rx, ry) = path.exit.rotate_cw().delta();
    let offset = match side {
        Side::Left => -LANE_OFFSET,
        Side::Right => LANE_OFFSET,
    };

    [
        (position.x as f32 + 0.5 + fx * (t) + rx * offset) * TILE_SIZE,
        (position.y as f32 + 0.5 + fy * (t) + ry * offset) * TILE_SIZE,
    ]
}
/// Helps determine an item's path and position along a belt.
pub fn slot_center(position: Position, slot_in_belt: u16, side: Side, path: BeltPath) -> [f32; 2] {
    lane_pos(position, slot_in_belt as f32 + 0.5, side, path)
}*/
