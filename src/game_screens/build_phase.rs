use ggez::graphics::{self};
use ggez::input::keyboard::KeyCode;
use ggez::input::mouse::MouseButton;
use ggez::{Context, GameResult};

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
use crate::render::buildings::draw_building;
use crate::render::map::{draw_grid, draw_map};

use super::Screen;
use super::pause_menu::PauseScreen;
use super::run_phase::RunScreen;
use super::stack_commands::StackCommand;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BtnAction {
    OpenRecipeMenu,
    BuildBelt,
    BuildMiner,
    Run,
    NoAct,
}

pub struct BuildphaseScreen {
    
    selected_action: BtnAction,
    over_toolbar: bool,
    
    direction: Direction,
    show_grid: bool,
}

impl BuildphaseScreen {
    pub fn new() -> Self {
        

        Self {

            selected_action: BtnAction::NoAct,
            over_toolbar: false,
            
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
        

        
            && !self.over_toolbar
        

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
                    
                        direction: self.direction,
                    
                    
                }
            }

            BtnAction::BuildMiner => {
                if ctx.mouse.button_just_pressed(MouseButton::Left) && !self.over_toolbar {
                    
                        direction: self.direction,
                        
                        production_ticks: 60,
                    
                    
                }
            }

            BtnAction::Run => {
                
                    self.blueprint.clone(),
                
            }

            BtnAction::NoAct => {}
        }
        Ok(None)
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context) -> GameResult {
        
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
