use std::fmt::Debug;

use crate::utils::binary_tree::leaf::Leaf;

pub struct BinaryTree<T: Clone + Debug> {
    pub leaves: Vec<Leaf<T>>,
}

impl<T> BinaryTree<T>
where
    T: Clone + Debug,
{
    pub fn new(data: T) -> Self {
        let root = Leaf::root(data);
        Self { leaves: vec![root] }
    }

    pub fn path_to(&self, leaf: &Leaf<T>) -> Vec<T> {
        let data = leaf.data.clone();
        match leaf.parent {
            None => vec![data],
            Some(parent_idx) => {
                let parent = &self.leaves[parent_idx];
                std::iter::once(data).chain(self.path_to(parent)).collect()
            }
        }
    }

    pub fn add_child(&mut self, parent_idx: usize, data: T) -> usize {
        let new_idx = self.next_idx();
        let leaf = Leaf {
            parent: Some(parent_idx),
            children: Vec::new(),
            index: new_idx,
            data,
        };

        let parent = &mut self.leaves[parent_idx];
        parent.children.push(new_idx);

        self.leaves.push(leaf);

        new_idx
    }

    pub fn print(&self) {
        self.print_from("", 0, false);
    }

    fn print_from(&self, prefix: &str, index: usize, is_last: bool) {
        let leaf = &self.leaves[index];

        println!(
            "{}{}{:?}",
            prefix,
            if is_last { "└── " } else { "├── " },
            leaf.data
        );

        for (i, next) in leaf.children.iter().enumerate() {
            let last = i == leaf.children.len() - 1;

            self.print_from(
                &format!("{}{}", prefix, if is_last { "    " } else { "│   " }),
                *next,
                last,
            );
        }
    }

    fn next_idx(&self) -> usize {
        self.leaves.len()
    }
}
