use std::collections::HashMap;

use crate::{
    day09::tile::{PlacedTile, Tile}, utils::{direction::Direction, grid::Grid},
};

mod placements;
mod tile;

pub fn part1(input: &str) -> String {
    let mut grid = Grid::from_lines(input.lines().collect());

    infer_traces(&mut grid);

    let cost = calculate_cost(&grid);
    cost.to_string()
}

pub fn part2(_input: &str) -> String {
    String::new()
}

fn update_grid(grid: &mut Grid, tile: PlacedTile) -> bool {
    if tile.row >= grid.rows || tile.col >= grid.cols {
        return false;
    }

    let data = Tile::to_char(&tile.cell);

    grid.data[tile.row][tile.col] = data;
    true
}

fn infer_traces(grid: &mut Grid) {
    let mut findings = 1usize;
    while findings > 0 {
        let updates = check_grid(&grid);
        findings = updates.len();

        for update in updates {
            update_grid(grid, update);
        }
    }
}

fn calculate_cost(grid: &Grid) -> u64 {
    let mut result = 0u64;

    for (row, rdata) in grid.data.iter().enumerate() {
        for (col, cdata) in rdata.iter().enumerate() {
            let pos_factor = (1 + row + 1000 * col) as u64;
            result += Tile::from(cdata.clone()).cost() * pos_factor;
        }
    }

    result
}

fn check_grid(grid: &Grid) -> Vec<PlacedTile> {
    let mut result = Vec::new();

    for row in 0..grid.rows {
        for col in 0..grid.cols {
            let elem = grid.get(row, col).unwrap();
            if elem != '.' {
                continue;
            }

            let neighbors = find_neighbors(grid, row, col);
            let candidates = placements::find_candidates(&neighbors);
            if candidates.len() == 1 {
                result.push(PlacedTile {
                    row,
                    col,
                    cell: candidates[0],
                });
            }
        }
    }

    result
}

fn find_neighbors(grid: &Grid, row: usize, col: usize) -> HashMap<Direction, Tile> {
    let mut result = HashMap::new();

    for dir in Direction::all() {
        if let Some(c) = grid.get_neighbor(row, col, dir) {
            result.insert(dir, Tile::from(c));
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_01: &str = include_str!("../../inputs/examples/day09/01.txt");
    const EXAMPLE_02: &str = include_str!("../../inputs/examples/day09/02.txt");
    const EXAMPLE_03: &str = include_str!("../../inputs/examples/day09/03.txt");

    #[test]
    fn part1_example_01() {
        assert_eq!(part1(EXAMPLE_01), "290521");
    }

    #[test]
    fn part1_example_02() {
        assert_eq!(part1(EXAMPLE_02), "50104");
    }

    #[test]
    fn part1_example_03() {
        assert_eq!(part1(EXAMPLE_03), "1853455");
    }
}
