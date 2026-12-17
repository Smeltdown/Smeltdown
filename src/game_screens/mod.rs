use ggez::graphics::{self};

use ggez::input::keyboard::KeyCode;
use ggez::input::mouse::MouseButton;
use ggez::{Context, GameResult};

use crate::generator;
use crate::map::difficulty::Difficulty;
use crate::map::grid::Direction;
use crate::map::grid::Position;
use crate::map::level::Level;
use crate::window::mapgrid::MachineKind::{Belt, Miner};
use crate::window::mapgrid::Shape::Square;
use crate::window::mapgrid::{Machine, MapGrid};
use crate::window::stack_commands::StackCommand;
use crate::window::window::{TILE_SIZE, draw_grid, draw_machine, draw_map};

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

    /// Executes upon popping the screen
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
    fn ui(&mut self, ctx: &egui::Context, interactive: bool) -> Option<StackCommand> {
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
        if ctx.keyboard.is_key_just_pressed(KeyCode::Escape) {
            return Ok(Some(StackCommand::Quit));
        }
        if ctx.keyboard.is_key_just_pressed(KeyCode::Return) {
            return Ok(Some(StackCommand::Push(Box::new(BuildphaseScreen::new()))));
        }

        Ok(None)
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context) -> GameResult {
        // TODO: Add proper implementation

        Ok(())
    }

    fn ui(&mut self, ctx: &egui::Context, interactive: bool) -> Option<StackCommand> {
        let mut command = None;

        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(egui::Color32::TRANSPARENT))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(100.0);

                    ui.heading(
                        egui::RichText::new("Smeltdown")
                            .size(40.0)
                            .color(egui::Color32::WHITE),
                    );

                    ui.add_space(50.0);

                    if ui
                        .add_sized([200.0, 50.0], egui::Button::new("Start Game"))
                        .clicked()
                    {
                        command = Some(StackCommand::Push(Box::new(BuildphaseScreen::new())));
                    }

                    ui.add_space(30.0);

                    if ui.button("Quit").clicked() {
                        command = Some(StackCommand::Quit);
                    }
                });
            });

        command
    }
}

pub struct BuildphaseScreen {
    level: Level,
    selected_action: BtnAction,
    mapgrid: MapGrid,
    direction: Direction,
    grid_toggle: bool,
}

impl BuildphaseScreen {
    pub fn new() -> Self {
        let level = generator::generate_level("test", Difficulty::Easy);

        let mapgrid = MapGrid::new(level.map.width.into(), level.map.height.into(), &level.map);

        Self {
            level: generator::generate_level("test", Difficulty::Easy),
            selected_action: BtnAction::NoAct,
            mapgrid,
            direction: Direction::South,
            grid_toggle: true,
        }
    }

    pub fn build_tool_bar(&mut self, ctx: &egui::Context, interactive: bool) {
        let direction = match self.direction {
                    Direction::North => "^",
                    Direction::East => ">",
                    Direction::South => "v",
                    Direction::West => "<",
                };

        egui::Area::new(egui::Id::new("build_toolbar"))
            .order(egui::Order::Background)
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(25, 30, 40))
                    .inner_margin(egui::Margin::same(2.0))
                    .show(ui, |ui| {
                        ui.set_min_size(egui::vec2(ctx.screen_rect().width(), 150.0));

                        ui.set_max_size(egui::vec2(ctx.screen_rect().width(), 150.0));

                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.add_space(85.0);
                            ui.add_enabled_ui(interactive, |ui| {
                                self.tool_bar_button(ui, "Recipe Menu", BtnAction::OpenRecipeMenu);
                                self.tool_bar_button(ui, "Belt", BtnAction::BuildBelt);
                                self.tool_bar_button(ui, "Miner", BtnAction::BuildMiner);
                                self.tool_bar_button(ui, "Run", BtnAction::Run);
                                if self.selected_action == BtnAction::BuildBelt || self.selected_action == BtnAction::BuildMiner {
                                   if ui
                                    .add_sized([50.0, 50.0], egui::Button::new(direction))
                                    .clicked()
                                    {
                                        match self.direction {
                                            Direction::North => self.direction = Direction::East,
                                            Direction::East => self.direction = Direction::South,
                                            Direction::South => self.direction = Direction::West,
                                            Direction::West => self.direction = Direction::North,
                                        }
                                    }
                                }

                            });
                        });
                    });
            });
    }

    pub fn tool_bar_button(&mut self, ui: &mut egui::Ui, label: &str, act: BtnAction) {
        let selected = self.selected_action == act;
        if ui
            .add_sized([150.0, 50.0], egui::Button::new(label).selected(selected && self.selected_action != BtnAction::Run))
            .clicked()
        {
            if !selected {
                self.selected_action = act;
                self.direction = Direction::South;
            }
            else {
                self.selected_action = BtnAction::NoAct;
            }
        }
    }
}

impl Screen for BuildphaseScreen {
    fn on_resume(&mut self) {
        self.selected_action = BtnAction::NoAct;
    }

