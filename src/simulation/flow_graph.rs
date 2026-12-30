use crate::items::Item;
use crate::map::grid::{Position, Side};

pub struct FlowGraph {
    pub(super) machines: Vec<Machine>,
    pub(super) lanes: Vec<Lane>,
    /// Lane indeces in the order they are ticked, target lanes first
    pub(super) lane_order: Vec<usize>,
}

/// Every machine has an input and an output side.
/// A side the machine doesn't use or that isn't connected to a lane is `None`.
/// E.g. a `Miner` has no input source.
#[readonly::make]
pub struct Machine {
    /// Top-left tile of the building it was made from. Only read when creating a `FlowView`.
    pub position: Position,
    /// How long it takes the machine to produce output
    pub production_ticks: u16,
    /// Pointer to the one lane slot this machine outputs onto (near_side, no fallback onto the other lane)
    pub output_target: Option<LaneSlot>,
    pub output_item: Option<OutputItem>,
    pub input_items: Option<Vec<InputItem>>,
    /// Pointer to lane slots from which this machine may pick up items
    pub input_sources: Option<Vec<LaneSlot>>,
}

/// The fields of a `Machine`. Fields that are left out stay `None`.
#[derive(Default)]
pub struct MachineParts {
    pub position: Position,
    pub production_ticks: u16,
    pub output_target: Option<LaneSlot>,
    pub output_item: Option<OutputItem>,
    pub input_items: Option<Vec<InputItem>>,
    pub input_sources: Option<Vec<LaneSlot>>,
}

impl Machine {
    /// Fails unless the input fields (items and source) are both set or both unset, the same
    /// holds for the output fields (item and target), at least one side is set, and
    /// `production_ticks` and every `buffer_size` are not 0.
    pub fn new(parts: MachineParts) -> Result<Self, String> {
        if parts.input_items.is_some() != parts.input_sources.is_some() {
            return Err("input items and input sources must be set together".to_string());
        }
        if parts.output_item.is_some() != parts.output_target.is_some() {
            return Err("output item and output target must be set together".to_string());
        }
        if parts.input_items.is_none() && parts.output_item.is_none() {
            return Err("machine has neither an input nor an output".to_string());
        }
        if parts
            .input_sources
            .as_ref()
            .is_some_and(|slots| slots.is_empty())
        {
            return Err("input sources cannot be empty".to_string());
        }
        if parts.production_ticks == 0 {
            return Err("production_ticks cannot be 0".to_string());
        }
        if parts
            .input_items
            .iter()
            .flatten()
            .any(|i| i.buffer_size == 0)
            || parts.output_item.iter().any(|o| o.buffer_size == 0)
        {
            return Err("buffer_size cannot be 0".to_string());
        }
        Ok(Self {
            position: parts.position,
            production_ticks: parts.production_ticks,
            output_target: parts.output_target,
            output_item: parts.output_item,
            input_items: parts.input_items,
            input_sources: parts.input_sources,
        })
    }
}

/// Which items an input accepts
#[derive(Debug)]
pub enum ItemFilter {
    /// E.g. a delivery point
    Any,
    Only(Item),
}

pub struct InputItem {
    pub item: ItemFilter,
    pub required_amount: u8,
    pub buffer_size: u8,
}

pub struct OutputItem {
    pub item: Item,
    pub produced_amount: u8,
    pub buffer_size: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct LaneId(pub u16);

/// One side of a belt chain, both sides share the same position
pub struct Lane {
    pub length: u16,
    /// Position of each belt tile on this lane in travel order. Slot `s` is on `positions[s / 4]`.
    /// Only read when creating a `FlowView`.
    pub positions: Vec<Position>,
    pub side: Side,
    /// Slot that recives the item leving this lane, 'None' if the lane ends
    pub feeds_into: Option<LaneSlot>,
}

#[derive(Clone, Copy)]
pub struct LaneSlot {
    /// LaneId is assigned by the synthesize function so LaneState knows which lane to use.
    pub lane: LaneId,
    pub slot_on_lane: u16,
}

/// Prints a FlowGraph to cli
pub fn print_flow_graph(flow_graph: &FlowGraph) {
    // "lane 0 slot 4", or "-" if the machine isn't connected to a lane
    let slot_text = |slot: &Option<LaneSlot>| match slot {
        Some(slot) => format!("lane {} slot {}", slot.lane.0, slot.slot_on_lane),
        None => "-".to_string(),
    };
    let sources_text = |slots: &Option<Vec<LaneSlot>>| match slots {
        Some(slots) => slots
            .iter()
            .map(|slot| format!("lane {} slot {}", slot.lane.0, slot.slot_on_lane))
            .collect::<Vec<_>>()
            .join(", "),
        None => "-".to_string(),
    };

    println!("{:─^40}", " Flow graph ");
    println!("lanes: {}", flow_graph.lanes.len());
    for (id, lane) in flow_graph.lanes.iter().enumerate() {
        println!("  lane {id}({:?}): {} slots", lane.side, lane.length);
    }

    println!("machines: {}", flow_graph.machines.len());
    for (id, machine) in flow_graph.machines.iter().enumerate() {
        // "-" if the machine has no input or output items
        let input_items = match &machine.input_items {
            Some(items) => items
                .iter()
                .map(|i| format!("{} {:?}", i.required_amount, i.item))
                .collect::<Vec<_>>()
                .join("; "),
            None => "-".to_string(),
        };
        let output_item = match &machine.output_item {
            Some(o) => format!("{} {:?}", o.produced_amount, o.item),
            None => "-".to_string(),
        };
        // " (buffer 2, 3)", or nothing if there are no items
        let buffer_text = |sizes: Vec<String>| match sizes.is_empty() {
            true => String::new(),
            false => format!(" (buffer {})", sizes.join(", ")),
        };
        let input_buffer = buffer_text(
            machine
                .input_items
                .iter()
                .flatten()
                .map(|i| i.buffer_size.to_string())
                .collect(),
        );
        let output_buffer = buffer_text(
            machine
                .output_item
                .iter()
                .map(|o| o.buffer_size.to_string())
                .collect(),
        );

        println!("  machine {id}: {} ticks", machine.production_ticks);
        println!(
            "    inputs{input_buffer}: {input_items} <- {}",
            sources_text(&machine.input_sources)
        );
        println!(
            "    output{output_buffer}: {output_item} -> {}",
            slot_text(&machine.output_target)
        );
    }
    println!("{:─^40}", "");
}
