use crate::game_screens::Screen;

pub enum StackCommand {
    Push(Box<dyn Screen>),
    Pop,
    Replace(Box<dyn Screen>),
    ClearAndPush(Box<dyn Screen>),
    Batch(Vec<StackCommand>),
    Quit,
}
