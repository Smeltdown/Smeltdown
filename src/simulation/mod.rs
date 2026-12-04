use crate::map::blueprint::Blueprint;
use crate::simulation::flowgraph::FlowGraph;

pub mod flowgraph;

impl FlowGraph {
    pub fn compile(blueprint: &Blueprint) -> FlowGraph {
        todo!()
    }
    pub fn tick(&mut self) {}
    pub fn delivered_items(&self) -> u16 {
        todo!()
    }
}

pub fn simulate(flow_graph: &mut FlowGraph, target: u16) {
    while flow_graph.delivered_items() < target {
        flow_graph.tick();
    }
}
