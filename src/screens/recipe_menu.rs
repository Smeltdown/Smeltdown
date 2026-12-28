use ggez::graphics::{self};
use ggez::input::keyboard::KeyCode;
use ggez::{Context, GameResult};

use crate::navigation::screen::Screen;
use crate::navigation::screen_stack::StackCommand;

pub struct RecipeMenuScreen;

impl RecipeMenuScreen {
    pub fn new() -> Self {
        Self
    }
}

impl Screen for RecipeMenuScreen {
    fn update(&mut self, ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        if ctx.keyboard.is_key_just_pressed(KeyCode::Escape) {
            return Ok(Some(StackCommand::Pop));
        }

        Ok(None)
    }

    fn draw(&mut self, _canvas: &mut graphics::Canvas, _ctx: &mut Context) -> GameResult {
        // TODO: Add proper implementation

        Ok(())
    }

    fn draw_below(&self) -> bool {
        true
    }
}
