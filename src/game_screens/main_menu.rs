use ggez::graphics::{self};
use ggez::input::keyboard::KeyCode;
use ggez::{Context, GameResult};

use super::Screen;
use super::build_phase::BuildphaseScreen;
use super::stack_commands::StackCommand;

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
