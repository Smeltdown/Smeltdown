use ggez::graphics::{self, Color, DrawMode, DrawParam, Mesh, Rect, Text, TextFragment};
use ggez::{Context, GameResult};

use ggez::input::mouse::MouseButton;
use ggez::input::keyboard::KeyCode;

use crate::generator;
use crate::map::difficulty::Difficulty;
use crate::map::level::Level;
use crate::window::stack_commands::StackCommand;
use crate::window::window::draw_map;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BtnAction {
    OpenRecipeMenu,
    BuildBelt,
    BuildMiner,
    Run,
    NoAct,
}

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
        // TODO: Add proper implementation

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


pub struct BuildphaseScreen {
    level: Level,
    selected_action: BtnAction,
}

impl BuildphaseScreen {
    pub fn new() -> Self {
        Self {
            level: generator::generate_level("test", Difficulty::Easy),
            selected_action: BtnAction::NoAct,
        }
    }

    pub fn build_tool_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("build_toolbar")
            .exact_height(150.0)
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(25, 30, 40))
                    .inner_margin(egui::Margin::same(2.0))
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(85.0);

                    self.tool_bar_button(ui, "Recipe Menu", BtnAction::OpenRecipeMenu,);
                    self.tool_bar_button(ui, "Belt", BtnAction::BuildBelt,);
                    self.tool_bar_button(ui, "Miner", BtnAction::BuildMiner,);
                    self.tool_bar_button(ui, "Run", BtnAction::Run,);
                });
            });
    }

    pub fn tool_bar_button(
        &mut self,
        ui: &mut egui::Ui,
        label: &str,
        act: BtnAction,
    ) {
        let selected = self.selected_action == act;
        
        if ui.add_sized(
                    [150.0, 50.0],
                    egui::Button::new(label)
                ).clicked() {
            self.selected_action = act;
        }
    }
}

impl Screen for BuildphaseScreen {
    fn on_resume(&mut self) {
        self.selected_action = BtnAction::NoAct;
    }

    fn update(&mut self, ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        match self.selected_action {
            BtnAction::OpenRecipeMenu => {
                return Ok(None)
            }

            BtnAction::BuildBelt => {
                return Ok(None)
            }

            BtnAction::BuildMiner => {
                return Ok(None)
            }

            BtnAction::Run => {
                return Ok(Some(StackCommand::Push(Box::new(RunScreen::new()))))
            }

            BtnAction::NoAct => {
                return Ok(None)
            }
            
        }

        Ok(None)
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context) -> GameResult {
        // Draw the map
        draw_map(ctx, canvas, 100.0, &self.level.map)?;

        Ok(())
    }

    fn ui(&mut self, ctx: &egui::Context) -> Option<StackCommand> {
        let mut command = None;
        self.build_tool_bar(ctx);
        command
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

    fn ui(&mut self, ctx: &egui::Context) -> Option<StackCommand> {
        let mut command = None;
        egui::TopBottomPanel::bottom("Run_toolbar")
            .exact_height(150.0)
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(25, 30, 40))
                    .inner_margin(egui::Margin::same(2.0))
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(560.0);
                    if ui.add_sized([150.0, 50.0], egui::Button::new("Stop")).clicked() {
                        command = Some(StackCommand::Pop);
                    }
                });
            });
        command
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
