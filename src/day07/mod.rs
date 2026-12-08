use std::collections::HashMap;

use crate::day07::{
    coordinate::Coordinate,
    location::Location::{self, Absolute, Midway, Relative},
};

mod coordinate;
mod location;

pub fn part1(input: &str) -> String {
    let nodes = parse_inputs(input);

    let location = find_absolute(&nodes, "SHOVEL".to_string());
    location.to_string()
}

pub fn part2(input: &str) -> String {
    let nodes = parse_inputs(input);

    let location = find_absolute(&nodes, "X".to_string());
    location.to_string()
}

fn parse_inputs(input: &str) -> HashMap<String, Location> {
    let mut result: HashMap<String, Location> = HashMap::new();
    for line in input.lines() {
        let (node, location) = parse_line(line);
        result.insert(node, location);
    }

    result
}

fn parse_line(line: &str) -> (String, Location) {
    let (node, tail) = line.split_once(" is ").unwrap();

    let location = if let Some(nodes) = tail.strip_prefix("between") {
        let (a, b) = nodes.split_once("and").unwrap();
        Location::Midway(
            a.replace(" ", "").to_string(),
            b.replace(" ", "").to_string(),
        )
    } else if let Some(coords) = tail.strip_prefix("at ") {
        Location::Absolute(parse_coordinate(coords))
    } else {
        let (coords, other_node) = tail.split_once(" from ").unwrap();
        Location::Relative(other_node.to_string(), parse_coordinate(coords))
    };

    (node.to_string(), location)
}

fn parse_coordinate(raw: &str) -> Coordinate {
    raw.replace("+", "")
        .split_once(",")
        .map(|(first, second)| Coordinate {
            x: first.parse().unwrap(),
            y: second.parse().unwrap(),
        })
        .unwrap()
}

fn find_absolute(nodes: &HashMap<String, Location>, start: String) -> Coordinate {
    if let Some(node) = nodes.get(&start) {
        match node.clone() {
            Absolute(c) => c,
            Relative(next, offset) => offset.plus(find_absolute(nodes, next)),
            Midway(a, b) => {
                let aloc = find_absolute(nodes, a);
                let bloc = find_absolute(nodes, b);
                Coordinate::midpoint(aloc, bloc)
            }
        }
    } else {
        Coordinate { x: 0, y: 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/examples/day07.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "10185,13797");
    }
}
