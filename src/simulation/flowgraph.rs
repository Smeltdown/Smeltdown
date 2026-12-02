use crate::items::{Item, ore::Ore};

pub struct NodeId(pub u16);

pub struct FlowGraph {
    nodes: Vec<Node>,
}

pub enum Node {
    Belt {
        length: u16,
        speed: u16,
        min_gap: u16,
        next: Option<NodeId>,
    },
    Miner {
        ore: Ore,
        interval_ticks: u16,
        output: Option<OutputPort>,
    },
    Delivery,
}

pub struct OutputPort {
    target: NodeId,
    item: Item,
    amount: u8,
    buffer_capacity: u8,
}
