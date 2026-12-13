use crate::items::Item;

pub struct FlowGraph {
    pub(super) machines: Vec<Machine>,
    pub(super) belts: Vec<Belt>,
}

// DeliveryPoint counts as a machine
/// Every machine has an input and an output side.
/// A side the machine doesn't use or that isn't connected to a belt is `None`.
/// E.g. a `Miner` has no input source.
#[readonly::make]
pub struct Machine {
    /// How long it takes the machine to produce Output
    pub production_ticks: u16,
    /// Pointer to belt slot onto which this machine outputs items
    pub output_target: Option<BeltSlot>,
    pub output_item: Option<OutputItem>,
    pub input_items: Option<Vec<InputItem>>,
    /// Pointer to belt slot from which this machine picks up items
    pub input_source: Option<BeltSlot>,
}

/// The fields of a `Machine`. Fields that are left out stay `None`.
#[derive(Default)]
pub struct MachineParts {
    pub production_ticks: u16,
    pub output_target: Option<BeltSlot>,
    pub output_item: Option<OutputItem>,
    pub input_items: Option<Vec<InputItem>>,
    pub input_source: Option<BeltSlot>,
}

impl Machine {
    /// Fails unless the input fields (items and source) are both set or both unset, the same
    /// holds for the output fields (item and target), and at least one side is set.
    pub fn new(parts: MachineParts) -> Result<Self, String> {
        if parts.input_items.is_some() != parts.input_source.is_some() {
            return Err("input items and input source must be set together".to_string());
        }
        if parts.output_item.is_some() != parts.output_target.is_some() {
            return Err("output item and output target must be set together".to_string());
        }
        if parts.input_items.is_none() && parts.output_item.is_none() {
            return Err("machine has neither an input nor an output".to_string());
        }
        Ok(Self {
            production_ticks: parts.production_ticks,
            output_target: parts.output_target,
            output_item: parts.output_item,
            input_items: parts.input_items,
            input_source: parts.input_source,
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
pub struct BeltId(pub u16);

pub struct Belt {
    pub length: u16,
}

// A single belt tile has 4 slots, the items move 1 slot per tick
#[derive(Clone, Copy)]
pub struct BeltSlot {
    /// BeltId is asigned by the synthesize function so that BeltState knows on which belt/lane it has to put the item
    pub belt: BeltId,
    pub slot_on_belt: u16,
}

/// Prints a FlowGraph into cli
pub fn print_flow_graph(flow_graph: &FlowGraph) {
    // "belt 0 slot 4", or "-" if the machine isn't connected to a belt
    let slot_text = |slot: &Option<BeltSlot>| match slot {
        Some(slot) => format!("belt {} slot {}", slot.belt.0, slot.slot_on_belt),
        None => "-".to_string(),
    };

    println!("{:─^40}", " Flow graph ");
    println!("belts: {}", flow_graph.belts.len());
    for (id, belt) in flow_graph.belts.iter().enumerate() {
        println!("  belt {id}: {} slots", belt.length);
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
            slot_text(&machine.input_source)
        );
        println!(
            "    output{output_buffer}: {output_item} -> {}",
            slot_text(&machine.output_target)
        );
    }
    println!("{:─^40}", "");
}
