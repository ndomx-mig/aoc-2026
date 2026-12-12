pub mod binary_tree;
pub mod direction;
pub mod grid;
pub mod index2d;

pub fn to_base(base10: u32, base: u32, length: usize) -> String {
    let mut result = String::new();
    let mut reminder = base10;

    while reminder > 0 {
        result.push(char::from_digit(reminder % base, 10).unwrap());
        reminder = reminder / base;
    }

    while result.len() < length {
        result.push('0');
    }

    result.chars().rev().collect()
}

pub fn to_symbols<T: Clone>(n: u32, symbols: &Vec<T>, length: usize) -> Vec<T> {
    let base = symbols.len();
    let as_base = to_base(n, base as u32, length);

    as_base
        .chars()
        .into_iter()
        .map(|c| {
            let index = c.to_digit(10).unwrap() as usize;
            symbols.get(index).unwrap().clone()
        })
        .collect()
}
