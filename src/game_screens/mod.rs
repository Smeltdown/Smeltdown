use ggez::graphics::{self, Color, DrawMode, DrawParam, Mesh, Rect, Text, TextFragment};
use ggez::{Context, GameResult};

use ggez::input::keyboard::Key;
use ggez::input::mouse::MouseButton;
use ggez::winit::keyboard::NamedKey;

use crate::window::stack_commands::StackCommand;

pub trait Screen {
    /// Executes when the screen is active and has the update permission
    fn on_active(&mut self, ctx: &mut Context) -> GameResult {
        Ok(())
    }

    /// Executes upon pushing the screen
    fn on_enter(&mut self, _ctx: &mut Context) -> GameResult {
        Ok(())
    }

    /// Executes upon poping the screen
    fn on_exit(&mut self, _ctx: &mut Context) -> GameResult {
        Ok(())
    }

    /// Executes when another screen gets pushed above it
    fn on_pause(&mut self) {}

    /// Executes when it is on top of the stack again
    fn on_resume(&mut self) {}

    /// Updates current screen stack structure
    fn update(&mut self, ctx: &mut Context) -> GameResult<Option<StackCommand>>;

    /// Handles rendering of the current screen state
    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context) -> GameResult;

    // Handles the permissions of the screens below the current one on the stack
    fn update_below(&self) -> bool {
        false
    }

    fn draw_below(&self) -> bool {
        false
    }
}

pub struct MainMenuScreen;

impl MainMenuScreen {
    pub fn new() -> Self {
        Self
    }
}

impl Screen for MainMenuScreen {
    fn update(&mut self, ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        if ctx
            .keyboard
            .is_logical_key_just_pressed(&Key::Named(NamedKey::Enter))
        {
            return Ok(Some(StackCommand::Push(Box::new(BuildphaseScreen::new()))));
        }

        Ok(None)
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context) -> GameResult {
        // TODO: Add proper implementation || this is only a test
        let rectangle = graphics::Mesh::new_rectangle(
            ctx,
            graphics::DrawMode::fill(),
            graphics::Rect::new(10.0, 10.0, 780.0, 580.0),
            graphics::Color::BLUE,
        )?;

        canvas.draw(&rectangle, graphics::DrawParam::default());

        Ok(())
    }
}

pub struct BuildphaseScreen;

impl BuildphaseScreen {
    pub fn new() -> Self {
        Self
    }
}

impl Screen for BuildphaseScreen {
    fn update(&mut self, ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        Ok(None)
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context) -> GameResult {
        // TODO: Add proper implementation || this is only a test

        Ok(())
    }
}

pub struct RunScreen;

impl RunScreen {
    pub fn new() -> Self {
        Self
    }
}

impl Screen for RunScreen {
    fn update(&mut self, _ctx: &mut Context) -> GameResult<Option<StackCommand>> {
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

pub struct UIScreen;

impl UIScreen {
    pub fn new() -> Self {
        Self
    }
}

impl Screen for UIScreen {
    fn update(&mut self, _ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        Ok(None)
    }

    fn draw(&mut self, _canvas: &mut graphics::Canvas, _ctx: &mut Context) -> GameResult {
        // TODO: Add proper implementation

        Ok(())
    }

    fn update_below(&self) -> bool {
        true
    }

    fn draw_below(&self) -> bool {
        true
    }
}

pub struct PauseScreen;

impl PauseScreen {
    pub fn new() -> Self {
        Self
    }
}

impl Screen for PauseScreen {
    fn update(&mut self, _ctx: &mut Context) -> GameResult<Option<StackCommand>> {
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

pub struct RecipeMenuScreen;

impl RecipeMenuScreen {
    pub fn new() -> Self {
        Self
    }
}

impl Screen for RecipeMenuScreen {
    fn update(&mut self, _ctx: &mut Context) -> GameResult<Option<StackCommand>> {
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

pub struct VictoryScreen;

impl VictoryScreen {
    pub fn new() -> Self {
        Self
    }
}

impl Screen for VictoryScreen {
    fn update(&mut self, _ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        Ok(None)
    }

    fn draw(&mut self, _canvas: &mut graphics::Canvas, _ctx: &mut Context) -> GameResult {
        // TODO: Add proper implementation

        Ok(())
    }

    fn update_below(&self) -> bool {
        true
    }

    fn draw_below(&self) -> bool {
        true
    }
}
