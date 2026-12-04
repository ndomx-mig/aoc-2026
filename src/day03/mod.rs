use std::{cmp::min, collections::HashSet};

pub fn part1(input: &str) -> String {
    let lines: Vec<&str> = input.lines().collect();

    let rows = lines.len();
    let cols = lines.first().map(|line| line.len()).unwrap_or(0);

    let max_size = min(rows, cols) - 1;

    let mut squares = 0usize;
    for row in 0..rows {
        for col in 0..cols {
            for size in 1..=max_size {
                let Some(square) = find_square(&lines, size, row, col) else {
                    break;
                };

                square.iter().all(|&c| c == '#').then(|| {
                    squares += 1;
                });
            }
        }
    }

    squares.to_string()
}

pub fn part2(input: &str) -> String {
    let lines: Vec<&str> = input.lines().collect();
    let cols = lines.first().map(|line| line.len()).unwrap_or(0);

    let trees = find_trees(&lines);
    let mut squares: HashSet<(usize, usize)> = HashSet::new();

    trees.iter().for_each(|&t1| {
        trees.iter().filter(|&t2| *t2 != t1).for_each(|&t2| {
            if let Some(mut square) = find_square_from_pair(&trees, t1, t2, cols) {
                square.sort();
                squares.insert((square[0], square[1]));
            }
        });
    });

    squares.len().to_string()
}

fn find_square(
    lines: &Vec<&str>,
    size: usize,
    start_row: usize,
    start_col: usize,
) -> Option<[char; 4]> {
    let char_at: fn(&&str, usize) -> Option<char> = |s, idx| {
        let as_chars: Vec<char> = s.chars().collect();
        as_chars.get(idx).map(|&c| c)
    };

    let mapped_chars = [
        lines
            .get(start_row)
            .and_then(|line| char_at(line, start_col)),
        lines
            .get(start_row)
            .and_then(|line| char_at(line, start_col + size)),
        lines
            .get(start_row + size)
            .and_then(|line| char_at(line, start_col)),
        lines
            .get(start_row + size)
            .and_then(|line| char_at(line, start_col + size)),
    ];

    if mapped_chars.iter().any(|opt| opt.is_none()) {
        return None;
    }

    Some(mapped_chars.map(|opt| opt.unwrap()))
}

fn find_trees(lines: &Vec<&str>) -> HashSet<(usize, usize)> {
    let mut trees = HashSet::new();

    lines.iter().enumerate().for_each(|(row, line)| {
        line.chars()
            .enumerate()
            .filter(|(_, c)| *c == '#')
            .for_each(|(col, _)| {
                trees.insert((row, col));
            });
    });

    trees
}

fn pos2idx(pos: (usize, usize), col_size: usize) -> usize {
    pos.0 * col_size + pos.1
}

fn distance(start: (usize, usize), end: (usize, usize)) -> (i32, i32) {
    (end.0 as i32 - start.0 as i32, end.1 as i32 - start.1 as i32)
}

fn rotate90(u: (i32, i32)) -> (i32, i32) {
    (u.1, -u.0)
}

fn find_offset(
    trees: &HashSet<(usize, usize)>,
    start: (usize, usize),
    offset: (i32, i32),
) -> Option<(usize, usize)> {
    let next_row = start.0 as i32 + offset.0;
    let next_col = start.1 as i32 + offset.1;

    if next_row < 0 || next_col < 0 {
        return None;
    }

    let next = ((next_row as usize), (next_col as usize));
    trees.get(&next).cloned()
}

fn find_square_from_pair(
    trees: &HashSet<(usize, usize)>,
    p0: (usize, usize),
    p1: (usize, usize),
    col_size: usize,
) -> Option<[usize; 4]> {
    let mut offset = distance(p0, p1);
    offset = rotate90(offset);

    let Some(p2) = find_offset(trees, p1, offset) else {
        return None;
    };

    offset = rotate90(offset);
    let Some(p3) = find_offset(trees, p2, offset) else {
        return None;
    };

    let i0 = pos2idx(p0, col_size);
    let i1 = pos2idx(p1, col_size);
    let i2 = pos2idx(p2, col_size);
    let i3 = pos2idx(p3, col_size);
    
    Some([i0, i1, i2, i3])
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1SQ_A: &str = include_str!("../../inputs/examples/day03/1sq_a.txt");
    const EXAMPLE_1SQ_B: &str = include_str!("../../inputs/examples/day03/1sq_b.txt");
    const EXAMPLE_1SQ_C: &str = include_str!("../../inputs/examples/day03/1sq_c.txt");
    const EXAMPLE_1SQ_D: &str = include_str!("../../inputs/examples/day03/1sq_d.txt");
    const EXAMPLE_1SQ_E: &str = include_str!("../../inputs/examples/day03/1sq_e.txt");
    const EXAMPLE_1SQ_F: &str = include_str!("../../inputs/examples/day03/1sq_f.txt");
    const EXAMPLE_1SQ_G: &str = include_str!("../../inputs/examples/day03/1sq_g.txt");

    const EXAMPLE_2SQ_A: &str = include_str!("../../inputs/examples/day03/2sq_a.txt");
    const EXAMPLE_2SQ_B: &str = include_str!("../../inputs/examples/day03/2sq_b.txt");
    const EXAMPLE_2SQ_C: &str = include_str!("../../inputs/examples/day03/2sq_c.txt");
    const EXAMPLE_2SQ_D: &str = include_str!("../../inputs/examples/day03/2sq_d.txt");

    const EXAMPLE_5SQ_A: &str = include_str!("../../inputs/examples/day03/5sq_a.txt");
    const EXAMPLE_5SQ_B: &str = include_str!("../../inputs/examples/day03/5sq_b.txt");

    const EXAMPLE_6SQ_A: &str = include_str!("../../inputs/examples/day03/6sq_a.txt");
    const EXAMPLE_6SQ_B: &str = include_str!("../../inputs/examples/day03/6sq_b.txt");

    const EXAMPLE_30SQ: &str = include_str!("../../inputs/examples/day03/30sq.txt");

    const EXAMPLE_196SQ: &str = include_str!("../../inputs/examples/day03/196sq.txt");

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
    fn part1_example_5sq_a() {
        assert_eq!(part1(EXAMPLE_5SQ_A), "5");
    }

    #[test]
    fn part1_example_30sq() {
        assert_eq!(part1(EXAMPLE_30SQ), "30");
    }

    #[test]
    fn part2_example_1sq_e() {
        assert_eq!(part2(EXAMPLE_1SQ_E), "1");
    }

    #[test]
    fn part2_example_1sq_f() {
        assert_eq!(part2(EXAMPLE_1SQ_F), "1");
    }

    #[test]
    fn part2_example_1sq_g() {
        assert_eq!(part2(EXAMPLE_1SQ_G), "1");
    }

    #[test]
    fn part2_example_5sq_b() {
        assert_eq!(part2(EXAMPLE_5SQ_B), "5");
    }

    #[test]
    fn part2_example_6sq_a() {
        assert_eq!(part2(EXAMPLE_6SQ_A), "6");
    }

    #[test]
    fn part2_example_6sq_b() {
        assert_eq!(part2(EXAMPLE_6SQ_B), "6");
    }

    #[test]
    fn part2_example_196sq() {
        assert_eq!(part2(EXAMPLE_196SQ), "196");
    }
}
