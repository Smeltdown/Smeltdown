use super::Screen;

pub enum StackCommand {
    Push(Box<dyn Screen>),
    Pop,
    Replace(Box<dyn Screen>),
    ClearAndPush(Box<dyn Screen>),
    Quit,
}
