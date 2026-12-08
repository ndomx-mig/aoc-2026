#[derive(Debug, Clone, Copy)]
pub struct Coordinate {
    pub x: i32,
    pub y: i32,
}

impl Coordinate {
    pub fn plus(&self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }

    pub fn midpoint(a: Self, b: Self) -> Self {
        a.plus(b).div(2)
    }

    pub fn to_string(&self) -> String {
        format!("{},{}", self.x, self.y)
    }

    fn div(&self, scalar: i32) -> Self {
        Self {
            x: self.x / scalar,
            y: self.y / scalar,
        }
    }
}
