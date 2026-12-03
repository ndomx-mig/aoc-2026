pub fn part1(_input: &str) -> String {
    String::new()
}

pub fn part2(_input: &str) -> String {
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1SQ_A: &str = include_str!("../../inputs/examples/day03/1sq_a.txt");
    const EXAMPLE_1SQ_B: &str = include_str!("../../inputs/examples/day03/1sq_b.txt");
    const EXAMPLE_1SQ_C: &str = include_str!("../../inputs/examples/day03/1sq_c.txt");
    const EXAMPLE_1SQ_D: &str = include_str!("../../inputs/examples/day03/1sq_d.txt");

    const EXAMPLE_2SQ_A: &str = include_str!("../../inputs/examples/day03/2sq_a.txt");
    const EXAMPLE_2SQ_B: &str = include_str!("../../inputs/examples/day03/2sq_b.txt");
    const EXAMPLE_2SQ_C: &str = include_str!("../../inputs/examples/day03/2sq_c.txt");
    const EXAMPLE_2SQ_D: &str = include_str!("../../inputs/examples/day03/2sq_d.txt");

    const EXAMPLE_5SQ: &str = include_str!("../../inputs/examples/day03/5sq.txt");
    const EXAMPLE_30SQ: &str = include_str!("../../inputs/examples/day03/30sq.txt");

    #[test]
    fn part1_example_1sq_a() {
        assert_eq!(part1(EXAMPLE_1SQ_A), "1");
    }

    #[test]
    fn part1_example_1sq_b() {
        assert_eq!(part1(EXAMPLE_1SQ_B), "1");
    }

    #[test]
    fn part1_example_1sq_c() {
        assert_eq!(part1(EXAMPLE_1SQ_C), "1");
    }

    #[test]
    fn part1_example_1sq_d() {
        assert_eq!(part1(EXAMPLE_1SQ_D), "1");
    }

    #[test]
    fn part1_example_2sq_a() {
        assert_eq!(part1(EXAMPLE_2SQ_A), "2");
    }

    #[test]
    fn part1_example_2sq_b() {
        assert_eq!(part1(EXAMPLE_2SQ_B), "2");
    }

    #[test]
    fn part1_example_2sq_c() {
        assert_eq!(part1(EXAMPLE_2SQ_C), "2");
    }

    #[test]
    fn part1_example_2sq_d() {
        assert_eq!(part1(EXAMPLE_2SQ_D), "2");
    }

    #[test]
    fn part1_example_5sq() {
        assert_eq!(part1(EXAMPLE_5SQ), "5");
    }

    #[test]
    fn part1_example_30sq() {
        assert_eq!(part1(EXAMPLE_30SQ), "30");
    }
}
