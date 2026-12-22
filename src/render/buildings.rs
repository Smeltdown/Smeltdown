use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Mesh, PxScale, Rect, Text, TextFragment};
use ggez::{Context, GameResult};

use super::colors::{BELT_COLOR, MINER_COLOR, ORE_COLOR};
use super::{ITEM_SIZE, TILE_SIZE};
use crate::buildings::Building;
use crate::items::Item;
use crate::items::ore::Ore;
use crate::map::grid::{Direction, Position};

pub fn draw_building(ctx: &mut Context, canvas: &mut Canvas, building: &Building) -> GameResult {
    let (color, size) = match building {
        // FIXME: move assigning size value to building
        Building::Belt(_) => ((BELT_COLOR), 1),
        // Miner size will be 2 in future versions
        Building::Miner(_) => ((MINER_COLOR), 1),
    };
    let direction = match building.direction() {
        Direction::North => "^",
        Direction::East => ">",
        Direction::South => "v",
        Direction::West => "<",
    };

    let rect = Mesh::new_rectangle(
        ctx,
        DrawMode::fill(),
        // TODO: add spacing around building
        Rect::new(
            building.position().x as f32 * TILE_SIZE,
            building.position().y as f32 * TILE_SIZE,
            size as f32 * TILE_SIZE,
            size as f32 * TILE_SIZE,
        ),
        color,
    )?;
    canvas.draw(&rect, DrawParam::default());

    let direction = Text::new(
        TextFragment::new(direction)
            .color(Color::WHITE)
            .scale(PxScale::from(32.0)),
    );
    canvas.draw(
        &direction,
        DrawParam::default().dest([
            building.position().x as f32 * TILE_SIZE + TILE_SIZE / 4.0 + 15.0,
            building.position().y as f32 * TILE_SIZE + TILE_SIZE / 4.0 + 10.0,
        ]),
    );

    Ok(())
}

/// Draws the progress bars of buildings as rectangles
pub fn draw_progress_bar(
    ctx: &mut Context,
    canvas: &mut Canvas,
    progress: u8,
    position: Position,
) -> GameResult {
    let bar_height = 8.0;
    let bar_length = TILE_SIZE - 20.0;
    let rect = Mesh::new_rectangle(
        ctx,
        DrawMode::fill(),
        Rect::new(
            position.x as f32 * TILE_SIZE + 10.0,
            position.y as f32 * TILE_SIZE + TILE_SIZE - (bar_height + 10.0),
            (bar_length / 100.0) * progress as f32,
            bar_height,
        ),
        Color::GREEN,
    )?;
    canvas.draw(&rect, DrawParam::default());

    Ok(())
}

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
pub fn slot_center(position: Position, direction: Direction, slot_in_belt: usize) -> [f32; 2] {
    let t = (slot_in_belt as f32 + 0.5) / 4.0;
    let (dx, dy) = match direction {
        Direction::North => (0.5, 1.0 - t),
        Direction::South => (0.5, t),
        Direction::East => (t, 0.5),
        Direction::West => (1.0 - t, 0.5),
    };
    [
        (position.x as f32 + dx) * TILE_SIZE,
        (position.y as f32 + dy) * TILE_SIZE,
    ]
}
