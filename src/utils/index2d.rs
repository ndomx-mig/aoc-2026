use crate::utils::direction::Direction;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Index2d {
    pub row: usize,
    pub col: usize,
}

impl Index2d {
    pub fn _plus(&self, other: Self) -> Self {
        Self {
            row: self.row + other.row,
            col: self.col + other.col,
        }
    }

    pub fn dist2(a: &Self, b: &Self) -> usize {
        let dr = (a.row as i32) - (b.row as i32);
        let dc = (a.col as i32) - (b.col as i32);

        (dc.pow(2) + dr.pow(2)) as usize
    }

    pub fn _move_to(&self, dir: Direction, bounds: Option<Self>) -> Option<Self> {
        let mut row_opt = Some(self.row);
        let mut col_opt = Some(self.col);

        match dir {
            Direction::Up => row_opt = row_opt.unwrap().checked_sub(1),
            Direction::Down => {
                row_opt = row_opt
                    .and_then(|r| bounds.map_or(Some(r + 1), |b| (r + 1 < b.row).then_some(r + 1)))
            }
            Direction::Left => col_opt = col_opt.unwrap().checked_sub(1),
            Direction::Right => {
                col_opt = col_opt
                    .and_then(|c| bounds.map_or(Some(c + 1), |b| (c + 1 < b.col).then_some(c + 1)))
            }
        }

        if let Some(row) = row_opt
            && let Some(col) = col_opt
        {
            return Some(Self { row, col });
        }

        None
    }
}
