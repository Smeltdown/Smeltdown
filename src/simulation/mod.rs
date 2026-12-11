use crate::items::Item;
use crate::map::level::Level;
use crate::simulation::flow_state::FlowState;

mod flow_graph;
mod flow_state;
mod ticks;

mod synthesize;

pub use flow_graph::{FlowGraph, print_flow_graph};
pub use synthesize::synthesize;
use ticks::tick;

/// Starts the tick simulation. Should run in a separate thread
pub fn simulate(level: Level, flow_graph: FlowGraph) -> Result {
    const DEBUG_TICKS: u32 = 600;

    let mut state = FlowState::new(&flow_graph);
    let mut delivered: Vec<Item> = Vec::new();
    let mut target_count: u32 = 0;
    let mut all_count: u32 = 0;

    for tick_number in 0..DEBUG_TICKS {
        delivered.clear();
        tick(&flow_graph, &mut state, &mut delivered);
        target_count += delivered
            .iter()
            .filter(|item| **item == level.target_item)
            .count() as u32;
        all_count += delivered.len() as u32;
        println!("tick {tick_number}: {:?}", state.lanes[0].lane_slots)
    }

    println!(
        "{DEBUG_TICKS} ticks, {all_count} items delivered, {target_count} x {:?} ",
        level.target_item
    );

    Result { result: false }
}

/// Returns the result of the simulation
pub struct Result {
    /// Whether the factory reached the target rate of the Level successfully
    pub result: bool,
}
