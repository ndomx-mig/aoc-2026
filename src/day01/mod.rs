use std::collections::HashMap;

pub fn part1(input: &str) -> String {
    let ids = parse_inputs(input);

    let mut id_map: HashMap<u32, usize> = HashMap::new();
    ids.iter().for_each(|id| {
        match id_map.get(id) {
            Some(&count) => id_map.insert(*id, count + 1),
            _ => id_map.insert(*id, 1),
        };
    });

    let mut pairs: Vec<(u32, usize)> = id_map.iter().map(|(&k, &v)| (k, v)).collect();
    pairs.sort_by(|&a, &b| b.1.cmp(&a.1));

    let prod: u32 = pairs.get(0..3).unwrap().iter().map(|(k, _)| k).product();
    prod.to_string()
}

pub fn part2(input: &str) -> String {
    let ids = parse_inputs(input);

    let mut id_map: HashMap<u32, usize> = HashMap::new();
    ids.iter().for_each(|id| {
        match id_map.get(id) {
            Some(&count) => id_map.insert(*id, count + 1),
            _ => id_map.insert(*id, 1),
        };
    });

    let mut pairs: Vec<(u32, usize)> = id_map.iter().map(|(&k, &v)| (k, v)).collect();
    pairs.sort_by(|&a, &b| a.1.cmp(&b.1));

    let prod: u32 = pairs.get(0..3).unwrap().iter().map(|(k, _)| k).product();
    prod.to_string()
}

fn parse_inputs(input: &str) -> Vec<u32> {
    input
        .split('\n')
        .into_iter()
        .map(|line| line.trim().parse().unwrap())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/examples/day01.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "186276");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "193050");
    }
}
