pub mod build_phase;
pub mod main_menu;
pub mod pause_menu;
pub mod recipe_menu;
pub mod result_menu;
pub mod run_phase;
pub mod screen_stack;
pub mod stack_commands;

use ggez::graphics::{self};
use ggez::{Context, GameResult};

use crate::game_screens::stack_commands::StackCommand;

pub trait Screen {
    /// Executes when the screen is active and has the update permission
    #[allow(unused_variables)]
    fn on_active(&mut self, ctx: &mut Context) -> GameResult {
        Ok(())
    }

    /// Executes upon pushing the screen
    fn on_enter(&mut self, _ctx: &mut Context) -> GameResult {
        Ok(())
    }

    /// Executes upon popping the screen
    fn on_exit(&mut self, _ctx: &mut Context) -> GameResult {
        Ok(())
    }

    /// Executes when another screen gets pushed above it
    fn on_pause(&mut self) {}

    /// Executes when it is on top of the stack again
    fn on_resume(&mut self) {}

    /// Updates the screen. Can change stack structure
    fn update(&mut self, ctx: &mut Context) -> GameResult<Option<StackCommand>>;

    /// Handles rendering of the current screen state
    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context) -> GameResult;

    /// Whether the screen below this one on the stack is also updated
    fn update_below(&self) -> bool {
        false
    }

    /// Whether the screen below this one on the stack draws
    fn draw_below(&self) -> bool {
        false
    }

    /// Handles rendering of the (egui) UI-elements
    #[allow(unused_variables)]
    fn ui(&mut self, ctx: &egui::Context, interactive: bool) -> Option<StackCommand> {
        None
    }
}
