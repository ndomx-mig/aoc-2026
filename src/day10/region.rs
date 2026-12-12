use std::collections::HashSet;

use crate::utils::{binary_tree::binary_tree::BinaryTree, index2d::Index2d};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum TileKind {
    RobotStart,
    Shelter,
    Path,
    _Wall,
}

#[derive(Debug, Clone, Copy)]
pub struct RegionTile {
    pub location: Index2d,
    pub kind: TileKind,
}

#[derive(Debug)]
pub struct Region {
    pub robots: Vec<Index2d>,
    pub shelters: Vec<Index2d>,
    pub paths: Vec<Index2d>,
    pub _walls: Vec<Index2d>,
}

impl Region {
    pub fn from_lines(region_str: String) -> Self {
        let mut robots: Vec<Index2d> = Vec::new();
        let mut shelters: Vec<Index2d> = Vec::new();
        let mut paths: Vec<Index2d> = Vec::new();
        let mut _walls: Vec<Index2d> = Vec::new();

        region_str.lines().enumerate().for_each(|(row, line)| {
            line.chars().enumerate().for_each(|(col, c)| {
                let pos = Index2d { row, col };
                match c {
                    '#' => _walls.push(pos),
                    '@' => robots.push(pos),
                    '.' => paths.push(pos),
                    'S' => shelters.push(pos),
                    _ => {}
                }
            });
        });

        Self {
            robots,
            shelters,
            paths,
            _walls,
        }
    }

    pub fn solve_robots(&self) -> Vec<usize> {
        self.robots
            .iter()
            .map(|&pos| self.solve_path(pos))
            .collect()
    }

    fn solve_path(&self, start_pos: Index2d) -> usize {
        let mut btree = BinaryTree::new(RegionTile {
            kind: TileKind::RobotStart,
            location: start_pos,
        });

        self.read_paths(&mut btree, 0);

        let shelter_opt = btree
            .leaves
            .iter()
            .find(|&l| l.data.kind == TileKind::Shelter);

        if let Some(shelter) = shelter_opt {
            let leaves = btree.path_to(shelter);
            return leaves.len().checked_sub(1).unwrap_or(0);
        }

        0
    }

    fn valid_paths(&self, start: Index2d, visited: HashSet<Index2d>) -> Vec<RegionTile> {
        let shelter_candidates = self
            .shelters
            .iter()
            .filter(|&p| !visited.contains(p) && Index2d::dist2(&start, p) == 1)
            .nth(0);

        if let Some(shelter) = shelter_candidates {
            return vec![RegionTile {
                kind: TileKind::Shelter,
                location: *shelter,
            }];
        }

        self.paths
            .iter()
            .filter_map(|p| {
                (!visited.contains(p) && Index2d::dist2(&start, p) == 1).then(|| RegionTile {
                    location: *p,
                    kind: TileKind::Path,
                })
            })
            .collect()
    }

    fn read_paths(&self, btree: &mut BinaryTree<RegionTile>, root_idx: usize) {
        let root = &btree.leaves[root_idx];
        let neighbors = self.valid_paths(
            root.data.location,
            btree.leaves.iter().map(|leaf| leaf.data.location).collect(),
        );

        for next in neighbors {
            let next_idx = btree.add_child(root_idx, next);
            self.read_paths(btree, next_idx);
        }
    }
}
