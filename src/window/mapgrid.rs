use crate::map::{Map, Tile, TileKind, grid::Position};

pub struct Cell {
    pub pos: Position,
    pub tile: Option<Tile>,
    pub machine: Option<usize>,
}

pub struct Machine {
    pub pos: Position,
    pub kind: MachineKind,
    pub shape: Shape,
}

pub enum MachineKind {
    Belt,
    Miner,
}

pub enum Shape {
    Square(u16),
    Rectangle(u16, u16),
}
pub struct MapGrid {
    pub cells: Vec<Vec<Cell>>,
    pub width: usize,
    pub height: usize,
    pub machine: Vec<Machine>,
}

impl Machine {
    pub fn new(pos: Position, kind: MachineKind, shape: Shape) -> Self {
        Self { pos, kind, shape }
    }
}

// Makes grid based on map from level with cells that can have a tile
impl MapGrid {
    pub fn new(width: usize, height: usize, map: &Map) -> Self {
        // Makes cells that have a tile if one exists in the same coordinates
        let mut cells = (0..height)
            .map(|y| {
                (0..width)
                    .map(|x| Cell {
                        pos: Position {
                            x: x as u16,
                            y: y as u16,
                        },
                        tile: None,
                        machine: None,
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();

        for tile in &map.tiles {
            let x = tile.pos.x as usize;
            let y = tile.pos.y as usize;

            if x < width && y < height {
                cells[y][x].tile = Some(*tile);
            }
        }
        Self {
            width,
            height,
            cells,
            machine: Vec::new(),
        }
    }
    pub fn add_machine(&mut self, machine: Machine) -> Result<(), String> {
        let id = self.machine.len();

        let x: u16 = machine.pos.x;
        let y: u16 = machine.pos.y;

        let (width, height) = match machine.shape {
            Shape::Square(size) => (size, size),
            Shape::Rectangle(width, height) => (width, height),
        };

        if machine.pos.x + width > self.width as u16 || machine.pos.y + height > self.height as u16
        {
            return Err("Machine is out of bounds".to_string());
        }

        for y in machine.pos.y..machine.pos.y + height {
            for x in machine.pos.x..machine.pos.x + width {
                // checks for every cell thats occupied by machine

                if (self.cells[y as usize][x as usize].machine.is_some()) {
                    return Err("Machine overlaps with another machine".to_string());
                    // doesn't allow machines to have overlap
                }
                if let Some(tile) = &self.cells[y as usize][x as usize].tile {
                    // doesn't allow placement on Deliverypoint

                    if tile.kind == TileKind::DeliveryPoint {
                        return Err("Can't place machine on delivery point".to_string());
                        // doesn't allow placement on Deliverypoint
                    }
                }
            }
        }
        //adds machine to cells
        for y in machine.pos.y..machine.pos.y + height {
            for x in machine.pos.x..machine.pos.x + width {
                self.cells[y as usize][x as usize].machine = Some(self.machine.len());
            }
        }

        self.machine.push(machine); // add machine to vector

        Ok(())
    }
}
