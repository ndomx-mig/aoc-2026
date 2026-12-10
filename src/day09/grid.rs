use crate::{day09::tile::{PlacedTile, Tile}, utils::direction::Direction};

#[derive(Debug)]
pub struct Grid {
    pub data: Vec<Vec<char>>,
    pub rows: usize,
    pub cols: usize,
}

impl Grid {
    pub fn from_lines(lines: Vec<&str>) -> Self {
        let rows = lines.len();
        let cols = lines.get(0).map(|&l| l.len()).unwrap_or(0);

        let data: Vec<Vec<char>> = lines.iter().map(|&line| line.chars().collect()).collect();

        Self { rows, cols, data }
    }

    pub fn get(&self, row: usize, col: usize) -> Option<char> {
        self.data.get(row).and_then(|r| r.get(col).map(|&c| c))
    }

    pub fn get_neighbor(&self, row: usize, col: usize, dir: Direction) -> Option<char> {
        match dir {
            Direction::Up => {
                let Some(next_row) = row.checked_sub(1) else {
                    return None;
                };

                self.get(next_row, col)
            }
            Direction::Down => {
                let Some(next_row) = (row + 1).le(&self.rows).then_some(row + 1) else {
                    return None;
                };

                self.get(next_row, col)
            }
            Direction::Left => {
                let Some(next_col) = col.checked_sub(1) else {
                    return None;
                };

                self.get(row, next_col)
            }
            Direction::Right => {
                let Some(next_col) = (col + 1).le(&self.cols).then_some(col + 1) else {
                    return None;
                };

                self.get(row, next_col)
            }
        }
    }

    pub fn set(&mut self, tile: PlacedTile) -> bool {
        if tile.row >= self.rows || tile.col >= self.cols {
            return false;
        }

        let data = Tile::to_char(&tile.cell);

        self.data[tile.row][tile.col] = data;
        true
    }

    pub fn print(&self) {
        for line in &self.data {
            println!("{:?}", line);
        }
    }
}
