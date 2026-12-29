use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Mesh, Rect};
use ggez::{Context, GameResult};

use crate::items::Item;
use crate::items::ore::Ore;
use crate::map::grid::{Direction, Position, Side};
use crate::render::colors::ORE_COLOR;

use super::{ITEM_SIZE, TILE_SIZE};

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

/// Helps determine an item's path and position along a belt.
pub fn slot_center(
    position: Position,
    direction: Direction,
    slot_in_belt: usize,
    side: Side,
) -> [f32; 2] {
    let t = (slot_in_belt as f32 + 0.5) / 4.0;
    let offset = match side {
        Side::Left => 0.25,
        Side::Right => 0.75,
    };
    let (dx, dy) = match direction {
        Direction::North => (offset, 1.0 - t),
        Direction::South => (offset, t),
        Direction::East => (t, offset),
        Direction::West => (1.0 - t, offset),
    };
    [
        (position.x as f32 + dx) * TILE_SIZE,
        (position.y as f32 + dy) * TILE_SIZE,
    ]
}
