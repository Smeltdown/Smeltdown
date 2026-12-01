use super::{CompileError, CompiledNetwork};
use crate::map::blueprint::Blueprint; // wherever it lives

pub fn compile(blueprint: &Blueprint) -> Result<CompiledNetwork, CompileError> {
    todo!();
    blueprint.buildings.iter().for_each(|building| {
        // find inputs/outputs and connections
    });

    Ok(CompiledNetwork::default())
}

// only step if State is running, otherwise stop simulation and return to editing
