use std::collections::{HashMap, HashSet};

type VertexRecord = HashMap<u32, HashSet<u32>>;

pub fn part1(input: &str) -> String {
    let mut vertices: VertexRecord = HashMap::new();

    for line in input.lines() {
        let split: Vec<&str> = line.split('-').collect();
        let first: u32 = split[0].parse().unwrap();
        let tail: Vec<u32> = split[1]
            .split(',')
            .map(|val| val.parse().unwrap())
            .collect();

        extend(&mut vertices, &first, &tail);
        for val in &tail {
            insert(&mut vertices, val, first);
        }
    }

    let steps = vertices.len().isqrt() / 2;

    let mut current = vertices
        .iter()
        .find_map(|(key, val)| (val.len() == 2).then_some(*key))
        .unwrap();

    let mut next: u32;
    let mut visited: HashSet<u32> = HashSet::new();
    for _ in 0..steps {
        next = find_diagonal(&vertices, current, &visited);

        visited.extend(vertices[&current].clone());
        current = next;
    }

    current.to_string()
}

pub fn part2(_input: &str) -> String {
    String::new()
}

fn extend(vertices: &mut VertexRecord, key: &u32, data: &Vec<u32>) {
    if let Some(entry) = vertices.get_mut(key) {
        entry.extend(data);
    } else {
        vertices.insert(*key, HashSet::from_iter(data.clone()));
    }
}

fn insert(vertices: &mut VertexRecord, key: &u32, data: u32) {
    extend(vertices, key, &vec![data]);
}

fn find_diagonal(vertices: &VertexRecord, start: u32, forbidden: &HashSet<u32>) -> u32 {
    let candidates: Vec<&u32> = vertices[&start].difference(forbidden).collect();
    let anchor = candidates[0];
    let next = candidates[1];

    let neighbors = vertices[next].clone();
    neighbors
        .iter()
        .filter_map(|&n| (n != start && vertices[&n].contains(anchor)).then_some(n))
        .collect::<Vec<u32>>()[0]
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/examples/day06.txt");
    const EXAMPLE2: &str = include_str!("../../inputs/examples/day06b.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "6");
    }

    #[test]
    fn part1_example_2() {
        assert_eq!(part1(EXAMPLE2), "13");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "");
    }
}
