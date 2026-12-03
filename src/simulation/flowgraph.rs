use crate::items::{Item, ore::Ore};

pub struct NodeId(pub u16);

pub struct FlowGraph {
    nodes: Vec<Node>,
    delivered_items: u16, //Können wir später noch auslagern
}

pub enum Node {
    Lane {
        length: u16,
        speed: u16,
        min_gap: u16,
        next: LaneNext,
        items: Vec<LaneItem>,
    },
    Miner {
        ore: Ore,
        interval_ticks: u16,
        progress_ticks: u16,
        output: Option<OutputPort>,
    },
}

pub enum LaneNext {
    Lane(NodeId),
    Delivery,
    Blocked,
}

pub struct LaneItem {
    item: Item,
    position_on_lane: u16,
}

pub struct OutputPort {
    target: NodeId,
    item: Item,
    amount: u8,
    buffer_capacity: u8,
}
