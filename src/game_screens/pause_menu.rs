use ggez::graphics::{self};
use ggez::input::keyboard::KeyCode;
use ggez::{Context, GameResult};

use super::Screen;
use super::main_menu::MainMenuScreen;
use super::stack_commands::StackCommand;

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
