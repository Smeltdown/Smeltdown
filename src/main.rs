mod buildings;
mod generator;
mod items;
mod map;
mod run_state;
mod simulation;

fn main() {
    let level = generator::generate_level("test", map::difficulty::Difficulty::Easy);
    generator::print_level(&level);
}
