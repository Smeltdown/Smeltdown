use super::{FlowView, SimulationResult};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

/// Connection from the app to a running simulation
pub struct SimulationHandle {
    pub(super) event_receiver: Receiver<SimulationEvent>,
    pub(super) speed: Arc<Mutex<Speed>>,
    pub(super) stop_requested: Arc<AtomicBool>,
}

impl SimulationHandle {
    /// Every event sent since the last call, oldest first. Empty if there is nothing new.
    pub fn new_events(&self) -> Vec<SimulationEvent> {
        self.event_receiver.try_iter().collect()
    }

    /// Used to change simulation speed (ticks per second) of the running simulation
    pub fn set_speed(&self, speed: Speed) {
        *self.speed.lock().unwrap() = speed;
    }
}

impl Drop for SimulationHandle {
    fn drop(&mut self) {
        self.stop_requested.store(true, Ordering::Relaxed);
    }
}

pub enum SimulationEvent {
    FlowView {
        /// Which tick the attached `flow_view` shows
        tick_counter: u32,
        /// Total number of items delivered at the time of the attached `flow_view`
        /// TODO: replace the total of delivered items with items per minute
        delivered_amount: u32,
        flow_view: FlowView,
    },
    SimulationResult(SimulationResult),
}

/// How fast the simulation runs. Everything except `Unlimited` is paced to real time and
/// sends a `FlowView` for every tick to the UI.
/// The default is `Realtime`, which every run starts at.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Speed {
    /// No ticks until the speed changes. The state stays as it is.
    Paused,
    Half,
    #[default]
    Realtime,
    Double,
    Quadruple,
    /// As fast as possible without sending views, only the result is available. For "solve now".
    Unlimited,
}

impl Speed {
    /// Ticks per real-time tick, `None` for `Unlimited` since it isn't paced
    pub(super) fn multiplier(self) -> Option<f32> {
        match self {
            Speed::Paused => Some(0.0),
            Speed::Half => Some(0.5),
            Speed::Realtime => Some(1.0),
            Speed::Double => Some(2.0),
            Speed::Quadruple => Some(4.0),
            Speed::Unlimited => None,
        }
    }
}
