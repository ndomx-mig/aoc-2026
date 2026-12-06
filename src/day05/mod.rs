use std::{
    collections::{HashSet, VecDeque},
};

use crate::{day05::operation::Operation, utils::to_symbols};

mod operation;

pub fn part1(input: &str) -> String {
    let ops = parse_operations(input);
    let max_length = ops.len().pow(3);

    let mut result_set: HashSet<u32> = HashSet::new();
    for index in 0..max_length {
        let result = evaluate_ops(index, &ops);
        result_set.insert(result);
    }

    result_set.iter().sum::<u32>().to_string()
}

pub fn part2(input: &str) -> String {
    let ops = parse_operations(input);

    let mut visited = HashSet::new();
    let mut to_visit = VecDeque::from([0u32]);

    while let Some(next) = to_visit.pop_front() {
        let result= apply_ops(next, &ops);
        for val in result {
            if visited.insert(val) {
                to_visit.push_back(val);
            }
        }
    }

    visited.iter().sum::<u32>().to_string()
}

fn parse_operations(input: &str) -> Vec<Operation> {
    let ops: Vec<&str> = input.split(" ").collect();

    let mut result = Vec::new();
    for op in ops {
        let content = op.replace("[", "").replace("]", "");

        if let Some(val) = content.strip_prefix("*") {
            result.push(Operation::Multiply(val.parse().unwrap()));
        } else if let Some(val) = content.strip_prefix("/") {
            result.push(Operation::Divide(val.parse().unwrap()));
        } else if content.starts_with("oct") {
            result.push(Operation::Oct);
        } else if content.starts_with("bksp") {
            result.push(Operation::Bksp);
        } else if content.contains("->") {
            let vals: Vec<&str> = content.split("->").collect();
            result.push(Operation::Replace(
                vals[0].parse().unwrap(),
                vals[1].parse().unwrap(),
            ));
        } else {
            let first = (content.as_bytes()[0] - b'0') as u32;
            result.push(Operation::Append(first));
        }
    }

    result
}

fn evaluate_ops(index: usize, ops: &Vec<Operation>) -> u32 {
    let as_ops = to_symbols(index as u32, ops, 3);
    as_ops.iter().fold(0, |acc, op| op.apply(acc))
}

fn apply_ops(n: u32, ops: &Vec<Operation>) -> HashSet<u32> {
    HashSet::from_iter(ops.iter().map(|op| op.apply(n)).filter(|&val| val < 10_000))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "4268");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "35332647");
    }

    #[test]
    fn part2_example_b() {
        assert_eq!(part2("[9]"), "11106");
    }
}
