use ggez::graphics;
use ggez::input::keyboard::KeyCode;
use ggez::input::mouse::MouseButton;
use ggez::{Context, GameResult};

use crate::buildings::Building;
use crate::generator;
use crate::map::blueprint::Blueprint;
use crate::map::difficulty::Difficulty;
use crate::map::grid::{Direction, Position};
use crate::map::level::Level;
use crate::navigation::screen::Screen;
use crate::navigation::screen_stack::StackCommand;
use crate::render::TILE_SIZE;
use crate::render::buildings::draw_building;
use crate::render::map::{draw_grid, draw_map};

use std::mem::replace;

use super::pause::PauseScreen;
use super::run::RunScreen;

const MAX_UNDO: usize = 30;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BtnAction {
    OpenRecipeMenu,
    BuildBelt,
    BuildMiner,
    Run,
    NoAct,
}

pub struct BuildScreen {
    level: Level,
    selected_action: BtnAction,
    over_toolbar: bool,
    blueprint: Blueprint,
    direction: Direction,
    show_grid: bool,
    /// Earlier states of blueprint.buildings, newest last
    undo_stack: Vec<Vec<Building>>,
    /// States that were undone, newest last. Cleared by every new change.
    redo_stack: Vec<Vec<Building>>,
}

impl BuildScreen {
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
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    /// Places a building and records the previous state for undo
    fn place(&mut self, building: Building) -> Result<(), String> {
        let before = self.blueprint.buildings.clone();
        self.blueprint.add_building(building)?;
        self.record(before);
        Ok(())
    }

    /// Removes the building at pos and records the previous state for undo
    fn remove(&mut self, pos: Position) -> Result<(), String> {
        let before = self.blueprint.buildings.clone();
        self.blueprint.remove_building(pos)?;
        self.record(before);
        Ok(())
    }

    /// Pushes `before` onto the undo stack (max. 30 entries) and clears the redo stack
    fn record(&mut self, before: Vec<Building>) {
        self.undo_stack.push(before);
        if self.undo_stack.len() > MAX_UNDO {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    fn undo(&mut self) {
        if let Some(previous) = self.undo_stack.pop() {
            let current = replace(&mut self.blueprint.buildings, previous);
            self.redo_stack.push(current);
        }
    }

    fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            let current = replace(&mut self.blueprint.buildings, next);
            self.undo_stack.push(current);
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
                            ui.add_space(10.0);
                            ui.add_enabled_ui(interactive, |ui| {
                                ui.add_enabled_ui(!self.undo_stack.is_empty(), |ui| {
                                    if ui
                                        .add_sized([30.0, 50.0], egui::Button::new("<-"))
                                        .clicked()
                                    {
                                        self.undo();
                                    }
                                });
                                ui.add_space(2.0);
                                ui.add_enabled_ui(!self.redo_stack.is_empty(), |ui| {
                                    if ui
                                        .add_sized([30.0, 50.0], egui::Button::new("->"))
                                        .clicked()
                                    {
                                        self.redo();
                                    }
                                });
                                ui.add_space(3.0);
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

impl Screen for BuildScreen {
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
            && let Err(error) = self.remove(pos)
        {
            println!("Couldn't remove building: {}", error)
        }

        if ctx.keyboard.is_key_just_pressed(KeyCode::T) {
            self.show_grid = !self.show_grid;
        }

        if ctx.keyboard.is_key_just_pressed(KeyCode::R) {
            self.direction = Direction::rotate_cw(self.direction);
        }

        if ctx.keyboard.is_key_just_pressed(KeyCode::Z) {
            self.undo();
        }

        if ctx.keyboard.is_key_just_pressed(KeyCode::Y) {
            self.redo();
        }

        match self.selected_action {
            BtnAction::OpenRecipeMenu => return Ok(None),

            BtnAction::BuildBelt => {
                if ctx.mouse.button_just_pressed(MouseButton::Left) && !self.over_toolbar {
                    let building = Building::belt(pos, self.direction);
                    if let Err(error) = self.place(building) {
                        println!("Couldn't place belt: {}", error);
                    }
                }
            }

            BtnAction::BuildMiner => {
                if ctx.mouse.button_just_pressed(MouseButton::Left) && !self.over_toolbar {
                    let tiles = self.blueprint.map.tiles_at(
                        pos,
                        Building::MINER_SIZE,
                        Building::MINER_SIZE,
                    );
                    let miner = Building::miner(pos, self.direction, &tiles);
                    if let Err(error) = miner.and_then(|building| self.place(building)) {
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
