use ggez::graphics;
use ggez::input::keyboard::KeyCode;
use ggez::{Context, GameResult};

use std::collections::HashMap;
use std::collections::HashSet;

use crate::buildings::BuildingKind;
use crate::map::blueprint::Blueprint;
use crate::map::grid::{Direction, Position, Side};
use crate::map::level::Level;
use crate::navigation::screen::Screen;
use crate::navigation::screen_stack::StackCommand;
use crate::render::buildings::draw_progress_bar;
use crate::render::items::{BeltPath, draw_item, lane_paths, slot_center};
use crate::simulation::{
    FlowView, SimulationEvent, SimulationHandle, SimulationResult, Speed, simulate,
};

use super::pause::PauseScreen;
use super::result::ResultScreen;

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

    lane_paths: Vec<Vec<BeltPath>>,
}

impl RunScreen {
    pub fn new(level: Level, blueprint: Blueprint) -> Self {
        let belt_directions: HashMap<Position, Direction> = blueprint
            .buildings
            .iter()
            .filter(|building| building.kind == BuildingKind::Belt)
            .map(|building| (building.position, building.direction))
            .collect();

        let machine_positions: HashSet<Position> = blueprint
            .buildings
            .iter()
            .filter(|building| building.kind != BuildingKind::Belt)
            .map(|building| building.position)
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
            lane_paths: Vec::new(),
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
                    if self.lane_paths.is_empty() {
                        self.lane_paths = flow_view
                            .lanes
                            .iter()
                            .map(|lane| lane_paths(&lane.positions, &self.belt_directions))
                            .collect();
                    }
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

        for (lane_idx, lane) in flow_view.lanes.iter().enumerate() {
            let side = if lane_idx % 2 == 0 {
                Side::Left
            } else {
                Side::Right
            };

            for (slot, item) in lane.slots.iter().enumerate() {
                let Some(item) = *item else {
                    continue;
                };

                let position = lane.positions[slot / 4];
                let Some(&direction) = self.belt_directions.get(&position) else {
                    // this should not be possible, since every lane from the flowview must correspond to a lane in the blueprint
                    continue;
                };

                let center = slot_center(
                    position,
                    direction,
                    slot % 4,
                    side,
                    self.lane_paths[lane_idx][slot / 4],
                );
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