    fn update(&mut self, ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        if ctx.keyboard.is_key_just_pressed(KeyCode::Escape) {
            return Ok(Some(StackCommand::Push(Box::new(PauseScreen::new()))));
        }
        let mouse_pos = ctx.mouse.position();

        let grid_x = (mouse_pos.x / TILE_SIZE) as u16;
        let grid_y = (mouse_pos.y / TILE_SIZE) as u16;

        if ctx.mouse.button_just_pressed(MouseButton::Right) {
            if let Err(error) = self
                .mapgrid
                .remove_machine(grid_x as usize, grid_y as usize)
            {
                println!("Couldn't remove machine: {}", error)
            }
        }

        if ctx.keyboard.is_key_just_pressed(KeyCode::T) {
            self.grid_toggle = !self.grid_toggle;
        }

        if ctx.keyboard.is_key_just_pressed(KeyCode::R) {
            match self.direction {
                Direction::North => self.direction = Direction::East,
                Direction::East => self.direction = Direction::South,
                Direction::South => self.direction = Direction::West,
                Direction::West => self.direction = Direction::North,
            }
        }

        match self.selected_action {
            BtnAction::OpenRecipeMenu => return Ok(None),

            BtnAction::BuildBelt => {
                if ctx.mouse.button_just_pressed(MouseButton::Left) {
                    let machine = Machine::new(
                        Position {
                            x: grid_x,
                            y: grid_y,
                        },
                        Belt,
                        Square(1),
                        self.direction,
                    );

                    if let Err(error) = self.mapgrid.add_machine(machine) {
                        println!("Couldn't place belt: {}", error);
                    }
                }
            }

            BtnAction::BuildMiner => {
                if ctx.mouse.button_just_pressed(MouseButton::Left) {
                    let machine = Machine::new(
                        Position {
                            x: grid_x,
                            y: grid_y,
                        },
                        Miner,
                        Square(2),
                        self.direction,
                    );

                    if let Err(error) = self.mapgrid.add_machine(machine) {
                        println!("Couldn't place miner: {}", error);
                    }
                }
            }

            BtnAction::Run => return Ok(Some(StackCommand::Push(Box::new(RunScreen::new())))),

            BtnAction::NoAct => {}
        }
        Ok(None)
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context) -> GameResult {
        // Draw the map
        draw_map(ctx, canvas, 100.0, &self.mapgrid)?;

        // draws currently in grid placed machines
        for machine in &self.mapgrid.machine {
            draw_machine(ctx, canvas, machine)?;
        }
        // Draws grid if toggle = true
        if self.grid_toggle {
            draw_grid(ctx, canvas, 100.0, self.mapgrid.width, self.mapgrid.height)?;
        }
        Ok(())
    }

    fn ui(&mut self, ctx: &egui::Context, interactive: bool) -> Option<StackCommand> {
        let mut command = None;
        self.build_tool_bar(ctx, interactive);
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
    fn update(&mut self, ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        if ctx.keyboard.is_key_just_pressed(KeyCode::Escape) {
            return Ok(Some(StackCommand::Push(Box::new(PauseScreen::new()))));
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

    fn ui(&mut self, ctx: &egui::Context, interactive: bool) -> Option<StackCommand> {
        let mut command = None;
        egui::Area::new(egui::Id::new("run_toolbar"))
            .order(egui::Order::Middle)
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(25, 30, 40))
                    .inner_margin(egui::Margin::same(2.0))
                    .show(ui, |ui| {
                        ui.set_min_size(egui::vec2(ctx.screen_rect().width(), 150.0));

                        ui.set_max_size(egui::vec2(ctx.screen_rect().width(), 150.0));

                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.add_space(560.0);
                            if ui
                                .add_sized([150.0, 50.0], egui::Button::new("Stop"))
                                .clicked()
                            {
                                command = Some(StackCommand::Pop);
                            }
                        });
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

    fn ui(&mut self, ctx: &egui::Context, interactive: bool) -> Option<StackCommand> {
        let mut command = None;

        egui::Area::new(egui::Id::new("pause_overlay"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::Pos2::ZERO)
            .show(ctx, |ui| {
                let screen_size = ctx.screen_rect().size();

                ui.set_min_size(screen_size);

                ui.painter().rect_filled(
                    egui::Rect::from_min_size(egui::Pos2::ZERO, screen_size),
                    0.0,
                    egui::Color32::from_black_alpha(150),
                );

                ui.centered_and_justified(|ui| {
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgba_unmultiplied(25, 30, 40, 245))
                        .stroke(egui::Stroke::new(1.5, egui::Color32::from_rgb(75, 85, 105)))
                        .inner_margin(egui::Margin::same(30.0))
                        .show(ui, |ui| {
                            ui.set_width(350.0);

                            ui.vertical_centered(|ui| {
                                ui.add_space(40.0);

                                ui.heading(
                                    egui::RichText::new("Game Paused")
                                        .size(40.0)
                                        .color(egui::Color32::WHITE),
                                );

                                ui.add_space(40.0);

                                if ui
                                    .add_sized([200.0, 50.0], egui::Button::new("Resume"))
                                    .clicked()
                                {
                                    command = Some(StackCommand::Pop);
                                }

                                ui.add_space(20.0);

                                if ui
                                    .add_sized(
                                        [200.0, 50.0],
                                        egui::Button::new("Return to Main Menu"),
                                    )
                                    .clicked()
                                {
                                    command = Some(StackCommand::ClearAndPush(Box::new(
                                        MainMenuScreen::new(),
                                    )));
                                }

                                ui.add_space(20.0);

                                if ui
                                    .add_sized([200.0, 50.0], egui::Button::new("Quit"))
                                    .clicked()
                                {
                                    command = Some(StackCommand::Quit);
                                }
                            });
                        });
                });
            });

        command
    }
}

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

pub struct ResultScreen;

impl ResultScreen {
    pub fn new() -> Self {
        Self
    }
}

impl Screen for ResultScreen {
    fn update(&mut self, ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        if ctx.keyboard.is_key_just_pressed(KeyCode::Escape) {
            return Ok(Some(StackCommand::Push(Box::new(PauseScreen::new()))));
        }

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
