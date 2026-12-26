use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Mesh, PxScale, Rect, Text, TextFragment};

use super::TILE_SIZE;
use super::colors::{BELT_COLOR, DELIVERY_POINT_COLOR, MINER_COLOR, ORE_COLOR, ROCK_COLOR};
use crate::buildings::Building;
use crate::buildings::BuildingKind;
use crate::map::grid::Direction;
use ggez::{Context, GameResult};

pub fn draw_building(ctx: &mut Context, canvas: &mut Canvas, building: &Building) -> GameResult {
    let color = match building.kind {
        BuildingKind::Belt => BELT_COLOR,
        BuildingKind::Miner { .. } => MINER_COLOR,
    };
    let size = building.size();
    let direction = match building.direction {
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
            building.position.x as f32 * TILE_SIZE,
            building.position.y as f32 * TILE_SIZE,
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
            building.position.x as f32 * TILE_SIZE + TILE_SIZE / 4.0 + 15.0,
            building.position.y as f32 * TILE_SIZE + TILE_SIZE / 4.0 + 10.0,
        ]),
    );

    Ok(())
}
