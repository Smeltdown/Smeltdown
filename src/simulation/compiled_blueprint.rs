use crate::buildings::Building;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CompiledBlueprint {
    lanes: Vec<Lane>,
    machine: Vec<Machine>,
}

pub struct Lane {
    config: BeltConfig,
    next: LaneNext,
}

pub struct Machine {
    building: Building,
    output: Option<OutputPort>,
}
