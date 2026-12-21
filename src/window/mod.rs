pub mod colors;
pub mod stack_commands;

use ggez::event::EventHandler;
use ggez::graphics::{
    self, Canvas, Color, DrawMode, DrawParam, Mesh, PxScale, Rect, Text, TextFragment,
};
use ggez::input::keyboard::KeyInput;
use ggez::{Context, GameResult};

use crate::buildings::Building;
use crate::game_screens::MainMenuScreen;
use crate::game_screens::Screen;
use crate::items::Item;
use crate::items::ore::Ore;
use crate::map::grid::{Direction, Position};
use crate::window::colors::{BELT_COLOR, DELIVERY_POINT_COLOR, MINER_COLOR, ORE_COLOR, ROCK_COLOR};
use crate::window::stack_commands::StackCommand;
use ggegui::Gui;

use crate::map::level::Level;
use crate::map::{Map, Tile, TileKind};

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
/// 100 physical pixels as size per map tile
pub const TILE_SIZE: f32 = 100.0;
pub const ITEM_SIZE: f32 = TILE_SIZE / 6.0;
/// Match color to each tile kind and draw it as a rectangle
fn draw_tile(ctx: &mut Context, canvas: &mut Canvas, tile: &Tile) -> GameResult {
    let (color, name) = match tile.kind {
        TileKind::Ore(_) => (ORE_COLOR, "O"),
        TileKind::Rock => (ROCK_COLOR, "R"),
        TileKind::DeliveryPoint => (DELIVERY_POINT_COLOR, "D"),
    };

    let rect = Mesh::new_rectangle(
        ctx,
        DrawMode::fill(),
        Rect::new(
            tile.pos.x as f32 * TILE_SIZE,
            tile.pos.y as f32 * TILE_SIZE,
            TILE_SIZE,
            TILE_SIZE,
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
            tile.pos.x as f32 * TILE_SIZE + TILE_SIZE / 4.0 + 15.0,
            tile.pos.y as f32 * TILE_SIZE + TILE_SIZE / 4.0 + 10.0,
        ]),
    );
    Ok(())
}

pub fn draw_building(ctx: &mut Context, canvas: &mut Canvas, building: &Building) -> GameResult {
    let (color, size) = match building {
        // FIXME: move assigning size value to building
        Building::Belt(_) => ((BELT_COLOR), 1),
        // Miner size will be 2 in future versions
        Building::Miner(_) => ((MINER_COLOR), 1),
    };
    let direction = match building.direction() {
        Direction::North => "^",
        Direction::East => ">",
        Direction::South => "v",
        Direction::West => "<",
    };

    let rect = Mesh::new_rectangle(
        ctx,
        DrawMode::fill(),
        // TODO: add spacing around building
        Rect::new(
            building.position().x as f32 * TILE_SIZE,
            building.position().y as f32 * TILE_SIZE,
            size as f32 * TILE_SIZE,
            size as f32 * TILE_SIZE,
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
            building.position().x as f32 * TILE_SIZE + TILE_SIZE / 4.0 + 15.0,
            building.position().y as f32 * TILE_SIZE + TILE_SIZE / 4.0 + 10.0,
        ]),
    );

    Ok(())
}

/// Draws the grid lines in white
pub fn draw_grid(ctx: &mut Context, canvas: &mut Canvas, map: &Map) -> GameResult {
    let width = map.width as f32 * TILE_SIZE;
    let height = map.height as f32 * TILE_SIZE;

    let mut grid = ggez::graphics::MeshBuilder::new();
    for i in 0..=map.width {
        let x = i as f32 * TILE_SIZE;
        grid.line(&[[x, 0.0], [x, height]], 1.0, Color::WHITE)?;
    }
    for j in 0..=map.height {
        let y = j as f32 * TILE_SIZE;
        grid.line(&[[0.0, y], [width, y]], 1.0, Color::WHITE)?;
    }
    canvas.draw(&Mesh::from_data(ctx, grid.build()), DrawParam::default());

    Ok(())
}

/// Draw tile rectangles based on the map
pub fn draw_map(ctx: &mut Context, canvas: &mut Canvas, map: &Map) -> GameResult {
    for tile in &map.tiles {
        draw_tile(ctx, canvas, tile)?;
    }
    Ok(())
}

/// Draws an item as a small colored square centered on `center` (in pixels).
/// The color depends on the item type, unknown items fall back to red.
pub fn draw_item(
    ctx: &mut Context,
    canvas: &mut Canvas,
    item: Item,
    center: [f32; 2],
) -> GameResult {
    let color = match item {
        // TODO: Implement proper item-to-color mappings, either in a separate file or directly in src/items.
        Item::Ore(Ore::Iron) => ORE_COLOR,
        _ => Color::RED,
    };

    let rect = Mesh::new_rectangle(
        ctx,
        DrawMode::fill(),
        Rect::new(
            center[0] - ITEM_SIZE / 2.0,
            center[1] - ITEM_SIZE / 2.0,
            ITEM_SIZE,
            ITEM_SIZE,
        ),
        color,
    )?;
    canvas.draw(&rect, DrawParam::default());

    Ok(())
}

/// Draws the progress bars of buildings as rectangles
pub fn draw_progress_bar(
    ctx: &mut Context,
    canvas: &mut Canvas,
    progress: u8,
    position: Position,
) -> GameResult {
    let bar_height = 8.0;
    let bar_length = TILE_SIZE - 20.0;
    let rect = Mesh::new_rectangle(
        ctx,
        DrawMode::fill(),
        Rect::new(
            position.x as f32 * TILE_SIZE + 10.0,
            position.y as f32 * TILE_SIZE + TILE_SIZE - (bar_height + 10.0),
            (bar_length / 100.0) * progress as f32,
            bar_height,
        ),
        Color::GREEN,
    )?;
    canvas.draw(&rect, DrawParam::default());

    Ok(())
}

/// Helps determine an item's path and position along a belt.
pub fn slot_center(position: Position, direction: Direction, slot_in_belt: usize) -> [f32; 2] {
    let t = (slot_in_belt as f32 + 0.5) / 4.0;
    let (dx, dy) = match direction {
        Direction::North => (0.5, 1.0 - t),
        Direction::South => (0.5, t),
        Direction::East => (t, 0.5),
        Direction::West => (1.0 - t, 0.5),
    };
    [
        (position.x as f32 + dx) * TILE_SIZE,
        (position.y as f32 + dy) * TILE_SIZE,
    ]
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

    /// Must be implemented, because the default requests close when the Escape key gets pressed
    #[allow(unused_variables)]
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

        // Looks for the lowest screen that has the draw permission
        let mut first = self.stack.len() - 1;

        while first > 0 && self.stack[first].draw_below() {
            first -= 1;
        }

        // Draws from bottom to top (order is important!)
        for screen in self.stack[first..].iter_mut() {
            screen.draw(canvas, ctx)?;
        }

        Ok(())
    }

    pub fn draw_ui(&mut self, ctx: &mut Context) -> GameResult {
        if self.stack.is_empty() {
            return Ok(());
        }

        // Find the lowest screen that allows drawing below
        let mut first = self.stack.len() - 1;

        while first > 0 && self.stack[first].draw_below() {
            first -= 1;
        }

        let mut ui_command = None;

        // Keeps egui's screen rect in sync with the canvas (outer window size differs under Wayland)
        // Fixes app crash if window is resized to be smaller
        let (width, height) = ctx.gfx.drawable_size();
        self.gui.input.resize_event(width, height);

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
