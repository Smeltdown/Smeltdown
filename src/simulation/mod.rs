use crate::map::blueprint::Blueprint;
use crate::map::level::Level;
use crate::simulation::flowgraph::FlowGraph;

pub mod flowgraph;

// TILE_LENGTH: u16 = 4; //should be moved to map and called Edge now is TileCount * TileLength
// LANE_SPEED: u16 = 1;

pub fn synthesize(blueprint: &Blueprint) -> FlowGraph {
    todo!()
}

pub fn simulate(level: Level, flow_graph: FlowGraph) -> Result {
    todo!()
}

pub struct Result {
    result: bool,
}
