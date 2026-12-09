pub fn part1(input: &str) -> String {
    let (mut seed, start, length) = parse_input(input);
    let mut index = 0usize;

    while read_password(&seed, start, length).is_none() {
        let range = index..(2 * index + 1);
        let sub: String = seed.get(range).unwrap().chars().rev().collect();

        seed.extend(sub.chars());
        index += 1;
    }

    read_password(&seed, start - 1, length).unwrap().to_string()
}

pub fn part2(input: &str) -> String {
    let (mut seed, fstart, length) = parse_input(input);
    let start = fstart + 100_000_000_000_000;

    String::new()
}

fn parse_input(input: &str) -> (String, usize, usize) {
    let lines: Vec<&str> = input.lines().collect();
    let delimiter = ": ";

    (
        lines[0].split_once(delimiter).unwrap().1.to_string(),
        lines[1].split_once(delimiter).unwrap().1.parse().unwrap(),
        lines[2].split_once(delimiter).unwrap().1.parse().unwrap(),
    )
}

fn read_password(seed: &String, start: usize, length: usize) -> Option<&str> {
    let range = start..(start + length);
    seed.get(range)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/examples/day08.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }
}
