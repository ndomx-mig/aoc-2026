pub fn part1(input: &str) -> String {
    let lines: Vec<&str> = input.lines().collect();

    let cost: usize = lines
        .iter()
        .map(|line| {
            let filtered = line.replace("?", "");
            let pattern = find_pattern(filtered.chars().collect(), &line.to_string());

            pattern.map(|s| s.len()).unwrap_or_default()
        })
        .sum();

    cost.to_string()
}

pub fn part2(input: &str) -> String {
    let lines: Vec<&str> = input.lines().collect();
    let joined = lines.join("").replace("?", "");

    println!("joined length={:?}", joined.len());

    String::new()
}

fn to_base(base10: usize, symbols: &Vec<char>, length: usize) -> String {
    let base = symbols.len();

    let mut result = Vec::new();
    let mut reminder = base10;

    while reminder > 0 {
        result.push(symbols[reminder % base]);
        reminder = reminder / base;
    }

    while result.len() < length {
        result.push(symbols[0]);
    }

    result.iter().rev().collect()
}

fn find_pattern(symbols: Vec<char>, target: &String) -> Option<String> {
    let base = symbols.len();
    if base == 0 {
        return Some("_".to_string());
    } else if base == 1 {
        return Some(symbols[0].to_string());
    }

    for digits in 1..=target.len() {
        let pattern_count = symbols.len().pow(digits as u32);
        for k in 0..pattern_count {
            let pattern = to_base(k, &symbols, digits);
            if evaluate_pattern(&pattern, target) {
                return Some(pattern);
            }
        }
    }

    None
}

fn evaluate_pattern(pattern: &String, target: &String) -> bool {
    let mut cycle_iter = pattern.chars().cycle();
    for c in target.chars() {
        let next = cycle_iter.next().unwrap_or('_');
        if c != next && c != '?' {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/examples/day04.txt");

    #[test]
    fn part1_example_1() {
        assert_eq!(part1("rgbrgbrgbr"), "3");
    }

    #[test]
    fn part1_example_2() {
        assert_eq!(part1("?vr"), "2");
    }

    #[test]
    fn part1_example_3() {
        assert_eq!(part1("o??v???y"), "5");
    }

    #[test]
    fn part1_example_4() {
        assert_eq!(part1("??bg?v??"), "4");
    }

    #[test]
    fn part1_example_5() {
        assert_eq!(part1("??b?????"), "1");
    }

    #[test]
    fn part1_example_6() {
        assert_eq!(part1("????????"), "1");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "16");
    }
}
