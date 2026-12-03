use crate::items::{Item, ore::Ore};

const LANE_LENGTH: u16 = 100;
const LANE_SPEED: u16 = 5;
const LANE_MIN_GAP: u16 = 20;

pub struct NodeId(pub u16);

pub struct FlowGraph {
    nodes: Vec<Node>,
    delivered_items: u16, //Can be moved may need u32 to avoid overflow
}

pub enum Node {
    Lane {
        length: u16,  //may need u32
        speed: u16,   //may need u32
        min_gap: u16, //may need u32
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
    buffered: u8,
}

impl OutputPort {
    pub fn new(target: NodeId, item: Item, amount: u8) -> Self {
        Self {
            target,
            item,
            amount,
            buffer_capacity: 2 * amount,
            buffered: 0,
        }
    }
}
