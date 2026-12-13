use crate::items::Item;
use crate::map::grid::Position;

/// UI-facing view of a `FlowState`. Everything is precomputed, so the UI doesn't need to
/// interpret simulation internals.
#[readonly::make]
#[derive(Clone, Debug)]
pub struct FlowView {
    pub machines: Vec<MachineView>,
    pub lanes: Vec<LaneView>,
}

#[readonly::make]
#[derive(Clone, Debug)]
pub struct MachineView {
    pub position: Position,
    /// Progress of the current production in percent, 0 while idle
    pub progress: u8,
    /// How full each input buffer is in percent, `None` if the machine has no inputs
    pub input_fullness: Option<Vec<u8>>,
    /// How full the output buffer is in percent, `None` if the machine has no output
    pub output_fullness: Option<u8>,
}

#[readonly::make]
#[derive(Clone, Debug)]
pub struct LaneView {
    /// Position of each belt tile on this lane in travel order. Slot `s` is on `positions[s / 4]`.
    pub positions: Vec<Position>,
    pub slots: Box<[Option<Item>]>,
}
