use crate::map::{Map, Tile};

pub struct Cell {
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
            .map(|x| {
                (0..width)
                    .map(|y| Cell {
                        tile: map
                            .tiles
                            .iter()
                            .find(|t| t.pos.x as usize == x && t.pos.y as usize == y)
                            .cloned(),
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
