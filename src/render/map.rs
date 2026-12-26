use super::TILE_SIZE;
use crate::map::{Map, Tile, TileKind};
use crate::render::colors::{BELT_COLOR, DELIVERY_POINT_COLOR, MINER_COLOR, ORE_COLOR, ROCK_COLOR};
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Mesh, PxScale, Rect, Text, TextFragment};
use ggez::{Context, GameResult};

/// Match color to each tile kind and draw it as a rectangle
fn draw_tile(ctx: &mut Context, canvas: &mut Canvas, tile: &Tile) -> GameResult {
    let (color, name) = match tile.kind {
        TileKind::Ore(_) => (ORE_COLOR, "O"),
        TileKind::Rock => (ROCK_COLOR, "R"),
        TileKind::DeliveryPoint => (DELIVERY_POINT_COLOR, "D"),
    };

    let rect = Mesh::new_rectangle(
        ctx,
        DrawMode::fill(),
        Rect::new(
            tile.pos.x as f32 * TILE_SIZE,
            tile.pos.y as f32 * TILE_SIZE,
            TILE_SIZE,
            TILE_SIZE,
        ),
        color,
    )?;

    canvas.draw(&rect, DrawParam::default());

    let text = Text::new(
        TextFragment::new(name)
            .color(Color::WHITE)
            .scale(PxScale::from(32.0)),
    );
    canvas.draw(
        &text,
        DrawParam::default().dest([
            tile.pos.x as f32 * TILE_SIZE + TILE_SIZE / 4.0 + 15.0,
            tile.pos.y as f32 * TILE_SIZE + TILE_SIZE / 4.0 + 10.0,
        ]),
    );
    Ok(())
}
/// Draws the grid lines in white
pub fn draw_grid(ctx: &mut Context, canvas: &mut Canvas, map: &Map) -> GameResult {
    let width = map.width as f32 * TILE_SIZE;
    let height = map.height as f32 * TILE_SIZE;

    let mut grid = ggez::graphics::MeshBuilder::new();
    for i in 0..=map.width {
        let x = i as f32 * TILE_SIZE;
        grid.line(&[[x, 0.0], [x, height]], 1.0, Color::WHITE)?;
    }
    for j in 0..=map.height {
        let y = j as f32 * TILE_SIZE;
        grid.line(&[[0.0, y], [width, y]], 1.0, Color::WHITE)?;
    }
    canvas.draw(&Mesh::from_data(ctx, grid.build()), DrawParam::default());

    Ok(())
}

/// Draw tile rectangles based on the map
pub fn draw_map(ctx: &mut Context, canvas: &mut Canvas, map: &Map) -> GameResult {
    for tile in &map.tiles {
        draw_tile(ctx, canvas, tile)?;
    }
    Ok(())
}
