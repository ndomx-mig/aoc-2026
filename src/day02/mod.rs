use std::iter::once;

pub fn part1(input: &str) -> String {
    let as_chars: Vec<char> = once('r').chain(input.chars()).collect();
    let steps: usize = as_chars
        .windows(2)
        .map(|window| {
            let c = window.get(0).unwrap();
            let n = window.get(1).unwrap();

            let from = char_to_idx(c);
            let to = char_to_idx(n);
            advance(from, to)
        })
        .sum();

    steps.to_string()
}

pub fn part2(_input: &str) -> String {
    String::new()
}

fn advance(from: usize, to: usize) -> usize {
    to.checked_sub(from)
        .filter(|_| from != to)
        .unwrap_or(6 + to - from)
}

fn char_to_idx(c: &char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("index not found"),
    }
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
}
