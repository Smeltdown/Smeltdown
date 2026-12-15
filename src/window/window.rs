use ggez::event::EventHandler;
use ggez::graphics::{
    self, Canvas, Color, DrawMode, DrawParam, Mesh, PxScale, Rect, Text, TextFragment,
};
use ggez::input::keyboard::KeyInput;
use ggez::{Context, GameResult};

use crate::game_screens::MainMenuScreen;
use crate::game_screens::Screen;
use crate::map::grid::Direction;
use crate::window::stack_commands::StackCommand;
use ggegui::Gui;

use crate::map::level::Level;
use crate::map::{Tile, TileKind};
use crate::window::mapgrid::{Machine, MachineKind, MapGrid, Shape};

pub struct GameState {
    screen_stack: ScreenStack,
    pub level: Level,
}

impl GameState {
    pub fn new(ctx: &mut Context, level: Level) -> GameResult<GameState> {
        let initial_screen = Box::new(MainMenuScreen::new());

        let screen_stack = ScreenStack::new(initial_screen, ctx)?;

        Ok(GameState {
            screen_stack,
            level,
        })
    }
}

pub const TILE_SIZE: f32 = 100.0;
// match color to each tilekind and draw as rectangle
fn draw_tile(ctx: &mut Context, canvas: &mut Canvas, tile: &Tile, tile_size: f32) -> GameResult {
    let (color, name) = match tile.kind {
        TileKind::Ore(_) => (Color::from_rgb(200, 100, 50), "O"),
        TileKind::Rock => (Color::from_rgb(100, 100, 25), "R"),
        TileKind::DeliveryPoint => (Color::from_rgb(20, 10, 160), "D"),
    };

    let rect = Mesh::new_rectangle(
        ctx,
        DrawMode::fill(),
        Rect::new(
            tile.pos.x as f32 * tile_size,
            tile.pos.y as f32 * tile_size,
            tile_size,
            tile_size,
        ),
        color,
    )?;

    canvas.draw(&rect, DrawParam::default());

    let text = Text::new(
        TextFragment::new(name)
            .color(Color::WHITE)
            .scale(PxScale::from(32.0)),
    );
    canvas.draw(
        &text,
        DrawParam::default().dest([
            tile.pos.x as f32 * tile_size + tile_size / 4.0 + 15.0,
            tile.pos.y as f32 * tile_size + tile_size / 4.0 + 10.0,
        ]),
    );
    Ok(())
}

pub fn draw_machine(ctx: &mut Context, canvas: &mut Canvas, machine: &Machine) -> GameResult {
    let color = match machine.kind {
        MachineKind::Belt => (Color::from_rgb(70, 70, 70)),
        MachineKind::Miner => (Color::from_rgb(70, 10, 20)),
    };
    let direction = match machine.direction {
        Direction::North => "Λ",
        Direction::East => ">",
        Direction::South => "v",
        Direction::West => "<",
    };
    let (width, height) = match machine.shape {
        Shape::Square(size) => (size as f32, size as f32),
        Shape::Rectangle(width, height) => (width as f32, height as f32),
    };

    let rect = Mesh::new_rectangle(
        ctx,
        DrawMode::fill(),
        Rect::new(
            machine.pos.x as f32 * TILE_SIZE,
            machine.pos.y as f32 * TILE_SIZE,
            width as f32 * TILE_SIZE,
            height as f32 * TILE_SIZE,
        ),
        color,
    )?;
    canvas.draw(&rect, DrawParam::default());

    let direction = Text::new(
        TextFragment::new(direction)
            .color(Color::WHITE)
            .scale(PxScale::from(32.0)),
    );
    canvas.draw(
        &direction,
        DrawParam::default().dest([
            machine.pos.x as f32 * TILE_SIZE + TILE_SIZE / 4.0 + 15.0,
            machine.pos.y as f32 * TILE_SIZE + TILE_SIZE / 4.0 + 10.0,
        ]),
    );

    Ok(())
}

// draws the grid lines in white
pub fn draw_grid(
    ctx: &mut Context,
    canvas: &mut Canvas,
    tile_size: f32,
    width: usize,
    height: usize,
) -> GameResult {
    let color: Color = Color::WHITE;

    for i in 0..=width {
        let x = i as f32 * tile_size;
        let line = Mesh::new_line(
            ctx,
            &[
                ggez::mint::Point2 { x, y: 0.0 },
                ggez::mint::Point2 {
                    x,
                    y: height as f32 * tile_size,
                },
            ],
            1.0,
            color,
        )?;
        canvas.draw(&line, DrawParam::default());
    }
    for j in 0..=height {
        let y = j as f32 * tile_size;
        let line = Mesh::new_line(
            ctx,
            &[
                ggez::mint::Point2 { x: 0.0, y },
                ggez::mint::Point2 {
                    x: width as f32 * tile_size,
                    y,
                },
            ],
            2.0,
            color,
        )?;
        canvas.draw(&line, DrawParam::default());
    }
    Ok(())
}

