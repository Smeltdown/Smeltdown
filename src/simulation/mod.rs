use crate::items::Item;
use crate::map::blueprint::Blueprint;
use crate::map::level::Level;
use crate::simulation::flow_state::FlowState;

mod flow_graph;
mod flow_state;
mod flow_view;
mod ticks;

mod synthesize;

use flow_graph::print_flow_graph;
use flow_view::{FlowView, print_flow_view};
use synthesize::synthesize;
use ticks::tick;

// MAX_TICKS is Minutes * seconds * ticks_per_second
const MAX_TICKS: u32 = 10 * 60 * 60;

/// Starts the tick simulation. Should run in a separate thread
pub fn simulate(level: Level, blueprint: &Blueprint) -> Result {
    let flow_graph = synthesize(blueprint);
    print_flow_graph(&flow_graph);
    let mut state = FlowState::new(&flow_graph);

    let mut delivered: Vec<Item> = Vec::new();

    //v.0.0.1 only
    let mut total_delivered: u32 = 0;

    for tick_number in 0..MAX_TICKS {
        delivered.clear();
        tick(&flow_graph, &mut state, &mut delivered);
        // flow_state::print_flow_state(&state, tick_number);
        print_flow_view(&FlowView::new(&flow_graph, &state), tick_number);
        total_delivered += delivered.len() as u32;
        // Simplification for v.0.0.1 only
        if total_delivered >= level.target_per_minute as u32 {
            return Result { result: true };
        }
    }

    Result { result: false }
}

/// Returns the result of the simulation
pub struct Result {
    /// Whether the factory reached the target rate of the Level successfully
    pub result: bool,
}
