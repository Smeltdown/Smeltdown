#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Position {
    pub x: u16,
    pub y: u16,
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

    /// Opposite direction
    pub fn opposite(self) -> Self {
        match self {
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::East => Direction::West,
            Direction::West => Direction::East,
        }
    }

    /// Next direction clockwise.
    pub fn rotate_cw(self) -> Direction {
        match self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        }
    }

    /// Returns direction as unit vector in screen coordinates
    pub fn to_step(self) -> (f32, f32) {
        match self {
            Direction::North => (0.0, -1.0),
            Direction::South => (0.0, 1.0),
            Direction::East => (1.0, 0.0),
            Direction::West => (-1.0, 0.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
/// Side of the lane on each belt.
pub enum Side {
    Left,
    Right,
}

impl Side {
    /// fixed order first Left then Right. Left is 0 as u16 and Right is 1 as u16
    pub const ALL: [Side; 2] = [Side::Left, Side::Right];
}