// draw tile rectangles based on map
pub fn draw_map(
    ctx: &mut Context,
    canvas: &mut Canvas,
    tile_size: f32,
    mapgrid: &MapGrid,
) -> GameResult {
    for row in &mapgrid.cells {
        for cell in row {
            if let Some(tile) = &cell.tile {
                draw_tile(ctx, canvas, tile, tile_size)?;
            }
        }
    }
    Ok(())
}

impl EventHandler for GameState {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        self.screen_stack.update(ctx)
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = graphics::Canvas::from_frame(ctx, Color::BLACK);

        self.screen_stack.draw(ctx, &mut canvas)?;
        // Build egui UI
        self.screen_stack.draw_ui(ctx)?;

        // Render egui
        canvas.draw(&self.screen_stack.gui, graphics::DrawParam::default());

        canvas.finish(ctx)
    }

    // Musst be implemented, because the default requests close when the Escape key gets pressed
    fn key_down_event(
        &mut self,
        ctx: &mut Context,
        input: KeyInput,
        _repeated: bool,
    ) -> GameResult {
        Ok(())
    }
}

pub struct ScreenStack {
    stack: Vec<Box<dyn Screen>>,
    gui: Gui,
}

impl ScreenStack {
    /// Creates a new stack
    pub fn new(mut initial_screen: Box<dyn Screen>, ctx: &mut Context) -> GameResult<Self> {
        initial_screen.on_enter(ctx)?;

        let mut gui = Gui::new(ctx);
        // This must be done to prevent a loading error for text that's sized 40.
        // This error only occurs on later screens.
        // Laying out the text rasterizes all characters into the font atlas.
        gui.ctx().fonts(|f| {
            f.layout_no_wrap(
                ('!'..='~').collect(),
                egui::FontId::proportional(40.0),
                egui::Color32::WHITE,
            )
        });

        Ok(Self {
            stack: vec![initial_screen],
            gui,
        })
    }

    /// Updates the screens and checks if they should update
    pub fn update(&mut self, ctx: &mut Context) -> GameResult {
        if self.stack.is_empty() {
            return Ok(());
        }

        // Looks for the lowest screen that has the update permission
        let mut first = self.stack.len() - 1;

        while first > 0 && self.stack[first].update_below() {
            first -= 1;
        }

        // Saves commands during updates instead of doing them
        let mut pending_command = None;
        // Updates the stack from top to bottom
        for i in (first..self.stack.len()).rev() {
            let command = self.stack[i].update(ctx)?;

            if command.is_some() {
                pending_command = command;
                break;
            }
        }

        for screen in self.stack[first..].iter_mut() {
            screen.on_active(ctx)?;
        }

        // Finally executes the commands
        if let Some(command) = pending_command {
            self.apply_command(ctx, command)?;
        }

        Ok(())
    }

    /// Draws the screens and checks if they should draw
    pub fn draw(&mut self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        if self.stack.is_empty() {
            return Ok(());
        }

        // looks for lowest screen that has the draw permission
        let mut first = self.stack.len() - 1;

        while first > 0 && self.stack[first].draw_below() {
            first -= 1;
        }

        // Draws from bottom to top (order important!)
        for screen in self.stack[first..].iter_mut() {
            screen.draw(canvas, ctx)?;
        }

        Ok(())
    }

    pub fn draw_ui(&mut self, ctx: &mut Context) -> GameResult {
        if self.stack.is_empty() {
            return Ok(());
        }

        // Find lowest screen that allows drawing below
        let mut first = self.stack.len() - 1;

        while first > 0 && self.stack[first].draw_below() {
            first -= 1;
        }

        let mut ui_command = None;

        {
            let gui_ctx = self.gui.ctx();

            // Draw UI from bottom to top
            for i in first..self.stack.len() {
                let interactive = i == self.stack.len() - 1;

                let command = self.stack[i].ui(&gui_ctx, interactive);

                if command.is_some() {
                    ui_command = command;
                }
            }
        }

        // Update egui input
        self.gui.update(ctx);

        if let Some(command) = ui_command {
            self.apply_command(ctx, command)?;
        }

        Ok(())
    }

    /// Handles the commands from the stack_commands.rs
    fn apply_command(&mut self, ctx: &mut Context, command: StackCommand) -> GameResult {
        match command {
            StackCommand::Push(mut screen) => {
                if let Some(current) = self.stack.last_mut() {
                    current.on_pause();
                }

                screen.on_enter(ctx)?;
                self.stack.push(screen);
            }

            StackCommand::Pop => {
                // Lowest screen remains
                if self.stack.len() > 1 {
                    if let Some(mut screen) = self.stack.pop() {
                        screen.on_exit(ctx)?;
                    }

                    if let Some(current) = self.stack.last_mut() {
                        current.on_resume();
                    }
                }
            }

            StackCommand::Replace(mut screen) => {
                if let Some(mut current) = self.stack.pop() {
                    current.on_exit(ctx)?;
                }

                screen.on_enter(ctx)?;
                self.stack.push(screen);
            }

            StackCommand::ClearAndPush(mut screen) => {
                while let Some(mut current) = self.stack.pop() {
                    current.on_exit(ctx)?;
                }

                screen.on_enter(ctx)?;
                self.stack.push(screen);
            }

            StackCommand::Quit => {
                ctx.request_quit();
            }
        }

        Ok(())
    }
}
