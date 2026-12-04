use crate::map::blueprint::Blueprint;
use crate::map::level::Level;

mod flow_graph;
mod flow_state;
pub use flow_graph::FlowGraph;

// TILE_LENGTH: u16 = 4; //should be moved to map and called Edge now is TileCount * TileLength
// LANE_SPEED: u16 = 1;

/// Compiles a Blueprint down to a FlowGraph
pub fn synthesize(blueprint: &Blueprint) -> FlowGraph {
    todo!()
}

/// Starts the tick simulation. Should run in a separate thread
pub fn simulate(level: Level, flow_graph: FlowGraph) -> Result {
    todo!()
}

/// Returns the result of the simulation
pub struct Result {
    /// Whether the factory reached the target rate of the Level successfully
    pub result: bool,
}
