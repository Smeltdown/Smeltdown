use crate::items::Item;
use crate::simulation::ticks::lane_ticks::tick_lane;
use crate::simulation::ticks::machine_ticks::tick_machine;
use crate::simulation::{
    FlowView, MAX_TICKS, SimulationEvent, SimulationResult, flow_graph::FlowGraph,
    flow_state::FlowState,
};
use std::sync::mpsc::Sender;

mod lane_ticks;
mod machine_ticks;

/// Simulates a single tick; first lanes then machines
fn tick(graph: &FlowGraph, state: &mut FlowState, delivered: &mut Vec<Item>) {
    for lane in state.lanes.iter_mut() {
        tick_lane(lane);
    }

    for (machine, machine_state) in graph.machines.iter().zip(state.machines.iter_mut()) {
        tick_machine(machine, machine_state, &mut state.lanes, delivered);
    }
}

/// Simulates all `ticks_to_do` ticks and sends the `FlowView` after each of them if `send_views`
/// is set. Returns the result as soon as the run is over, `None` otherwise.
pub(super) fn simulate_tick_batch(
    ticks_to_do: u32,
    send_views: bool,
    flow_graph: &FlowGraph,
    state: &mut FlowState,
    tick_counter: &mut u32,
    total_delivered: &mut u32,
    target_amount: u16,
    event_sender: &Sender<SimulationEvent>,
) -> Option<SimulationResult> {
    for _ in 0..ticks_to_do {
        // Max ticks exceeded
        // -> Factory doesn't deliver required amount or takes too long to ramp up
        // -> Show fail to user
        if *tick_counter >= MAX_TICKS {
            return Some(SimulationResult { result: false });
        }

        let mut delivered_items: Vec<Item> = Vec::new();
        tick(flow_graph, state, &mut delivered_items);
        *tick_counter += 1;
        // Update total delivered counter
        *total_delivered += delivered_items.len() as u32;
        //print_flow_state(state, *tick_counter);

        if send_views {
            let flow_view = FlowView::new(flow_graph, state);
            //print_flow_view(&flow_view, *tick_counter);

            let _ = event_sender.send(SimulationEvent::FlowView {
                tick_counter: *tick_counter,
                delivered_amount: *total_delivered,
                flow_view,
            });
        }

        // TODO: after v0.0.1: make this win on the rate instead of the total of delivered items
        // Return true if target_amount is reached
        if *total_delivered >= target_amount as u32 {
            return Some(SimulationResult { result: true });
        }
    }

    None
}
