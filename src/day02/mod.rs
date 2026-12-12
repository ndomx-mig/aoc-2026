use std::{collections::HashMap, iter::once};

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn part1(input: &str) -> String {
    count_steps(input)
}

pub fn part2(input: &str) -> String {
    let sorting_order: HashMap<char, usize> =
        HashMap::from([('r', 6), ('v', 5), ('b', 4), ('g', 3), ('y', 2), ('o', 1)]);

    let mut as_chars: Vec<char> = input.chars().collect();
    as_chars.sort_by(|a, b| sorting_order[b].cmp(&sorting_order[a]));

    let sorted_input: String = as_chars.into_iter().collect();
    count_steps(&sorted_input)
}

fn count_steps(input: &str) -> String {
    let as_chars: Vec<char> = once('r').chain(input.chars()).collect();
    let steps: usize = as_chars
        .windows(2)
        .map(|window| {
            let curr = window.first().unwrap();
            let next = window.get(1).unwrap();

            let from = WAYPOINTS.iter().position(|c| c == curr).unwrap();
            let to = WAYPOINTS.iter().position(|c| c == next).unwrap();
            advance(from, to)
        })
        .sum();

    steps.to_string()
}

fn advance(from: usize, to: usize) -> usize {
    to.checked_sub(from)
        .filter(|_| from != to)
        .unwrap_or(6 + to - from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example_a() {
        assert_eq!(part1("roygbv"), "11");
    }

    #[test]
    fn part1_example_b() {
        assert_eq!(part1("vbgyor"), "30");
    }

    #[test]
    fn part1_example_c() {
        assert_eq!(part1("vvvvvv"), "35");
    }

    #[test]
    fn part2_example_a() {
        assert_eq!(part2("vrvbvg"), "33");
    }

    #[test]
    fn part2_example_b() {
        assert_eq!(part2("groovyyoyo"), "55");
    }

    #[test]
    fn part2_example_c() {
        assert_eq!(part2("roygbvroygbvroygbv"), "103");
    }
}
