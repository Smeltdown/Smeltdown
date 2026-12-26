use ggez::event::EventHandler;
use ggez::graphics::{self, Canvas, Color, DrawParam};
use ggez::input::keyboard::KeyInput;
use ggez::{Context, GameResult};

use crate::game_screens::MainMenuScreen;
use crate::map::level::Level;

use super::ScreenStack;

pub struct GameState {
    screen_stack: ScreenStack,
    pub level: Level,
}

impl GameState {
    pub fn new(ctx: &mut Context, level: Level) -> GameResult<GameState> {
        let initial_screen = Box::new(MainMenuScreen::new());

        let screen_stack = ScreenStack::new(initial_screen, ctx)?;

        Ok(GameState {
            screen_stack,
            level,
        })
    }
}

impl EventHandler for GameState {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        self.screen_stack.update(ctx)
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = graphics::Canvas::from_frame(ctx, Color::BLACK);

        self.screen_stack.draw(ctx, &mut canvas)?;
        // Build egui UI
        self.screen_stack.draw_ui(ctx)?;

        // Render egui
        canvas.draw(&self.screen_stack.gui, graphics::DrawParam::default());

        canvas.finish(ctx)
    }

    /// Must be implemented, because the default requests close when the Escape key gets pressed
    #[allow(unused_variables)]
    fn key_down_event(
        &mut self,
        ctx: &mut Context,
        input: KeyInput,
        _repeated: bool,
    ) -> GameResult {
        Ok(())
    }
}
