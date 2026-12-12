use crate::day10::region::Region;

mod region;

pub fn part1(input: &str) -> String {
    let regions = parse_input(input);

    regions
        .iter()
        .map(|region| region.solve_robots().iter().sum::<usize>() as u64)
        .product::<u64>()
        .to_string()
}

pub fn part2(_input: &str) -> String {
    String::new()
}

fn parse_input(input: &str) -> Vec<Region> {
    let mut regions = Vec::new();

    let mut start = 0usize;
    for (row, line) in input.lines().enumerate() {
        if line.len() == 0 {
            let region_raw = input
                .lines()
                .skip(start)
                .take(row - start)
                .collect::<Vec<&str>>()
                .join("\n");

            regions.push(Region::from_lines(region_raw));
            start = row + 1;
        }
    }

    let last_region = input.lines().skip(start).collect::<Vec<&str>>().join("\n");

    regions.push(Region::from_lines(last_region));
    regions
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/examples/day10.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "48384");
    }
}
