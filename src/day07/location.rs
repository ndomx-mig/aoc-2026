use crate::day07::coordinate::Coordinate;

#[derive(Debug, Clone)]
pub enum Location {
    Absolute(Coordinate),
    Relative(String, Coordinate),
    Midway(String, String),
}
