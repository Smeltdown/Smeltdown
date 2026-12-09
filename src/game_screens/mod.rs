use ggez::graphics::{self, Color, DrawMode, DrawParam, Mesh, Rect, Text, TextFragment};
use ggez::{Context, GameResult};


use ggez::input::mouse::MouseButton;
use ggez::input::keyboard::KeyCode;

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

    /// Handles rendering of the (egui) UI-elements
    fn ui(&mut self, ctx: &egui::Context) -> Option<StackCommand> {
        None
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
        if ctx.keyboard.is_key_just_pressed(KeyCode::Return)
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

    fn ui(&mut self, ctx: &egui::Context) -> Option<StackCommand> {

        let mut command = None;

        egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(100.0);

                ui.heading(
                    egui::RichText::new("Smeltdown")
                    .size(40.0)
                    .color(egui::Color32::WHITE)
                );

                ui.add_space(50.0);

                if ui.add_sized(
                    [200.0, 50.0],
                    egui::Button::new("Start Game")
                ).clicked() {
                    command = Some(
                        StackCommand::Push(
                            Box::new(BuildphaseScreen::new())
                        )
                    );
                }

                ui.add_space(30.0);

                if ui.button("Quit").clicked() {
                    command = Some(
                        StackCommand::Quit
                    );
                }
            });
        });

        command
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
