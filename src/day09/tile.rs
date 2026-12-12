use crate::utils::direction::Direction;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Unknown,
    Block,
    Horizontal,
    Vertical,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Tile {
    pub fn from(c: char) -> Self {
        match c {
            '#' => Self::Block,
            '-' => Self::Horizontal,
            '|' => Self::Vertical,
            'F' => Self::TopLeft,
            '7' => Self::TopRight,
            'L' => Self::BottomLeft,
            'J' => Self::BottomRight,
            _ => Self::Unknown,
        }
    }

    pub fn as_char(&self) -> char {
        match self {
            Tile::Unknown => '.',
            Tile::Block => '#',
            Tile::Horizontal => '-',
            Tile::Vertical => '|',
            Tile::TopLeft => 'F',
            Tile::TopRight => '7',
            Tile::BottomLeft => 'L',
            Tile::BottomRight => 'J',
        }
    }

    pub fn connects_to(&self, dir: &Direction) -> bool {
        match self {
            Tile::Unknown => true,
            Tile::Block => false,
            Tile::Horizontal => [Direction::Left, Direction::Right].contains(dir),
            Tile::Vertical => [Direction::Up, Direction::Down].contains(dir),
            Tile::TopLeft => [Direction::Right, Direction::Down].contains(dir),
            Tile::TopRight => [Direction::Left, Direction::Down].contains(dir),
            Tile::BottomLeft => [Direction::Right, Direction::Up].contains(dir),
            Tile::BottomRight => [Direction::Left, Direction::Up].contains(dir),
        }
    }

    pub fn cost(&self) -> u64 {
        match self {
            Tile::Unknown => 0,
            Tile::Block => 0,
            Tile::Horizontal => 3,
            Tile::Vertical => 2,
            Tile::TopLeft => 5,
            Tile::TopRight => 7,
            Tile::BottomLeft => 11,
            Tile::BottomRight => 13,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PlacedTile {
    pub row: usize,
    pub col: usize,
    pub cell: Tile,
}
