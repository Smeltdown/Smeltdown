use crate::map::blueprint::Blueprint;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RunState {
    Running,
    Editing,
}

impl RunState {
    pub fn start(&mut self, blueprint: Blueprint) {
        if *self == RunState::Editing {
            let network = compile(blueprint); // compile doesnt exist yet 
            *self = RunState::Running { network };
        }
    }

    pub fn stop(&mut self) {
        if *self == RunState::Running {
            *self = RunState::Editing;
        }
    }
}
