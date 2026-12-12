use ggez::graphics::{self, Color, DrawMode, DrawParam, Mesh, Rect, Text, TextFragment};
use ggez::winit::window;
use ggez::{Context, GameResult};

use ggez::input::keyboard::Key;
use ggez::input::mouse::MouseButton;
use ggez::winit::keyboard::NamedKey;

use crate::generator;
use crate::map::difficulty::Difficulty;
use crate::map::grid::Position;
use crate::map::level::{self, Level};
use crate::window::mapgrid::MachineKind::Miner;
use crate::window::mapgrid::Shape::Square;
use crate::window::mapgrid::{Machine, MachineKind, MapGrid};
use crate::window::stack_commands::StackCommand;
use crate::window::window::{TILE_SIZE, draw_machine, draw_map};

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

pub struct MainMenuScreen {
    start_button: Rect,
}

impl MainMenuScreen {
    pub fn new() -> Self {
        Self {
            start_button: Rect::new(
                230.0, // X
                250.0, // Y
                340.0, // Width
                90.0,  // Height
            ),
        }
    }
}

impl Screen for MainMenuScreen {
    fn update(&mut self, ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        let mouse_pos = ctx.mouse.position();
        if (ctx
            .keyboard
            .is_logical_key_just_pressed(&Key::Named(NamedKey::Enter)))
            || (self.start_button.contains(mouse_pos)
                && ctx.mouse.button_just_pressed(MouseButton::Left))
        {
            return Ok(Some(StackCommand::Push(Box::new(BuildphaseScreen::new()))));
        }

        Ok(None)
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context) -> GameResult {
        // Gets current mouse position
        let mouse_pos = ctx.mouse.position();

        let button_color = if self.start_button.contains(mouse_pos) {
            Color::from_rgb(80, 140, 240)
        } else {
            Color::from_rgb(50, 100, 200)
        };

        let button = Mesh::new_rectangle(ctx, DrawMode::fill(), self.start_button, button_color)?;
        canvas.draw(&button, DrawParam::default());

        let text = Text::new(TextFragment::new("Start Game").scale(60.0));
        let text_position = [self.start_button.x + 10.0, self.start_button.y + 15.0];
        canvas.draw(
            &text,
            DrawParam::default().dest(text_position).color(Color::WHITE),
        );

        Ok(())
    }
}

pub struct BuildphaseScreen {
    level: Level,
    mapgrid: MapGrid,
    run_button: Rect,
}

impl BuildphaseScreen {
    pub fn new() -> Self {
        let level = generator::generate_level("test", Difficulty::Easy);

        let mapgrid = MapGrid::new(level.map.width.into(), level.map.height.into(), &level.map);

        Self {
            level,
            mapgrid,
            run_button: Rect::new(
                650.0, // X
                500.0, // Y
                140.0, // Width
                90.0,  // Height
            ),
        }
    }
}

impl Screen for BuildphaseScreen {
    fn update(&mut self, ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        let mouse_pos = ctx.mouse.position();

        if self.run_button.contains(mouse_pos) && ctx.mouse.button_just_pressed(MouseButton::Left) {
            return Ok(Some(StackCommand::Push(Box::new(RunScreen::new()))));
        }

        if ctx.mouse.button_just_pressed(MouseButton::Left) {
            let grid_x = (mouse_pos.x / TILE_SIZE) as u16;
            let grid_y = (mouse_pos.y / TILE_SIZE) as u16;

            let machine = Machine::new(
                Position {
                    x: grid_x,
                    y: grid_y,
                },
                Miner,
                Square(2),
            );

            self.mapgrid.add_machine(machine);
        }

        Ok(None)
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context) -> GameResult {
        // First the map
        draw_map(ctx, canvas, 100.0, &self.mapgrid)?;

        let mouse_pos = ctx.mouse.position();

        let button_color = if self.run_button.contains(mouse_pos) {
            Color::from_rgb(80, 140, 240)
        } else {
            Color::from_rgb(50, 100, 200)
        };
        // draws currently in grid placed machines
        for machine in &self.mapgrid.machine {
            draw_machine(ctx, canvas, machine, &self.mapgrid)?;
        }

        let button = Mesh::new_rectangle(ctx, DrawMode::fill(), self.run_button, button_color)?;
        canvas.draw(&button, DrawParam::default());

        let text = Text::new(TextFragment::new("Run").scale(60.0));
        let text_position = [self.run_button.x + 10.0, self.run_button.y + 15.0];
        canvas.draw(
            &text,
            DrawParam::default().dest(text_position).color(Color::WHITE),
        );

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

pub struct PauseScreen;

impl PauseScreen {
    pub fn new() -> Self {
        Self
    }
}

impl Screen for PauseScreen {
    fn update(&mut self, ctx: &mut Context) -> GameResult<Option<StackCommand>> {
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

pub struct ResultScreen;

impl ResultScreen {
    pub fn new() -> Self {
        Self
    }
}

impl Screen for ResultScreen {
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
