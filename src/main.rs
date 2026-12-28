mod buildings;
mod game;
mod generator;
mod items;
mod map;
mod navigation;
mod render;
mod screens;
mod simulation;

use crate::game::Game;
use ggez::{ContextBuilder, conf, event};

fn main() {
    let level = generator::generate_level("test", map::difficulty::Difficulty::Easy);
    generator::print_map(&level.map);

    let mut blueprint = map::blueprint::Blueprint::new(level.map.clone());
    blueprint.buildings = level.reference_solution.clone();
    generator::print_blueprint(&blueprint);

    let window_setup = conf::WindowSetup::default().title("Smeltdown");

    let (mut ctx, event_loop) = ContextBuilder::new("Smeltdown", "Smeltdown")
        .window_setup(window_setup)
        .build()
        .expect("failed build");

    let game = Game::new(&mut ctx, level).expect("failed gamestate");

    event::run(ctx, event_loop, game);
}
