use crate::items::Item;
use crate::simulation::flow_graph::{ItemFilter, Machine};
use crate::simulation::flow_state::{LaneState, MachineState};

/// Machine tick goes through 4 steps per machine
///
/// For more details on the steps see the helper functions below
///
/// Order (pick up items -> start production -> produce -> output items onto lane)
pub(super) fn tick_machine(
    machine: &Machine,
    state: &mut MachineState,
    lanes: &mut [LaneState],
    delivered: &mut Vec<Item>,
) {
    pick_from_lane(machine, state, lanes, delivered);
    start_production(machine, state);
    produce(machine, state);
    output_to_lane(machine, state, lanes);
}

/// Picks up one item from the lane and puts it into input_buffer
/// if the machine is a delivery point -> adds the item to delivered items
fn pick_from_lane(
    machine: &Machine,
    state: &mut MachineState,
    lane_state: &mut [LaneState],
    delivered: &mut Vec<Item>,
) {
    // If machine has no input skip this function
    let (Some(sources), Some(inputs)) = (
        machine.input_sources.as_deref(),
        machine.input_items.as_deref(),
    ) else {
        return;
    };
    // if every Input buffer is full we don't need to pick up any items
    if inputs
        .iter()
        .zip(state.input_buffer.iter())
        .all(|(input, buffer)| buffer.stored_amount >= input.buffer_size)
    {
        return;
    }

    // Delivery point (no output-machine): at most one item per lane
    if machine.output_item.is_none() {
        let mut last_taken = None;
        for source in sources {
            if last_taken == Some(source.lane) {
                continue;
            }
            let slot =
                &mut lane_state[source.lane.0 as usize].lane_slots[source.slot_on_lane as usize];
            if let Some(item) = slot.take() {
                delivered.push(item);
                last_taken = Some(source.lane);
            }
        }
        return;
    }
    // Every other machine: one item per tick into a fitting input buffer
    for source in sources {
        let slot = &mut lane_state[source.lane.0 as usize].lane_slots[source.slot_on_lane as usize];

        // if the slot is empty try the next lane
        let Some(item) = *slot else {
            continue;
        };

        // if it's a wrong item try next lane and if the buffer is full try next input else it picks up the item
        let Some(index) =
            inputs
                .iter()
                .zip(state.input_buffer.iter())
                .position(|(input, buffer)| {
                    let accepts = match input.item {
                        ItemFilter::Any => true,
                        ItemFilter::Only(wanted) => wanted == item,
                    };
                    accepts && buffer.stored_amount < input.buffer_size
                })
        else {
            continue;
        };

        state.input_buffer[index].stored_amount += 1;
        *slot = None;
        return;
    }
}

/// Start a new production if all ingredients are present and there is still room in the output_buffer.
fn start_production(machine: &Machine, state: &mut MachineState) {
    if state.remaining_production_ticks != 0 {
        return;
    }

    let inputs = machine.input_items.as_deref().unwrap_or(&[]);

    // Checks if every item needed for the recipe is there
    let has_all_ingredients = inputs
        .iter()
        .zip(state.input_buffer.iter())
        .all(|(input_item, buffer)| buffer.stored_amount >= input_item.required_amount);
    // checks if the stored_amount + the produced_amount fits into buffer_size
    let has_room = match &machine.output_item {
        Some(output) => {
            state.output_buffer.stored_amount + output.produced_amount <= output.buffer_size
        }
        None => true,
    };

    if !(has_all_ingredients && has_room) {
        return;
    }

    // Consumes the items needed for one craft
    for (input_item, buffer) in inputs.iter().zip(state.input_buffer.iter_mut()) {
        buffer.stored_amount -= input_item.required_amount;
    }

    state.remaining_production_ticks = machine.production_ticks;
}

/// Continues an ongoing production, if finished move item to output_buffer
fn produce(machine: &Machine, state: &mut MachineState) {
    // 0 means that the machine is currently idle
    if state.remaining_production_ticks == 0 {
        return;
    }

    // Can't underflow because the early return makes sure the counter is at least 1
    state.remaining_production_ticks -= 1;

    if state.remaining_production_ticks == 0
        && let Some(output) = &machine.output_item
    {
        // Can't overflow because production can only start when there is enough room in the buffer
        state.output_buffer.stored_amount += output.produced_amount;
    }
}

/// Moves one item from output_buffer to lane_slots if the slot is free
fn output_to_lane(machine: &Machine, state: &mut MachineState, lane_state: &mut [LaneState]) {
    if state.output_buffer.stored_amount == 0 {
        return;
    }

    // If the machine has no output side, skip this function
    let (Some(target), Some(output)) = (machine.output_target, &machine.output_item) else {
        return;
    };

    let slot = &mut lane_state[target.lane.0 as usize].lane_slots[target.slot_on_lane as usize];

    if slot.is_none() {
        *slot = Some(output.item);
        state.output_buffer.stored_amount -= 1;
    }
}
