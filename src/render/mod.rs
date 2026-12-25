pub mod buildings;
pub mod colors;
pub mod items;
pub mod map;
pub mod stack_commands;

use ggez::event::EventHandler;
use ggez::graphics::{self, Color};
use ggez::input::keyboard::KeyInput;
use ggez::{Context, GameResult};

use crate::game_screens::MainMenuScreen;
use crate::game_screens::screen_stack::ScreenStack;

use crate::map::level::Level;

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
/// 100 physical pixels as size per map tile
pub const TILE_SIZE: f32 = 100.0;
pub const ITEM_SIZE: f32 = TILE_SIZE / 6.0;

impl EventHandler for GameState {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        self.screen_stack.update(ctx)
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = graphics::Canvas::from_frame(ctx, Color::BLACK);

        self.screen_stack.draw(ctx, &mut canvas)?;
        // Build and render egui UI
        self.screen_stack.draw_ui(ctx, &mut canvas)?;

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
