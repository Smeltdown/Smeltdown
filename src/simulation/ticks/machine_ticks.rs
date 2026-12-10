use crate::items::Item;
use crate::simulation::flow_graph::{ItemFilter, Machine};
use crate::simulation::flow_state::{LaneState, MachineState};

pub fn machine_tick(
    machine: &Machine,
    state: &mut MachineState,
    lanes: &mut [LaneState],
    delivered: &mut Vec<Item>,
) {
    produce(machine, state);
    start_production(machine, state);
    output_to_lane(machine, state, lanes);
    pick_from_lane(machine, state, lanes, delivered);
}

/// Continuous an ongoing Production
fn produce(machine: &Machine, state: &mut MachineState) {
    if state.production_cycle_ticks == 0 {
        return;
    }
    state.production_cycle_ticks -= 1;
    if state.production_cycle_ticks == 0 {
        if let Some(output) = &machine.output_item {
            state.output_buffer.stored_amount += output.produced_amount;
        }
    }
}

/// Start new Production if all ingredients are present and there is still room in the output_buffer.
fn start_production(machine: &Machine, state: &mut MachineState) {
    if state.production_cycle_ticks != 0 {
        return;
    }

    let inputs = machine.input_items.as_deref().unwrap_or(&[]);

    let ingredients = inputs
        .iter()
        .zip(state.input_buffer.iter())
        .all(|(input_item, buffer)| buffer.stored_amount >= input_item.required_amount);

    let has_room = match &machine.output_item {
        Some(output) => {
            state.output_buffer.stored_amount + output.produced_amount <= output.buffer_size
        }
        None => true,
    };

    if !(ingredients && has_room) {
        return;
    }

    for (input_item, buffer) in inputs.iter().zip(state.input_buffer.iter_mut()) {
        buffer.stored_amount -= input_item.required_amount;
    }

    state.production_cycle_ticks = machine.production_ticks;
}

/// Moves Items from output_buffer to belt_slots
fn output_to_lane(machine: &Machine, state: &mut MachineState, lane_state: &mut [LaneState]) {
    if state.output_buffer.stored_amount == 0 {
        return;
    }

    let (Some(target), Some(output)) = (machine.output_target, &machine.output_item) else {
        return;
    };

    let slot = &mut lane_state[target.lane.0 as usize].lane_slots[target.slot_on_lane as usize];

    if slot.is_none() {
        *slot = Some(output.item);
        state.output_buffer.stored_amount -= 1;
    }
}

/// Picks Items from lane and puts them into input_buffer or if deliverypoint into the Vec<Item>
fn pick_from_lane(
    machine: &Machine,
    state: &mut MachineState,
    lane_state: &mut [LaneState],
    delivered: &mut Vec<Item>,
) {
    let (Some(source), Some(inputs)) = (machine.input_source, machine.input_items.as_deref())
    else {
        return;
    };

    let slot = &mut lane_state[source.lane.0 as usize].lane_slots[source.slot_on_lane as usize];

    let Some(item) = *slot else {
        return;
    };

    let Some(index) = inputs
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
        return;
    };

    state.input_buffer[index].stored_amount += 1;
    *slot = None;

    if machine.output_item.is_none() {
        delivered.push(item);
    }
}
