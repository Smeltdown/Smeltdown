use crate::map::blueprint::Blueprint;
use crate::simulation::flowgraph::FlowGraph;

pub mod flowgraph;

impl FlowGraph {
    pub fn compile(blueprint: &Blueprint) -> FlowGraph;
    pub fn tick(&mut self);
    /*
    Update order should be Downstream first. So in a lane of A -> B -> C, C should be updated first, then B, then A.
    or do it Uptream and name them in reverse C -> B -> A. then the first NodeId gets updated first.
    Move Belts before Miners. Will leave one empty belt movement at the start.
    */
    pub fn delivered_items(&self) -> u16;
}

pub fn simulate(flow_graph: &mut FlowGraph, target: u16) {
    while flow_graph.delivered_items() < target {
        flow_graph.tick();
    }
}
