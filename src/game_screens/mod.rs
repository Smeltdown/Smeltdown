pub mod screen_stack;

use ggez::graphics::{self};

use ggez::input::keyboard::KeyCode;
use ggez::input::mouse::MouseButton;
use ggez::{Context, GameResult};

use std::collections::HashMap;
use std::collections::HashSet;

use crate::buildings::Building;
use crate::buildings::belt::BeltConfig;
use crate::buildings::miner::MinerConfig;
use crate::generator;
use crate::items::ore::Ore::Iron;
use crate::map::blueprint::Blueprint;
use crate::map::difficulty::Difficulty;
use crate::map::grid::{Direction, Position};
use crate::map::level::Level;
use crate::render::TILE_SIZE;
use crate::render::buildings::{draw_building, draw_progress_bar};
use crate::render::items::{draw_item, slot_center};
use crate::render::map::{draw_grid, draw_map};
use crate::render::stack_commands::StackCommand;
use crate::simulation::{
    FlowView, SimulationEvent, SimulationHandle, SimulationResult, Speed, simulate,
};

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

    /// Updates current screen stack structure
    fn update(&mut self, ctx: &mut Context) -> GameResult<Option<StackCommand>>;

    /// Handles rendering of the current screen state
    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context) -> GameResult;

    /// Whether the screen below this one on the stack is also updated
    fn update_below(&self) -> bool {
        false
    }

    fn draw_below(&self) -> bool {
        false
    }

    /// Handles rendering of the (egui) UI-elements
    #[allow(unused_variables)]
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

    #[allow(unused_variables)]
    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context) -> GameResult {
        // TODO: Add proper implementation

        Ok(())
    }

    #[allow(unused_variables)]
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

        // Show game version, read directly from Cargo.toml
        egui::Area::new(egui::Id::new("version_label"))
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-10.0, -10.0))
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(concat!("v", env!("CARGO_PKG_VERSION")))
                        .color(egui::Color32::GRAY),
                );
            });

        command
    }
}

pub struct BuildphaseScreen {
    level: Level,
    selected_action: BtnAction,
    over_toolbar: bool,
    blueprint: Blueprint,
    direction: Direction,
    show_grid: bool,
}

impl BuildphaseScreen {
    pub fn new() -> Self {
        let level = generator::generate_level("test", Difficulty::Easy);

        let blueprint = Blueprint::new(level.map.clone());

        Self {
            level,
            selected_action: BtnAction::NoAct,
            over_toolbar: false,
            blueprint,
            direction: Direction::South,
            show_grid: true,
        }
    }

