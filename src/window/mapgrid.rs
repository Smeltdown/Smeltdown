use crate::map::{Map, Tile, grid::Position};

pub struct Cell {
    pub position: Position,
    pub tile: Option<Tile>,
}

pub struct MapGrid {
    pub cells: Vec<Vec<Cell>>,
    pub width: usize,
    pub height: usize,
}

// Makes grid based on map from level with cells that can have a tile
impl MapGrid {
    pub fn new(width: usize, height: usize, map: &Map) -> Self {
        // Makes cells that have a tile if one exists in the same coordinates
        let mut cells = (0..height)
            .map(|y| {
                (0..width)
                    .map(|x| Cell {
                        position: Position {
                            x: x as u16,
                            y: y as u16,
                        },
                        tile: None,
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
        }
    }
}
