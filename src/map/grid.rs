#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Position {
    pub x: u16,
    pub y: u16,
}

/// Placeholder far outside any map, not a usable tile.
impl Default for Position {
    fn default() -> Self {
        Self {
            x: u16::MAX,
            y: u16::MAX,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    pub const ALL: [Direction; 4] = [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ];

    /// Next direction clockwise.
    pub fn rotate_cw(self) -> Direction {
        match self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        }
    }
}

impl Position {
    pub fn step(self, dir: Direction, n: u16) -> Option<Position> {
        match dir {
            Direction::North => Some(Position {
                x: self.x,
                y: self.y.checked_sub(n)?,
            }),
            Direction::East => Some(Position {
                x: self.x.checked_add(n)?,
                y: self.y,
            }),
            Direction::South => Some(Position {
                x: self.x,
                y: self.y.checked_add(n)?,
            }),
            Direction::West => Some(Position {
                x: self.x.checked_sub(n)?,
                y: self.y,
            }),
        }
    }
}
