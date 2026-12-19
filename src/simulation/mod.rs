use crate::map::blueprint::Blueprint;
use crate::map::level::Level;
use crate::simulation::flow_state::FlowState;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

mod flow_graph;
mod flow_state;
mod flow_view;
mod simulation_api;
mod synthesize;
mod ticks;

use flow_graph::{FlowGraph, print_flow_graph};
pub use flow_view::{FlowView, print_flow_view};
pub use simulation_api::{SimulationEvent, SimulationHandle, Speed};
use synthesize::synthesize;
use ticks::simulate_tick_batch;

/// MAX_TICKS is 10 min * TPS constant
pub const MAX_TICKS: u32 = 600 * (TICKS_PER_SECOND as u32);
const TICKS_PER_SECOND: u16 = 10;
/// After a freeze, the simulation makes up at most this many seconds of lost time
/// Without it, a 10-minute freeze (e.g. the OS waking up from sleep) would try to run 6000 ticks in one go
const MAX_CATCH_UP_SECONDS: f32 = 0.25;
/// Ticks per loop in Unlimited (aka fast-forward) mode
const UNLIMITED_BATCH_TICKS: u32 = 1000;

/// Starts the tick simulation in a separate thread at `Speed::Realtime`. Dropping the handle
/// stops it.
pub fn simulate(level: Level, blueprint: &Blueprint) -> SimulationHandle {
    let flow_graph = synthesize(blueprint);
    print_flow_graph(&flow_graph);
    let state = FlowState::new(&flow_graph);

    let (event_sender, event_receiver) = channel();
    // Pass the initial state to the UI immediately, so it can draw it while the thread starts up
    let _ = event_sender.send(SimulationEvent::FlowView {
        tick_counter: 0,
        delivered_amount: 0,
        flow_view: FlowView::new(&flow_graph, &state),
    });

    let speed = Arc::new(Mutex::new(Speed::default()));
    let stop_requested = Arc::new(AtomicBool::new(false));

    std::thread::spawn({
        // Don't let the thread consume the shared vars
        let speed = speed.clone();
        let stop_requested = stop_requested.clone();
        move || {
            simulation_thread(
                SimulationVars {
                    flow_graph,
                    state,
                    tick_counter: 0,
                    total_delivered: 0,
                },
                level.target_per_minute,
                event_sender,
                speed,
                stop_requested,
            )
        }
    });

    // Handle also uses pointers to the vars
    SimulationHandle {
        event_receiver,
        speed,
        stop_requested,
    }
}

/// All mutable simulation vars
struct SimulationVars {
    flow_graph: FlowGraph,
    state: FlowState,
    tick_counter: u32,
    // TODO: replace the total of delivered items with items per minute
    total_delivered: u32,
}

/// main function that runs in the separate simulation thread
fn simulation_thread(
    mut sim_vars: SimulationVars,
    target_amount: u16,
    event_sender: Sender<SimulationEvent>,
    speed: Arc<Mutex<Speed>>,
    stop_requested: Arc<AtomicBool>,
) {
    // Used to track real time that passed since the last loop iteration
    let mut last_iteration_start = Instant::now();
    let mut owed_ticks: f32 = 0.0;

    // Start the actual loop
    let result = loop {
        // SimulationHandle was dropped -> force-end without a result
        if stop_requested.load(Ordering::Relaxed) {
            return;
        }

        // The current speed set by the user.
        let current_speed = *speed.lock().unwrap();
        // Real time that has passed since the previous loop started, in seconds
        let elapsed_seconds = last_iteration_start
            .elapsed()
            .as_secs_f32()
            .min(MAX_CATCH_UP_SECONDS);
        // Restart the stopwatch now, so the next loop also counts the time spent on ticks and sleep
        last_iteration_start = Instant::now();

        // Calculate how many ticks need to be simulated in this loop
        let ticks_to_do = match current_speed.multiplier() {
            Some(multiplier) => {
                // Total owed ticks
                owed_ticks += elapsed_seconds * TICKS_PER_SECOND as f32 * multiplier;
                // only whole ticks can be simulated -> carry fractions over to the next loop
                let whole_ticks = owed_ticks as u32;
                owed_ticks -= whole_ticks as f32;

                whole_ticks
            }
            // Unlimited (aka fast-forward) mode doesn't sleep -> simulate big batches
            None => UNLIMITED_BATCH_TICKS,
        };

        // Simulate the required ticks and return immediately if a result is returned by it
        if let Some(result) = simulate_tick_batch(
            &mut sim_vars,
            ticks_to_do,
            // Unlimited (aka fast-forward) mode doesn't send views
            !matches!(current_speed, Speed::Unlimited),
            target_amount,
            &event_sender,
        ) {
            break result;
        }

        match current_speed.multiplier() {
            // Sleeps until the next tick is due
            Some(multiplier) if multiplier > 0.0 => std::thread::sleep(Duration::from_secs_f32(
                (1.0 - owed_ticks) / (TICKS_PER_SECOND as f32 * multiplier),
            )),
            // Paused: no tick is ever due, so it only polls for speed changes and stop requests
            Some(_) => std::thread::sleep(Duration::from_millis(20)),
            // Don't sleep in Unlimited (aka fast-forward) mode
            None => {}
        }
    };

    // Always send the final state to have the UI update to all final values
    // Especially to make a final update after Unlimited (aka fast-forward) mode
    let _ = event_sender.send(SimulationEvent::FlowView {
        tick_counter: sim_vars.tick_counter,
        delivered_amount: sim_vars.total_delivered,
        flow_view: FlowView::new(&sim_vars.flow_graph, &sim_vars.state),
    });
    let _ = event_sender.send(SimulationEvent::SimulationResult(result));
}

/// Returns the result of the simulation
pub struct SimulationResult {
    /// Whether the factory reached the target rate of the Level successfully
    pub success: bool,
}
