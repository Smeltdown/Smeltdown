use ggez::{Context, GameResult};
use ggez::graphics::{self, Color, DrawParam, Rect};

use ggez::input::keyboard::Key;
use ggez::winit::keyboard::NamedKey;

use crate::window::stack_commands::StackCommand;

pub trait Screen {
    //Code that executes opon entering the screen
    fn on_enter(&mut self, _ctx: &mut Context) -> GameResult {
        Ok(())
    }

    //Code that executes opon exiting the screen
    fn on_exit(&mut self, _ctx: &mut Context) -> GameResult {
        Ok(())
    }

    //Code that executes when another screen draws above it
    fn on_pause(&mut self) {}

    //Code that executes when it becomes visible again
    fn on_resume(&mut self) {}

    // update current screen state
    fn update(&mut self, ctx: &mut Context) -> GameResult<Option<StackCommand>>;
    
    // handels rendering of the current screen state
    fn draw(&mut self,canvas: &mut graphics::Canvas, ctx: &mut Context) -> GameResult;
    
    // since we want to put the screens on a stack
    // handels the permissions of the screens below the current one
    fn update_below(&self) -> bool {
        false
    }

    fn draw_below(&self) -> bool {
        false
    }
}


pub struct MainMenuScreen;

impl MainMenuScreen {
    pub fn new() -> Self {
        Self
    }
}

impl Screen for MainMenuScreen {
    fn update(&mut self, ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        if ctx.keyboard.is_logical_key_just_pressed(
            &Key::Named(NamedKey::Enter)
        ) {
            return Ok(Some(
                StackCommand::Push(
                    Box::new(GameplayScreen::new())
                )
            ));
        }

        Ok(None)
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context,) -> GameResult {
        // to be done || this is only a test
         let rectangle = graphics::Mesh::new_rectangle(
            ctx,
            graphics::DrawMode::fill(),
            graphics::Rect::new(10.0, 10.0, 780.0, 580.0),
            graphics::Color::BLUE,
        )?;

        canvas.draw(
        &rectangle,
        graphics::DrawParam::default(),
        );
        
        Ok(())
    }
}

pub struct GameplayScreen;

impl GameplayScreen {
    pub fn new() -> Self {
        Self
    }
}

impl Screen for GameplayScreen {
    fn update(&mut self, ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        if ctx.keyboard.is_logical_key_just_pressed(
            &Key::Named(NamedKey::Enter)
        ) {
            return Ok(Some(
                StackCommand::Pop
            ));
        }

        Ok(None)
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context,) -> GameResult {
        // to be done || this is only a test
         let rectangle = graphics::Mesh::new_rectangle(
            ctx,
            graphics::DrawMode::fill(),
            graphics::Rect::new(10.0, 10.0, 200.0, 200.0),
            graphics::Color::RED,
        )?;

        canvas.draw(
        &rectangle,
        graphics::DrawParam::default(),
        );
        
        Ok(())
    }
}

pub struct RunScreen;

impl RunScreen {
    pub fn new() -> Self {
        Self
    }
}

impl Screen for RunScreen {
    fn update(&mut self, _ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        Ok(None)
    }

    fn draw(&mut self, _canvas: &mut graphics::Canvas, _ctx: &mut Context,) -> GameResult {
        // to be done

        Ok(())
    }

    fn draw_below(&self) -> bool {
        true
    }
}

pub struct UIScreen;

impl UIScreen {
    pub fn new() -> Self {
        Self
    }
}

impl Screen for UIScreen {
    fn update(&mut self, _ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        Ok(None)
    }

    fn draw(&mut self, _canvas: &mut graphics::Canvas, _ctx: &mut Context,) -> GameResult {
        // to be done

        Ok(())
    }

    fn update_below(&self) -> bool {
        true
    }

    fn draw_below(&self) -> bool {
        true
    }
}

pub struct PauseScreen;

impl PauseScreen {
    pub fn new() -> Self {
        Self
    }
}

impl Screen for PauseScreen {
    fn update(&mut self, _ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        Ok(None)
    }

    fn draw(&mut self, _canvas: &mut graphics::Canvas, _ctx: &mut Context,) -> GameResult {
        // to be done

        Ok(())
    }

    fn draw_below(&self) -> bool {
        true
    }
}

pub struct RecipeMenuScreen;

impl RecipeMenuScreen {
    pub fn new() -> Self {
        Self
    }
}

impl Screen for RecipeMenuScreen {
    fn update(&mut self, _ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        Ok(None)
    }

    fn draw(&mut self, _canvas: &mut graphics::Canvas, _ctx: &mut Context,) -> GameResult {
        // to be done

        Ok(())
    }


    fn draw_below(&self) -> bool {
        true
    }
}

pub struct VictoryScreen;

impl VictoryScreen {
    pub fn new() -> Self {
        Self
    }
}

impl Screen for VictoryScreen {
    fn update(&mut self, _ctx: &mut Context) -> GameResult<Option<StackCommand>> {
        Ok(None)
    }

    fn draw(&mut self, _canvas: &mut graphics::Canvas, _ctx: &mut Context,) -> GameResult {
        // to be done

        Ok(())
    }

    fn update_below(&self) -> bool {
        true
    }

    fn draw_below(&self) -> bool {
        true
    }
}