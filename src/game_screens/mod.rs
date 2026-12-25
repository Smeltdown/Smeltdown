pub mod build_phase;
pub mod main_menu;
pub mod pause_menu;
pub mod recipe_menu;
pub mod result_menu;
pub mod run_phase;
pub mod stack_commands;

use ggez::graphics::{self};

use ggez::input::keyboard::KeyCode;
use ggez::input::mouse::MouseButton;
use ggez::{Context, GameResult};

use std::collections::HashMap;
use std::collections::HashSet;

use crate::buildings::Building;
use crate::buildings::belt::BeltConfig;
use crate::buildings::miner::MinerConfig;
use crate::game_screens::build_phase::BtnAction;
use crate::game_screens::pause_menu::PauseScreen;
use crate::game_screens::result_menu::ResultScreen;
use crate::game_screens::stack_commands::StackCommand;
use crate::generator;
use crate::items::ore::Ore::Iron;
use crate::map::blueprint::Blueprint;
use crate::map::difficulty::Difficulty;
use crate::map::grid::{Direction, Position};
use crate::map::level::Level;
use crate::render::TILE_SIZE;
use crate::render::buildings::{draw_building, draw_item, draw_progress_bar, slot_center};
use crate::render::map::{draw_grid, draw_map};
use crate::simulation::{
    FlowView, SimulationEvent, SimulationHandle, SimulationResult, Speed, simulate,
};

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
