use std::collections::HashMap;

use crate::{day09::tile::Tile, utils::direction::Direction};

#[derive(Debug, PartialEq, Eq)]
enum PlacementResult {
    Candidate,
    Required,
    Invalid,
}

pub fn find_candidates(neighbors: &HashMap<Direction, Tile>) -> Vec<Tile> {
    let mut result = Vec::new();

    match horizontal_fit(neighbors) {
        PlacementResult::Candidate => result.push(Tile::Horizontal),
        PlacementResult::Required => return vec![Tile::Horizontal],
        PlacementResult::Invalid => {},
    }

    match vertical_fit(neighbors) {
        PlacementResult::Candidate => result.push(Tile::Vertical),
        PlacementResult::Required => return vec![Tile::Vertical],
        PlacementResult::Invalid => {},
    }

    match top_left_fit(neighbors) {
        PlacementResult::Candidate => result.push(Tile::TopLeft),
        PlacementResult::Required => return vec![Tile::TopLeft],
        PlacementResult::Invalid => {},
    }

    match top_right_fit(neighbors) {
        PlacementResult::Candidate => result.push(Tile::TopRight),
        PlacementResult::Required => return vec![Tile::TopRight],
        PlacementResult::Invalid => {},
    }

    match bottom_left_fit(neighbors) {
        PlacementResult::Candidate => result.push(Tile::BottomLeft),
        PlacementResult::Required => return vec![Tile::BottomLeft],
        PlacementResult::Invalid => {},
    }

    match bottom_right_fit(neighbors) {
        PlacementResult::Candidate => result.push(Tile::BottomRight),
        PlacementResult::Required => return vec![Tile::BottomRight],
        PlacementResult::Invalid => {},
    }

    result
}

fn horizontal_fit(neighbors: &HashMap<Direction, Tile>) -> PlacementResult {
    let Some(left) = neighbors.get(&Direction::Left) else {
        return PlacementResult::Invalid;
    };

    let Some(right) = neighbors.get(&Direction::Right) else {
        return PlacementResult::Invalid;
    };

    if let Some(up) = neighbors.get(&Direction::Up) {
        if up.connects_to(&Direction::Down) && up != &Tile::Unknown {
            return PlacementResult::Invalid;
        }
    }

    if let Some(down) = neighbors.get(&Direction::Down) {
        if down.connects_to(&Direction::Up) && down != &Tile::Unknown {
            return PlacementResult::Invalid;
        }
    }

    if !left.connects_to(&Direction::Right) {
        return PlacementResult::Invalid;
    }

    if !right.connects_to(&Direction::Left) {
        return PlacementResult::Invalid;
    }

    if [left, right].contains(&&Tile::Unknown) {
        return PlacementResult::Candidate;
    }

    PlacementResult::Required
}

fn vertical_fit(neighbors: &HashMap<Direction, Tile>) -> PlacementResult {
    let Some(up) = neighbors.get(&Direction::Up) else {
        return PlacementResult::Invalid;
    };

    let Some(down) = neighbors.get(&Direction::Down) else {
        return PlacementResult::Invalid;
    };

    if let Some(left) = neighbors.get(&Direction::Left) {
        if left.connects_to(&Direction::Right) && left != &Tile::Unknown {
            return PlacementResult::Invalid;
        }
    }

    if let Some(right) = neighbors.get(&Direction::Right) {
        if right.connects_to(&Direction::Left) && right != &Tile::Unknown {
            return PlacementResult::Invalid;
        }
    }

    if !up.connects_to(&Direction::Down) {
        return PlacementResult::Invalid;
    }

    if !down.connects_to(&Direction::Up) {
        return PlacementResult::Invalid;
    }

    if [up, down].contains(&&Tile::Unknown) {
        return PlacementResult::Candidate;
    }

    PlacementResult::Required
}

