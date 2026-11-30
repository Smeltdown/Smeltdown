use ggez::{Context, ContextBuilder, GameResult, conf};
use ggez::graphics::{self, Color, DrawParam, Rect};
use ggez::event::{self, EventHandler};

pub trait Screen {
    // update current screen state
    fn update(&mut self, ctx: &mut Context) -> GameResult;
    // handels rendering of the current screen state
    fn draw(&mut self,canvas: &mut graphics::Canvas, ctx: &mut Context) -> GameResult;
    // since we want to put the screens on a stack
    // handels the permissions of the screens below the current one
    fn blocks_update_below(&self) -> bool {
        true
    }

    fn blocks_render_below(&self) -> bool {
        false
    }
}


pub struct MainMenuScreen;

impl MainMenuScreen {
    pub fn new(ctx: &mut Context) -> GameResult<Self> {
        Ok(Self {})
    }
}

impl Screen for MainMenuScreen {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        Ok(())
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context,) -> GameResult {
        // to be done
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

    fn blocks_update_below(&self) -> bool {
        true
    }

    fn blocks_render_below(&self) -> bool {
        false
    }
}

pub struct GameplayScreen;

impl GameplayScreen {
    pub fn new(ctx: &mut Context) -> GameResult<Self> {
        Ok(Self {})
    }
}

impl Screen for GameplayScreen {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        Ok(())
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context,) -> GameResult {
        // to be done

        Ok(())
    }

    fn blocks_update_below(&self) -> bool {
        true
    }

    fn blocks_render_below(&self) -> bool {
        true
    }
}

pub struct RunScreen;

impl RunScreen {
    pub fn new(ctx: &mut Context) -> GameResult<Self> {
        Ok(Self {})
    }
}

impl Screen for RunScreen {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        Ok(())
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context,) -> GameResult {
        // to be done

        Ok(())
    }

    fn blocks_update_below(&self) -> bool {
        true
    }

    fn blocks_render_below(&self) -> bool {
        true
    }
}

pub struct UIScreen;

impl UIScreen {
    pub fn new(ctx: &mut Context) -> GameResult<Self> {
        Ok(Self {})
    }
}

impl Screen for UIScreen {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        Ok(())
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context,) -> GameResult {
        // to be done

        Ok(())
    }

    fn blocks_update_below(&self) -> bool {
        false
    }

    fn blocks_render_below(&self) -> bool {
        false
    }
}

pub struct PauseScreen;

impl PauseScreen {
    pub fn new(ctx: &mut Context) -> GameResult<Self> {
        Ok(Self {})
    }
}

impl Screen for PauseScreen {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        Ok(())
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context,) -> GameResult {
        // to be done

        Ok(())
    }

    fn blocks_update_below(&self) -> bool {
        true
    }

    fn blocks_render_below(&self) -> bool {
        false
    }
}

pub struct RecipeMenuScreen;

impl RecipeMenuScreen {
    pub fn new(ctx: &mut Context) -> GameResult<Self> {
        Ok(Self {})
    }
}

impl Screen for RecipeMenuScreen {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        Ok(())
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context,) -> GameResult {
        // to be done

        Ok(())
    }

    fn blocks_update_below(&self) -> bool {
        true
    }

    fn blocks_render_below(&self) -> bool {
        false
    }
}

pub struct VictoryScreen;

impl VictoryScreen {
    pub fn new(ctx: &mut Context) -> GameResult<Self> {
        Ok(Self {})
    }
}

impl Screen for VictoryScreen {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        Ok(())
    }

    fn draw(&mut self, canvas: &mut graphics::Canvas, ctx: &mut Context,) -> GameResult {
        // to be done

        Ok(())
    }

    fn blocks_update_below(&self) -> bool {
        false
    }

    fn blocks_render_below(&self) -> bool {
        false
    }
}