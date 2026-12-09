use crate::map::level::Level;

mod flow_graph;
mod flow_state;
mod ticks;

mod synthesize;

pub use flow_graph::{FlowGraph, print_flow_graph};
pub use synthesize::synthesize;

/// Starts the tick simulation. Should run in a separate thread
pub fn simulate(level: Level, flow_graph: FlowGraph) -> Result {
    todo!()
}

/// Returns the result of the simulation
pub struct Result {
    /// Whether the factory reached the target rate of the Level successfully
    pub result: bool,
}
