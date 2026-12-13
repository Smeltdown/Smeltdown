use crate::map::{
    Map, Tile, TileKind,
    grid::{Direction, Position},
};

pub struct Cell {
    pub pos: Position,
    pub tile: Option<Tile>,
    pub machine: Option<usize>,
}

pub struct Machine {
    pub pos: Position,
    pub kind: MachineKind,
    pub shape: Shape,
    pub direction: Direction,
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
    pub fn new(pos: Position, kind: MachineKind, shape: Shape, direction: Direction) -> Self {
        Self {
            pos,
            kind,
            shape,
            direction,
        }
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
    pub fn add_machine(&mut self, machine: Machine) -> Result<bool, String> {
        let id = self.machine.len();

        let x: u16 = machine.pos.x;
        let y: u16 = machine.pos.y;

        let (width, height) = match machine.shape {
            Shape::Square(size) => (size, size),
            Shape::Rectangle(width, height) => (width, height),
        };

        if machine.pos.x + width > self.width as u16 || machine.pos.y + height > self.height as u16
        {
            return Ok(false);
        }

        for y in machine.pos.y..machine.pos.y + height {
            for x in machine.pos.x..machine.pos.x + width {
                // checks for every cell thats occupied by machine

                if (self.cells[y as usize][x as usize].machine.is_some()) {
                    return Err("Machine overlaps with another machine".to_string());
                    // doesn't allow machines to have overlap
                }
                if let Some(tile) = &self.cells[y as usize][x as usize].tile {
                    // doesn't allow placement on Deliverypoint and rock

                    if tile.kind == TileKind::DeliveryPoint {
                        return Err("Can't place machine on delivery point".to_string());
                        // doesn't allow placement on Deliverypoint
                    }

                    if tile.kind == TileKind::Rock {
                        return Err("Can't place machine on rock".to_string());
                        // doesn't allow placement on rock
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

        // prints new machine's attributes
        println!(
            "id: {}, x: {}, y: {}, dir: {:#?}",
            id, x, y, machine.direction
        );
        self.machine.push(machine); // add machine to vector

        Ok(true)
    }

    pub fn remove_machine(&mut self, x: usize, y: usize) -> Result<(), String> {
        if x >= self.width || y >= self.height {
            return Err("attempt to remove outside of grid".to_string());
        }

        let machine_id = self.cells[y][x]
            .machine
            .ok_or_else(|| return "no machine at this position".to_string())?;

        //remove machine index from grid
        self.machine.remove(machine_id);

        //remove machine from every cell it occupied and have every bigger index move one back
        for row in &mut self.cells {
            for cell in row {
                if let Some(id) = cell.machine {
                    if id == machine_id {
                        cell.machine = None;
                    } else if id > machine_id {
                        cell.machine = Some(id - 1);
                    }
                }
            }
        }
        Ok(())
    }
}

//(self.cells[y as usize][x as usize].machine.len() == id) {
//                  self.cells[y as usize][x as usize].machine = None();
//            }
