use crate::items::{Item, ore::Ore};

const TILE_LENGTH: u16 = 100; //should be moved to map and called Edge now is TileCount * TileLength
const LANE_SPEED: u16 = 5;
const LANE_MIN_GAP: u16 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EdgeId(pub u16);

pub struct FlowGraph {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
    delivered_items: u16, //Can be moved may need u32 to avoid overflow
}

pub struct Edge {
    end: EdgeEnd,
    length: u16, // If we need more then 655 in one chain either change to u32 or change TILE_LENGTH
    items: Vec<EdgeItem>,
}

pub enum Node {
    Miner {
        ore: Ore,
        interval_ticks: u16,
        progress_ticks: u16,
        output: Option<OutputPort>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeEnd {
    Delivery,
    Blocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EdgeItem {
    item: Item,
    position_on_edge: u16,
}

pub struct OutputPort {
    target: EdgeId,
    drop_position: u16, // where the machine drops the item on the Edge.
    item: Item,
    amount: u8,
    buffer_capacity: u8,
    buffered: u8,
}

impl OutputPort {
    pub fn new(target: EdgeId, drop_position: u16, item: Item, amount: u8) -> Self {
        Self {
            target,
            drop_position,
            item,
            amount,
            buffer_capacity: 2 * amount,
            buffered: 0,
        }
    }
}
