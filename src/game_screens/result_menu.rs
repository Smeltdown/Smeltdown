use ggez::graphics::{self};
use ggez::input::keyboard::KeyCode;
use ggez::{Context, GameResult};

use crate::simulation::SimulationResult;

use super::Screen;
use super::main_menu::MainMenuScreen;
use super::stack_commands::StackCommand;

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
