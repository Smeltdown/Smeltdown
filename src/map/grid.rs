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
    /// Defines which side of the belt is nearest from the machine or belt
    /// None if the belt chain is not next to the machine or belt or faces against the item flow or along item flow
    pub fn near_side(belt: Direction, facing: Direction) -> Option<Side> {
        use Direction::*;
        match (belt, facing) {
            // machine stands on the left side of the belt, so near_side is the left one
            (East, South) | (North, East) | (West, North) | (South, West) => Some(Side::Left),
            // machine stands on the right side of the belt, so near_side is the right one
            (East, North) | (North, West) | (West, South) | (South, East) => Some(Side::Right),
            _ => None,
        }
    }
}
