use crate::utils::direction::Direction;

#[derive(Debug)]
pub struct Grid {
    pub data: Vec<Vec<char>>,
    pub rows: usize,
    pub cols: usize,
}

impl Grid {
    pub fn from_lines(lines: Vec<&str>) -> Self {
        let rows = lines.len();
        let cols = lines.first().map(|&l| l.len()).unwrap_or(0);

        let data: Vec<Vec<char>> = lines.iter().map(|&line| line.chars().collect()).collect();

        Self { rows, cols, data }
    }

    pub fn get(&self, row: usize, col: usize) -> Option<char> {
        self.data.get(row).and_then(|r| r.get(col).copied())
    }

    pub fn get_neighbor(&self, row: usize, col: usize, dir: Direction) -> Option<char> {
        match dir {
            Direction::Up => {
                let next_row = row.checked_sub(1)?;
                self.get(next_row, col)
            }
            Direction::Down => {
                let next_row = (row + 1).le(&self.rows).then_some(row + 1)?;
                self.get(next_row, col)
            }
            Direction::Left => {
                let next_col = col.checked_sub(1)?;
                self.get(row, next_col)
            }
            Direction::Right => {
                let next_col = (col + 1).le(&self.cols).then_some(col + 1)?;
                self.get(row, next_col)
            }
        }
    }

    pub fn _print(&self) {
        for line in &self.data {
            println!("{:?}", line);
        }
    }
}