    pub fn build_tool_bar(&mut self, ctx: &egui::Context, interactive: bool) {
        // the direction button is just a temporary solution for the v0.0.1 release
        let direction = match self.direction {
            Direction::North => "^",
            Direction::East => ">",
            Direction::South => "v",
            Direction::West => "<",
        };

        let frame_response = egui::Area::new(egui::Id::new("build_toolbar"))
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
                                if (self.selected_action == BtnAction::BuildBelt
                                    || self.selected_action == BtnAction::BuildMiner)
                                    && ui
                                        .add_sized([50.0, 50.0], egui::Button::new(direction))
                                        .clicked()
                                {
                                    self.direction = Direction::rotate_cw(self.direction);
                                }
                            })
                        })
                    })
            });
        // to disable the err msg when pressing a button on the toolbar
        let toolbar_rect = frame_response.inner.response.rect;

        let pointer_over_toolbar = ctx
            .pointer_latest_pos()
            .is_some_and(|pos| toolbar_rect.contains(pos));

        self.over_toolbar = pointer_over_toolbar;
    }

    pub fn tool_bar_button(&mut self, ui: &mut egui::Ui, label: &str, act: BtnAction) {
        let selected = self.selected_action == act;
        if ui
            .add_sized(
                [150.0, 50.0],
                egui::Button::new(label)
                    .selected(selected && self.selected_action != BtnAction::Run),
            )
            .clicked()
        {
            self.over_toolbar = true;
            if !selected {
                self.selected_action = act;
                self.direction = Direction::South;
            } else {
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
        let pos = Position {
            x: (ctx.mouse.position().x / TILE_SIZE) as u16,
            y: (ctx.mouse.position().y / TILE_SIZE) as u16,
        };

        if ctx.mouse.button_just_pressed(MouseButton::Right)
            && !self.over_toolbar
            && let Err(error) = self.blueprint.remove_building(pos)
        {
            println!("Couldn't remove building: {}", error)
        }

        if ctx.keyboard.is_key_just_pressed(KeyCode::T) {
            self.show_grid = !self.show_grid;
        }

        if ctx.keyboard.is_key_just_pressed(KeyCode::R) {
            self.direction = Direction::rotate_cw(self.direction);
        }

        match self.selected_action {
            BtnAction::OpenRecipeMenu => return Ok(None),

            BtnAction::BuildBelt => {
                if ctx.mouse.button_just_pressed(MouseButton::Left) && !self.over_toolbar {
                    let building = Building::Belt(BeltConfig {
                        position: pos,
                        direction: self.direction,
                    });
                    if let Err(error) = self.blueprint.add_building(building) {
                        println!("Couldn't place belt: {}", error);
                    }
                }
            }

            BtnAction::BuildMiner => {
                if ctx.mouse.button_just_pressed(MouseButton::Left) && !self.over_toolbar {
                    let building = Building::Miner(MinerConfig {
                        position: pos,
                        direction: self.direction,
                        produce: Iron,
                        production_ticks: 60,
                    });
                    if let Err(error) = self.blueprint.add_building(building) {
                        println!("Couldn't place miner: {}", error);
                    }
                }
            }

            BtnAction::Run => {
                return Ok(Some(StackCommand::Push(Box::new(RunScreen::new(
                    self.level.clone(),
                    self.blueprint.clone(),
                )))));
            }

            BtnAction::NoAct => {}
        }
        Ok(None)
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context) -> GameResult {
        draw_map(ctx, canvas, &self.blueprint.map)?;

        // draws currently in grid placed buildings
        for building in &self.blueprint.buildings {
            draw_building(ctx, canvas, building)?;
        }
        // Draws grid
        if self.show_grid {
            draw_grid(ctx, canvas, &self.blueprint.map)?;
        }
        Ok(())
    }

    fn ui(&mut self, ctx: &egui::Context, interactive: bool) -> Option<StackCommand> {
        self.build_tool_bar(ctx, interactive);
        None
    }
}

pub struct RunScreen {
    /// Runs the simulation. Popping the screen (e.g. via Stop) ends the simulation.
    simulation: SimulationHandle,
    /// Current simulation speed set by the player
    speed: Speed,
    /// Newest state of the simulation, to be drawn together with a blueprint
    /// Only `None` inside `new`, until the starting state of the simulation arrives
    flow_view: Option<FlowView>,
    /// Number of ticks simulated up to the newest `flow_view`
    tick_counter: u32,
    /// Items that have to be delivered to win
    target_amount: u16,
    /// Items delivered up to the newest `flow_view`
    delivered_amount: u32,
    /// Set as soon as the run is over
    result: Option<SimulationResult>,
    /// Saves the directions once per RunScreen, since Blueprint doesn't change
    belt_directions: HashMap<Position, Direction>,
    /// Saves all machines that aren't belts, once per run
    machine_positions: HashSet<Position>,
    /// To see if we have been in ResultScreen
    seen_result: bool,
}

impl RunScreen {
    pub fn new(level: Level, blueprint: Blueprint) -> Self {
        let belt_directions: HashMap<Position, Direction> = blueprint
            .buildings
            .iter()
            .filter_map(|building| match building {
                Building::Belt(belt) => Some((belt.position, belt.direction)),
                _ => None,
            })
            .collect();

        let machine_positions: HashSet<Position> = blueprint
            .buildings
            .iter()
            .filter(|building| !matches!(building, Building::Belt(_)))
            .map(|building| building.position())
            .collect();

        let mut screen = Self {
            target_amount: level.target_per_minute,
            simulation: simulate(level, &blueprint),
            speed: Speed::default(),
            flow_view: None,
            tick_counter: 0,
            delivered_amount: 0,
            result: None,
            belt_directions,
            machine_positions,
            seen_result: false,
        };
        // Simulation sends the initial pre-simulation state immediately
        screen.handle_events();
        screen
    }

    fn handle_events(&mut self) {
        for event in self.simulation.new_events() {
            match event {
                SimulationEvent::FlowView {
                    tick_counter,
                    delivered_amount,
                    flow_view,
                } => {
                    self.tick_counter = tick_counter;
                    self.delivered_amount = delivered_amount;
                    self.flow_view = Some(flow_view);
                }
                SimulationEvent::SimulationResult(result) => {
                    self.result = Some(result);
                }
            }
        }
    }
}

impl Screen for RunScreen {
    fn on_pause(&mut self) {
        self.simulation.set_speed(Speed::Paused);
    }

    fn on_resume(&mut self) {
        self.simulation.set_speed(self.speed);
    }

    fn update(&mut self, ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        if ctx.keyboard.is_key_just_pressed(KeyCode::Escape) {
            return Ok(Some(StackCommand::Push(Box::new(PauseScreen::new()))));
        }

        self.handle_events();
        if let Some(result) = self.result.take() {
            self.seen_result = true;
            return Ok(Some(StackCommand::Push(Box::new(ResultScreen::new(
                result,
                self.delivered_amount,
                self.target_amount,
            )))));
        }

        if self.seen_result {
            return Ok(Some(StackCommand::Pop));
        }
        Ok(None)
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context) -> GameResult {
        // TODO: Implement interpolation (e.g. bridge the 4 lane positions into a smooth animation) e.g. using previous FlowViews

        let Some(flow_view) = &self.flow_view else {
            // in theory cannot trigger since simulation sends the initial state right away
            return Ok(());
        };

        for lane in &flow_view.lanes {
            for (slot, item) in lane.slots.iter().enumerate() {
                let Some(item) = *item else {
                    continue;
                };

                let position = lane.positions[slot / 4];
                let Some(&direction) = self.belt_directions.get(&position) else {
                    // this should not be possible, since every lane from the flowview must correspond to a lane in the blueprint
                    continue;
                };

                let center = slot_center(position, direction, slot % 4);
                draw_item(ctx, canvas, item, center)?;
            }
        }

        for machine in &flow_view.machines {
            if self.machine_positions.contains(&machine.position) && machine.progress > 0 {
                draw_progress_bar(ctx, canvas, machine.progress, machine.position)?;
            }
        }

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
                            // Seven equally wide buttons with the same gap between them and at both
                            // edges
                            let button_width = 100.0;
                            let gap = ((ui.available_width() - 7.0 * button_width) / 8.0).max(0.0);
                            ui.spacing_mut().item_spacing.x = gap;
                            ui.add_space(0.0);

                            // TODO: Fast-forward shouldn't be able to be undone, so disable other speed buttons if pressed
                            ui.add_enabled_ui(interactive, |ui| {
                                for (label, speed) in [
                                    ("Pause", Speed::Paused),
                                    ("0.5x", Speed::Half),
                                    ("1x", Speed::Realtime),
                                    ("2x", Speed::Double),
                                    ("4x", Speed::Quadruple),
                                    ("Fast-forward", Speed::Unlimited),
                                ] {
                                    let button =
                                        egui::Button::new(label).selected(self.speed == speed);
                                    if ui.add_sized([button_width, 50.0], button).clicked() {
                                        self.speed = speed;
                                        self.simulation.set_speed(speed);
                                    }
                                }
                            });

                            if ui
                                .add_sized([button_width, 50.0], egui::Button::new("Stop"))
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

    #[allow(unused_variables)]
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
                        .stroke(egui::Stroke::new(
                            1.5_f32,
                            egui::Color32::from_rgb(75, 85, 105),
                        ))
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

pub struct ResultScreen {
    result: SimulationResult,
    delivered_amount: u32,
    target_amount: u16,
}

impl ResultScreen {
    pub fn new(result: SimulationResult, delivered_amount: u32, target_amount: u16) -> Self {
        Self {
            result,
            delivered_amount,
            target_amount,
        }
    }
}

#[allow(unused_variables)]
impl Screen for ResultScreen {
    fn update(&mut self, _ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        Ok(None)
    }

    fn draw(&mut self, _canvas: &mut graphics::Canvas, _ctx: &mut Context) -> GameResult {
        Ok(())
    }

    fn draw_below(&self) -> bool {
        true
    }

    fn ui(&mut self, ctx: &egui::Context, interactive: bool) -> Option<StackCommand> {
        let mut command = None;

        egui::Area::new(egui::Id::new("result_overlay"))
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
                        .stroke(egui::Stroke::new(
                            1.5_f32,
                            egui::Color32::from_rgb(75, 85, 105),
                        ))
                        .inner_margin(egui::Margin::same(30.0))
                        .show(ui, |ui| {
                            ui.set_width(350.0);

                            ui.vertical_centered(|ui| {
                                ui.add_space(40.0);

                                let (title, color) = if self.result.success {
                                    ("Level Won", egui::Color32::WHITE)
                                } else {
                                    ("Level Lost", egui::Color32::RED)
                                };

                                ui.heading(egui::RichText::new(title).size(40.0).color(color));

                                ui.add_space(15.0);

                                ui.label(
                                    egui::RichText::new(format!(
                                        "Delivered Amount: {} / {}",
                                        self.delivered_amount, self.target_amount
                                    ))
                                    .color(egui::Color32::WHITE),
                                );

                                ui.add_space(40.0);

                                if ui
                                    .add_sized([200.0, 50.0], egui::Button::new("Retry"))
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
                            });
                        });
                });
            });

        command
    }
}
