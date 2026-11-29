use ggez::event::{self, EventHandler};
use ggez::graphics::{self, Color, DrawParam, Rect};
use ggez::{Context, GameResult};

pub struct GameState {}

impl GameState {
    pub fn new(_ctx: &mut Context) -> GameResult<GameState> {
        Ok(GameState {})
    }
}

impl EventHandler for GameState {
    fn update(&mut self, _ctx: &mut Context) -> GameResult {
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = graphics::Canvas::from_frame(ctx, Color::BLACK);
        let square = Rect::new(0.0, 0.0, 100.0, 100.0);

        canvas.draw(
            &graphics::Quad,
            DrawParam::default()
                .dest(square.point())
                .scale(square.size())
                .color(Color::GREEN),
        );
        canvas.finish(ctx)
    }
}