fn top_left_fit(neighbors: &HashMap<Direction, Tile>) -> PlacementResult {
    let Some(right) = neighbors.get(&Direction::Right) else {
        return PlacementResult::Invalid;
    };

    let Some(down) = neighbors.get(&Direction::Down) else {
        return PlacementResult::Invalid;
    };

    if let Some(left) = neighbors.get(&Direction::Left) {
        if left.connects_to(&Direction::Right) && left != &Tile::Unknown {
            return PlacementResult::Invalid;
        }
    }

    if let Some(up) = neighbors.get(&Direction::Up) {
        if up.connects_to(&Direction::Down) && up != &Tile::Unknown {
            return PlacementResult::Invalid;
        }
    }

    if !down.connects_to(&Direction::Up) {
        return PlacementResult::Invalid;
    }

    if !right.connects_to(&Direction::Left) {
        return PlacementResult::Invalid;
    }

    if [down, right].contains(&&Tile::Unknown) {
        return PlacementResult::Candidate;
    }

    PlacementResult::Required
}

fn top_right_fit(neighbors: &HashMap<Direction, Tile>) -> PlacementResult {
    let Some(left) = neighbors.get(&Direction::Left) else {
        return PlacementResult::Invalid;
    };

    let Some(down) = neighbors.get(&Direction::Down) else {
        return PlacementResult::Invalid;
    };

    if let Some(right) = neighbors.get(&Direction::Right) {
        if right.connects_to(&Direction::Left) && right != &Tile::Unknown {
            return PlacementResult::Invalid;
        }
    }

    if let Some(up) = neighbors.get(&Direction::Up) {
        if up.connects_to(&Direction::Down) && up != &Tile::Unknown {
            return PlacementResult::Invalid;
        }
    }

    if !left.connects_to(&Direction::Right) {
        return PlacementResult::Invalid;
    }

    if !down.connects_to(&Direction::Up) {
        return PlacementResult::Invalid;
    }

    if [left, down].contains(&&Tile::Unknown) {
        return PlacementResult::Candidate;
    }

    PlacementResult::Required
}

fn bottom_left_fit(neighbors: &HashMap<Direction, Tile>) -> PlacementResult {
    let Some(up) = neighbors.get(&Direction::Up) else {
        return PlacementResult::Invalid;
    };

    let Some(right) = neighbors.get(&Direction::Right) else {
        return PlacementResult::Invalid;
    };

    if let Some(left) = neighbors.get(&Direction::Left) {
        if left.connects_to(&Direction::Right) && left != &Tile::Unknown {
            return PlacementResult::Invalid;
        }
    }

    if let Some(down) = neighbors.get(&Direction::Down) {
        if down.connects_to(&Direction::Up) && down != &Tile::Unknown {
            return PlacementResult::Invalid;
        }
    }

    if !up.connects_to(&Direction::Down) {
        return PlacementResult::Invalid;
    }

    if !right.connects_to(&Direction::Left) {
        return PlacementResult::Invalid;
    }

    if [up, right].contains(&&Tile::Unknown) {
        return PlacementResult::Candidate;
    }

    PlacementResult::Required
}

fn bottom_right_fit(neighbors: &HashMap<Direction, Tile>) -> PlacementResult {
    let Some(up) = neighbors.get(&Direction::Up) else {
        return PlacementResult::Invalid;
    };

    let Some(left) = neighbors.get(&Direction::Left) else {
        return PlacementResult::Invalid;
    };

    if let Some(down) = neighbors.get(&Direction::Down) {
        if down.connects_to(&Direction::Up) && down != &Tile::Unknown {
            return PlacementResult::Invalid;
        }
    }

    if let Some(right) = neighbors.get(&Direction::Right) {
        if right.connects_to(&Direction::Left) && right != &Tile::Unknown {
            return PlacementResult::Invalid;
        }
    }

    if !up.connects_to(&Direction::Down) {
        return PlacementResult::Invalid;
    }

    if !left.connects_to(&Direction::Right) {
        return PlacementResult::Invalid;
    }

    if [up, left].contains(&&Tile::Unknown) {
        return PlacementResult::Candidate;
    }

    PlacementResult::Required
}
