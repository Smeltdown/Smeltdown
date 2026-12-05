use ggez::graphics::{self, Color, DrawParam, DrawMode, Mesh, Rect, Text, TextFragment};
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

pub struct MainMenuScreen{
    button_rect: Rect,
}

impl MainMenuScreen {
    pub fn new() -> Self {
        Self {
            button_rect: Rect::new(
                300.0, // X
                250.0, // Y
                300.0, // Breite
                90.0,  // Höhe
            ),
        }
    }
}

impl Screen for MainMenuScreen {
    fn update(&mut self, ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        let mouse_pos = ctx.mouse.position();
        if (ctx
            .keyboard
            .is_logical_key_just_pressed(&Key::Named(NamedKey::Enter))) || 
        (self.button_rect.contains(mouse_pos) && ctx.mouse.button_just_pressed(MouseButton::Left))
        {
            return Ok(Some(StackCommand::Batch(vec![
                StackCommand::Push(
                    Box::new(BuildphaseScreen::new())
                ),
                StackCommand::Push(
                    Box::new(UIScreen::new())
                ),
                ])));
        }

        Ok(None)
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context) -> GameResult {
        // TODO: Add proper implementation || this is only a test

        let button = Mesh::new_rectangle(
            ctx,
            DrawMode::fill(),
            self.button_rect,
            Color::BLUE,
        )?;

        canvas.draw(&button, DrawParam::default());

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
        let rectangle = graphics::Mesh::new_rectangle(
            ctx,
            graphics::DrawMode::fill(),
            graphics::Rect::new(10.0, 10.0, 200.0, 200.0),
            graphics::Color::RED,
        )?;

        canvas.draw(&rectangle, graphics::DrawParam::default());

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

pub struct UIScreen {
    button_rect: Rect,
}

impl UIScreen {
    pub fn new() -> Self {
        Self {
            button_rect: Rect::new(
                650.0, // X
                500.0, // Y
                140.0, // Breite
                90.0,  // Höhe
            ),
        }
    }
}

impl Screen for UIScreen {
    fn on_active(&mut self, ctx: &mut Context) -> GameResult {
        let mouse_pos = ctx.mouse.position();
        if self.button_rect.contains(mouse_pos) && ctx.mouse.button_just_pressed(MouseButton::Left) {
                println!("Button wurde geklickt!");
        }

        Ok(())
    }

    fn update(&mut self, _ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        Ok(None)
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context) -> GameResult {
        // TODO: Add proper implementation
        let mouse_pos = ctx.mouse.position();

        let button_color = if self.button_rect.contains(mouse_pos) {
            Color::from_rgb(80, 140, 240)
        } else {
            Color::from_rgb(50, 100, 200)
        };
        
        let button = Mesh::new_rectangle(
            ctx,
            DrawMode::fill(),
            self.button_rect,
            button_color,
        )?;

        canvas.draw(&button, DrawParam::default());

        let text = Text::new(
            TextFragment::new("Run")
                .scale(60.0)
        );

        // Text position
        let text_position = [
            self.button_rect.x + 10.0,
            self.button_rect.y + 15.0,
        ];

        canvas.draw(
            &text,
            DrawParam::default()
            .dest(text_position)
            .color(Color::WHITE),
        );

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
