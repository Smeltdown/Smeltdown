use ggez::{Context, ContextBuilder, GameResult, conf};
use ggez::graphics::{self, Color, DrawParam, Rect};
use ggez::event::{self, EventHandler};  




struct GameState {
    
    
}


impl GameState {
    pub fn new(ctx: &mut Context) -> GameResult<GameState>     {
        
        

        
       Ok (GameState{})
    }
}

impl EventHandler for GameState {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
       let mut canvas = graphics::Canvas::from_frame(ctx, Color::BLACK);
       let square = Rect::new(0.0, 0.0, 100.0, 100.0);

    canvas.draw(
        &graphics::Quad,
        DrawParam::default()
            .dest(square.point())
            .scale(square.size())
            .color(Color::GREEN),
    
    );
        canvas.finish(ctx)
    }
}

fn main() {

    let window_setup = conf::WindowSetup::default()
    .title("window");

    let (mut ctx, event_loop) = ContextBuilder::new("test", "me")
    .window_setup(window_setup)
    .build()
    .expect("failed build");

    let gamestate = GameState::new(&mut ctx).expect("idk");

    event::run(ctx, event_loop, gamestate);

    println!("Hello, world!");
}